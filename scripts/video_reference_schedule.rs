// Shared-encoder input cadence only. Output classification still requires the
// actual codec metadata; a successful hint is never disposable-frame evidence.
#[derive(Debug, Default)]
pub struct Schedule {
    enabled: bool,
    phase: u8,
    prepared: bool,
}

impl Schedule {
    pub fn configure<E>(requested: bool, configure: impl FnOnce() -> Result<bool, E>) -> Result<Self, E> {
        Ok(Self { enabled: requested && configure()?, ..Self::default() })
    }

    pub fn prepare<E>(&mut self, hint: impl FnOnce() -> Result<bool, E>) -> Result<bool, E> {
        if !self.enabled || self.phase != 2 { return Ok(false); }
        if !self.prepared {
            if !hint()? { self.enabled = false; return Ok(false); }
            self.prepared = true;
        }
        Ok(true)
    }

    // Call for every successfully accepted input, including buffered output.
    // Do not call on rejected input: the codec may retain its pending hint.
    pub fn accepted(&mut self) {
        if self.enabled { self.phase = (self.phase + 1) % 3; }
        self.prepared = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_and_unsupported_never_request_hints() {
        let mut disabled = Schedule::configure::<()>(false, ||panic!("default must not configure codec")).unwrap();
        let mut unsupported = Schedule::configure::<()>(true, ||Ok(false)).unwrap();
        for _ in 0..128 {
            for schedule in [&mut disabled, &mut unsupported] {
                assert!(!schedule.prepare::<()>(||panic!("unsupported hint")).unwrap());
                schedule.accepted();
            }
        }
        assert!(Schedule::configure(true, ||Err::<bool,_>("configuration failed")).is_err());
    }

    #[test]
    fn only_accepted_inputs_advance_and_rejected_input_keeps_one_pending_hint() {
        let mut schedule = Schedule::configure::<()>(true, ||Ok(true)).unwrap();
        for _ in 0..2 {
            assert!(!schedule.prepare::<()>(||panic!("premature hint")).unwrap());
            schedule.accepted();
        }
        assert!(schedule.prepare(||Err::<bool,_>("hint failed")).is_err());
        assert!(schedule.prepare::<()>(||Ok(true)).unwrap());
        // An encode error causes no accepted() call and must not issue a second
        // request or shift the eventual output to a different input.
        assert!(schedule.prepare::<()>(||panic!("duplicate pending hint")).unwrap());
        schedule.accepted();
        assert!(!schedule.prepare::<()>(||panic!("phase shifted")).unwrap());
        schedule.accepted();schedule.accepted();
        assert!(schedule.prepare::<()>(||Ok(true)).unwrap());
    }

    #[test]
    fn lost_capability_stops_hints_without_changing_output_truth() {
        let mut schedule = Schedule::configure::<()>(true, ||Ok(true)).unwrap();
        schedule.accepted();schedule.accepted();
        assert!(!schedule.prepare::<()>(||Ok(false)).unwrap());
        for _ in 0..128 {
            schedule.accepted();
            assert!(!schedule.prepare::<()>(||panic!("disabled capability retried")).unwrap());
        }
    }
}
