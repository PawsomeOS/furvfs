#[derive(Debug, Clone, Copy)]
pub struct UnixPermission {
    pub read: bool,
    pub write: bool,
    pub execute: bool
}

#[derive(Debug, Clone, Copy)]
pub struct UnixPermissionSet {
    pub owner: UnixPermission,
    pub group: UnixPermission,
    pub everyone: UnixPermission,
    pub set_uid: bool,
    pub set_gid: bool,
    pub sticky: bool   
}

impl From<u16> for UnixPermissionSet {
    fn from(mode: u16) -> Self {
        Self {
            owner: UnixPermission {
                read: mode & 0o400 != 0,
                write: mode & 0o200 != 0,
                execute: mode & 0o100 != 0,
            },
            group: UnixPermission {
                read: mode & 0o040 != 0,
                write: mode & 0o020 != 0,
                execute: mode & 0o010 != 0,
            },
            everyone: UnixPermission {
                read: mode & 0o004 != 0,
                write: mode & 0o002 != 0,
                execute: mode & 0o001 != 0,
            },
            set_uid: mode & 0o4000 != 0,
            set_gid: mode & 0o2000 != 0,
            sticky: mode & 0o1000 != 0,
        }
    }
}

impl Into<u16> for UnixPermissionSet {
    fn into(self) -> u16 {
        let mut mode = 0;
        if self.owner.read { mode |= 0o400; }
        if self.owner.write { mode |= 0o200; }
        if self.owner.execute { mode |= 0o100; }

        if self.group.read { mode |= 0o040; }
        if self.group.write { mode |= 0o020; }
        if self.group.execute { mode |= 0o010; }

        if self.everyone.read { mode |= 0o004; }
        if self.everyone.write { mode |= 0o002; }
        if self.everyone.execute { mode |= 0o001; }

        if self.set_uid { mode |= 0o4000; }
        if self.set_gid { mode |= 0o2000; }
        if self.sticky { mode |= 0o1000; }

        mode
    }
}