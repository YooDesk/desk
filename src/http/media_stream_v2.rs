//! Per-authenticated-WS v2 state. SDK calls are supplied by the session wrapper.
use super::media_discard_v2::{DiscardLedger, SourceClass};
use crate::media_wire_v2::{Description, DropReceipt, ENVELOPE, MAX_FRAME};
use anyhow::{ensure, Result};
use axum::extract::ws::Message;
use crate::desk::video_codec_tag::VideoCodec;
use crate::desk::video_reference::VideoReference;

#[derive(Clone,Copy)]
pub(super) enum ReferenceSource {
    Unknown,
    ProvenH264,
    Sdk(VideoReference),
}

pub(super) const WS_PROTOCOL: &str = "raccess.media-ws.v2";
pub(super) const RESET_FENCE_PROTOCOL: &str = "raccess.media-reset-fence.v1";

#[derive(Clone,Copy)]
enum FenceStage { Begun, Written, WriteFailed, AckReceived, SdkRefreshed }
impl FenceStage {
    fn label(self)->&'static str {match self {
        Self::Begun=>"begun",Self::Written=>"written",Self::WriteFailed=>"write-failed",
        Self::AckReceived=>"ack-received",Self::SdkRefreshed=>"sdk-refreshed",
    }}
}

#[derive(Default)]
pub(super) struct StreamV2 {
    ledger: DiscardLedger,
    epoch: u32,
    message: u64,
    required: u64,
    source_required_pts: Option<i64>,
    last_pts: Option<i64>,
    codec: Option<VideoCodec>,
    admitted_required: u64,
    admitted_disposable: u64,
    decoded_acks: u64,
    discarded_messages: u64,
    retired_acks: u64,
    host_retired_ack_settlements: u64,
    last_rejection: Option<&'static str>,
    last_admission_rejection: Option<&'static str>,
    last_discard_rejection: Option<&'static str>,
    last_discard_detail: Option<&'static str>,
    last_discard_epoch: Option<u32>,
    last_ack_relation: Option<&'static str>,
    fence_number: u32,
    pending_fence: Option<(u32, std::time::Instant)>,
    decode_wait_since: Option<std::time::Instant>,
    completed_fences: u64,
    fence_trace: std::collections::VecDeque<serde_json::Value>,
}

impl Drop for StreamV2 {
    fn drop(&mut self) {
        // Opt-in, bounded metadata only: no identities or payload.
        static REPORTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        if std::env::var(format!("{}_MEDIA_V2_DIAGNOSTICS", env!("PRODUCT_ID").replace('-', "_"))).as_deref() == Ok("1") &&
            REPORTS.try_update(std::sync::atomic::Ordering::Relaxed,
                std::sync::atomic::Ordering::Relaxed, |n| (n < 128).then_some(n + 1)).is_ok() {
            let (pending,retired,evictions,drained)=self.ledger.ack_counters();
            eprintln!("media_v2_summary {}", serde_json::json!({
                "admittedRequired": self.admitted_required,
                "admittedDisposable": self.admitted_disposable,
                "decodedAcks": self.decoded_acks,
                "discardedMessages": self.discarded_messages,
                "retiredAcks": self.retired_acks,
                "hostRetiredAckSettlements":self.host_retired_ack_settlements,
                "lastRejection": self.last_rejection,
                "lastAdmissionRejection":self.last_admission_rejection,
                "lastDiscardRejection":self.last_discard_rejection,
                "lastDiscardDetail":self.last_discard_detail,"lastDiscardEpoch":self.last_discard_epoch,
                "currentMediaEpoch":self.epoch,
                "lastAckRelation":self.last_ack_relation,"pendingAtClose":pending,
                "retiredProofsAtClose":retired,"retiredProofEvictions":evictions,"cumulativeDrainedExtra":drained,
                "completedResetFences":self.completed_fences,
                "resetFenceTrace":self.fence_trace,
            }));
        }
    }
}

impl StreamV2 {
    fn record_fence_stage(&mut self,stage:FenceStage,now:std::time::Instant) {
        let Some((fence,since))=self.pending_fence else {return;};
        if self.fence_trace.len()==64 {self.fence_trace.pop_front();}
        self.fence_trace.push_back(serde_json::json!({"fence":fence,"stage":stage.label(),
            "elapsedMs":now.saturating_duration_since(since).as_millis(),
            "atUnixMs":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()}));
    }
    fn trace_fence(&mut self,stage:FenceStage) {
        if std::env::var(format!("{}_MEDIA_V2_DIAGNOSTICS", env!("PRODUCT_ID").replace('-', "_"))).as_deref()==Ok("1") {
            self.record_fence_stage(stage,std::time::Instant::now());
        }
    }
    pub fn fence_written(&mut self,success:bool) {
        self.trace_fence(if success {FenceStage::Written}else{FenceStage::WriteFailed});
    }
    pub fn fence_pending(&self) -> bool { self.pending_fence.is_some() }
    pub fn has_unsettled(&self) -> bool { self.ledger.has_unsettled() }
    // First-image decoding retains the existing startup budget, including
    // large independent pictures. Watch continuity only after real output.
    pub fn needs_decode_watch(&self) -> bool { self.decoded_acks != 0 && self.ledger.has_pending_decodes() }
    pub fn wants_refresh_tick(&self, watch_decode: bool) -> bool {
        self.fence_pending() || (watch_decode && self.needs_decode_watch())
    }
    pub fn decode_stalled(&mut self, now: std::time::Instant) -> bool {
        if self.fence_pending() { return false; }
        if !self.needs_decode_watch() { self.decode_wait_since=None;return false; }
        let since=self.decode_wait_since.get_or_insert(now);
        now.saturating_duration_since(*since) >= std::time::Duration::from_secs(3)
    }
    pub fn fence_expired(&self, now: std::time::Instant) -> bool {
        self.pending_fence.is_some_and(|(_,since)| now.saturating_duration_since(since) >= std::time::Duration::from_secs(5))
    }
    pub fn begin_fence(&mut self, now: std::time::Instant) -> Result<Message> {
        ensure!(!self.fence_pending(), "v2 fence already pending");
        let fence = self.fence_number.checked_add(1).ok_or_else(||anyhow::anyhow!("v2 fence exhausted"))?;
        let epoch = self.epoch.checked_add(1).ok_or_else(||anyhow::anyhow!("v2 epoch exhausted"))?;
        self.fence_number = fence;
        self.pending_fence = Some((fence, now));
        self.trace_fence(FenceStage::Begun);
        Ok(Message::Text(serde_json::json!({"type":"video_reset_fence","v":1,
            "fence":fence,"media_epoch":epoch}).to_string().into()))
    }
    pub fn complete_fence(&mut self, version:u32, fence:u32, refresh:impl FnOnce()->Result<()>) -> Result<()> {
        ensure!(version == 1 && self.pending_fence.is_some_and(|(expected,_)|expected == fence), "v2 fence mismatch");
        self.trace_fence(FenceStage::AckReceived);
        ensure!(!self.fence_expired(std::time::Instant::now()), "v2 fence deadline");
        refresh()?;
        self.trace_fence(FenceStage::SdkRefreshed);
        self.ledger.fenced_refresh();
        self.decode_wait_since = None;
        self.source_required_pts = None;
        self.pending_fence = None;
        self.completed_fences = self.completed_fences.saturating_add(1);
        Ok(())
    }
    fn binary(payload: &[u8], d: Description, created: u64) -> Result<Message> {
        ensure!(!payload.is_empty() && payload.len() <= MAX_FRAME - ENVELOPE - 10, "v2 payload budget");
        let mut bytes = Vec::with_capacity(ENVELOPE + payload.len());
        bytes.extend_from_slice(b"YMW2");
        bytes.extend_from_slice(&[d.flags,0,0,0]);
        bytes.extend_from_slice(&d.epoch.to_be_bytes());
        bytes.extend_from_slice(&d.message.to_be_bytes());
        bytes.extend_from_slice(&d.required.to_be_bytes());
        bytes.extend_from_slice(&created.to_be_bytes());
        bytes.extend_from_slice(payload);
        Ok(Message::Binary(bytes.into()))
    }

    /// `disposable` comes only from the host classifier, never client metadata.
    /// Cached/unowned or repeated pictures do not consume source IDs or epochs.
    #[cfg(test)]
    pub fn video(&mut self, payload: &[u8], key: bool, pts: i64, disposable: bool,
        owned: impl FnMut(i64) -> Result<bool>) -> Result<Option<Message>> {
        self.video_codec(payload,key,pts,disposable,VideoCodec::H264,owned)
    }

    #[cfg(test)]
    pub fn video_codec(&mut self, payload: &[u8], key: bool, pts: i64, disposable: bool,
        codec: VideoCodec, owned: impl FnMut(i64) -> Result<bool>) -> Result<Option<Message>> {
        self.video_source(payload,key,pts,codec,
            if disposable {ReferenceSource::ProvenH264}else{ReferenceSource::Unknown},owned)
    }

    pub fn video_source(&mut self,payload:&[u8],key:bool,pts:i64,codec:VideoCodec,
        source:ReferenceSource,mut owned:impl FnMut(i64)->Result<bool>)->Result<Option<Message>> {
        let mut ownership_error=false;
        let result=self.video_source_inner(payload,key,pts,codec,source,|pts|{
            let result=owned(pts);ownership_error|=result.is_err();result
        });
        if let Err(error)=&result {
            // Fixed categories only; no arbitrary SDK/error strings enter logs.
            self.last_admission_rejection=Some(if ownership_error {"ownership"}else{match error.to_string().as_str() {
                "v2 video during reset fence"=>"fence",
                "v2 unsupported codec"|"v2 codec change needs independent start"=>"codec",
                "v2 missing independent start"|"v2 SDK independent metadata"=>"independent-start",
                "v2 SDK predecessor range"=>"source-range",
                "v2 SDK predecessor outside current chain"=>"source-parent",
                "v2 epoch exhausted"|"v2 IDs exhausted"=>"id-overflow",
                "v2 creation time"=>"clock",
                "v2 ledger budget"=>"ledger-budget",
                "v2 ledger PTS"=>"ledger-pts",
                "v2 source class"=>"source-class",
                _=>"other",
            }});
        }
        result
    }

    fn video_source_inner(&mut self,payload:&[u8],key:bool,pts:i64,codec:VideoCodec,
        source:ReferenceSource,owned:impl FnMut(i64)->Result<bool>)->Result<Option<Message>> {
        ensure!(!self.fence_pending(), "v2 video during reset fence");
        if self.last_pts.is_some_and(|last| pts <= last) { return Ok(None); }
        ensure!(matches!(codec,VideoCodec::H264|VideoCodec::Hevc|VideoCodec::Av1),"v2 unsupported codec");
        ensure!(key || self.codec.is_none_or(|previous|previous==codec),"v2 codec change needs independent start");
        ensure!(key || self.epoch != 0,"v2 missing independent start");
        let (disposable,next_source_required)=match source {
            ReferenceSource::Unknown=>(false,None),
            ReferenceSource::ProvenH264=>(codec==VideoCodec::H264,None),
            ReferenceSource::Sdk(info)=>{
                if key {
                    ensure!(!info.disposable&&info.required_predecessor_pts.is_none(),"v2 SDK independent metadata");
                    (false,Some(pts))
                }else{
                    let parent=info.required_predecessor_pts.filter(|parent|*parent>=0&&*parent<pts)
                        .ok_or_else(||anyhow::anyhow!("v2 SDK predecessor range"))?;
                    match self.source_required_pts {
                        Some(required)=>{
                            ensure!(parent==required,"v2 SDK predecessor outside current chain");
                            (info.disposable,Some(if info.disposable {required}else{pts}))
                        }
                        None=>(false,None), // Unknown chain must wait for a known key.
                    }
                }
            }
        };
        let epoch = if key {self.epoch.checked_add(1).ok_or_else(||anyhow::anyhow!("v2 epoch exhausted"))?} else {self.epoch};
        let message = self.message.checked_add(1).ok_or_else(||anyhow::anyhow!("v2 IDs exhausted"))?;
        let flags = if key {3} else if disposable && self.ledger.epoch_decoded() {0} else {1};
        let d = Description {epoch,message,required:if key {0} else {self.required},flags};
        let created = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis().try_into()?;
        ensure!(created != 0,"v2 creation time");
        let bytes = Self::binary(payload,d,created)?;
        if !self.ledger.fetched_if_owned(d,pts,
            if flags == 0 {SourceClass::ProvenDisposable} else {SourceClass::Required},owned)? {
            return Ok(None);
        }
        self.epoch = epoch; self.message = message; self.last_pts = Some(pts);self.codec=Some(codec);
        self.source_required_pts=next_source_required;
        if flags & 1 != 0 {self.required = message;}
        if flags == 0 { self.admitted_disposable += 1; } else { self.admitted_required += 1; }
        Ok(Some(bytes))
    }

    pub fn reliable(&self, payload: &[u8]) -> Result<Message> {
        Self::binary(payload,Description {epoch:0,message:0,required:0,flags:4},0)
    }

    pub fn reset(&self) -> Result<Message> {
        Ok(Message::Text(serde_json::json!({"type":"video_reset",
            "media_epoch":self.epoch.checked_add(1).ok_or_else(||anyhow::anyhow!("v2 epoch exhausted"))?}).to_string().into()))
    }

    pub fn refreshed(&mut self) { self.ledger.refreshed();self.source_required_pts=None;self.decode_wait_since=None; }

    #[cfg(test)]
    pub fn decoded(&mut self, pts: i64, ack: impl FnOnce(i64) -> Result<()>) -> Result<()> {
        self.decoded_v2(pts,|pts|{ack(pts)?;Ok(true)})
    }

    pub fn decoded_v2(&mut self, pts: i64, ack: impl FnOnce(i64) -> Result<bool>) -> Result<()> {
        let mut called_sdk = false;
        let result = self.ledger.decoded_v2(pts, |pts| { called_sdk = true; ack(pts) });
        if result.is_err() {
            self.last_rejection = Some(if called_sdk { "ack-sdk" } else { "ack-ledger" });
            self.last_ack_relation=Some(self.ledger.ack_relation(pts));
        }
        if result? {
            self.decoded_acks = self.decoded_acks.saturating_add(1);
            self.decode_wait_since = self.needs_decode_watch().then(std::time::Instant::now);
        } else {
            self.retired_acks = self.retired_acks.saturating_add(1);
            if !self.needs_decode_watch() { self.decode_wait_since=None; }
        }
        Ok(())
    }

    /// The ledger validates exact issued/fetched membership before this closure
    /// can run. A successful negative ownership query proves this old credit is
    /// no longer active. Consume only that Host proof, never a decoded sample.
    pub fn decoded_v2_with_ownership(&mut self,pts:i64,ack:impl FnOnce(i64)->Result<bool>,
        owned:impl FnOnce(i64)->Result<bool>)->Result<()> {
        let mut host_retired=false;
        self.decoded_v2(pts,|pts|match ack(pts) {
            Ok(decoded)=>Ok(decoded),
            Err(error)=>if matches!(owned(pts),Ok(false)) {
                host_retired=true;Ok(false)
            } else {Err(error)},
        })?;
        if host_retired {self.host_retired_ack_settlements=self.host_retired_ack_settlements.saturating_add(1);}
        Ok(())
    }

    pub fn discard(&mut self, text: &[u8], release: impl FnOnce(&[i64]) -> Result<()>) -> Result<()> {
        let receipt = match DropReceipt::decode(text) {
            Ok(receipt)=>receipt,
            Err(error)=>{self.last_discard_rejection=Some("parse");return Err(error);}
        };
        self.last_discard_epoch=Some(receipt.media_epoch);
        let mut called_sdk=false;
        let result=self.ledger.discard(&receipt,|pts|{called_sdk=true;release(pts)});
        if let Err(error)=result {
            self.last_discard_rejection=Some(if called_sdk {"sdk"}else{"ledger"});
            // Map only fixed ledger errors; never persist arbitrary SDK/error text.
            self.last_discard_detail=Some(if called_sdk {"sdk"}else{match error.to_string().as_str() {
                "v2 receipt epoch"=>"epoch",
                "v2 receipt before decoded epoch start"=>"bootstrap",
                "v2 receipt count"=>"count",
                "v2 receipt order"=>"order",
                "v2 receipt not fetched or settled"=>"not-pending",
                "v2 receipt required picture"=>"required",
                _=>"other",
            }});
            return Err(error);
        }
        self.discarded_messages = self.discarded_messages.saturating_add(receipt.messages.len() as u64);
        if !self.needs_decode_watch() { self.decode_wait_since=None; }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn decoded_watch_ignores_idle_and_requests_recovery_for_unanswered_owned_frames() {
        let now=std::time::Instant::now();let mut wire=StreamV2::default();
        assert!(!wire.wants_refresh_tick(true));
        assert!(!wire.decode_stalled(now+std::time::Duration::from_secs(60)));
        wire.video(&[1],true,10,false,|_|Ok(true)).unwrap().unwrap();
        assert!(!wire.wants_refresh_tick(true), "first picture retains startup headroom");
        wire.decoded(10,|_|Ok(())).unwrap();
        wire.video(&[2],false,20,false,|_|Ok(true)).unwrap().unwrap();
        assert!(!wire.wants_refresh_tick(false));assert!(wire.wants_refresh_tick(true));
        assert!(!wire.decode_stalled(now));
        assert!(!wire.decode_stalled(now+std::time::Duration::from_millis(2999)));
        assert!(wire.decode_stalled(now+std::time::Duration::from_secs(3)));
        wire.begin_fence(now+std::time::Duration::from_secs(3)).unwrap();
        assert!(!wire.decode_stalled(now+std::time::Duration::from_secs(4)));
        assert!(!wire.fence_expired(now+std::time::Duration::from_millis(7999)));
        assert!(wire.fence_expired(now+std::time::Duration::from_secs(8)));
    }

    #[test]
    fn only_actual_decoded_ack_renews_the_outstanding_picture_watch() {
        for genuine in [false,true] {
            let start=std::time::Instant::now()-std::time::Duration::from_secs(10);
            let mut wire=StreamV2::default();
            wire.video(&[1],true,1,false,|_|Ok(true)).unwrap().unwrap();
            wire.decoded(1,|_|Ok(())).unwrap();
            wire.video(&[1],false,10,false,|_|Ok(true)).unwrap().unwrap();
            wire.video(&[2],false,20,false,|_|Ok(true)).unwrap().unwrap();
            wire.decode_stalled(start);
            wire.decoded_v2(10,|_|Ok(genuine)).unwrap();
            if genuine {
                let renewed=wire.decode_wait_since.unwrap();assert!(renewed>start);
                assert!(!wire.decode_stalled(renewed+std::time::Duration::from_millis(2999)));
                assert!(wire.decode_stalled(renewed+std::time::Duration::from_secs(3)));
            } else {
                assert_eq!(wire.decode_wait_since,Some(start));
                assert!(wire.decode_stalled(start+std::time::Duration::from_secs(3)));
            }
        }
    }

    #[test]
    fn settling_the_last_disposable_does_not_turn_static_video_into_a_stall() {
        let now=std::time::Instant::now();let mut wire=StreamV2::default();
        wire.video(&[1],true,10,false,|_|Ok(true)).unwrap().unwrap();
        wire.decoded(10,|_|Ok(())).unwrap();
        wire.video(&[2],false,20,true,|_|Ok(true)).unwrap().unwrap();
        assert!(!wire.decode_stalled(now));
        wire.discard(br#"{"type":"media_drop","v":2,"media_epoch":1,"messages":["2"]}"#,|_|Ok(())).unwrap();
        assert!(!wire.needs_decode_watch());
        assert!(!wire.decode_stalled(now+std::time::Duration::from_secs(60)));
    }

    #[test]
    fn issued_late_ack_survives_sdk_retired_eviction_without_new_decode_credit() {
        use super::super::media_discard_v2::sdk_window::Window;
        use std::cell::RefCell;
        let window=RefCell::new(Window::default());let now=std::time::Instant::now();
        let mut wire=StreamV2::default();
        for (pts,key) in [(1,true),(2,false)] {
            window.borrow_mut().admit(pts,now,100).unwrap();window.borrow_mut().fetched(pts);
            wire.video(&[1],key,pts,false,|pts|Ok(window.borrow().is_fetched(pts))).unwrap().unwrap();
            if pts==1 {wire.decoded_v2(pts,|pts|{window.borrow_mut().ack(pts).unwrap();Ok(true)}).unwrap();}
        }
        for pts in 100..165 {
            window.borrow_mut().clear();window.borrow_mut().admit(pts,now,100).unwrap();
            window.borrow_mut().fetched(pts);
        }
        window.borrow_mut().clear();
        assert_eq!(window.borrow().ack_diagnostics(2).0,"evicted-reset-retired");
        assert!(window.borrow_mut().ack(2).is_none());
        window.borrow_mut().admit(1000,now,200).unwrap();window.borrow_mut().fetched(1000);
        let before=window.borrow().usage();let reserve=window.borrow().decoder_reserve();
        wire.decoded_v2_with_ownership(2,|pts|{
            let mut sdk=window.borrow_mut();
            if sdk.take_retired(pts) {return Ok(false);}
            sdk.ack(pts).ok_or_else(||anyhow::anyhow!("SDK lost retired proof"))?;Ok(true)
        },|pts|Ok(window.borrow().is_fetched(pts))).expect("Host-issued fetched proof must settle a retired-only ACK");
        assert_eq!((wire.decoded_acks,wire.retired_acks),(1,1));
        assert_eq!(wire.host_retired_ack_settlements,1);
        assert!(!wire.ledger.epoch_decoded());assert_eq!(window.borrow().usage(),before);
        assert_eq!(window.borrow().decoder_reserve(),reserve);
        assert!(window.borrow_mut().discard_fetched(1000).is_none(),"retired ACK cannot unlock fresh bootstrap");
        assert!(wire.decoded_v2_with_ownership(2,|_|panic!("replayed ACK reached SDK"),|_|panic!("replayed proof query")).is_err());
        assert!(wire.decoded_v2_with_ownership(9999,|_|panic!("unknown ACK reached SDK"),|_|panic!("unknown proof query")).is_err());
        assert_eq!(window.borrow_mut().ack(1000).unwrap().frames,1);
    }

    #[test]
    fn sdk_failure_still_rejects_active_ownership_and_failed_ownership_queries() {
        for unavailable in [false,true] {
            let mut wire=StreamV2::default();wire.video(&[1],true,10,false,|_|Ok(true)).unwrap();
            let before=wire.ledger.ack_counters();
            let error=wire.decoded_v2_with_ownership(10,|_|anyhow::bail!("original SDK failure"),|_|{
                if unavailable {anyhow::bail!("ownership unavailable");}Ok(true)
            }).unwrap_err();
            assert_eq!(error.to_string(),"original SDK failure");
            assert_eq!(wire.ledger.ack_counters(),before);
            assert_eq!((wire.decoded_acks,wire.retired_acks,wire.host_retired_ack_settlements),(0,0,0));
            assert_eq!(wire.last_rejection,Some("ack-sdk"));
        }
    }

    #[test]
    fn accepted_sdk_decode_and_retirement_never_fall_back_to_an_owner_query() {
        for decoded in [true,false] {
            let mut wire=StreamV2::default();wire.video(&[1],true,10,false,|_|Ok(true)).unwrap();
            wire.decoded_v2_with_ownership(10,|_|Ok(decoded),|_|panic!("accepted SDK result queried ownership")).unwrap();
            assert_eq!(wire.host_retired_ack_settlements,0);
            assert_eq!((wire.decoded_acks,wire.retired_acks),if decoded {(1,0)}else{(0,1)});
            assert_eq!(wire.ledger.epoch_decoded(),decoded);
        }
    }
    #[test]
    fn fence_stage_history_is_bounded_and_never_completes_a_fence() {
        let mut wire=StreamV2::default();let start=std::time::Instant::now();
        wire.begin_fence(start).unwrap();wire.fence_trace.clear();
        for index in 0..130 {
            wire.record_fence_stage(FenceStage::Written,start+std::time::Duration::from_millis(index));
        }
        assert_eq!(wire.fence_trace.len(),64);
        assert_eq!(wire.fence_trace.front().unwrap()["elapsedMs"],66);
        assert_eq!(wire.fence_trace.back().unwrap()["elapsedMs"],129);
        assert!(wire.fence_trace.iter().all(|row|row.as_object().unwrap().len()==4&&row["stage"]=="written"&&row["fence"]==1));
        assert!(wire.fence_pending());assert_eq!(wire.completed_fences,0);
        assert_eq!(wire.ledger.ack_counters(),(0,0,0,0));
        assert!(wire.fence_expired(start+std::time::Duration::from_secs(5)));
        assert!(wire.complete_fence(1,2,||panic!("diagnostics must not consent")).is_err());
    }
    use super::*;
    use crate::media_wire_v2::Envelope;

    #[test]
    fn repeated_fenced_refreshes_do_not_evict_live_ack_proofs_or_create_decode_credit() {
        let mut wire = StreamV2::default();
        let mut pts = 0;
        for cycle in 0..5 {
            for offset in 0..64 {
                pts += 10;
                assert!(wire.video(&[1],offset==0,pts,false,|_|Ok(true)).unwrap().is_some());
            }
            let now = std::time::Instant::now();
            wire.begin_fence(now).unwrap();
            assert!(wire.fence_pending());
            assert!(wire.video(&[1],true,pts+10,false,|_|panic!("fetch during fence")).is_err());
            assert!(wire.complete_fence(1,cycle+2,||panic!("wrong fence reached SDK")).is_err());
            assert!(wire.complete_fence(2,cycle+1,||panic!("wrong version reached SDK")).is_err());
            // Already queued old ACKs remain exact and are not mistaken for new
            // decode when a shared encoder already invalidated the SDK window.
            wire.decoded_v2(pts-630, |_|Ok(false)).unwrap();
            assert!(!wire.ledger.epoch_decoded());
            assert!(wire.complete_fence(1,cycle+1,||anyhow::bail!("SDK refresh failed")).is_err());
            assert!(wire.has_unsettled());
            wire.complete_fence(1,cycle+1,||Ok(())).unwrap();
            assert!(!wire.fence_pending());
            assert!(!wire.has_unsettled());
            assert!(!wire.ledger.epoch_decoded());
            assert!(wire.complete_fence(1,cycle+1,||panic!("replayed fence reached SDK")).is_err());
            assert!(wire.decoded_v2(pts,|_|panic!("old ACK reached new SDK window")).is_err());
            assert_eq!(wire.ledger.ack_counters(),(0,0,0,0));
        }
        assert_eq!((wire.completed_fences,wire.decoded_acks,wire.retired_acks),(5,0,5));
        pts += 10;
        wire.video(&[1],true,pts,false,|_|Ok(true)).unwrap();
        assert!(!wire.ledger.epoch_decoded());
        wire.decoded_v2(pts,|_|Ok(true)).unwrap();
        assert!(wire.ledger.epoch_decoded());
    }

    #[test]
    fn fence_deadline_exhaustion_and_unsolicited_ack_never_refresh() {
        let mut wire = StreamV2::default();
        assert!(wire.complete_fence(1,1,||panic!("unsolicited refresh")).is_err());
        let start = std::time::Instant::now();
        wire.begin_fence(start).unwrap();
        assert!(wire.begin_fence(start).is_err());
        assert!(!wire.fence_expired(start+std::time::Duration::from_millis(4999)));
        assert!(wire.fence_expired(start+std::time::Duration::from_secs(5)));
        wire.pending_fence=Some((1,start-std::time::Duration::from_secs(5)));
        assert!(wire.complete_fence(1,1,||panic!("expired refresh")).is_err());
        wire.pending_fence=None;wire.fence_number=u32::MAX;
        assert!(wire.begin_fence(start).is_err());
        assert!(!wire.fence_pending());
    }

    fn description(message: Message) -> Description {
        let Message::Binary(bytes) = message else {panic!("binary expected")};
        let value = Envelope::decode(&bytes).unwrap();
        assert_eq!(value.data,b"picture");
        value.description
    }

    fn sdk(disposable:bool,parent:Option<i64>)->ReferenceSource {
        ReferenceSource::Sdk(VideoReference {disposable,required_predecessor_pts:parent})
    }

    #[test]
    fn sdk_av1_bootstrap_promotion_keeps_source_and_conservative_wire_chains_separate() {
        let mut wire=StreamV2::default();
        let key=description(wire.video_source(b"picture",true,10,VideoCodec::Av1,sdk(false,None),|_|Ok(true)).unwrap().unwrap());
        let promoted=description(wire.video_source(b"picture",false,20,VideoCodec::Av1,sdk(true,Some(10)),|_|Ok(true)).unwrap().unwrap());
        assert_eq!((key.flags,promoted.flags,promoted.required),(3,1,1));
        assert_eq!(wire.source_required_pts,Some(10));
        wire.decoded(10,|_|Ok(())).unwrap();
        let disposable=description(wire.video_source(b"picture",false,30,VideoCodec::Av1,sdk(true,Some(10)),|_|Ok(true)).unwrap().unwrap());
        assert_eq!((disposable.flags,disposable.required),(0,2));
        let required=description(wire.video_source(b"picture",false,40,VideoCodec::Av1,sdk(false,Some(10)),|_|Ok(true)).unwrap().unwrap());
        assert_eq!((required.flags,required.required),(1,2));assert_eq!(wire.source_required_pts,Some(40));
        let next=description(wire.video_source(b"picture",false,50,VideoCodec::Av1,sdk(true,Some(40)),|_|Ok(true)).unwrap().unwrap());
        assert_eq!((next.flags,next.required),(0,4));
        assert!(wire.discard(br#"{"type":"media_drop","v":2,"media_epoch":1,"messages":["2"]}"#,
            |_|panic!("promoted required frame cannot reach SDK discard")).is_err());
        wire.discard(br#"{"type":"media_drop","v":2,"media_epoch":1,"messages":["3","5"]}"#,
            |pts|{assert_eq!(pts,&[30,50]);Ok(())}).unwrap();
        assert_eq!(wire.discarded_messages,2);
    }

    #[test]
    fn sdk_wrong_parent_cannot_advance_current_stream_or_query_sdk() {
        let mut wire=StreamV2::default();
        wire.video_source(b"picture",true,10,VideoCodec::Av1,sdk(false,None),|_|Ok(true)).unwrap();
        for source in [sdk(true,Some(5)),sdk(true,Some(20)),sdk(false,None)] {
            assert!(wire.video_source(b"picture",false,20,VideoCodec::Av1,source,
                |_|panic!("invalid predecessor queried SDK")).is_err());
            assert_eq!((wire.epoch,wire.message,wire.required,wire.source_required_pts),(1,1,1,Some(10)));
            assert!(matches!(wire.last_admission_rejection,Some("source-parent"|"source-range")));
        }
    }

    #[test]
    fn refreshed_stream_rejects_old_source_parent_after_a_new_owned_key() {
        let mut wire=StreamV2::default();
        wire.video_source(b"picture",true,10,VideoCodec::Av1,sdk(false,None),|_|Ok(true)).unwrap();
        wire.decoded(10,|_|Ok(())).unwrap();wire.refreshed();
        assert_eq!(wire.source_required_pts,None);
        assert!(wire.video_source(b"picture",true,20,VideoCodec::Av1,sdk(false,None),|_|Ok(false)).unwrap().is_none());
        assert_eq!((wire.epoch,wire.message,wire.source_required_pts),(1,1,None));
        wire.video_source(b"picture",true,30,VideoCodec::Av1,sdk(false,None),|_|Ok(true)).unwrap();
        wire.decoded(30,|_|Ok(())).unwrap();
        assert!(wire.video_source(b"picture",false,40,VideoCodec::Av1,sdk(true,Some(10)),
            |_|panic!("old generation queried SDK")).is_err());
        assert_eq!((wire.epoch,wire.message,wire.source_required_pts),(2,2,Some(30)));
        let next=description(wire.video_source(b"picture",false,50,VideoCodec::Av1,sdk(true,Some(30)),|_|Ok(true)).unwrap().unwrap());
        assert_eq!((next.epoch,next.flags,next.required),(2,0,2));
    }

    #[test]
    fn unknown_metadata_requires_a_new_known_key_to_reenable_sdk_discard() {
        let mut wire=StreamV2::default();
        wire.video_source(b"picture",true,10,VideoCodec::Av1,sdk(false,None),|_|Ok(true)).unwrap();
        wire.decoded(10,|_|Ok(())).unwrap();
        wire.video_source(b"picture",false,20,VideoCodec::Av1,ReferenceSource::Unknown,|_|Ok(true)).unwrap();
        let next=description(wire.video_source(b"picture",false,30,VideoCodec::Av1,sdk(true,Some(10)),|_|Ok(true)).unwrap().unwrap());
        assert_eq!(next.flags,1);assert_eq!(wire.source_required_pts,None);
        wire.video_source(b"picture",true,40,VideoCodec::Av1,sdk(false,None),|_|Ok(true)).unwrap();
        wire.decoded(40,|_|Ok(())).unwrap();
        let next=description(wire.video_source(b"picture",false,50,VideoCodec::Av1,sdk(true,Some(40)),|_|Ok(true)).unwrap().unwrap());
        assert_eq!(next.flags,0);
    }

    #[test]
    fn unowned_unknown_picture_does_not_destroy_the_current_sdk_chain() {
        let mut wire=StreamV2::default();
        wire.video_source(b"picture",true,10,VideoCodec::Av1,sdk(false,None),|_|Ok(true)).unwrap();
        wire.decoded(10,|_|Ok(())).unwrap();
        assert!(wire.video_source(b"picture",false,20,VideoCodec::Av1,ReferenceSource::Unknown,|_|Ok(false)).unwrap().is_none());
        assert_eq!(wire.source_required_pts,Some(10));
        let next=description(wire.video_source(b"picture",false,30,VideoCodec::Av1,sdk(true,Some(10)),|_|Ok(true)).unwrap().unwrap());
        assert_eq!((next.message,next.flags),(2,0));
    }

    #[test]
    fn host_frame_owner_to_wire_ledger_to_sdk_discard_never_forges_decode_ack() {
        use super::super::media_discard_v2::sdk_window::Window;
        use crate::desk::video_reference::FrameReferences;
        use std::sync::Arc;
        let mut sdk_window=Window::default();let references=FrameReferences::default();
        let mut wire=StreamV2::default();let now=std::time::Instant::now();
        let mut owners=Vec::new();
        for (pts,key,disposable,parent) in [(10,true,false,None),(20,false,false,Some(10)),
            (30,false,true,Some(20)),(40,false,false,Some(20))] {
            let frame=Arc::new(b"picture".to_vec());
            sdk_window.admit(pts,now,frame.len()).unwrap();sdk_window.fetched(pts);
            assert!(references.record(&frame,pts,key,Some(VideoReference {disposable,required_predecessor_pts:parent})));
            let source=ReferenceSource::Sdk(references.get(&frame,pts).unwrap());
            let d=description(wire.video_source(&frame,key,pts,VideoCodec::Av1,source,
                |pts|Ok(sdk_window.is_fetched(pts))).unwrap().unwrap());
            assert_eq!(d.flags,if key {3}else if disposable {0}else{1});
            if key {wire.decoded_v2(pts,|pts|Ok(sdk_window.ack(pts).is_some())).unwrap();}
            owners.push(frame);
        }
        assert_eq!(sdk_window.usage().0,3);assert_eq!(wire.decoded_acks,1);
        assert!(wire.discard(br#"{"type":"media_drop","v":2,"media_epoch":1,"messages":["2"]}"#,
            |_|panic!("required message reached SDK discard")).is_err());
        wire.discard(br#"{"type":"media_drop","v":2,"media_epoch":1,"messages":["3"]}"#,
            |pts|{assert_eq!(pts,&[30]);assert!(sdk_window.discard_batch_fetched(pts).is_some());Ok(())}).unwrap();
        assert_eq!(sdk_window.usage().0,2);assert_eq!(wire.decoded_acks,1);
        assert!(!sdk_window.is_fetched(30));assert!(sdk_window.ack(30).is_none());
        assert!(sdk_window.is_fetched(20)&&sdk_window.is_fetched(40));
        wire.decoded_v2(40,|pts|Ok(sdk_window.ack(pts).is_some())).unwrap();
        assert_eq!(sdk_window.usage().0,0);assert_eq!(wire.decoded_acks,2);
        assert_eq!(owners.len(),4);
    }

    #[test]
    fn bootstrap_requires_actual_decoded_ack_before_disposable_class() {
        let mut wire = StreamV2::default();
        let first = description(wire.video(b"picture",true,10,false,|_|Ok(true)).unwrap().unwrap());
        let next = description(wire.video(b"picture",false,20,true,|_|Ok(true)).unwrap().unwrap());
        assert_eq!((first.flags,first.message,first.required),(3,1,0));
        assert_eq!((next.flags,next.message,next.required),(1,2,1));
        assert!(wire.decoded(10,|_|anyhow::bail!("SDK refused")).is_err());
        assert_eq!(wire.last_rejection,Some("ack-sdk"));
        assert_eq!(wire.decoded_acks,0);
        let next = description(wire.video(b"picture",false,30,true,|_|Ok(true)).unwrap().unwrap());
        assert_eq!(next.flags,1);
        wire.decoded(10,|_|Ok(())).unwrap();
        let next = description(wire.video(b"picture",false,40,true,|_|Ok(true)).unwrap().unwrap());
        assert_eq!((next.flags,next.message,next.required),(0,4,3));
        let required = description(wire.video(b"picture",false,50,false,|_|Ok(true)).unwrap().unwrap());
        assert_eq!((required.flags,required.required),(1,3));
        let next = description(wire.video(b"picture",false,60,true,|_|Ok(true)).unwrap().unwrap());
        assert_eq!(next.required,5);
        assert!(wire.decoded(10,|_|panic!("settled ACK reached SDK")).is_err());
        assert_eq!(wire.last_rejection,Some("ack-ledger"));
    }

    #[test]
    fn cached_and_invalid_pictures_cannot_advance_identity() {
        let mut wire = StreamV2::default();
        assert!(wire.video(b"picture",true,10,false,|_|Ok(false)).unwrap().is_none());
        assert!(wire.video(b"",true,10,false,|_|panic!("invalid payload query")).is_err());
        assert!(wire.video(b"picture",true,10,false,|_|anyhow::bail!("replaced worker")).is_err());
        let first = description(wire.video(b"picture",true,10,false,|_|Ok(true)).unwrap().unwrap());
        assert_eq!((first.epoch,first.message),(1,1));
        assert!(wire.video(b"picture",true,10,false,|_|panic!("duplicate query")).unwrap().is_none());
        let next = description(wire.video(b"picture",true,20,false,|_|Ok(true)).unwrap().unwrap());
        assert_eq!((next.epoch,next.message,next.required),(2,2,0));
    }

    #[test]
    fn codec_changes_need_owned_keys_and_other_codecs_never_expire() {
        let mut wire=StreamV2::default();
        let first=description(wire.video_codec(b"picture",true,10,true,VideoCodec::Hevc,|_|Ok(true)).unwrap().unwrap());
        assert_eq!((first.epoch,first.flags),(1,3));
        wire.decoded(10,|_|Ok(())).unwrap();
        let required=description(wire.video_codec(b"picture",false,11,true,VideoCodec::Hevc,|_|Ok(true)).unwrap().unwrap());
        assert_eq!(required.flags,1);
        assert!(wire.video_codec(b"picture",false,12,true,VideoCodec::Av1,|_|panic!("invalid transition queried ownership")).is_err());
        assert_eq!((wire.epoch,wire.message),(1,2));
        assert!(wire.video_codec(b"picture",true,12,false,VideoCodec::Av1,|_|Ok(false)).unwrap().is_none());
        assert_eq!(wire.codec,Some(VideoCodec::Hevc));
        let next=description(wire.video_codec(b"picture",true,13,false,VideoCodec::Av1,|_|Ok(true)).unwrap().unwrap());
        assert_eq!((next.epoch,next.flags),(2,3));
        assert!(!wire.ledger.epoch_decoded());
        let required=description(wire.video_codec(b"picture",false,14,true,VideoCodec::Av1,|_|Ok(true)).unwrap().unwrap());
        assert_eq!(required.flags,1);
    }

    #[test]
    fn retired_ack_does_not_count_as_decoder_output_or_enable_disposable_bootstrap() {
        let mut wire=StreamV2::default();
        wire.video(b"picture",true,10,false,|_|Ok(true)).unwrap();
        wire.decoded(10,|_|Ok(())).unwrap();
        wire.video(b"picture",false,20,false,|_|Ok(true)).unwrap();
        wire.refreshed();
        wire.decoded(20,|_|panic!("retired ACK reached SDK")).unwrap();
        assert_eq!((wire.decoded_acks,wire.retired_acks),(1,1));
        wire.video(b"picture",true,30,false,|_|Ok(true)).unwrap();
        let bootstrap=description(wire.video(b"picture",false,40,true,|_|Ok(true)).unwrap().unwrap());
        assert_eq!(bootstrap.flags,1);
        wire.decoded(30,|_|Ok(())).unwrap();
        let ready=description(wire.video(b"picture",false,50,true,|_|Ok(true)).unwrap().unwrap());
        assert_eq!(ready.flags,0);
        assert_eq!((wire.decoded_acks,wire.retired_acks),(2,1));
        assert!(wire.decoded(20,|_|panic!("retired ACK replay reached SDK")).is_err());
    }

    #[test]
    fn receipt_is_bound_to_this_stream_and_releases_only_proved_disposable_pts() {
        let mut wire = StreamV2::default();
        wire.video(b"picture",true,10,false,|_|Ok(true)).unwrap();
        wire.decoded(10,|_|Ok(())).unwrap();
        wire.video(b"picture",false,20,true,|_|Ok(true)).unwrap();
        wire.video(b"picture",false,30,false,|_|Ok(true)).unwrap();
        let invalid = br#"{"type":"media_drop","v":2,"media_epoch":1,"messages":["2","3"]}"#;
        assert!(wire.discard(b"invalid",|_|panic!("malformed receipt reached SDK")).is_err());
        assert_eq!(wire.last_discard_rejection,Some("parse"));
        assert!(wire.discard(invalid,|_|panic!("mixed reference batch")).is_err());
        assert_eq!(wire.last_discard_rejection,Some("ledger"));
        assert_eq!(wire.last_discard_detail,Some("required"));
        let receipt = br#"{"type":"media_drop","v":2,"media_epoch":1,"messages":["2"]}"#;
        assert!(StreamV2::default().discard(receipt,|_|panic!("other stream")).is_err());
        assert!(wire.discard(receipt,|_|anyhow::bail!("SDK refused")).is_err());
        assert_eq!(wire.last_discard_rejection,Some("sdk"));
        assert_eq!(wire.last_discard_detail,Some("sdk"));
        assert_eq!(wire.discarded_messages,0);
        wire.discard(receipt,|pts|{assert_eq!(pts,&[20]);Ok(())}).unwrap();
        assert_eq!((wire.admitted_required,wire.admitted_disposable,wire.discarded_messages),(2,1,1));
        assert!(wire.discard(receipt,|_|panic!("replay")).is_err());
        assert_eq!(wire.last_discard_detail,Some("not-pending"));
        assert_eq!(wire.last_discard_rejection,Some("ledger"));
        assert_eq!(wire.discarded_messages,1);
        wire.decoded(30,|pts|{assert_eq!(pts,30);Ok(())}).unwrap();
    }

    #[test]
    fn reliable_controls_and_reset_do_not_consume_media_ids() {
        let mut wire = StreamV2::default();
        let Message::Binary(bytes) = wire.reliable(b"control").unwrap() else {panic!()};
        let c = Envelope::decode(&bytes).unwrap();
        assert_eq!((c.description.flags,c.created_at_ms,c.data),(4,0,&b"control"[..]));
        wire.reset().unwrap();
        assert_eq!(description(wire.video(b"picture",true,10,false,|_|Ok(true)).unwrap().unwrap()).message,1);
    }
}
