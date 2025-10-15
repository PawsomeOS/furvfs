use crate::prelude::*;

pub const DEFAULT_READ_MODE: OpenMode = OpenMode { 
    exclusive: false,
    read: true,
    write: false
};

pub const DEFAULT_WRITE_MODE: OpenMode = OpenMode { 
    exclusive: true,
    read: true,
    write: true
};

pub struct OpenMode {
    pub exclusive: bool,
    pub read: bool,
    pub write: bool
}

impl Default for OpenMode {
    fn default() -> Self {
        Self { 
            exclusive: false, 
            read: true, 
            write: false 
        }
    }
}

impl From<u8> for OpenMode {
    fn from(value: u8) -> Self {
        Self { 
            exclusive: value.get_bit(7), 
            read: value.get_bit(0), 
            write: value.get_bit(1)
        }
    }
}

impl Into<u8> for OpenMode {
    fn into(self) -> u8 {
        let mut value: u8 = 0;
        
        value.set_bit(7, self.exclusive);
        value.set_bit(0, self.read);
        value.set_bit(1, self.write);

        value
    }
}