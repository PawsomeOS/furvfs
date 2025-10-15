use core::ffi::c_void;
type CPointer = *mut c_void;

pub trait Disk {
    fn capacity(&self) -> usize;
    fn read(&self, buffer: *mut u8, count: usize) -> usize;
    fn write(&mut self, buffer: *const u8, count: usize) -> usize;
}

#[repr(C)]
pub struct CDiskVTable {
    pub capacity: extern "C" fn(this: *mut c_void) -> usize,
    pub read: extern "C" fn(this: *mut c_void, *mut u8, usize) -> usize,
    pub write: extern "C" fn(this: *mut c_void, *const u8, usize) -> usize
}

pub struct CDisk {
    pub v_table: &'static CDiskVTable,
    // pub inner: CPointer
}

impl Disk for CDisk {
    fn capacity(&self) -> usize {
        let this = self as *const _ as *mut c_void;
        (self.v_table.capacity)(this)
    }

    fn read(&self, buffer: *mut u8, count: usize) -> usize {
        let this = self as *const _ as *mut c_void;
        (self.v_table.read)(this, buffer, count)
    }

    fn write(&mut self, buffer: *const u8, count: usize) -> usize {
        let this = self as *const _ as *mut c_void;
        (self.v_table.write)(this, buffer, count)
    }
}