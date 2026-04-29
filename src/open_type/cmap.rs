// https://learn.microsoft.com/en-us/typography/opentype/spec/cmap

use crate::open_type::error::OpenTypeError;
use crate::open_type::types::Offset32;
use crate::wire;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformId {
    Unicode,
    Macintosh,
    Iso,
    Windows,
    Custom,
    Unknown(u16),
}

impl PlatformId {
    pub fn from_raw(value: u16) -> Self {
        match value {
            0 => Self::Unicode,
            1 => Self::Macintosh,
            2 => Self::Iso,
            3 => Self::Windows,
            4 => Self::Custom,
            other => Self::Unknown(other),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodingRecord {
    pub platform_id: u16,
    pub encoding_id: u16,
    pub subtable_offset: Offset32,
}

impl EncodingRecord {
    pub fn decode(reader: &mut wire::Reader<'_>) -> Result<Self, OpenTypeError> {
        let platform_id = reader.read_u16_be()?;
        let encoding_id = reader.read_u16_be()?;
        let subtable_offset = reader.read_u32_be()?;

        Ok(Self {
            platform_id,
            encoding_id,
            subtable_offset,
        })
    }

    pub fn platform(&self) -> PlatformId {
        PlatformId::from_raw(self.platform_id)
    }

    pub fn is_unicode_candidate(&self) -> bool {
        match (self.platform(), self.encoding_id) {
            (PlatformId::Unicode, 3 | 4 | 6) => true,
            (PlatformId::Windows, 1 | 10) => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cmap {
    pub version: u16,
    pub records: Vec<EncodingRecord>,
}

impl Cmap {
    pub fn decode(reader: &mut wire::Reader<'_>) -> Result<Self, OpenTypeError> {
        let version = reader.read_u16_be()?;
        let num_tables = reader.read_u16_be()?;

        let mut records = Vec::with_capacity(usize::from(num_tables));

        for _ in 0..usize::from(num_tables) {
            records.push(EncodingRecord::decode(reader)?);
        }

        Ok(Self { version, records })
    }

    pub fn find_best_unicode_record(&self) -> Option<&EncodingRecord> {
        self.records
            .iter()
            .find(|r| r.platform() == PlatformId::Windows && r.encoding_id == 10)
            .or_else(|| {
                self.records
                    .iter()
                    .find(|r| r.platform() == PlatformId::Unicode && r.encoding_id == 6)
            })
            .or_else(|| {
                self.records
                    .iter()
                    .find(|r| r.platform() == PlatformId::Windows && r.encoding_id == 1)
            })
            .or_else(|| {
                self.records
                    .iter()
                    .find(|r| r.platform() == PlatformId::Unicode && matches!(r.encoding_id, 3 | 4))
            })
    }
}

pub fn read_subtable_format(
    cmap_data: &[u8],
    record: &EncodingRecord,
) -> Result<u16, OpenTypeError> {
    let offset = record.subtable_offset as usize;

    let mut reader = wire::Reader::at(cmap_data, offset);

    reader.read_u16_be().map_err(OpenTypeError::from)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmapFormat12 {
    pub format: u16,
    pub length: u32,
    pub language: u32,
    pub groups: Vec<SequentialMapGroup>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequentialMapGroup {
    pub start_char_code: u32,
    pub end_char_code: u32,
    pub start_glyph_id: u32,
}

impl CmapFormat12 {
    pub fn decode(reader: &mut wire::Reader<'_>) -> Result<Self, OpenTypeError> {
        let format = reader.read_u16_be()?;
        if format != 12 {
            return Err(OpenTypeError::InvalidFormat);
        }

        let _reserved = reader.read_u16_be()?;
        let length = reader.read_u32_be()?;
        let language = reader.read_u32_be()?;
        let num_groups = reader.read_u32_be()?;

        let mut groups = Vec::with_capacity(num_groups as usize);

        for _ in 0..num_groups {
            groups.push(SequentialMapGroup::decode(reader)?);
        }

        Ok(Self {
            format,
            length,
            language,
            groups,
        })
    }

    pub fn glyph_id_for_char(&self, codepoint: u32) -> Option<u32> {
        for group in &self.groups {
            if group.start_char_code <= codepoint && codepoint <= group.end_char_code {
                return Some(group.start_glyph_id + (codepoint - group.start_char_code));
            }
        }

        None
    }
}

impl SequentialMapGroup {
    pub fn decode(reader: &mut wire::Reader<'_>) -> Result<Self, OpenTypeError> {
        let start_char_code = reader.read_u32_be()?;
        let end_char_code = reader.read_u32_be()?;
        let start_glyph_id = reader.read_u32_be()?;

        Ok(Self {
            start_char_code,
            end_char_code,
            start_glyph_id,
        })
    }
}
