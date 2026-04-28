use crate::open_type::error::OpenTypeError;
use crate::open_type::types::Tag;
use crate::wire;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Table {
    pub tag: Tag,
    pub checksum: u32,
    pub offset: u32,
    pub length: u32,
}

impl Table {
    pub fn decode(reader: &mut wire::Reader) -> Result<Self, OpenTypeError> {
        let tag = reader.read_array::<4>()?;
        let checksum = reader.read_u32_be()?;
        let offset = reader.read_u32_be()?;
        let length = reader.read_u32_be()?;

        Ok(Self {
            tag,
            checksum,
            offset,
            length,
        })
    }
}
