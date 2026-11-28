//! Desk 业务端选择媒体类别与 epoch；Connector 无需读取 protobuf/编码参考。
use axum::extract::ws::Message;
use crate::media_wire::{ENVELOPE, MAX_FRAME};

pub(super) struct StreamWire {
    enabled: bool,
    epoch: u32,
    bootstrap_pts: Option<i64>,
}

impl StreamWire {
    pub fn new(enabled: bool) -> Self { Self {enabled, epoch:0, bootstrap_pts:None} }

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
