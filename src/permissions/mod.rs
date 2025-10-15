pub mod unix;

#[repr(C)]
pub enum PermissionModes {
    Unknown = 0,
    UNIX = 1,
    ACL = 2,
}

pub enum Permissions {
    UNIXPermission(),
    ACLPermission(),
}