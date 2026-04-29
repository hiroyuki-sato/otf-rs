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

    //-----------------------------------------------------
    // Future idea: wrap Tag in a struct for better ergonomics.
    //-----------------------------------------------------
    //
    // Example:
    //
    // #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    // pub struct Tag([u8; 4]);
    //
    // impl Tag {
    //     pub const CMAP: Self = Self(*b"cmap");
    //     pub const HEAD: Self = Self(*b"head");
    //     pub const GLYF: Self = Self(*b"glyf");
    //     pub const LOCA: Self = Self(*b"loca");
    //
    //     pub fn as_str(&self) -> Option<&str> {
    //         std::str::from_utf8(&self.0).ok()
    //     }
    // }
    //
    // This allows comparisons like:
    //     if table.tag == Tag::CMAP { ... }
    //
    // instead of:
    //     if table.tag == *b"cmap" { ... }
    pub fn tag_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.tag).ok()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    //-----------------------------------------------------
    // Table tests
    //-----------------------------------------------------
    #[test]
    fn table_decode_basic() {
        let buf = [
            b'c', b'm', b'a', b'p', // tag
            0x12, 0x34, 0x56, 0x78, // checksum
            0x00, 0x00, 0x01, 0x00, // offset
            0x00, 0x00, 0x00, 0x20, // length
        ];

        let mut reader = wire::Reader::new(&buf);

        let table = Table::decode(&mut reader).unwrap();

        assert_eq!(table.tag, *b"cmap");
        assert_eq!(table.checksum, 0x1234_5678);
        assert_eq!(table.offset, 0x0000_0100);
        assert_eq!(table.length, 0x0000_0020);
        assert_eq!(reader.position(), 16);
        assert_eq!(reader.remaining(), 0);
    }

    #[test]
    fn table_decode_multiple() {
        let buf = [
            // first table
            b'h', b'e', b'a', b'd', 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00,
            0x00, 0x20, // second table
            b'g', b'l', b'y', b'f', 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x30, 0x00, 0x00,
            0x00, 0x40,
        ];

        let mut reader = wire::Reader::new(&buf);

        let t1 = Table::decode(&mut reader).unwrap();
        let t2 = Table::decode(&mut reader).unwrap();

        assert_eq!(t1.tag, *b"head");
        assert_eq!(t2.tag, *b"glyf");
        assert_eq!(reader.remaining(), 0);
    }

    //-----------------------------------------------------
    // Table tests
    //-----------------------------------------------------
    #[test]
    fn table_decode_unexpected_eof() {
        let buf = [
            b'c', b'm', b'a', b'p', 0x12, 0x34, 0x56, // insufficient bytes
        ];

        let mut reader = wire::Reader::new(&buf);

        let err = Table::decode(&mut reader).unwrap_err();

        assert!(format!("{err:?}").contains("UnexpectedEof"));
    }

    #[test]
    fn table_decode_error_advances_past_successfully_read_fields() {
        let buf = [
            b'c', b'm', b'a', b'p', 0x12, 0x34, 0x56, // insufficient bytes
        ];

        let mut reader = wire::Reader::new(&buf);

        let _ = Table::decode(&mut reader);

        assert_eq!(reader.position(), 4);
    }

    //-----------------------------------------------------
    // Table tag_str tests
    //-----------------------------------------------------
    #[test]
    fn table_tag_str_returns_ascii_str() {
        let table = Table {
            tag: *b"cmap",
            checksum: 0,
            offset: 0,
            length: 0,
        };

        let s = table.tag_str();

        assert_eq!(s, Some("cmap"));
    }

    #[test]
    fn table_tag_str_returns_none_for_invalid_utf8() {
        let table = Table {
            tag: [0xff, 0xff, 0xff, 0xff],
            checksum: 0,
            offset: 0,
            length: 0,
        };

        let s = table.tag_str();

        assert_eq!(s, None);
    }
}
