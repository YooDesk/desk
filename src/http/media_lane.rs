//! Desk 业务端选择媒体类别与 epoch；Connector 无需读取 protobuf/编码参考。
use axum::extract::ws::Message;
use crate::media_wire::{ENVELOPE, MAX_FRAME};

pub(super) struct StreamWire {
    enabled: bool,
    epoch: u32,
    bootstrap_pts: Option<i64>,
    nal_diagnostics: Option<NalDiagnostics>,
}

struct NalDiagnostics {
    reported: std::time::Instant,
    frames: u64,
    bytes: u64,
    unknown: u64,
    nal_bytes: [u64; 32],
    vcl_ref_bytes: [u64; 4],
    non_reference_pieces: u64,
    reference_pieces: u64,
}

#[derive(Default)]
struct NalCounts {
    by_type: [u64; 32],
    by_vcl_ref: [u64; 4],
}

// 只统计，不改编码数据。未知或 Annex B/AVCC 歧义输入不作 NAL 类型推断。
fn h264_nal_bytes(data: &[u8]) -> Option<NalCounts> {
    fn prefix(data: &[u8], at: usize) -> usize {
        if data.get(at..at.saturating_add(4)) == Some(&[0,0,0,1]) {4}
        else if data.get(at..at.saturating_add(3)) == Some(&[0,0,1]) {3} else {0}
    }
    fn add(counts: &mut NalCounts, nal: &[u8]) -> Option<()> {
        let header = *nal.first()?;
        if header & 0x80 != 0 || header & 31 == 0 { return None; }
        let kind = (header & 31) as usize;
        let reference = ((header >> 5) & 3) as usize;
        if kind == 5 && reference == 0 { return None; }
        counts.by_type[kind] += nal.len() as u64;
        if (1..=5).contains(&kind) { counts.by_vcl_ref[reference] += nal.len() as u64; }
        Some(())
    }
    if data.is_empty() { return None; }
    let mut avcc = NalCounts::default();
    let mut at = 0;
    let avcc_ok = (|| {
        while at < data.len() {
            let length = u32::from_be_bytes(data.get(at..at+4)?.try_into().ok()?) as usize;
            at += 4;
            let end = at.checked_add(length)?;
            add(&mut avcc, data.get(at..end)?)?;
            at = end;
        }
        Some(())
    })().is_some();
    if prefix(data, 0) == 0 { return avcc_ok.then_some(avcc); }
    if avcc_ok { return None; }
    let mut counts = NalCounts::default();
    at = 0;
    while at < data.len() {
        let start = prefix(data, at);
        if start == 0 { return None; }
        let begin = at + start;
        let mut end = begin;
        while end < data.len() && prefix(data,end) == 0 { end += 1; }
        add(&mut counts, data.get(begin..end)?)?;
        at = end;
    }
    Some(counts)
}

impl StreamWire {
    pub fn new(enabled: bool) -> Self { Self {enabled, epoch:0, bootstrap_pts:None,
        nal_diagnostics: std::env::var_os(format!("{}_H264_NAL_DIAGNOSTICS", env!("PRODUCT_ID").replace('-', "_"))).map(|_| NalDiagnostics {
            reported:std::time::Instant::now(),frames:0,bytes:0,unknown:0,nal_bytes:[0;32],
            vcl_ref_bytes:[0;4],non_reference_pieces:0,reference_pieces:0})} }

    pub fn observe_h264(&mut self, bytes: &[u8]) {
        let Some(stats) = &mut self.nal_diagnostics else { return; };
        stats.frames += 1; stats.bytes += bytes.len() as u64;
        if let Some(counts) = h264_nal_bytes(bytes) {
            if counts.by_vcl_ref[1..].iter().any(|&n| n>0) { stats.reference_pieces += 1; }
            else if counts.by_vcl_ref[0]>0 { stats.non_reference_pieces += 1; }
            for (total, count) in stats.nal_bytes.iter_mut().zip(counts.by_type) { *total += count; }
            for (total, count) in stats.vcl_ref_bytes.iter_mut().zip(counts.by_vcl_ref) { *total += count; }
        } else { stats.unknown += 1; }
        if stats.reported.elapsed() >= std::time::Duration::from_secs(1) {
            eprintln!("h264_nal_stats {}", serde_json::json!({"frames":stats.frames,"bytes":stats.bytes,
                "unknownFrames":stats.unknown,"nalBytes":stats.nal_bytes,"vclRefBytes":stats.vcl_ref_bytes,
                "nonReferencePieces":stats.non_reference_pieces,"referencePieces":stats.reference_pieces}));
            stats.reported = std::time::Instant::now();
        }
    }

    fn binary(&self, payload: &[u8], flags: u8, epoch: u32) -> Result<Message, ()> {
        if !self.enabled { return Ok(Message::Binary(payload.to_vec().into())); }
        // total 还包括 WS 的最长固定头，保证 Native/浏览器相同的 32 MiB 界。
        if payload.is_empty() || payload.len() > MAX_FRAME - ENVELOPE - 10 { return Err(()); }
        let created = if flags == 4 {0} else {
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_| ())?
                .as_millis().try_into().map_err(|_| ())?
        };
        if flags != 4 && created == 0 { return Err(()); }
        let mut bytes = Vec::with_capacity(ENVELOPE + payload.len());
        bytes.extend_from_slice(b"YMW1"); bytes.extend_from_slice(&[flags,0,0,0]);
        bytes.extend_from_slice(&epoch.to_be_bytes()); bytes.extend_from_slice(&u64::to_be_bytes(created));
        bytes.extend_from_slice(payload);
        Ok(Message::Binary(bytes.into()))
    }

    pub fn video(&mut self, payload: &[u8], key: bool, pts: i64) -> Result<Message, ()> {
        if !self.enabled { return self.binary(payload, 0, 0); }
        if key {
            self.epoch = self.epoch.checked_add(1).ok_or(())?;
            self.bootstrap_pts = Some(pts);
        }
        if self.epoch == 0 { return Err(()); }
        // Reordered H.264 decoding may need several inputs before first output.
        // Protect that bootstrap until a genuine decoded ACK for this epoch;
        // expiring its deltas can otherwise repeatedly destroy decoder startup.
        self.binary(payload, if key {3} else if self.bootstrap_pts.is_some() {1} else {0}, self.epoch)
    }

    pub fn decoded(&mut self, pts: i64) {
        if self.bootstrap_pts.is_some_and(|start| pts >= start) { self.bootstrap_pts = None; }
    }

    pub fn reliable(&self, payload: &[u8]) -> Result<Message, ()> { self.binary(payload, 4, 0) }

    pub fn reset(&self) -> Result<Message, ()> {
        let text = if self.enabled {
            serde_json::json!({"type":"video_reset", "media_epoch": self.epoch.checked_add(1).ok_or(())?}).to_string()
        } else { "{\"type\":\"video_reset\"}".into() };
        Ok(Message::Text(text.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nal_diagnostics_count_filler_without_rewriting_or_guessing_framing() {
        let annex = [0,0,0,1,0x41,7,8,0,0,1,0x0c,0xff,0xff,0x80];
        let counts = h264_nal_bytes(&annex).unwrap();
        assert_eq!(counts.by_type[1],3); assert_eq!(counts.by_type[12],4);
        assert_eq!(counts.by_vcl_ref,[0,0,3,0]);
        assert_eq!(h264_nal_bytes(&[0,0,0,3,0x41,7,8]).unwrap().by_type[1],3);
        for invalid in [&[][..], &[0,0,1][..], &[0,0,0,2,0x41][..], &[0,0,1,0x80][..]] {
            assert!(h264_nal_bytes(invalid).is_none());
        }
        let mut ambiguous = vec![0,0,1,2,0x41]; ambiguous.resize(262,0xff);
        assert!(h264_nal_bytes(&ambiguous).is_none());
    }
    #[test]
    fn non_reference_vcl_is_not_confused_with_metadata_or_invalid_idr() {
        let nonref = h264_nal_bytes(&[0,0,1,0x01,0x80,0,0,1,0x06,0x80]).unwrap();
        assert_eq!(nonref.by_vcl_ref,[2,0,0,0]);
        let mixed = h264_nal_bytes(&[0,0,1,0x01,0x80,0,0,1,0x21,0x80]).unwrap();
        assert_eq!(mixed.by_vcl_ref,[2,2,0,0]);
        assert_eq!(h264_nal_bytes(&[0,0,1,0x65,0x80]).unwrap().by_vcl_ref,[0,0,0,2]);
        assert!(h264_nal_bytes(&[0,0,1,0x05,0x80]).is_none());
    }
    fn parsed(message: Message) -> (u8,u32,u64,Vec<u8>) {
        let Message::Binary(bytes) = message else { panic!("binary expected") };
        let (flags,epoch,created,data) = crate::media_wire::envelope(&bytes).unwrap();
        (flags,epoch,created,data.to_vec())
    }
    #[test]
    fn keyframes_start_new_epochs_and_controls_keep_the_reliable_class() {
        let mut wire = StreamWire::new(true);
        assert!(wire.video(b"delta", false, 0).is_err());
        let key = parsed(wire.video(b"key", true, 10).unwrap());
        assert_eq!((key.0,key.1,key.3.as_slice()),(3,1,&b"key"[..])); assert!(key.2 > 0);
        let delta = parsed(wire.video(b"delta", false, 11).unwrap()); assert_eq!((delta.0,delta.1),(1,1));
        wire.decoded(9);
        assert_eq!(parsed(wire.video(b"startup",false,12).unwrap()).0,1);
        wire.decoded(10);
        assert_eq!(parsed(wire.video(b"live",false,13).unwrap()).0,0);
        let Message::Text(reset) = wire.reset().unwrap() else {panic!()};
        let reset: serde_json::Value = serde_json::from_str(&reset).unwrap(); assert_eq!(reset["media_epoch"],2);
        let reliable = parsed(wire.reliable(b"cursor/audio").unwrap());
        assert_eq!((reliable.0,reliable.1,reliable.2),(4,0,0));
        assert_eq!(parsed(wire.video(b"key2",true,20).unwrap()).1,2);
        wire.decoded(13);
        assert_eq!(parsed(wire.video(b"startup2",false,21).unwrap()).0,1);
        assert!(wire.reliable(&[]).is_err());
    }
    #[test]
    fn legacy_wire_preserves_original_payload_and_reset() {
        let mut wire = StreamWire::new(false);
        assert_eq!(wire.video(b"old",false,0).unwrap().into_data(),b"old"[..]);
        assert_eq!(wire.reliable(b"audio").unwrap().into_data(),b"audio"[..]);
        let Message::Text(reset) = wire.reset().unwrap() else {panic!()};
        assert_eq!(reset.as_str(),"{\"type\":\"video_reset\"}");
    }
}
