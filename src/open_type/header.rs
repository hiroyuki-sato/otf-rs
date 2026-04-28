use crate::open_type::error::OpenTypeError;
use crate::open_type::table::Table;
use crate::wire;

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
