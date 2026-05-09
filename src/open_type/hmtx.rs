// https://learn.microsoft.com/en-us/typography/opentype/spec/hmtx

use crate::open_type::error::OpenTypeError;
use crate::open_type::types::{FWord, UfWord};
use crate::wire;

pub struct Hmtx {
    pub h_metrics: Vec<LongHorMetric>,
    pub left_side_bearings: Vec<FWord>,
}

pub struct LongHorMetric {
    pub advance_width: UfWord,
    pub left_side_bearing: FWord,
}

impl Hmtx {
    pub fn decode(
        reader: &mut wire::Reader<'_>,
        num_glyphs: u16,
        number_of_h_metrics: u16,
    ) -> Result<Self, OpenTypeError> {
        let mut h_metrics = Vec::with_capacity(usize::from(number_of_h_metrics));

        for _ in 0..usize::from(number_of_h_metrics) {
            h_metrics.push(LongHorMetric::decode(reader)?);
        }

        let lsb_count = usize::from(num_glyphs.saturating_sub(number_of_h_metrics));
        let mut left_side_bearings = Vec::with_capacity(lsb_count);

        for _ in 0..lsb_count {
            left_side_bearings.push(reader.read_i16_be()?);
        }

        Ok(Self {
            h_metrics,
            left_side_bearings,
        })
    }

    pub fn advance_width(&self, glyph_id: usize) -> Option<UfWord> {
        if glyph_id < self.h_metrics.len() {
            Some(self.h_metrics[glyph_id].advance_width)
        } else {
            self.h_metrics.last().map(|m| m.advance_width)
        }
    }

    pub fn left_side_bearing(&self, glyph_id: usize) -> Option<FWord> {
        if glyph_id < self.h_metrics.len() {
            Some(self.h_metrics[glyph_id].left_side_bearing)
        } else {
            let index = glyph_id.checked_sub(self.h_metrics.len())?;
            self.left_side_bearings.get(index).copied()
        }
    }
}

impl LongHorMetric {
    pub fn decode(reader: &mut wire::Reader<'_>) -> Result<Self, OpenTypeError> {
        let advance_width = reader.read_u16_be()?;
        let left_side_bearing = reader.read_i16_be()?;

        Ok(Self {
            advance_width,
            left_side_bearing,
        })
    }
}
