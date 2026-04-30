// https://learn.microsoft.com/en-us/typography/opentype/spec/head
use crate::open_type::error::OpenTypeError;
use crate::open_type::types::{Fixed, LongDateTime};
use crate::wire;

pub struct Head {
    pub major_version: u16,
    pub minor_version: u16,
    pub font_revision: Fixed,
    pub check_sum_adjustment: u32,
    // pub magic_number: u32,
    pub flags: u16,
    pub units_per_em: u16,
    pub created: LongDateTime,
    pub modified: LongDateTime,
    pub x_min: i16,
    pub y_min: i16,
    pub x_max: i16,
    pub y_max: i16,
    pub mac_style: u16,
    pub lowest_rec_ppem: u16,
    pub font_direction_hint: i16,
    pub index_to_loc_format: i16,
    pub glyph_data_format: i16,
}

impl Head {
    pub fn decode(reader: &mut wire::Reader<'_>) -> Result<Self, OpenTypeError> {
        let major_version = reader.read_u16_be()?;
        let minor_version = reader.read_u16_be()?;
        let font_revision = reader.read_i32_be()?;
        let check_sum_adjustment = reader.read_u32_be()?;
        let _magic_number = reader.read_u32_be()?;

        let flags = reader.read_u16_be()?;
        let units_per_em = reader.read_u16_be()?;

        let created = reader.read_i64_be()?;
        let modified = reader.read_i64_be()?;

        let x_min = reader.read_i16_be()?;
        let y_min = reader.read_i16_be()?;
        let x_max = reader.read_i16_be()?;
        let y_max = reader.read_i16_be()?;

        let mac_style = reader.read_u16_be()?;
        let lowest_rec_ppem = reader.read_u16_be()?;
        let font_direction_hint = reader.read_i16_be()?;

        let index_to_loc_format = reader.read_i16_be()?;
        let glyph_data_format = reader.read_i16_be()?;

        Ok(Self {
            major_version,
            minor_version,
            font_revision,
            check_sum_adjustment,
            flags,
            units_per_em,
            created,
            modified,
            x_min,
            y_min,
            x_max,
            y_max,
            mac_style,
            lowest_rec_ppem,
            font_direction_hint,
            index_to_loc_format,
            glyph_data_format,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Head;
    use crate::wire::Reader;

    //-----------------------------------------------------
    // Head tests
    //-----------------------------------------------------
    #[test]
    fn head_decode_reads_all_fields() {
        let buf = [
            0x00, 0x01, // major_version
            0x00, 0x00, // minor_version
            0x00, 0x02, 0x80, 0x00, // font_revision
            0x12, 0x34, 0x56, 0x78, // check_sum_adjustment
            0x5f, 0x0f, 0x3c, 0xf5, // magic_number
            0x00, 0x1f, // flags
            0x08, 0x00, // units_per_em
            0x00, 0x00, 0x00, 0x00, 0x65, 0x43, 0x21, 0x00, // created
            0x00, 0x00, 0x00, 0x00, 0x65, 0x43, 0x22, 0x00, // modified
            0xfd, 0xd7, // x_min = -553
            0xfd, 0xc5, // y_min = -571
            0x08, 0x00, // x_max = 2048
            0x07, 0x71, // y_max = 1905
            0x00, 0x00, // mac_style
            0x00, 0x08, // lowest_rec_ppem
            0x00, 0x02, // font_direction_hint
            0x00, 0x01, // index_to_loc_format
            0x00, 0x00, // glyph_data_format
        ];

        let mut reader = Reader::new(&buf);

        let head = Head::decode(&mut reader).unwrap();

        assert_eq!(head.major_version, 1);
        assert_eq!(head.minor_version, 0);
        assert_eq!(head.font_revision, 0x0002_8000);
        assert_eq!(head.check_sum_adjustment, 0x1234_5678);
        assert_eq!(head.flags, 0x001f);
        assert_eq!(head.units_per_em, 2048);
        assert_eq!(head.created, 0x0000_0000_6543_2100);
        assert_eq!(head.modified, 0x0000_0000_6543_2200);
        assert_eq!(head.x_min, -553);
        assert_eq!(head.y_min, -571);
        assert_eq!(head.x_max, 2048);
        assert_eq!(head.y_max, 1905);
        assert_eq!(head.mac_style, 0);
        assert_eq!(head.lowest_rec_ppem, 8);
        assert_eq!(head.font_direction_hint, 2);
        assert_eq!(head.index_to_loc_format, 1);
        assert_eq!(head.glyph_data_format, 0);

        assert_eq!(reader.position(), 54);
        assert_eq!(reader.remaining(), 0);
    }
}
