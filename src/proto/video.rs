use super::{message,video_frame,EncodedVideoFrame,EncodedVideoFrames,Message};
use crate::desk::video_codec_tag::VideoCodec;

/// Read the declared format, never infer it from an Annex-B-like byte prefix.
pub(crate) fn pieces(message: &Message) -> Option<(VideoCodec,&[EncodedVideoFrame])> {
    let Some(message::Union::VideoFrame(video))=&message.union else {return None;};
    let (codec,frames)=match &video.union {
        Some(video_frame::Union::H264s(frames))=>(VideoCodec::H264,frames),
        Some(video_frame::Union::H265s(frames))=>(VideoCodec::Hevc,frames),
        Some(video_frame::Union::Av1s(frames))=>(VideoCodec::Av1,frames),
        _=>return None,
    };
    if frames.frames.is_empty() {return None;}
    Some((codec,&frames.frames))
}

pub(crate) fn packet(data: Vec<u8>, key: bool, pts: i64, codec: VideoCodec, display: i32) -> Option<Message> {
    if data.is_empty() || pts<0 {return None;}
    let format = match codec {
        VideoCodec::H264 => video_frame::Union::H264s,
        VideoCodec::Hevc => video_frame::Union::H265s,
        VideoCodec::Av1 => video_frame::Union::Av1s,
        _ => return None,
    };
    Some(single_picture(data, key, pts, display, format))
}

pub(crate) fn single_picture(data: Vec<u8>, key: bool, pts: i64, display: i32,
    format: fn(EncodedVideoFrames) -> video_frame::Union) -> Message {
    let mut frames = EncodedVideoFrames::new();
    frames.frames.push(EncodedVideoFrame { data, key, pts, ..Default::default() });
    let mut message = Message::new();
    message.set_video_frame(super::VideoFrame { display, union: Some(format(frames)), ..Default::default() });
    message
}

#[cfg(test)]
mod tests {
    use super::*;
    use protobuf::Message as _;
    #[test]
    fn format_survives_frozen_message_serialization() {
        for codec in [VideoCodec::H264,VideoCodec::Hevc,VideoCodec::Av1] {
            let message=packet(vec![1,2,3],true,42,codec,0).unwrap();
            let bytes=message.write_to_bytes().unwrap();let decoded=Message::parse_from_bytes(&bytes).unwrap();
            let (actual,pieces)=pieces(&decoded).unwrap();
            assert_eq!(actual,codec);assert_eq!(pieces.len(),1);
            assert_eq!((&pieces[0].data,pieces[0].key,pieces[0].pts),(&vec![1,2,3],true,42));
        }
    }
    #[test]
    fn empty_or_unsupported_packets_do_not_become_h264() {
        assert!(packet(vec![1],true,1,VideoCodec::Vp9,0).is_none());
        assert!(packet(Vec::new(),true,1,VideoCodec::H264,0).is_none());
        assert!(packet(vec![1],true,-1,VideoCodec::H264,0).is_none());
        assert!(pieces(&Message::new()).is_none());
    }
}
