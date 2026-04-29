// https://learn.microsoft.com/en-us/typography/opentype/spec/maxp
use crate::open_type::error::OpenTypeError;
use crate::open_type::types::Version16Dot16;
use crate::wire;

pub struct Maxp {
    pub version: Version16Dot16,
    pub num_glyphs: u16,
    // pub extra: Option<MaxpV10>, // TODO
}

impl Maxp {
    pub fn decode(reader: &mut wire::Reader) -> Result<Self, OpenTypeError> {
        let major = reader.read_u16_be()?;
        let minor = reader.read_u16_be()?;
        let version = Version16Dot16 { major, minor };
        let num_glyphs = reader.read_u16_be()?;

        Ok(Self {
            version,
            num_glyphs,
        })
    }
}
