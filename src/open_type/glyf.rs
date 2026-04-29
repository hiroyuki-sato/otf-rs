// https://learn.microsoft.com/en-us/typography/opentype/spec/glyf
use crate::open_type::error::OpenTypeError;
use crate::wire;

pub type SimpleGlyphFlag = u8;

pub const ON_CURVE_POINT: SimpleGlyphFlag = 0x01;
pub const X_SHORT_VECTOR: SimpleGlyphFlag = 0x02;
pub const Y_SHORT_VECTOR: SimpleGlyphFlag = 0x04;
pub const REPEAT_FLAG: SimpleGlyphFlag = 0x08;
pub const X_IS_SAME_OR_POSITIVE_X_SHORT_VECTOR: SimpleGlyphFlag = 0x10;
pub const Y_IS_SAME_OR_POSITIVE_Y_SHORT_VECTOR: SimpleGlyphFlag = 0x20;
pub const OVERLAP_SIMPLE: SimpleGlyphFlag = 0x40;
pub const RESERVED: SimpleGlyphFlag = 0x80;

pub enum GlyphDescription {
    Simple(SimpleGlyphDescription),
    // Composite(CompositeGlyphDescritpion)
}

pub struct SimpleGlyphDescription {
    pub end_pts_of_contours: Vec<u16>,
    // pub instruction_length: u16, use vec.len()
    pub instructions: Vec<u8>,
    pub flags: Vec<SimpleGlyphFlag>,
    pub x: Vec<i16>, // u8 or u16,
    pub y: Vec<i16>, // u8 or u16
}

impl SimpleGlyphDescription {
    pub fn decode(
        reader: &mut wire::Reader,
        number_of_contours: i16,
    ) -> Result<Self, OpenTypeError> {
        let end_pts_of_contours = reader.read_u16_be_vec(number_of_contours as usize)?;
        let instruction_length = reader.read_u16_be()?;
        let instructions = reader.read_slice(instruction_length as usize)?.to_vec();

        let point_count = match end_pts_of_contours.last() {
            Some(last) => usize::from(*last) + 1,
            None => 0,
        };

        let mut flags = Vec::with_capacity(point_count);

        while flags.len() < point_count {
            let flag = reader.read_u8()?;

            flags.push(flag);

            if flag & REPEAT_FLAG != 0 {
                let repeat_count = reader.read_u8()?;
                for _ in 0..repeat_count {
                    flags.push(flag);
                }
            }
        }

        if flags.len() != point_count {
            return Err(OpenTypeError::InvalidFormat);
        }

        let x = Self::decode_coordinates(
            reader,
            &flags,
            X_SHORT_VECTOR,
            X_IS_SAME_OR_POSITIVE_X_SHORT_VECTOR,
        )?;

        let y = Self::decode_coordinates(
            reader,
            &flags,
            Y_SHORT_VECTOR,
            Y_IS_SAME_OR_POSITIVE_Y_SHORT_VECTOR,
        )?;

        Ok(Self {
            end_pts_of_contours,
            instructions,
            flags,
            x,
            y,
        })
    }

    fn decode_coordinates(
        reader: &mut wire::Reader<'_>,
        flags: &[SimpleGlyphFlag],
        short_vector_flag: SimpleGlyphFlag,
        same_or_positive_flag: SimpleGlyphFlag,
    ) -> Result<Vec<i16>, OpenTypeError> {
        let mut values = Vec::with_capacity(flags.len());
        let mut current: i16 = 0;

        for flag in flags {
            let delta = if flag & short_vector_flag != 0 {
                let v = reader.read_u8()? as i16;

                if flag & same_or_positive_flag != 0 {
                    v
                } else {
                    -v
                }
            } else if flag & same_or_positive_flag != 0 {
                0
            } else {
                reader.read_i16_be()?
            };

            current = current.wrapping_add(delta);
            values.push(current);
        }

        Ok(values)
    }
}

pub struct Glyf {
    pub number_of_contours: i16,
    pub x_min: i16,
    pub y_min: i16,
    pub x_max: i16,
    pub y_max: i16,
    pub desc: GlyphDescription,
}

impl Glyf {
    pub fn decode(reader: &mut wire::Reader) -> Result<Self, OpenTypeError> {
        let number_of_contours = reader.read_i16_be()?;
        let x_min = reader.read_i16_be()?;
        let y_min = reader.read_i16_be()?;
        let x_max = reader.read_i16_be()?;
        let y_max = reader.read_i16_be()?;

        let desc = if number_of_contours >= 0 {
            GlyphDescription::Simple(SimpleGlyphDescription::decode(reader, number_of_contours)?)
        } else {
            // GlyphDescription::Composite doesn't implement yet.
            return Err(OpenTypeError::InvalidFormat);
        };

        Ok(Self {
            number_of_contours,
            x_min,
            y_min,
            x_max,
            y_max,
            desc,
        })
    }

    pub fn dump_points(&self) {
        match &self.desc {
            GlyphDescription::Simple(simple) => {
                println!("simple glyph");
                println!("contours: {}", self.number_of_contours);
                println!("points: {}", simple.x.len());
                println!("instructions: {}", simple.instructions.len());

                let mut contour_start = 0usize;

                for (contour_index, end) in simple.end_pts_of_contours.iter().enumerate() {
                    let contour_end = usize::from(*end);

                    println!(
                        "contour {}: points {}..={}",
                        contour_index, contour_start, contour_end
                    );

                    for point_index in contour_start..=contour_end {
                        let flag = simple.flags[point_index];
                        let on_curve = flag & ON_CURVE_POINT != 0;

                        println!(
                            "  point {}: x={} y={} on_curve={}",
                            point_index, simple.x[point_index], simple.y[point_index], on_curve
                        );
                    }

                    contour_start = contour_end + 1;
                }
            }
        }
    }
}
