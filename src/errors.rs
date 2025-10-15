#[derive(Debug, Clone)]
pub enum VFSError {
    GenericError,
    OperationNotSupported
}

pub type VFSResult<T> = Result<T, VFSError>;