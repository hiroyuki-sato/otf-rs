// https://learn.microsoft.com/en-us/typography/opentype/spec/head
use crate::open_type::error::OpenTypeError;
use crate::wire;

// minimal header
pub struct Head {
    pub units_per_em: u16,
    pub x_min: i16,
    pub y_min: i16,
    pub x_max: i16,
    pub y_max: i16,
    pub index_to_loc_format: i16,
}

impl Head {
    pub fn decode(reader: &mut wire::Reader<'_>) -> Result<Self, OpenTypeError> {
        let _version = reader.read_u32_be()?;
        let _font_revision = reader.read_u32_be()?;
        let _check_sum_adjustment = reader.read_u32_be()?;
        let _magic_number = reader.read_u32_be()?;

        let _flags = reader.read_u16_be()?;
        let units_per_em = reader.read_u16_be()?;

        let _created = reader.read_i64_be()?;
        let _modified = reader.read_i64_be()?;

        let x_min = reader.read_i16_be()?;
        let y_min = reader.read_i16_be()?;
        let x_max = reader.read_i16_be()?;
        let y_max = reader.read_i16_be()?;

        let _mac_style = reader.read_u16_be()?;
        let _lowest_rec_ppem = reader.read_u16_be()?;
        let _font_direction_hint = reader.read_i16_be()?;

        let index_to_loc_format = reader.read_i16_be()?;
        let _glyph_data_format = reader.read_i16_be()?;

        Ok(Self {
            units_per_em,
            x_min,
            y_min,
            x_max,
            y_max,
            index_to_loc_format,
        })
    }
}
