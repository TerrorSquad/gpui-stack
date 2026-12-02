# 0005. One running app per user; later launches and links hand off

- Status: Accepted

## Context

A desktop app is started again from the menu, a file manager or a `scheme://` link while it already runs. Two
processes on the same data race their writes.

## Decision

- The first launch listens on a Unix socket in the user's runtime folder (`$XDG_RUNTIME_DIR`, else a 0700 folder of
  ours; refused if it isn't the user's alone); the socket is 0600. A later launch sends its arguments (a version
  line, then one per line, at most 1 MiB, within 2 s) and exits; one that gets no answer exits with a message
  instead of starting a second app.
- macOS delivers `scheme://` links as an Apple Event to the running app (`on_open_urls`); they go through the same
  channel as the socket's messages.
- An arriving link never acts alone: it may open or show something, never change data or make a request.
- No TCP port and no local web server.
- `--install-desktop` (Linux: desktop file with the scheme, icon) and `--install-app` (macOS: an ad-hoc signed
  `.app`) write only under the user's home, idempotently; uninstall removes only what is marked ours.

## Consequences

- Windows isn't covered by the socket (no `std::os::unix`): add a named pipe if you target it.
