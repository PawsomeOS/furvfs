use core::{cell::UnsafeCell, ops::Deref};

use alloc::{boxed::Box, collections::btree_map::BTreeMap, string::{String, ToString}, sync::Arc, vec::Vec};
use spin::Mutex;

use crate::FileType;

use super::prelude::*;

pub struct VirtualFileSystem {
    mounts: BTreeMap<String, FileRef>
}

impl VirtualFileSystem {
    pub fn new() -> Self {
        Self { mounts: BTreeMap::new() }
    }

    pub fn mount(&mut self, path: &str, controller: FileRef) {
        self.mounts.insert(path.to_string(), controller);
    }

    pub fn umount(&mut self, path: &str) {
        self.mounts.remove(path);
    }

    fn mount_matches(mp: &str, path: &str) -> bool {
        if mp == "/" {
            // root matches everything that starts with '/'
            return path.starts_with('/');
        }
        // mp must be exact prefix and next char (if any) must be '/'
        if path == mp { return true; }
        path.starts_with(mp) && path.as_bytes().get(mp.len()) == Some(&b'/')
    }

    pub fn resolve(&self, path: &str) -> Option<FileRef> {
        // find the *longest* mount path that matches `path`
        let mount_entry = self.mounts
            .iter()
            .filter(|(mp, _)| Self::mount_matches(mp.as_str(), path))
            .max_by_key(|(mp, _)| mp.len())?; // None if no mount matches

        let (mount_path, file_ref) = mount_entry;
        let relative_path = &path[mount_path.len()..];

        if relative_path.is_empty() || relative_path == "/" {
            return Some(file_ref.clone());
        }

        // traverse using FileRefs directly
        let mut current = file_ref.clone();
        for part in relative_path.trim_start_matches('/').split('/') {
            let children = current.list().ok()?;
            current = children.into_iter().find(|f| {
                f.get_name().ok().map_or(false, |name| name == part)
            })?;
        }

        Some(current)
    }
}

impl File for VirtualFileSystem {
    fn get_type(&self) -> VFSResult<FileType> {
        Ok(FileType::Directory)
    }

    fn list(&self) -> VFSResult<Vec<FileRef>> {
        // If root is mounted, delegate to that filesystem
        if let Some(root_fs) = self.mounts.get("/") {
            return root_fs.list();
        }

        // Otherwise, return the mount points as entries
        let entries: Vec<FileRef> = self.mounts.values().cloned().collect();
        Ok(entries)
    }

    fn get_name(&self) -> VFSResult<&str> {
        Ok("/")
    }

    fn delete_entry(&mut self, name: &str) -> VFSResult<()> {
        Ok(())
    }
}

type WrappedVFS = Box<VirtualFileSystem>;

pub struct VirtualFileSystemRef {
    inner: Arc<VirtualFileSystemRefInner>
}

struct VirtualFileSystemRefInner {
    vfs: UnsafeCell<WrappedVFS>,
    lock: Mutex<()>
}

impl VirtualFileSystemRef {
    pub fn new(file: WrappedVFS) -> Self {
        Self {
            inner: Arc::new(VirtualFileSystemRefInner {
                vfs: UnsafeCell::new(file),
                lock: Mutex::new(())
            })
        }
    }

    pub fn lock<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&mut VirtualFileSystem) -> R,
    {
        let _guard = self.inner.lock.lock();

        // SAFETY: we hold the mutex, so mutable access is safe
        let file = unsafe { &mut *self.inner.vfs.get() };
        f(file.as_mut()) // deref Box -> &mut dyn File
    }
}

impl Clone for VirtualFileSystemRef {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}

impl Deref for VirtualFileSystemRef {
    type Target = VirtualFileSystem;

    fn deref(&self) -> &Self::Target {
        unsafe { &*self.inner.vfs.get() }
    }
}

unsafe impl Send for VirtualFileSystemRef {}
unsafe impl Sync for VirtualFileSystemRef {}