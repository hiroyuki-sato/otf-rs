use crate::open_type::error::OpenTypeError;
use crate::wire;

#[derive(Debug)]
pub enum Loca {
    Short(Vec<u16>), // format 0
    Long(Vec<u32>),  // format 1
}

impl Loca {
    pub fn decode(
        reader: &mut wire::Reader<'_>,
        num_glyphs: u16,
        index_to_loc_format: i16,
    ) -> Result<Self, OpenTypeError> {
        let count = usize::from(num_glyphs) + 1;

        if index_to_loc_format == 0 {
            let mut v = Vec::with_capacity(count);
            for _ in 0..count {
                v.push(reader.read_u16_be()?);
            }
            Ok(Loca::Short(v))
        } else {
            let mut v = Vec::with_capacity(count);
            for _ in 0..count {
                v.push(reader.read_u32_be()?);
            }
            Ok(Loca::Long(v))
        }
    }

    pub fn glyph_offset(&self, glyph_id: usize) -> u32 {
        match self {
            Loca::Short(v) => (v[glyph_id] as u32) * 2,
            Loca::Long(v) => v[glyph_id],
        }
    }

    pub fn glyph_length(&self, glyph_id: usize) -> u32 {
        match self {
            Loca::Short(v) => ((v[glyph_id + 1] - v[glyph_id]) as u32) * 2,
            Loca::Long(v) => v[glyph_id + 1] - v[glyph_id],
        }
    }
}
