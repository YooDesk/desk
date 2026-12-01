use crate::video_codec_tag::VideoCodec;

pub const H264: u32 = 1;
pub const HEVC: u32 = 2;
pub const AV1: u32 = 4;
const KNOWN: u32 = H264 | HEVC | AV1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decoding {
    pub mask: u32,
    pub preferred: Option<VideoCodec>,
}

impl Decoding {
    pub const LEGACY: Self = Self {
        mask: H264,
        preferred: Some(VideoCodec::H264),
    };
    pub fn parse(mask: u32, preferred: u32) -> Option<Self> {
        if mask == 0 || mask & !KNOWN != 0 {
            return None;
        }
        let preferred = if preferred == 0 {
            None
        } else {
            let codec = VideoCodec::from_tag(preferred)?;
            if mask & bit(codec) == 0 {
                return None;
            }
            Some(codec)
        };
        Some(Self { mask, preferred })
    }
    pub fn allows(self, codec: VideoCodec) -> bool {
        self.mask & bit(codec) != 0
    }
}

fn bit(codec: VideoCodec) -> u32 {
    match codec {
        VideoCodec::H264 => H264,
        VideoCodec::Hevc => HEVC,
        VideoCodec::Av1 => AV1,
        _ => 0,
    }
}

/// One deterministic choice for the intersection. Conflicting preferences do
/// not break compatible viewers; the established H.264 baseline wins ties.
pub fn select(viewers: &[Decoding], available: u32) -> Option<(u32, VideoCodec)> {
    if viewers.is_empty() {
        return Some((H264, VideoCodec::H264));
    }
    let common = viewers
        .iter()
        .fold(KNOWN, |mask, viewer| mask & viewer.mask);
    let usable = common & available;
    if usable == 0 {
        return None;
    }
    let mut preferred = None;
    let mut conflict = false;
    for codec in viewers.iter().filter_map(|v| v.preferred) {
        if usable & bit(codec) == 0 {
            continue;
        }
        if preferred.is_some_and(|previous| previous != codec) {
            conflict = true;
        }
        preferred = Some(codec);
    }
    let chosen = if !conflict { preferred } else { None };
    let chosen = chosen.or_else(|| {
        [VideoCodec::H264, VideoCodec::Hevc, VideoCodec::Av1]
            .into_iter()
            .find(|c| usable & bit(*c) != 0)
    })?;
    Some((common, chosen))
}

pub fn available() -> u32 {
    let encoding = scrap::codec::Encoder::supported_encoding();
    u32::from(encoding.h264) * H264
        | u32::from(encoding.h265) * HEVC
        | u32::from(encoding.av1) * AV1
}

pub fn apply(common: u32, chosen: VideoCodec) {
    use base::message_proto::{supported_decoding::PreferCodec, SupportedDecoding};
    let mut decoding = SupportedDecoding::new();
    decoding.ability_h264 = u32::from(common & H264 != 0) as _;
    decoding.ability_h265 = u32::from(common & HEVC != 0) as _;
    decoding.ability_av1 = u32::from(common & AV1 != 0) as _;
    decoding.prefer = match chosen {
        VideoCodec::Hevc => PreferCodec::H265,
        VideoCodec::Av1 => PreferCodec::AV1,
        _ => PreferCodec::H264,
    }
    .into();
    // The reserved SDK peer represents all local viewers, never one OS/client.
    scrap::codec::Encoder::update(scrap::codec::EncodingUpdate::Update(1, decoding));
}

pub fn current() -> Option<VideoCodec> {
    match scrap::codec::Encoder::negotiated_codec() {
        scrap::CodecFormat::H264 => Some(VideoCodec::H264),
        scrap::CodecFormat::H265 => Some(VideoCodec::Hevc),
        scrap::CodecFormat::AV1 => Some(VideoCodec::Av1),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn modern() -> Decoding {
        Decoding::parse(H264 | HEVC, VideoCodec::Hevc as u32).unwrap()
    }
    #[test]
    fn legacy_join_constrains_shared_codec_and_exit_restores_remaining_preference() {
        assert_eq!(
            select(&[modern()], KNOWN),
            Some((H264 | HEVC, VideoCodec::Hevc))
        );
        assert_eq!(
            select(&[modern(), Decoding::LEGACY], KNOWN),
            Some((H264, VideoCodec::H264))
        );
        assert_eq!(
            select(&[modern()], KNOWN),
            Some((H264 | HEVC, VideoCodec::Hevc))
        );
    }
    #[test]
    fn disjoint_or_unavailable_codecs_are_rejected_before_admission() {
        let av1 = Decoding::parse(AV1, VideoCodec::Av1 as u32).unwrap();
        assert!(select(&[Decoding::LEGACY, av1], KNOWN).is_none());
        assert!(select(&[av1], H264 | HEVC).is_none());
        assert_eq!(
            select(&[modern()], H264),
            Some((H264 | HEVC, VideoCodec::H264))
        );
    }
    #[test]
    fn preference_conflicts_are_order_independent() {
        let baseline = Decoding::parse(H264 | HEVC, VideoCodec::H264 as u32).unwrap();
        assert_eq!(
            select(&[modern(), baseline], KNOWN),
            select(&[baseline, modern()], KNOWN)
        );
        assert_eq!(
            select(&[modern(), baseline], KNOWN).unwrap().1,
            VideoCodec::H264
        );
    }
    #[test]
    fn invalid_masks_and_preferences_never_enable_a_codec() {
        for (mask, prefer) in [
            (0, 0),
            (8, 0),
            (u32::MAX, 0),
            (H264, 2),
            (H264, 5),
            (H264, 99),
        ] {
            assert!(Decoding::parse(mask, prefer).is_none());
        }
        assert!(!Decoding::LEGACY.allows(VideoCodec::Hevc));
    }
}
