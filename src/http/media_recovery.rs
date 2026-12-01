//! One bounded refresh policy for client errors and host queue loss, on all backends.
use std::time::{Duration, Instant};

const INTERVAL: Duration = Duration::from_millis(250);

#[derive(Default)]
pub(super) struct Recovery {
    last: Option<Instant>,
    queued: bool,
}

impl Recovery {
    pub fn started(now: Instant) -> Self { Self { last: Some(now), queued: false } }
    pub fn pending(&self) -> bool { self.queued }
    pub fn request(&mut self, now: Instant) -> bool {
        self.queued = true;
        self.poll(now)
    }
    pub fn poll(&mut self, now: Instant) -> bool {
        if !self.queued || self.last.is_some_and(|last| now.saturating_duration_since(last) < INTERVAL) {
            return false;
        }
        self.queued = false;
        self.last = Some(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_client_and_host_loss_coalesce_without_losing_retry() {
        let start=Instant::now();let mut recovery=Recovery::default();
        assert!(recovery.request(start));
        // Host lag and decoder errors must share one pending retry.
        for ms in [10,40,100,200] { assert!(!recovery.request(start+Duration::from_millis(ms))); }
        assert!(recovery.pending());
        assert!(!recovery.poll(start+Duration::from_millis(249)));
        assert!(recovery.poll(start+INTERVAL));assert!(!recovery.pending());
        assert!(!recovery.poll(start+INTERVAL*2));
        assert!(recovery.request(start+INTERVAL*2));
    }

    #[test]
    fn startup_refresh_also_counts_and_repeated_lag_cannot_bypass_it() {
        let start=Instant::now();let mut recovery=Recovery::started(start);
        assert!(!recovery.poll(start+INTERVAL));
        assert!(!recovery.request(start+Duration::from_millis(1)));
        for ms in 2..250 { assert!(!recovery.request(start+Duration::from_millis(ms))); }
        assert!(recovery.poll(start+INTERVAL));
        assert!(!recovery.request(start+Duration::from_millis(251)));
        assert!(recovery.pending());
        assert!(recovery.poll(start+INTERVAL*2));
    }
}
