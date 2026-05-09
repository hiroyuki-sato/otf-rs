// https://learn.microsoft.com/en-us/typography/opentype/spec/hdmx

use crate::open_type::error::OpenTypeError;
use crate::wire;

pub struct Hdmx {
    pub version: u16,
    pub num_records: u16,
    pub size_device_record: u32,
    pub records: Vec<DeviceRecord>,
}

pub struct DeviceRecord {
    pub pixel_size: u8,
    pub max_width: u8,
    pub widths: Vec<u8>,
}

impl Hdmx {
    pub fn decode(reader: &mut wire::Reader<'_>, num_glyphs: u16) -> Result<Self, OpenTypeError> {
        let version = reader.read_u16_be()?;
        let num_records = reader.read_u16_be()?;
        let size_device_record = reader.read_u32_be()?;

        let mut records = Vec::with_capacity(usize::from(num_records));

        for _ in 0..usize::from(num_records) {
            records.push(DeviceRecord::decode(
                reader,
                usize::from(num_glyphs),
                size_device_record as usize,
            )?);
        }

        Ok(Self {
            version,
            num_records,
            size_device_record,
            records,
        })
    }
}

impl DeviceRecord {
    pub fn decode(
        reader: &mut wire::Reader<'_>,
        num_glyphs: usize,
        size_device_record: usize,
    ) -> Result<Self, OpenTypeError> {
        let pixel_size = reader.read_u8()?;
        let max_width = reader.read_u8()?;

        let widths = reader.read_slice(num_glyphs)?.to_vec();

        let consumed = 2 + num_glyphs;
        if size_device_record < consumed {
            return Err(OpenTypeError::InvalidFormat);
        }

        let padding_len = size_device_record - consumed;
        let _padding = reader.read_slice(padding_len)?;

        Ok(Self {
            pixel_size,
            max_width,
            widths,
        })
    }
}
