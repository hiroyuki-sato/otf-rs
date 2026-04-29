use crate::open_type::error::OpenTypeError;
use crate::open_type::table::Table;
use crate::wire;

#[derive(Debug)]
pub struct Header {
    pub version: u32,
    pub num_tables: u16,
    pub search_range: u16,
    pub entry_selector: u16,
    pub range_shift: u16,
    pub tables: Vec<Table>,
}

impl Header {
    const MAGIC_OTTO: u32 = 0x4F54_544F;
    const MAGIC_TTF: u32 = 0x0001_0000;

    pub fn decode(reader: &mut wire::Reader<'_>) -> Result<Self, OpenTypeError> {
        let version = reader.read_u32_be()?;
        if version != Self::MAGIC_OTTO && version != Self::MAGIC_TTF {
            return Err(OpenTypeError::InvalidMagicNumber { version });
        }

        let num_tables = reader.read_u16_be()?;
        let search_range = reader.read_u16_be()?;
        let entry_selector = reader.read_u16_be()?;
        let range_shift = reader.read_u16_be()?;

        let mut tables = Vec::with_capacity(usize::from(num_tables));

        for _ in 0..usize::from(num_tables) {
            tables.push(Table::decode(reader)?);
        }

        Ok(Self {
            version,
            num_tables,
            search_range,
            entry_selector,
            range_shift,
            tables,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    //-----------------------------------------------------
    // Header decode tests
    //-----------------------------------------------------
    #[test]
    fn header_decode_ttf_without_tables() {
        let buf = [
            0x00, 0x01, 0x00, 0x00, // version
            0x00, 0x00, // num_tables
            0x00, 0x00, // search_range
            0x00, 0x00, // entry_selector
            0x00, 0x00, // range_shift
        ];

        let mut reader = wire::Reader::new(&buf);

        let header = Header::decode(&mut reader).unwrap();

        assert_eq!(header.version, 0x0001_0000);
        assert_eq!(header.num_tables, 0);
        assert_eq!(header.search_range, 0);
        assert_eq!(header.entry_selector, 0);
        assert_eq!(header.range_shift, 0);
        assert_eq!(header.tables.len(), 0);
        assert_eq!(reader.position(), 12);
        assert_eq!(reader.remaining(), 0);
    }

    #[test]
    fn header_decode_otto_without_tables() {
        let buf = [
            b'O', b'T', b'T', b'O', // version
            0x00, 0x00, // num_tables
            0x00, 0x00, // search_range
            0x00, 0x00, // entry_selector
            0x00, 0x00, // range_shift
        ];

        let mut reader = wire::Reader::new(&buf);

        let header = Header::decode(&mut reader).unwrap();

        assert_eq!(header.version, 0x4F54_544F);
        assert_eq!(header.num_tables, 0);
        assert_eq!(header.tables.len(), 0);
        assert_eq!(reader.position(), 12);
    }

    #[test]
    fn header_decode_with_tables() {
        let buf = [
            0x00, 0x01, 0x00, 0x00, // version
            0x00, 0x02, // num_tables
            0x00, 0x20, // search_range
            0x00, 0x01, // entry_selector
            0x00, 0x10, // range_shift
            // first table
            b'c', b'm', b'a', b'p', // tag
            0x12, 0x34, 0x56, 0x78, // checksum
            0x00, 0x00, 0x01, 0x00, // offset
            0x00, 0x00, 0x00, 0x20, // length
            // second table
            b'g', b'l', b'y', b'f', // tag
            0x87, 0x65, 0x43, 0x21, // checksum
            0x00, 0x00, 0x02, 0x00, // offset
            0x00, 0x00, 0x00, 0x40, // length
        ];

        let mut reader = wire::Reader::new(&buf);

        let header = Header::decode(&mut reader).unwrap();

        assert_eq!(header.version, 0x0001_0000);
        assert_eq!(header.num_tables, 2);
        assert_eq!(header.search_range, 0x0020);
        assert_eq!(header.entry_selector, 0x0001);
        assert_eq!(header.range_shift, 0x0010);

        assert_eq!(header.tables.len(), 2);

        assert_eq!(header.tables[0].tag, *b"cmap");
        assert_eq!(header.tables[0].checksum, 0x1234_5678);
        assert_eq!(header.tables[0].offset, 0x0000_0100);
        assert_eq!(header.tables[0].length, 0x0000_0020);

        assert_eq!(header.tables[1].tag, *b"glyf");
        assert_eq!(header.tables[1].checksum, 0x8765_4321);
        assert_eq!(header.tables[1].offset, 0x0000_0200);
        assert_eq!(header.tables[1].length, 0x0000_0040);

        assert_eq!(reader.position(), 44);
        assert_eq!(reader.remaining(), 0);
    }

    #[test]
    fn header_decode_rejects_invalid_magic_number() {
        let buf = [
            0x12, 0x34, 0x56, 0x78, // invalid version
            0x00, 0x00, // num_tables
            0x00, 0x00, // search_range
            0x00, 0x00, // entry_selector
            0x00, 0x00, // range_shift
        ];

        let mut reader = wire::Reader::new(&buf);

        let err = Header::decode(&mut reader).unwrap_err();

        match err {
            OpenTypeError::InvalidMagicNumber { version } => {
                assert_eq!(version, 0x1234_5678);
            }
            other => panic!("expected InvalidMagicNumber, got {other:?}"),
        }

        assert_eq!(reader.position(), 4);
    }

    #[test]
    fn header_decode_unexpected_eof_in_header() {
        let buf = [
            0x00, 0x01, 0x00, 0x00, // version
            0x00, 0x01, // num_tables
            0x00, // insufficient bytes
        ];

        let mut reader = wire::Reader::new(&buf);

        let err = Header::decode(&mut reader).unwrap_err();

        assert!(format!("{err:?}").contains("UnexpectedEof"));
    }

    #[test]
    fn header_decode_unexpected_eof_in_table_records() {
        let buf = [
            0x00, 0x01, 0x00, 0x00, // version
            0x00, 0x01, // num_tables
            0x00, 0x10, // search_range
            0x00, 0x00, // entry_selector
            0x00, 0x00, // range_shift
            b'c', b'm', b'a', b'p', // partial table record
        ];

        let mut reader = wire::Reader::new(&buf);

        let err = Header::decode(&mut reader).unwrap_err();

        assert!(format!("{err:?}").contains("UnexpectedEof"));
    }
}
