pub type Offset8 = u8;
pub type Offset16 = u16;
pub type Offset24 = u32; // Decoded from 3 bytes.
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

#[cfg(test)]
mod test {
    use super::*;

    //-----------------------------------------------------
    // Version16Dot16 tests
    //-----------------------------------------------------
    #[test]
    fn version16dot16_decode_basic() {
        let raw = 0x0001_0000; // 1.0

        let v = Version16Dot16::decode(raw);

        assert_eq!(v.major, 1);
        assert_eq!(v.minor, 0);
    }

    #[test]
    fn version16dot16_decode_non_zero_minor() {
        let raw = 0x0002_0033; // 2.51

        let v = Version16Dot16::decode(raw);

        assert_eq!(v.major, 2);
        assert_eq!(v.minor, 0x0033);
    }

    #[test]
    fn version16dot16_decode_max_values() {
        let raw = 0xFFFF_FFFF;

        let v = Version16Dot16::decode(raw);

        assert_eq!(v.major, 0xFFFF);
        assert_eq!(v.minor, 0xFFFF);
    }

    #[test]
    fn version16dot16_decode_zero() {
        let raw = 0x0000_0000;

        let v = Version16Dot16::decode(raw);

        assert_eq!(v.major, 0);
        assert_eq!(v.minor, 0);
    }
}
