// https://learn.microsoft.com/ja-jp/typography/opentype/spec/name
use crate::open_type::error::OpenTypeError;
use crate::open_type::types::Offset16;
use crate::wire;

struct NameRecord {
    platform_id: u16,
    encoding_id: u16,
    language_id: u16,
    name_id: u16,
    length: u16,
    string_offset: Offset16,
}

pub struct Name {
    pub version: u16,
    pub count: u16,
    // storage_offset: Offset16,
    // name_record: Vec<NameRecord>,
}

impl Name {
    pub fn decode(reader: &mut wire::Reader) -> Result<Self, OpenTypeError> {
        let version = reader.read_u16_be()?;
        let count = reader.read_u16_be()?;

        Ok(Self { version, count })
    }
}
