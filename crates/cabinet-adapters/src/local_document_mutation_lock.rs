//! Cross-runtime/process serialization for current-document mutations.
//!
//! Each validated workspace/document pair maps to an opaque app-data lock path. The returned
//! guard must span commit, current projection, compensation, and any authoritative event handoff
//! that belongs to that mutation. OS file locking releases the guard when its process exits.

use std::fs::TryLockError;
use std::fs::{File, OpenOptions};
use std::path::PathBuf;

use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalDocumentMutationLockError {
    StorageUnavailable,
}

pub struct LocalDocumentMutationLock {
    root: PathBuf,
}

pub struct LocalDocumentMutationGuard {
    file: File,
    lock_root: PathBuf,
    workspace_id: WorkspaceId,
    document_id: DocumentId,
}

impl LocalDocumentMutationLock {
    pub fn new(app_data_root: PathBuf) -> Self {
        Self {
            root: app_data_root.join("document-mutation-locks"),
        }
    }

    pub fn acquire(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<LocalDocumentMutationGuard, LocalDocumentMutationLockError> {
        let file = self.open_lock_file(workspace_id, document_id)?;
        file.lock()
            .map_err(|_| LocalDocumentMutationLockError::StorageUnavailable)?;
        Ok(LocalDocumentMutationGuard {
            file,
            lock_root: self.root.clone(),
            workspace_id: workspace_id.clone(),
            document_id: document_id.clone(),
        })
    }

    /// Nonblocking recovery acquisition; a busy document is deferred rather than holding
    /// the common workspace lease while waiting on a legacy/nonparticipating writer.
    pub fn try_acquire(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<Option<LocalDocumentMutationGuard>, LocalDocumentMutationLockError> {
        let file = self.open_lock_file(workspace_id, document_id)?;
        match file.try_lock() {
            Ok(()) => Ok(Some(LocalDocumentMutationGuard {
                file,
                lock_root: self.root.clone(),
                workspace_id: workspace_id.clone(),
                document_id: document_id.clone(),
            })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(_)) => Err(LocalDocumentMutationLockError::StorageUnavailable),
        }
    }

    fn open_lock_file(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<File, LocalDocumentMutationLockError> {
        let path = self
            .root
            .join(hex_encode(workspace_id.as_str()))
            .join(format!("{}.lock", hex_encode(document_id.as_str())));
        let parent = path
            .parent()
            .ok_or(LocalDocumentMutationLockError::StorageUnavailable)?;
        std::fs::create_dir_all(parent)
            .map_err(|_| LocalDocumentMutationLockError::StorageUnavailable)?;
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)
            .map_err(|_| LocalDocumentMutationLockError::StorageUnavailable)
    }
}

impl LocalDocumentMutationGuard {
    pub fn matches(
        &self,
        lock: &LocalDocumentMutationLock,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> bool {
        let _ = &self.file;
        self.lock_root == lock.root
            && self.workspace_id == *workspace_id
            && self.document_id == *document_id
    }
}

fn hex_encode(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn independent_lock_instances_exclude_same_document_until_guard_drop() {
        let temp = TempRoot::new();
        let first = LocalDocumentMutationLock::new(temp.path.clone());
        let second = LocalDocumentMutationLock::new(temp.path.clone());
        let other_root = LocalDocumentMutationLock::new(temp.path.join("other-root"));
        let workspace = WorkspaceId::new("workspace-lock").unwrap();
        let document = DocumentId::new("document-lock").unwrap();
        let other_document = DocumentId::new("other-document-lock").unwrap();

        let guard = first.acquire(&workspace, &document).unwrap();
        assert!(guard.matches(&first, &workspace, &document));
        assert!(!guard.matches(&first, &workspace, &other_document));
        assert!(!guard.matches(&other_root, &workspace, &document));
        assert!(second.try_acquire(&workspace, &document).unwrap().is_none());
        assert!(
            second
                .try_acquire(&workspace, &other_document)
                .unwrap()
                .is_some()
        );

        drop(guard);
        assert!(second.try_acquire(&workspace, &document).unwrap().is_some());
    }

    struct TempRoot {
        path: PathBuf,
    }

    impl TempRoot {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "sponzey-document-mutation-lock-{}-{nonce}-{}",
                std::process::id(),
                TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed),
            ));
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
