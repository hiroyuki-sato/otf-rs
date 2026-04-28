use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use crate::open_type::error::OpenTypeError;

pub trait FontSource {
    fn len(&self) -> Result<u64, OpenTypeError>;
    fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> Result<(), OpenTypeError>;
}

pub struct FileSource {
    file: File,
    len: u64,
}

impl FileSource {
    pub fn open(path: &std::path::Path) -> Result<Self, OpenTypeError> {
        let file = File::open(path)?;
        let len = file.metadata()?.len();
        Ok(Self { file, len })
    }
}

impl FontSource for FileSource {
    fn len(&self) -> Result<u64, OpenTypeError> {
        Ok(self.len)
    }

    fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> Result<(), OpenTypeError> {
        self.file.seek(SeekFrom::Start(offset))?;
        self.file.read_exact(buf)?;
        Ok(())
    }
}
