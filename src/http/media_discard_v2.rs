//! Host-only v2 receipt ledger. One instance belongs to one authenticated WS.
//!
//! Never populate this from a client description: the host must classify the
//! original encoded picture and observe the actual SDK fetch first. This module
//! is not wired into the v1 stream or advertised as a runtime capability.
use crate::media_wire_v2::{decimal, Description, DropReceipt, Sender};
use anyhow::{ensure, Result};
use std::collections::VecDeque;

const MAX_PENDING: usize = 64;

// Exercise the actual SDK window without linking the capture/encoder DLL.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../desk-engine/src/video_window.rs"]
mod sdk_window;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SourceClass {
    Required,
    ProvenDisposable,
}

#[derive(Debug)]
struct Fetched {
    description: Description,
    pts: i64,
}

/// Non-cloneable stream-owned mapping. Neither SID nor PTS comes from a receipt.
#[derive(Default, Debug)]
pub(super) struct DiscardLedger {
    sender: Sender,
    pending: VecDeque<Fetched>,
    epoch: u32,
    decoded_epoch: Option<u32>,
    last_pts: Option<i64>,
}

impl DiscardLedger {
    /// Admission for runtime wiring: a cached poll result without current SDK
    /// ownership is skipped without consuming an ID/epoch. This snapshot does not
    /// replace the atomic SDK revalidation in discard/decoded operations.
    pub fn fetched_if_owned(
        &mut self,
        description: Description,
        pts: i64,
        class: SourceClass,
        owned: impl FnOnce(i64) -> Result<bool>,
    ) -> Result<bool> {
        if !owned(pts)? { return Ok(false); }
        self.fetched(description,pts,class)?;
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
        self.pending.push_back(Fetched { description, pts });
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
        ensure!(
            self.decoded_epoch == Some(self.epoch),
            "v2 receipt before decoded epoch start"
        );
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
    pub fn decoded(&mut self, pts: i64, ack: impl FnOnce(i64) -> Result<()>) -> Result<()> {
        let index = self
            .pending
            .iter()
            .position(|entry| entry.pts == pts)
            .ok_or_else(|| anyhow::anyhow!("v2 ACK not fetched or settled"))?;
        ack(pts)?;
        self.decoded_epoch = Some(self.pending[index].description.epoch);
        self.pending.drain(..=index);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
