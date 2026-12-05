//! Bounded stream exit metadata; no identities, payloads or arbitrary errors.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
#[derive(Clone, Copy)]
pub(super) enum Phase {
    Startup,
    Format,
    Waiting,
    Refresh,
    Receive,
    Discard,
    Control,
    Frame,
    Admission,
    FrameWrite,
    Cursor,
    Audio,
}
impl Phase {
    fn label(self) -> &'static str {
        match self {
            Self::Startup => "startup",
            Self::Format => "format",
            Self::Waiting => "waiting",
            Self::Refresh => "refresh",
            Self::Receive => "receive",
            Self::Discard => "discard",
            Self::Control => "control",
            Self::Frame => "frame",
            Self::Admission => "admission",
            Self::FrameWrite => "frame-write",
            Self::Cursor => "cursor",
            Self::Audio => "audio",
        }
    }
}
#[derive(Clone, Copy)]
pub(super) enum End {
    StartupRefresh,
    FormatEnvelope,
    FormatWrite,
    FenceTimeout,
    Refresh,
    PeerClose,
    PeerEnd,
    Receive,
    PongWrite,
    Discard,
    FutureAck,
    UnexpectedFenceAck,
    PingWrite,
    InvalidControl,
    Control,
    UnexpectedMessage,
    FrameParse,
    FrameShape,
    Admission,
    FrameWriteDeadline,
    FrameWriteTransport,
    FramesClosed,
    CursorEnvelope,
    CursorWrite,
    CursorsClosed,
    AudioEnvelope,
    AudioWrite,
    AudioClosed,
}
impl End {
    fn label(self) -> &'static str {
        match self {
            Self::StartupRefresh => "startup-refresh",
            Self::FormatEnvelope => "format-envelope",
            Self::FormatWrite => "format-write",
            Self::FenceTimeout => "fence-timeout",
            Self::Refresh => "refresh",
            Self::PeerClose => "peer-close",
            Self::PeerEnd => "peer-end",
            Self::Receive => "receive",
            Self::PongWrite => "pong-write",
            Self::Discard => "discard",
            Self::FutureAck => "future-ack",
            Self::UnexpectedFenceAck => "unexpected-fence-ack",
            Self::PingWrite => "ping-write",
            Self::InvalidControl => "invalid-control",
            Self::Control => "control",
            Self::UnexpectedMessage => "unexpected-message",
            Self::FrameParse => "frame-parse",
            Self::FrameShape => "frame-shape",
            Self::Admission => "admission",
            Self::FrameWriteDeadline => "frame-write-deadline",
            Self::FrameWriteTransport => "frame-write-transport",
            Self::FramesClosed => "frames-closed",
            Self::CursorEnvelope => "cursor-envelope",
            Self::CursorWrite => "cursor-write",
            Self::CursorsClosed => "cursors-closed",
            Self::AudioEnvelope => "audio-envelope",
            Self::AudioWrite => "audio-write",
            Self::AudioClosed => "audio-closed",
        }
    }
}
static REPORTS: AtomicUsize = AtomicUsize::new(0);
pub(super) struct Trace {
    ordinal: Option<usize>,
    start: Instant,
    phase: Phase,
    end: Option<End>,
}
impl Trace {
    pub(super) fn new() -> Self {
        let ordinal = if std::env::var(format!("{}_MEDIA_V2_DIAGNOSTICS", env!("PRODUCT_ID").replace('-', "_"))).as_deref() == Ok("1") {
            let n = REPORTS.fetch_add(1, Ordering::Relaxed);
            (n < 128).then_some(n + 1)
        } else {
            None
        };
        Self {
            ordinal,
            start: Instant::now(),
            phase: Phase::Startup,
            end: None,
        }
    }
    pub(super) fn phase(&mut self, phase: Phase) {
        self.phase = phase;
    }
    pub(super) fn finish(&mut self, end: End) {
        self.end = Some(end);
    }
    fn value(&self, panicking: bool) -> serde_json::Value {
        serde_json::json!({"v":1,"stream":self.ordinal,"phase":self.phase.label(),
            "end":self.end.map(End::label).unwrap_or(if panicking {"panic"}else{"future-dropped"}),
            "panicking":panicking,"elapsedMs":self.start.elapsed().as_millis(),
            "atUnixMs":SystemTime::now().duration_since(UNIX_EPOCH).map(|time|time.as_millis()).unwrap_or(0)})
    }
}
impl Drop for Trace {
    fn drop(&mut self) {
        if self.ordinal.is_some() {
            eprintln!("media_v2_exit {}", self.value(std::thread::panicking()));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn actual_future_cancel_panic_and_completed_exit_preserve_distinct_metadata() {
        struct Observed {
            trace: Trace,
            sender: Option<tokio::sync::oneshot::Sender<serde_json::Value>>,
        }
        impl Drop for Observed {
            fn drop(&mut self) {
                if let Some(sender) = self.sender.take() {
                    let _ = sender.send(self.trace.value(std::thread::panicking()));
                }
            }
        }
        for outcome in ["cancel", "complete", "panic"] {
            let (entered, ready) = tokio::sync::oneshot::channel();
            let (sender, observed) = tokio::sync::oneshot::channel();
            let task = tokio::spawn(async move {
                let mut state = Observed {
                    trace: Trace {
                        ordinal: None,
                        start: Instant::now(),
                        phase: Phase::Startup,
                        end: None,
                    },
                    sender: Some(sender),
                };
                state.trace.phase(Phase::FrameWrite);
                entered.send(()).unwrap();
                match outcome {
                    "cancel" => std::future::pending::<()>().await,
                    "panic" => panic!("intentional fixture panic"),
                    _ => state.trace.finish(End::FrameWriteDeadline),
                }
            });
            ready.await.unwrap();
            if outcome == "cancel" {
                task.abort();
            }
            let result = task.await;
            match outcome {
                "cancel" => assert!(result.unwrap_err().is_cancelled()),
                "panic" => assert!(result.unwrap_err().is_panic()),
                _ => result.unwrap(),
            }
            let row = observed.await.unwrap();
            assert_eq!(row["phase"], "frame-write");
            assert_eq!(
                row["end"],
                match outcome {
                    "cancel" => "future-dropped",
                    "panic" => "panic",
                    _ => "frame-write-deadline",
                }
            );
            assert_eq!(row["panicking"], outcome == "panic");
        }
    }
}
