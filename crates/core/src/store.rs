//! Atomic JSON files: written to a temp file beside the target, synced, then renamed over it, all through `fsio`,
//! so a crash or a full disk never leaves a half-written file under the real name.

use crate::fsio;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::io::{self, Write as _};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("couldn't read or write {path}: {source}")]
    Io { path: String, source: io::Error },
    #[error("{path} isn't valid: {source}")]
    Bad { path: String, source: serde_json::Error },
}

fn io(path: &Path) -> impl FnOnce(io::Error) -> StoreError + '_ {
    move |source| StoreError::Io {
        path: path.display().to_string(),
        source,
    }
}

/// Writes `bytes` to `path` atomically: `<path>.tmp`, synced, then renamed.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    if let Some(dir) = path.parent() {
        fsio::create_dir_all(dir).map_err(io(dir))?;
    }
    let tmp = path.with_extension("tmp");
    let result = (|| {
        let mut out = fsio::create(&tmp)?;
        out.write_all(bytes)?;
        out.sync_all()?;
        fsio::rename(&tmp, path)
    })();
    if result.is_err() {
        // a failed write leaves nothing behind; the old file is untouched
        let _ = std::fs::remove_file(&tmp);
    }
    result.map_err(io(path))
}

/// `value` as pretty JSON, atomically.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), StoreError> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|source| StoreError::Bad {
        path: path.display().to_string(),
        source,
    })?;
    write_atomic(path, &bytes)
}

/// The JSON at `path`; `None` when there is no file yet. A file that doesn't parse is an error, never a default:
/// writing a default over it would lose what was there.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, StoreError> {
    let bytes = match fsio::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(io(path)(e)),
    };
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|source| StoreError::Bad {
            path: path.display().to_string(),
            source,
        })
}
