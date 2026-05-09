// https://learn.microsoft.com/en-us/typography/opentype/spec/hhea

use crate::open_type::error::OpenTypeError;
use crate::open_type::types::{FWord, UfWord};
use crate::wire;

pub struct Hhea {
    pub major_version: u16,
    pub minor_version: u16,
    pub ascender: FWord,
    pub descender: FWord,
    pub line_gap: FWord,
    pub advance_width_max: UfWord,
    pub min_left_side_bearing: FWord,
    pub min_right_side_bearing: FWord,
    pub x_max_extent: FWord,
    pub caret_slope_rise: i16,
    pub caret_slope_run: i16,
    pub caret_offset: i16,
    pub metric_data_format: i16,
    pub number_of_h_metrics: u16,
}

impl Hhea {
    pub fn decode(reader: &mut wire::Reader<'_>) -> Result<Self, OpenTypeError> {
        let major_version = reader.read_u16_be()?;
        let minor_version = reader.read_u16_be()?;

        let ascender = reader.read_i16_be()?;
        let descender = reader.read_i16_be()?;
        let line_gap = reader.read_i16_be()?;

        let advance_width_max = reader.read_u16_be()?;

        let min_left_side_bearing = reader.read_i16_be()?;
        let min_right_side_bearing = reader.read_i16_be()?;
        let x_max_extent = reader.read_i16_be()?;

        let caret_slope_rise = reader.read_i16_be()?;
        let caret_slope_run = reader.read_i16_be()?;
        let caret_offset = reader.read_i16_be()?;

        let _reserved0 = reader.read_i16_be()?;
        let _reserved1 = reader.read_i16_be()?;
        let _reserved2 = reader.read_i16_be()?;
        let _reserved3 = reader.read_i16_be()?;

        let metric_data_format = reader.read_i16_be()?;
        let number_of_h_metrics = reader.read_u16_be()?;

        Ok(Self {
            major_version,
            minor_version,
            ascender,
            descender,
            line_gap,
            advance_width_max,
            min_left_side_bearing,
            min_right_side_bearing,
            x_max_extent,
            caret_slope_rise,
            caret_slope_run,
            caret_offset,
            metric_data_format,
            number_of_h_metrics,
        })
    }
}
