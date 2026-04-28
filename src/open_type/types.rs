pub type Offset8 = u8;
pub type Offset16 = u16;
// pub type Offset24 = u32; // Decode from 3 bytes manually.
pub type Offset32 = u32;

pub type FWord = i16;
pub type UfWord = u16;

pub type Fixed = i32;
pub type F2Dot14 = i16;
pub type LongDateTime = i64;

pub type Tag = [u8; 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version16Dot16 {
    pub major: u16,
    pub minor: u16,
}

impl Version16Dot16 {
    pub fn decode(raw: u32) -> Self {
        Self {
            major: (raw >> 16) as u16,
            minor: (raw & 0xffff) as u16,
        }
    }
}
