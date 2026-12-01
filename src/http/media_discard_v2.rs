//! Host-only v2 receipt ledger. One instance belongs to one authenticated WS.
//!
//! Never populate this from a client description: the host must classify the
//! original encoded picture and observe the actual SDK fetch first. This module
//! is reachable only from explicitly negotiated v2 streams, never v1 controls.
use crate::media_wire_v2::{decimal, Description, DropReceipt, Sender};
use anyhow::{ensure, Result};
use std::collections::VecDeque;

const MAX_PENDING: usize = 64;

// Exercise the actual SDK window without linking the capture/encoder DLL.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../desk-engine/src/video_window.rs"]
pub(super) mod sdk_window;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SourceClass {
    Required,
    ProvenDisposable,
}

#[derive(Debug, Clone)]
struct Fetched {
    description: Description,
    pts: i64,
    discard_qualified: bool,
}

/// Stream-owned mapping. Neither SID nor PTS comes from a receipt.
#[derive(Default, Debug, Clone)]
pub(super) struct DiscardLedger {
    sender: Sender,
    pending: VecDeque<Fetched>,
    retired_pts: VecDeque<i64>,
    // Diagnostic evidence only. Never consulted by decoded_v2 for acceptance.
    evicted_retired_pts: VecDeque<i64>,
    epoch: u32,
    decoded_epoch: Option<u32>,
    last_pts: Option<i64>,
    highest_decoded_pts: Option<i64>,
    retired_evictions: u64,
    cumulative_drained_extra: u64,
}

impl DiscardLedger {
    pub fn has_unsettled(&self) -> bool { !self.pending.is_empty() || !self.retired_pts.is_empty() }
    pub fn has_pending_decodes(&self) -> bool { !self.pending.is_empty() }

    /// Only after an explicitly negotiated, exact ordered client fence and a
    /// successful SDK refresh. This releases ownership, never decode credit.
    pub fn fenced_refresh(&mut self) {
        self.pending.clear();
        self.retired_pts.clear();
        self.evicted_retired_pts.clear();
        self.decoded_epoch = None;
    }
    fn remember_retired(&mut self, pts: i64) {
        if self.retired_pts.len() == MAX_PENDING {
            if let Some(evicted) = self.retired_pts.pop_front() {
                if self.evicted_retired_pts.len() == MAX_PENDING {
                    self.evicted_retired_pts.pop_front();
                }
                self.evicted_retired_pts.push_back(evicted);
            }
            self.retired_evictions=self.retired_evictions.saturating_add(1);
        }
        self.retired_pts.push_back(pts);
    }

    /// Called only after a successful SDK refresh has cleared old credits.
    /// Retain bounded proof for a single genuine late ACK, never SDK credit.
    pub fn refreshed(&mut self) {
        for entry in std::mem::take(&mut self.pending) { self.remember_retired(entry.pts); }
        self.decoded_epoch = None;
    }
    pub fn epoch_decoded(&self) -> bool { self.epoch != 0 && self.decoded_epoch == Some(self.epoch) }
    pub fn ack_relation(&self,pts:i64)->&'static str {
        if self.pending.iter().any(|entry|entry.pts==pts) {"pending"}
        else if self.retired_pts.contains(&pts) {"retired"}
        else if self.evicted_retired_pts.contains(&pts) {"evicted-retired"}
        else if self.highest_decoded_pts==Some(pts) {"duplicate-decoded"}
        else if self.highest_decoded_pts.is_some_and(|highest|pts<highest) {"before-decoded"}
        else {"unmapped"}
    }
    pub fn ack_counters(&self)->(usize,usize,u64,u64) {
        (self.pending.len(),self.retired_pts.len(),self.retired_evictions,self.cumulative_drained_extra)
    }
    /// Admission for runtime wiring: a cached poll result without current SDK
    /// ownership is skipped without consuming an ID/epoch. This snapshot does not
    /// replace the atomic SDK revalidation in discard/decoded operations.
    pub fn fetched_if_owned(
        &mut self,
        description: Description,
        pts: i64,
        class: SourceClass,
        mut owned: impl FnMut(i64) -> Result<bool>,
    ) -> Result<bool> {
        if !owned(pts)? { return Ok(false); }
        // Refresh can retire SDK credits while this WS still has their mappings.
        // Keep genuinely owned older pictures so in-flight ACKs remain valid.
        // Stage the sweep: a failed query/admission must not mutate the ledger.
        let mut next = self.clone();
        if description.flags == 3 {
            let mut retained = VecDeque::new();
            for entry in std::mem::take(&mut next.pending) {
                if owned(entry.pts)? { retained.push_back(entry); }
                else { next.remember_retired(entry.pts); }
            }
            next.pending = retained;
        }
        next.fetched(description,pts,class)?;
        *self = next;
        Ok(true)
    }
    /// Record only after a real SDK fetch, with host-owned classification.
    /// Admission failure leaves sequence state and the ledger unchanged.
    fn fetched(
        &mut self,
        description: Description,
        pts: i64,
        class: SourceClass,
    ) -> Result<()> {
        ensure!(self.pending.len() < MAX_PENDING, "v2 ledger budget");
        ensure!(
            pts >= 0 && self.last_pts.is_none_or(|last| pts > last),
            "v2 ledger PTS"
        );
        ensure!(
            (description.flags == 0) == (class == SourceClass::ProvenDisposable),
            "v2 source class"
        );
        self.sender.accept(description)?;
        self.epoch = description.epoch;
        self.last_pts = Some(pts);
        let discard_qualified=description.flags==0 && self.decoded_epoch==Some(description.epoch);
        self.pending.push_back(Fetched { description, pts, discard_qualified });
        Ok(())
    }

    /// Validate the whole receipt before invoking the atomic SDK operation.
    /// Failed SDK operations leave all mappings available for retry. The caller
    /// must serialize this operation with decoded ACKs on the same stream.
    pub fn discard(
        &mut self,
        receipt: &DropReceipt,
        release: impl FnOnce(&[i64]) -> Result<()>,
    ) -> Result<()> {
        ensure!(receipt.media_epoch == self.epoch, "v2 receipt epoch");

        // Recheck public fields: callers cannot bypass syntax invariants by
        // mutating a previously decoded receipt.
        ensure!(
            !receipt.messages.is_empty() && receipt.messages.len() <= 16,
            "v2 receipt count"
        );
        let mut ids = Vec::with_capacity(receipt.messages.len());
        let mut pts = Vec::with_capacity(receipt.messages.len());
        let mut previous = 0;
        for text in &receipt.messages {
            let id = decimal(text, false)?;
            ensure!(id > previous, "v2 receipt order");
            let entry = self
                .pending
                .iter()
                .find(|entry| {
                    entry.description.epoch == receipt.media_epoch
                        && entry.description.message == id
                })
                .ok_or_else(|| anyhow::anyhow!("v2 receipt not fetched or settled"))?;
            ensure!(entry.description.flags == 0, "v2 receipt required picture");
            // Immutable qualification survives a later SDK reset. The SDK still
            // revalidates current ownership or an exact one-use retired proof.
            ensure!(entry.discard_qualified,"v2 receipt before decoded epoch start");
            ids.push(id);
            pts.push(entry.pts);
            previous = id;
        }
        release(&pts)?;
        self.pending
            .retain(|entry| !ids.contains(&entry.description.message));
        Ok(())
    }

    /// Mirror a successful genuine decoded ACK. Exact PTS membership is checked
    /// before the SDK call; a previously discarded/settled PTS cannot ACK anew.
    /// `false` consumes one host-proved retired ACK without invoking the SDK,
    /// changing decoded epoch, or producing latency/QoS samples.
    #[cfg(test)]
    pub fn decoded(&mut self, pts: i64, ack: impl FnOnce(i64) -> Result<()>) -> Result<bool> {
        self.decoded_v2(pts,|pts|{ack(pts)?;Ok(true)})
    }

    pub fn decoded_v2(&mut self, pts: i64, ack: impl FnOnce(i64) -> Result<bool>) -> Result<bool> {
        if let Some(index) = self.retired_pts.iter().position(|retired| *retired == pts) {
            self.retired_pts.remove(index);
            return Ok(false);
        }
        let index = self
            .pending
            .iter()
            .position(|entry| entry.pts == pts)
            .ok_or_else(|| anyhow::anyhow!("v2 ACK not fetched or settled"))?;
        if !ack(pts)? {
            let entry=self.pending.remove(index).unwrap();
            if entry.description.epoch==self.epoch { self.decoded_epoch=None; }
            return Ok(false);
        }
        self.decoded_epoch = Some(self.pending[index].description.epoch);
        for entry in &mut self.pending {
            if entry.description.epoch==self.decoded_epoch.unwrap() && entry.description.flags==0 {
                entry.discard_qualified=true;
            }
        }
        self.highest_decoded_pts=Some(self.highest_decoded_pts.map_or(pts,|previous|previous.max(pts)));
        self.cumulative_drained_extra=self.cumulative_drained_extra.saturating_add(index as u64);
        self.pending.drain(..=index);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_retired_discard_settles_once_without_touching_new_window() {
        let mut ledger=DiscardLedger::default();
        let mut window=sdk_window::Window::default();let now=std::time::Instant::now();
        window.admit(10,now,100).unwrap();window.fetched(10);
        ledger.fetched(description(1,0,3),10,SourceClass::Required).unwrap();
        ledger.decoded_v2(10,|pts|{window.ack(pts).unwrap();Ok(true)}).unwrap();
        for (id,pts,flags) in [(2,20,0),(3,30,1)] {
            window.admit(pts,now,200).unwrap();window.fetched(pts);
            ledger.fetched(description(id,1,flags),pts,
                if flags==0 {SourceClass::ProvenDisposable}else{SourceClass::Required}).unwrap();
        }
        // SDK has reset; Host has not yet fetched the new independently decodable picture.
        window.clear();window.admit(40,now,400).unwrap();window.fetched(40);
        assert!(!ledger.decoded_v2(30,|pts|{assert!(window.take_retired(pts));Ok(false)}).unwrap());
        assert!(!ledger.epoch_decoded());let before=window.usage();
        ledger.discard(&receipt(1,&["2"]),|pts|{
            let settled=window.settle_discard_batch(pts).ok_or_else(||anyhow::anyhow!("stale SDK settlement rejected"))?;
            assert_eq!(settled.bytes,0);assert!(!settled.release_sdk);Ok(())
        }).expect("proved disposable receipt must consume old proof, never new credit");
        assert_eq!(window.usage(),before);assert!(window.is_fetched(40));
        assert!(!ledger.epoch_decoded());
        assert!(window.discard_batch_fetched(&[40]).is_none(),"new bootstrap still requires real decode");
        assert!(ledger.discard(&receipt(1,&["2"]),|_|panic!("replayed receipt reached SDK")).is_err());
        assert!(!window.take_retired(20),"receipt consumed the one-use reset proof");
    }

    #[test]
    fn external_sdk_reset_ack_is_not_new_decode_or_replay_credit() {
        let mut ledger=DiscardLedger::default();
        ledger.fetched(description(1,0,3),10,SourceClass::Required).unwrap();
        assert!(!ledger.decoded_v2(10,|_|Ok(false)).unwrap());
        assert!(!ledger.epoch_decoded());
        assert!(ledger.decoded_v2(10,|_|panic!("retired replay")).is_err());
        ledger.fetched(description(2,1,1),20,SourceClass::Required).unwrap();
        assert!(ledger.decoded_v2(20,|_|anyhow::bail!("SDK failure")).is_err());
        assert!(ledger.decoded_v2(20,|_|Ok(true)).unwrap());
        assert!(ledger.epoch_decoded());
        ledger.fetched(description(3,2,1),30,SourceClass::Required).unwrap();
        ledger.fetched(Description{epoch:2,message:4,required:0,flags:3},40,SourceClass::Required).unwrap();
        // Real decoders may ACK the older epoch before acknowledging its new key.
        assert!(!ledger.decoded_v2(30,|_|Ok(false)).unwrap());
        assert!(!ledger.epoch_decoded());
        assert!(ledger.decoded_v2(40,|_|Ok(true)).unwrap());
        assert!(ledger.epoch_decoded());
    }

    #[test]
    fn sdk_refresh_late_acks_never_touch_new_window_or_unlock_its_epoch() {
        let mut ledger = DiscardLedger::default();
        let mut window = sdk_window::Window::default();
        let now = std::time::Instant::now();
        for id in 1..=4 {
            let pts = id * 10;
            window.admit(pts,now,id as usize * 100).unwrap();window.fetched(pts);
            ledger.fetched(description(id as u64,(id-1) as u64,if id==1 {3}else{1}),pts,SourceClass::Required).unwrap();
        }
        assert!(ledger.decoded(10,|pts|{window.ack(pts).unwrap();Ok(())}).unwrap());
        window.clear();
        ledger.refreshed();
        assert!(!ledger.decoded(20,|_|panic!("expired ACK reached SDK before key")).unwrap());
        assert!(!ledger.epoch_decoded());
        window.admit(50,now,500).unwrap();window.fetched(50);
        ledger.fetched(Description{epoch:2,message:5,required:0,flags:3},50,SourceClass::Required).unwrap();
        assert!(!ledger.decoded(30,|_|panic!("old ACK unlocked new epoch")).unwrap());
        assert!(!ledger.epoch_decoded());
        assert!(ledger.decoded(50,|pts|{
            let ack=window.ack(pts).unwrap();assert_eq!((ack.frames,ack.bytes),(1,500));Ok(())
        }).unwrap());
        assert!(ledger.epoch_decoded());
        assert!(!ledger.decoded(40,|_|panic!("old ACK reached new SDK window")).unwrap());
        assert!(ledger.epoch_decoded());
        assert!(ledger.decoded(20,|_|panic!("retired replay")).is_err());
        assert!(ledger.decoded(999,|_|panic!("forged ACK")).is_err());
        assert!(ledger.decoded(10,|_|panic!("already decoded replay")).is_err());
    }

    #[test]
    fn retired_history_is_bounded_and_does_not_keep_replay_credit() {
        let mut ledger = DiscardLedger::default();
        for epoch in 1..=2 {
            for offset in 1..=64 {
                let id=(epoch as u64-1)*64+offset;
                ledger.fetched(Description{epoch,message:id,required:if offset==1 {0}else{id-1},
                    flags:if offset==1 {3}else{1}},id as i64,SourceClass::Required).unwrap();
            }
            ledger.refreshed();
            assert_eq!(ledger.retired_pts.len(),64);
            assert!(ledger.pending.is_empty());
        }
        assert!(ledger.decoded(64,|_|panic!("evicted history")).is_err());
        assert!(!ledger.decoded(65,|_|panic!("retired ACK")).unwrap());
        assert!(ledger.decoded(65,|_|panic!("retired ACK replay")).is_err());
        assert!(!ledger.epoch_decoded());
    }

    #[test]
    fn evicted_diagnostic_proof_is_exact_bounded_and_never_accepts_ack() {
        let mut ledger = DiscardLedger::default();
        for epoch in 1..=3 {
            for offset in 1..=64 {
                let id = (epoch as u64 - 1) * 64 + offset;
                ledger.fetched(Description {epoch, message:id,
                    required:if offset == 1 {0} else {id - 1},
                    flags:if offset == 1 {3} else {1}},
                    id as i64 * 10, SourceClass::Required).unwrap();
            }
            ledger.refreshed();
        }
        assert_eq!(ledger.evicted_retired_pts.len(), MAX_PENDING);
        assert_eq!(ledger.ack_relation(640), "unmapped");
        assert_eq!(ledger.ack_relation(650), "evicted-retired");
        assert_eq!(ledger.ack_relation(651), "unmapped");
        assert_eq!(ledger.ack_relation(1290), "retired");
        assert!(ledger.decoded_v2(650, |_| panic!("diagnostic proof granted credit")).is_err());
        assert!(!ledger.epoch_decoded());
        assert!(!ledger.decoded_v2(1290, |_| panic!("retired ACK reached SDK")).unwrap());
        assert!(ledger.decoded_v2(1290, |_| panic!("retired replay")).is_err());
    }

    #[test]
    fn refresh_reclaims_expired_mapping_budget_without_acknowledging_new_epoch() {
        let mut ledger = DiscardLedger::default();
        for id in 1..=64 {
            ledger.fetched(description(id, id - 1,
                if id == 1 {3} else {1}), id as i64, SourceClass::Required).unwrap();
        }
        let next = Description {epoch:2,message:65,required:0,flags:3};
        assert!(ledger.fetched_if_owned(next,65,SourceClass::Required,
            |pts| if pts == 32 {anyhow::bail!("worker replaced")} else {Ok(pts == 65)}).is_err());
        assert_eq!(ledger.pending.len(),64);
        assert!(ledger.retired_pts.is_empty(), "failed ownership sweep must not retire active mappings");
        assert!(ledger.fetched_if_owned(next,65,SourceClass::Required,|pts|Ok(pts >= 64)).unwrap());
        assert_eq!(ledger.pending.len(),2);
        assert!(!ledger.decoded(63, |_|panic!("expired ACK reached SDK")).unwrap());
        assert!(ledger.decoded(63, |_|panic!("retired ACK replay reached SDK")).is_err());
        ledger.decoded(64, |_|Ok(())).unwrap();
        assert!(!ledger.epoch_decoded());
        ledger.decoded(65, |_|Ok(())).unwrap();
        assert!(ledger.epoch_decoded());
    }

    #[test]
    fn cached_or_failed_ownership_checks_do_not_admit_or_advance_source() {
        let mut ledger = DiscardLedger::default();
        let d = description(1,0,3);
        assert!(!ledger.fetched_if_owned(d,10,SourceClass::Required,|pts| {
            assert_eq!(pts,10); Ok(false)
        }).unwrap());
        assert!(ledger.fetched_if_owned(d,10,SourceClass::Required,|_| anyhow::bail!("worker replaced")).is_err());
        assert_eq!(ledger.sender,Sender::default());
        assert!(ledger.pending.is_empty());
        assert!(ledger.fetched_if_owned(d,10,SourceClass::Required,|_| Ok(true)).unwrap());
        assert_eq!(ledger.pending.len(),1);
    }

    fn description(message: u64, required: u64, flags: u8) -> Description {
        Description {
            epoch: 1,
            message,
            required,
            flags,
        }
    }
    fn ledger() -> DiscardLedger {
        let mut ledger = DiscardLedger::default();
        for (id, parent, flags, pts) in [(1, 0, 3, 10), (2, 1, 0, 20), (3, 1, 1, 30), (4, 3, 0, 40)]
        {
            ledger
                .fetched(
                    description(id, parent, flags),
                    pts,
                    if flags == 0 {
                        SourceClass::ProvenDisposable
                    } else {
                        SourceClass::Required
                    },
                )
                .unwrap();
        }
        ledger.decoded(10, |_| Ok(())).unwrap();
        ledger
    }
    fn receipt(epoch: u32, ids: &[&str]) -> DropReceipt {
        DropReceipt::decode(
            serde_json::json!({"type":"media_drop","v":2,
            "media_epoch":epoch,"messages":ids})
            .to_string()
            .as_bytes(),
        )
        .unwrap()
    }
    #[test]
    fn receipt_resolves_only_source_owned_pts_and_cannot_release_twice() {
        let mut ledger = ledger();
        ledger
            .discard(&receipt(1, &["2", "4"]), |pts| {
                assert_eq!(pts, &[20, 40]);
                Ok(())
            })
            .unwrap();
        assert!(ledger
            .discard(&receipt(1, &["2"]), |_| panic!("replay release"))
            .is_err());
        assert_eq!(
            ledger.pending.iter().map(|e| e.pts).collect::<Vec<_>>(),
            [30]
        );
        ledger
            .decoded(30, |pts| {
                assert_eq!(pts, 30);
                Ok(())
            })
            .unwrap();
        assert!(ledger.pending.is_empty());
    }
    #[test]
    fn forged_required_future_unfetched_and_stale_batches_never_invoke_sdk() {
        for r in [
            receipt(1, &["2", "3"]),
            receipt(1, &["2", "5"]),
            receipt(2, &["2"]),
        ] {
            let mut ledger = ledger();
            assert!(ledger.discard(&r, |_| panic!("invalid release")).is_err());
            assert_eq!(ledger.pending.len(), 3);
        }
        let mut other_stream = DiscardLedger::default();
        assert!(other_stream
            .discard(&receipt(1, &["2"]), |_| panic!("cross stream"))
            .is_err());
    }
    #[test]
    fn sdk_failure_preserves_the_entire_batch_and_ack_mapping() {
        let mut ledger = ledger();
        assert!(ledger
            .discard(&receipt(1, &["2", "4"]), |_| anyhow::bail!("SDK refused"))
            .is_err());
        assert_eq!(ledger.pending.len(), 3);
        assert!(ledger
            .decoded(30, |_| anyhow::bail!("SDK refused"))
            .is_err());
        assert_eq!(ledger.pending.len(), 3);
        ledger
            .discard(&receipt(1, &["2", "4"]), |_| Ok(()))
            .unwrap();
    }
    #[test]
    fn decoded_prefix_and_new_epoch_cannot_reopen_old_credits() {
        let mut ledger = ledger();
        ledger.decoded(30, |_| Ok(())).unwrap();
        assert!(ledger
            .discard(&receipt(1, &["2"]), |_| panic!("settled release"))
            .is_err());
        assert!(ledger.decoded(20, |_| panic!("old ACK")).is_err());
        ledger
            .fetched(
                Description {
                    epoch: 2,
                    message: 5,
                    required: 0,
                    flags: 3,
                },
                50,
                SourceClass::Required,
            )
            .unwrap();
        assert!(ledger
            .discard(&receipt(1, &["4"]), |_| panic!("stale epoch"))
            .is_err());
        assert!(ledger
            .discard(&receipt(2, &["4"]), |_| panic!("wrong epoch entry"))
            .is_err());
    }
    #[test]
    fn rejected_source_admission_is_atomic_and_bounded() {
        let mut ledger = ledger();
        assert!(ledger
            .fetched(description(5, 3, 0), 50, SourceClass::Required)
            .is_err());
        assert!(ledger
            .fetched(description(5, 3, 0), 40, SourceClass::ProvenDisposable)
            .is_err());
        ledger
            .fetched(description(5, 3, 0), 50, SourceClass::ProvenDisposable)
            .unwrap();
        for id in 6..=65 {
            ledger
                .fetched(
                    description(id, 3, 0),
                    id as i64 * 10,
                    SourceClass::ProvenDisposable,
                )
                .unwrap();
        }
        assert!(ledger
            .fetched(description(66, 3, 0), 660, SourceClass::ProvenDisposable)
            .is_err());
        ledger.decoded(30, |_| Ok(())).unwrap();
        ledger
            .fetched(description(66, 3, 0), 660, SourceClass::ProvenDisposable)
            .unwrap();
    }

    #[test]
    fn each_epoch_requires_real_decoded_start_before_discard() {
        let mut ledger = DiscardLedger::default();
        ledger
            .fetched(description(1, 0, 3), 10, SourceClass::Required)
            .unwrap();
        ledger
            .fetched(description(2, 1, 0), 20, SourceClass::ProvenDisposable)
            .unwrap();
        assert!(ledger
            .discard(&receipt(1, &["2"]), |_| panic!("bootstrap release"))
            .is_err());
        assert!(ledger
            .decoded(10, |_| anyhow::bail!("decode not accepted"))
            .is_err());
        assert!(ledger
            .discard(&receipt(1, &["2"]), |_| panic!("false bootstrap"))
            .is_err());
        ledger.decoded(10, |_| Ok(())).unwrap();
        ledger.discard(&receipt(1, &["2"]), |_| Ok(())).unwrap();
        ledger
            .fetched(
                Description {
                    epoch: 2,
                    message: 3,
                    required: 0,
                    flags: 3,
                },
                30,
                SourceClass::Required,
            )
            .unwrap();
        ledger
            .fetched(
                Description {
                    epoch: 2,
                    message: 4,
                    required: 3,
                    flags: 0,
                },
                40,
                SourceClass::ProvenDisposable,
            )
            .unwrap();
        assert!(ledger
            .discard(&receipt(2, &["4"]), |_| panic!("new epoch bootstrap"))
            .is_err());
        ledger.decoded(30, |_| Ok(())).unwrap();
        ledger.discard(&receipt(2, &["4"]), |_| Ok(())).unwrap();
    }

    #[test]
    fn actual_sdk_window_discards_do_not_inflate_later_decoded_ack() {
        let mut ledger = DiscardLedger::default();
        let mut window = sdk_window::Window::default();
        let now = std::time::Instant::now();
        for (id, parent, flags) in [(1, 0, 3), (2, 1, 0), (3, 1, 1), (4, 3, 0)] {
            let pts = id as i64 * 10;
            window.admit(pts, now, id as usize * 100).unwrap();
            window.fetched(pts);
            ledger
                .fetched(
                    description(id, parent, flags),
                    pts,
                    if flags == 0 {
                        SourceClass::ProvenDisposable
                    } else {
                        SourceClass::Required
                    },
                )
                .unwrap();
        }
        ledger
            .decoded(10, |pts| {
                let ack = window.ack(pts).unwrap();
                assert_eq!((ack.frames, ack.bytes), (1, 100));
                Ok(())
            })
            .unwrap();
        let before = window.usage();
        assert!(ledger
            .discard(&receipt(1, &["2", "3"]), |_| panic!("reference credit"))
            .is_err());
        assert_eq!(window.usage(), before);
        ledger
            .discard(&receipt(1, &["2", "4"]), |pts| {
                let discard = window.discard_batch_fetched(pts).unwrap();
                assert_eq!(discard.bytes, 600);
                Ok(())
            })
            .unwrap();
        ledger
            .decoded(30, |pts| {
                let ack = window.ack(pts).unwrap();
                assert_eq!((ack.frames, ack.bytes), (1, 300));
                Ok(())
            })
            .unwrap();
        assert_eq!(window.usage().0, 0);
        assert_eq!(window.usage().1, 0);
    }
}
