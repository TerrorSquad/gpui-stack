//! One running app per user (docs/adr/0005): the runtime folder and its socket, handing a later launch's arguments
//! (files, `gpui-stack://` links) to the app already running there, and the listening half the window runs. There is
//! no TCP port and no local web server.
//!
//! The socket is trusted no further than that: a message over `MAX_TEXT`, slower than `TIMEOUT`, without the version
//! line, or (on Linux) from another user is dropped without an answer. Messages are never logged.

use std::fs::{self, DirBuilder};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::MetadataExt as _;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::UnixListener;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;
use std::time::Instant;

/// The most a message may hold.
pub const MAX_TEXT: usize = 1 << 20;
/// How long a write, a read or a whole message may take, on either side.
pub const TIMEOUT: Duration = Duration::from_secs(2);
/// The first line of a message: the wire format's version.
pub const HELLO: &str = "gpui-stack 1\n";
/// The listener's whole answer to a message it took.
pub const OK: &[u8] = b"ok\n";
/// `sun_path`'s size, the trailing NUL included: a socket path must be shorter.
const SUN_PATH: usize = if cfg!(target_os = "macos") { 104 } else { 108 };

#[derive(Debug)]
pub enum InstanceError {
    /// The runtime folder isn't the user's alone.
    Unsafe(String),
    /// Another the app is on the socket (answering, or hung).
    Running,
    Io(std::io::Error),
}

impl From<std::io::Error> for InstanceError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl std::fmt::Display for InstanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsafe(why) => write!(f, "{why}"),
            Self::Running => write!(f, "the app is already running"),
            Self::Io(e) => write!(f, "{e}"),
        }
    }
}

/// The folder the socket lives in: `GPUI_STACK_RUNTIME_DIR` (tests), else in a Flatpak
/// `$XDG_RUNTIME_DIR`, else the fallback
/// (`fallback_dir`). Whichever it is, it must be a real folder (not a link), ours, and 0700, else `Unsafe`: someone else
/// able to open it could read what is sent or plant a socket of their own. A shared temp folder could hold one someone
/// else made first.
pub fn runtime_dir(env: &impl Fn(&str) -> Option<String>) -> Result<PathBuf, InstanceError> {
    let set = |k: &str| env(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let uid = rustix::process::getuid().as_raw();
    // inside a Flatpak the host's runtime folder isn't visible: the app's own one is (ADR 0026)
    let dir = set("GPUI_STACK_RUNTIME_DIR")
        .or_else(|| set("XDG_RUNTIME_DIR"))
        .map_or_else(|| fallback_dir(env, uid), Ok)?;
    // bind would fail with a bare "invalid argument"; this says why
    let socket = socket_path(&dir);
    if socket.as_os_str().len() >= SUN_PATH {
        return Err(InstanceError::Unsafe(format!(
            "the socket path {} is longer than the system allows ({} bytes)",
            socket.display(),
            SUN_PATH - 1
        )));
    }
    let mut builder = DirBuilder::new();
    // the macOS fallback's parents (~/Library/Caches) may be missing in a bare home
    builder.mode(0o700).recursive(cfg!(target_os = "macos"));
    let existed = fs::symlink_metadata(&dir).is_ok();
    match builder.create(&dir) {
        // made here: 0700 whatever the umask did to it
        Ok(()) if !existed => fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?,
        Ok(()) => {}
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.into()),
    }
    // ponytail: checked here, bound later; on a temp folder without the sticky bit someone could swap the folder in
    // between. Every usual temp folder is sticky; an fd-relative bind (bindat) would close it if one isn't.
    // not followed: a link someone else planted would point the socket wherever they like
    let m = fs::symlink_metadata(&dir)?;
    if !m.is_dir() || m.uid() != uid || m.mode() & 0o777 != 0o700 {
        return Err(InstanceError::Unsafe(format!(
            "{} isn't a folder only this user can open",
            dir.display()
        )));
    }
    Ok(dir)
}

/// Without a runtime folder from the session: on Linux `<temp>/gpui-stack-<uid>`. On macOS a fixed folder in the
/// user's caches (`~/Library/Caches/gpui-stack`), since `$TMPDIR` can differ between a Terminal launch and one from
/// macOS's launch service, and the two must find the same socket.
fn fallback_dir(env: &impl Fn(&str) -> Option<String>, uid: u32) -> Result<PathBuf, InstanceError> {
    let set = |k: &str| env(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(target_os = "macos") {
        let home = set("HOME")
            .filter(|h| h.is_absolute())
            .ok_or_else(|| InstanceError::Unsafe("HOME isn't set, so there is no folder for the socket".into()))?;
        return Ok(home.join("Library/Caches/gpui-stack"));
    }
    Ok(set("TMPDIR")
        .unwrap_or_else(std::env::temp_dir)
        .join(format!("gpui-stack-{uid}")))
}

#[must_use]
pub fn socket_path(dir: &Path) -> PathBuf {
    dir.join("gpui-stack.sock")
}

#[derive(Debug, PartialEq, Eq)]
pub enum HandOff {
    /// The running the app has the addresses.
    Delivered,
    /// Nothing listens: this launch is the one.
    NotRunning,
    /// Something accepted but didn't answer in time: a hung the app, which must not get a second engine beside it.
    NoAnswer,
}

/// The message `hand_off` sends for `args`, and how many of them it carries. Arguments with a newline can't be framed
/// and are left out; the listener drops a message over `MAX_TEXT` whole, so the ones after the first that wouldn't
/// fit are left out instead.
#[must_use]
pub fn message(args: &[String]) -> (String, usize) {
    let mut msg = String::from(HELLO);
    let mut n = 0;
    for a in args.iter().filter(|a| !a.contains('\n')) {
        if msg.len() + a.len() + 1 > MAX_TEXT {
            break;
        }
        msg.push_str(a);
        msg.push('\n');
        n += 1;
    }
    (msg, n)
}

/// Sends `args` to the the app listening in `dir`. Arguments with a newline can't be framed and are left out.
#[must_use]
pub fn hand_off(dir: &Path, args: &[String]) -> HandOff {
    let path = socket_path(dir);
    // a socket someone else made isn't the app: nothing is sent to it
    if fs::symlink_metadata(&path).is_ok_and(|m| m.uid() != rustix::process::getuid().as_raw()) {
        return HandOff::NotRunning;
    }
    // ponytail: connect has no timeout; a listener whose backlog is full could hold it. A non-blocking connect
    // polled for TIMEOUT would bound it if that ever shows up.
    let Ok(mut s) = UnixStream::connect(&path) else {
        // no socket, a stale one (refused), or one we can't open: nobody to hand to
        return HandOff::NotRunning;
    };
    let (msg, _) = message(args);
    let sent = s.set_write_timeout(Some(TIMEOUT)).is_ok()
        && s.write_all(msg.as_bytes()).is_ok()
        && s.shutdown(std::net::Shutdown::Write).is_ok();
    if !sent || s.set_read_timeout(Some(TIMEOUT)).is_err() {
        return HandOff::NoAnswer;
    }
    let mut answer = Vec::new();
    match s.take(OK.len() as u64 + 1).read_to_end(&mut answer) {
        Ok(_) if answer == OK => HandOff::Delivered,
        _ => HandOff::NoAnswer,
    }
}

/// Connections read at once; more are dropped, so a flood can't make a thread each.
const MAX_CONNECTIONS: usize = 16;

/// The socket and its accept thread. Dropping it stops the thread and removes the socket file, if it is still the one
/// this listener made (a later instance may have replaced it after this one was taken for stale).
pub struct Listener {
    path: PathBuf,
    inode: (u64, u64),
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        if fs::symlink_metadata(&self.path).is_ok_and(|m| (m.dev(), m.ino()) == self.inode) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// Whether a the app listens in `dir`, asked without a message: it doesn't come forward (`--background` at login
/// leaves a running one alone). A connection that sends nothing is dropped unanswered there.
#[must_use]
pub fn running(dir: &Path) -> bool {
    UnixStream::connect(socket_path(dir)).is_ok()
}

/// Listens in `dir`: each message's arguments (after the version line) go to `tx`. A socket that answers means
/// the app is running (`Running`); one that doesn't is a leftover from a crash, replaced.
pub fn listen(dir: &Path, tx: async_channel::Sender<Vec<String>>) -> Result<Listener, InstanceError> {
    let path = socket_path(dir);
    let socket = match UnixListener::bind(&path) {
        Err(e) if e.kind() == ErrorKind::AddrInUse => {
            // only a socket nobody listens on is a crash's leftover; one that accepts but doesn't answer is a hung
            // the app, never replaced by a second engine
            // asked without a message, so a window already running isn't brought forward by the probe
            if running(dir) {
                return Err(InstanceError::Running);
            }
            fs::remove_file(&path)?;
            UnixListener::bind(&path)?
        }
        other => other?,
    };
    // set before any accept, whatever the umask made it
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    let m = fs::symlink_metadata(&path)?;
    // ponytail: the accept loop polls every 50 ms so Drop can stop it without a wake-up connection
    socket.set_nonblocking(true)?;
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let thread = std::thread::Builder::new()
        .name("gpui-stack-instance".into())
        .spawn(move || accept_loop(&socket, &flag, &tx))?;
    Ok(Listener {
        path,
        inode: (m.dev(), m.ino()),
        stop,
        thread: Some(thread),
    })
}

fn accept_loop(socket: &UnixListener, stop: &AtomicBool, tx: &async_channel::Sender<Vec<String>>) {
    let open = Arc::new(AtomicUsize::new(0));
    while !stop.load(Ordering::Relaxed) {
        match socket.accept() {
            Ok((s, _)) => {
                if open.fetch_add(1, Ordering::Relaxed) >= MAX_CONNECTIONS {
                    open.fetch_sub(1, Ordering::Relaxed);
                    continue;
                }
                let (count, tx) = (open.clone(), tx.clone());
                // one thread each, so a client that stalls doesn't hold up the next
                let spawned = std::thread::Builder::new()
                    .name("gpui-stack-instance".into())
                    .spawn(move || {
                        if let Some(args) = serve(s) {
                            let _ = tx.send_blocking(args);
                        }
                        count.fetch_sub(1, Ordering::Relaxed);
                    });
                if spawned.is_err() {
                    open.fetch_sub(1, Ordering::Relaxed);
                }
            }
            // nothing waiting (or a passing accept error, such as out of file handles): look again shortly
            Err(_) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

/// Reads one message and answers `ok`; `None` (no answer) for anything over the size or time limits, malformed, or
/// from another user.
fn serve(mut s: UnixStream) -> Option<Vec<String>> {
    // macOS hands the listener's non-blocking mode on to accepted sockets
    s.set_nonblocking(false).ok()?;
    if !same_user(&s) {
        return None;
    }
    let deadline = Instant::now() + TIMEOUT;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 16 << 10];
    loop {
        let left = deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())?;
        s.set_read_timeout(Some(left)).ok()?;
        match s.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > MAX_TEXT {
                    return None;
                }
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    let args = parse_message(&buf)?;
    s.set_write_timeout(Some(TIMEOUT)).ok()?;
    s.write_all(OK).ok()?;
    Some(args)
}

/// The arguments of a version-1 message, one per line.
pub fn parse_message(buf: &[u8]) -> Option<Vec<String>> {
    let body = std::str::from_utf8(buf).ok()?.strip_prefix(HELLO)?;
    Some(body.split_terminator('\n').map(String::from).collect())
}

/// The folder is the user's alone already; on Linux the peer's uid is checked too, in case it was opened up.
#[cfg(target_os = "linux")]
fn same_user(s: &UnixStream) -> bool {
    rustix::net::sockopt::socket_peercred(s).is_ok_and(|c| c.uid == rustix::process::getuid())
}

#[cfg(not(target_os = "linux"))]
fn same_user(_: &UnixStream) -> bool {
    true
}
