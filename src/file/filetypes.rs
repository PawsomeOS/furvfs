use crate::prelude::*;

#[repr(u8)]
pub enum FileType {
    Unknown         = 0xFF,
    Regular         = 1,
    Directory       = 2,
    Device          = 3,
    Socket          = 4,
    Pipe            = 5
}

