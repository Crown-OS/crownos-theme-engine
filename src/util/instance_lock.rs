use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

const LOCK_PATH_UNDER_RUNTIME_DIR: &str = "crownos/theme-engine.lock";

/// An exclusive lock on a file. The system drops the lock when this value
/// drops or the process ends.
#[derive(Debug)]
pub struct InstanceLock {
    _file: File,
}

impl InstanceLock {
    /// Takes the lock at `path` and creates the parent directory first.
    /// Gives `None` when another process holds the lock.
    pub fn try_acquire(path: &Path) -> io::Result<Option<Self>> {
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Self { _file: file })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }
}

/// The lock file of the watcher. `None` when the session has no runtime directory.
pub fn watcher_lock_path() -> Option<PathBuf> {
    dirs::runtime_dir().map(|runtime_dir| runtime_dir.join(LOCK_PATH_UNDER_RUNTIME_DIR))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_lock_path(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("theme-engine-lock-{}-{name}", std::process::id()))
            .join("nested/theme-engine.lock")
    }

    #[test]
    fn a_second_lock_on_the_same_file_is_refused_until_the_first_drops() -> io::Result<()> {
        let path = scratch_lock_path("exclusive");
        let first = InstanceLock::try_acquire(&path)?;
        assert!(first.is_some());
        assert!(InstanceLock::try_acquire(&path)?.is_none());

        drop(first);
        assert!(InstanceLock::try_acquire(&path)?.is_some());

        if let Some(root) = path.ancestors().nth(2) {
            fs::remove_dir_all(root)?;
        }
        Ok(())
    }

    #[test]
    fn the_watcher_lock_is_under_the_runtime_directory() {
        if let (Some(path), Some(runtime_dir)) = (watcher_lock_path(), dirs::runtime_dir()) {
            assert_eq!(path, runtime_dir.join("crownos/theme-engine.lock"));
        }
    }
}
