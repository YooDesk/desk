/// Stable internal C/worker tags, independent of platform and encoder names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VideoCodec {
    H264 = 1,
    Hevc = 2,
    Av1 = 3,
    Vp8 = 4,
    Vp9 = 5,
}

impl VideoCodec {
    pub fn from_tag(tag: u32) -> Option<Self> {
        match tag {
            1 => Some(Self::H264),
            2 => Some(Self::Hevc),
            3 => Some(Self::Av1),
            4 => Some(Self::Vp8),
            5 => Some(Self::Vp9),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_round_trip_without_aliasing_other_codecs_to_h264() {
        for codec in [
            VideoCodec::H264,
            VideoCodec::Hevc,
            VideoCodec::Av1,
            VideoCodec::Vp8,
            VideoCodec::Vp9,
        ] {
            assert_eq!(VideoCodec::from_tag(codec as u32), Some(codec));
        }
    }

    #[test]
    fn unknown_and_uninitialized_tags_are_not_guessed() {
        for tag in [0, 6, 255, u32::MAX] {
            assert_eq!(VideoCodec::from_tag(tag), None);
        }
    }
}
