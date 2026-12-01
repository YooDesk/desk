/// A buffered encoder must get a chance to produce its first packet before a
/// refresh can reset it. This is a codec-state rule, independent of the OS.
pub fn allowed(unfed: bool, output_seen: bool, synchronous: bool) -> bool {
    unfed || output_seen || synchronous
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffered_warmup_survives_repeated_refresh_requests() {
        for _ in 0..12 {
            assert!(!allowed(false, false, false));
        }
        assert!(allowed(false, true, false));
    }

    #[test]
    fn unfed_or_synchronous_encoder_keeps_existing_refresh_path() {
        assert!(allowed(true, false, false));
        assert!(allowed(false, false, true));
        assert!(allowed(true, true, true));
    }
}
