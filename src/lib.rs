#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(feature = "std"))]
extern crate alloc;

mod prelude;

pub mod vfs;
pub use vfs::VirtualFileSystem;

pub mod disk;
pub use disk::Disk;

pub mod file;
pub use file::{
    File, 
    open_mode::OpenMode, 
    filetypes::FileType
};

pub mod errors;

pub mod ramdisk;
pub use ramdisk::RAMDisk;

pub mod filetree;

pub mod permissions;

// pub use permissions::Permissions;