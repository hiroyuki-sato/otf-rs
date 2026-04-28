use crate::wire;

pub enum OpenTypeError {
    Io(std::io::Error),
    Wire(wire::Error),
    UnexpectedEof,
    InvalidFormat,
    OutOfBounds,
}

impl From<wire::Error> for OpenTypeError {
    fn from(err: wire::Error) -> Self {
        Self::Wire(err)
    }
}

impl From<std::io::Error> for OpenTypeError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}
