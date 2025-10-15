use core::{cell::UnsafeCell, ffi::c_void, ops::Deref};

use alloc::{boxed::Box, sync::Arc, vec::Vec};
use chrono::{DateTime, Utc};
use spin::Mutex;

use crate::{prelude::*};

pub mod open_mode;
pub mod filetypes;

type Owner = u16;

#[allow(unused_variables)]
pub trait File {
    // metadata / inspection
    fn get_type(&self) -> VFSResult<filetypes::FileType> { Err(VFSError::OperationNotSupported) }
    fn get_size(&self) -> VFSResult<usize> { Err(VFSError::OperationNotSupported) }
    fn get_name(&self) -> VFSResult<&str> { Err(VFSError::OperationNotSupported) }
    fn get_modification_time(&self) -> VFSResult<DateTime<Utc>> { Err(VFSError::OperationNotSupported) }
    fn get_open_socket_count(&self) -> VFSResult<usize> { Err(VFSError::OperationNotSupported) }

    // authority
    fn get_owner(&self) -> VFSResult<Owner> { Err(VFSError::OperationNotSupported) }
    fn set_owner(&mut self, owner: Owner) -> VFSResult<()> { Err(VFSError::OperationNotSupported) }

    fn get_permissions(&self) -> VFSResult<Permissions> { Err(VFSError::OperationNotSupported) }
    fn set_permissions(&mut self, permissions: Permissions) -> VFSResult<()> { Err(VFSError::OperationNotSupported) }

    // fs operations
    fn rename(&self, name: &str) -> VFSResult<bool> { Err(VFSError::OperationNotSupported) }
    fn delete(&mut self) -> VFSResult<bool> { Err(VFSError::OperationNotSupported) }
    fn open(&mut self, mode: open_mode::OpenMode) -> VFSResult<FileRef> { Err(VFSError::OperationNotSupported) }

    // directory operations
    fn list(&self) -> VFSResult<Vec<FileRef>> { Err(VFSError::OperationNotSupported) } // How do I return the list SIZE? Null (None) termination?
    fn create_file(&mut self, name: &str) -> VFSResult<FileRef> { Err(VFSError::OperationNotSupported) }
    fn create_dir(&mut self, name: &str) -> VFSResult<FileRef> { Err(VFSError::OperationNotSupported) }
    fn delete_entry(&mut self, name: &str) -> VFSResult<()> { Err(VFSError::OperationNotSupported) } //? do I want this, or should they get the child, then call `delete()` on it

    // socket/device/pipe operations
    fn poll(&self) -> VFSResult<u8> { Err(VFSError::OperationNotSupported) }
    fn ioctl(&mut self, cmd: u32, arg: usize) -> VFSResult<u8> { Err(VFSError::OperationNotSupported) }
    fn duplicate(&self) -> VFSResult<FileRef> { Err(VFSError::OperationNotSupported) }
    fn is_open(&self) -> VFSResult<bool> { Err(VFSError::OperationNotSupported) }
    fn read(&mut self, buf: &mut [u8], count: usize) -> VFSResult<usize> { Err(VFSError::OperationNotSupported) }
    fn write(&mut self, buf: &[u8], count: usize) -> VFSResult<usize> { Err(VFSError::OperationNotSupported) }
    fn seek(&mut self, pos: isize) -> VFSResult<usize> { Err(VFSError::OperationNotSupported) }
    fn close(&mut self) -> VFSResult<()> { Err(VFSError::OperationNotSupported) }
}

type CPointer = *mut c_void;

#[repr(C)]
pub struct CFileTable {
    // metadata / inspection
    pub get_type: extern "C" fn(this: CPointer) -> u8,
    pub get_size: extern "C" fn(this: CPointer) -> usize,
    pub get_name: extern "C" fn(this: CPointer, out_ptr: *mut *const u8, out_len: *mut usize) -> usize,
    pub get_modification_time: extern "C" fn(this: CPointer) -> u64,
    pub get_open_socket_count: extern "C" fn(this: CPointer) -> usize,

    // authority
    pub get_owner: extern "C" fn(this: CPointer) -> u32,
    pub set_owner: extern "C" fn(this: CPointer, owner: u32) -> i32,

    pub get_unix_permissions: extern "C" fn(this: CPointer) -> u32,
    pub set_unix_permissions: extern "C" fn(this: CPointer, perms: u32) -> i32,

    // fs operations
    pub rename: extern "C" fn(this: CPointer, name: *const u8, len: usize) -> i32,
    pub delete: extern "C" fn(this: CPointer) -> i32,
    pub open: extern "C" fn(this: CPointer, mode: u32) -> CPointer,

    // directory operations
    pub list: extern "C" fn(
        this: CPointer,
        out_ptr: *mut *const CPointer,
        capacity: usize,
    ) -> i128,

    pub create_file: extern "C" fn(this: CPointer, name: *const u8, len: usize) -> CPointer,
    pub create_dir: extern "C" fn(this: CPointer, name: *const u8, len: usize) -> CPointer,
    pub delete_entry: extern "C" fn(this: CPointer, name: *const u8, len: usize) -> i32,

    // socket/device/pipe operations
    pub read: extern "C" fn(this: CPointer, buf: *mut u8, cap: usize) -> usize,
    pub write: extern "C" fn(this: CPointer, buf: *const u8, count: usize) -> usize,
    pub seek: extern "C" fn(this: CPointer, pos: isize) -> usize,
    pub close: extern "C" fn(this: CPointer) -> i32
}

pub struct CFile {
    pub v_table: &'static CFileTable,
    pub inner: CPointer
}

pub struct FileRef {
    inner: Arc<FileRefInner>
}

type WrappedFile = Box<dyn File + Send + Sync>;

struct FileRefInner {
    file: UnsafeCell<WrappedFile>,
    write_lock: Mutex<()>
}

impl FileRef {
    pub fn new(file: WrappedFile) -> Self {
        Self {
            inner: Arc::new(FileRefInner { 
                file: UnsafeCell::new(file), 
                write_lock: Mutex::new(()) 
            })
        }
    }

    pub fn lock<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&mut dyn File) -> R,
    {
        let _guard = self.inner.write_lock.lock();

        // SAFETY: we hold the mutex, so mutable access is safe
        let file = unsafe { &mut *self.inner.file.get() };
        f(file.as_mut()) // deref Box -> &mut dyn File
    }
}

impl Clone for FileRef {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}

impl Deref for FileRef {
    type Target = dyn File + Send + Sync;

    fn deref(&self) -> &Self::Target {
        // SAFETY: read-only access, no UB
        unsafe { 
            // get &Box<dyn File> from UnsafeCell
            let boxed: &Box<dyn File + Send + Sync> = &*self.inner.file.get(); 
            // deref Box to get &dyn File
            &**boxed
        }
    }
}

unsafe impl Send for FileRefInner {}
unsafe impl Sync for FileRefInner {}