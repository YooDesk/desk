use std::time::{Duration, Instant};

/// Commit an applied quality only after the encoder accepts it. Failed updates
/// leave capture running and retry the latest target at most once per second.
#[derive(Default)]
pub struct QualityUpdate {
    retry_at: Option<Instant>,
}

impl QualityUpdate {
    pub fn update<T, E>(
        &mut self,
        applied: &mut f32,
        target: f32,
        now: Instant,
        apply: impl FnOnce(f32) -> Result<T, E>,
    ) -> Option<Result<T, E>> {
        if *applied == target || self.retry_at.is_some_and(|deadline| now < deadline) {
            return None;
        }
        match apply(target) {
            Ok(value) => {
                *applied = target;
                self.retry_at = None;
                Some(Ok(value))
            }
            Err(error) => {
                self.retry_at = Some(now + Duration::from_secs(1));
                Some(Err(error))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepted_update_commits_and_unchanged_target_is_not_repeated() {
        let mut updater = QualityUpdate::default();
        let mut applied = 1.0;
        let now = Instant::now();
        assert_eq!(
            updater.update(&mut applied, 0.5, now, |_| Ok::<_, ()>(1200)),
            Some(Ok(1200))
        );
        assert_eq!(applied, 0.5);
        assert!(updater
            .update(&mut applied, 0.5, now, |_| -> Result<(), ()> {
                panic!("duplicate update")
            })
            .is_none());
    }

    #[test]
    fn failure_preserves_applied_quality_and_retries_only_after_cooldown() {
        let mut updater = QualityUpdate::default();
        let mut applied = 1.0;
        let now = Instant::now();
        assert_eq!(
            updater.update(&mut applied, 0.5, now, |_| Err::<(), _>(7)),
            Some(Err(7))
        );
        assert_eq!(applied, 1.0);
        for ms in 0..1000 {
            assert!(updater
                .update(
                    &mut applied,
                    0.5,
                    now + Duration::from_millis(ms),
                    |_| -> Result<(), i32> { panic!("retry storm") }
                )
                .is_none());
        }
        assert_eq!(
            updater.update(&mut applied, 0.5, now + Duration::from_secs(1), |_| Ok::<
                _,
                i32,
            >(
                900
            )),
            Some(Ok(900))
        );
        assert_eq!(applied, 0.5);
    }

    #[test]
    fn retry_applies_the_latest_target_not_the_failed_target() {
        let mut updater = QualityUpdate::default();
        let mut applied = 1.0;
        let now = Instant::now();
        updater
            .update(&mut applied, 0.5, now, |_| Err::<(), _>(()))
            .unwrap()
            .unwrap_err();
        let result = updater.update(&mut applied, 0.25, now + Duration::from_secs(1), |target| {
            assert_eq!(target, 0.25);
            Ok::<_, ()>(600)
        });
        assert_eq!(result, Some(Ok(600)));
        assert_eq!(applied, 0.25);
    }

    #[test]
    fn canceled_target_needs_no_write_and_does_not_extend_cooldown() {
        let mut updater = QualityUpdate::default();
        let mut applied = 1.0;
        let now = Instant::now();
        updater
            .update(&mut applied, 0.5, now, |_| Err::<(), _>(()))
            .unwrap()
            .unwrap_err();
        assert!(updater
            .update(
                &mut applied,
                1.0,
                now + Duration::from_millis(900),
                |_| -> Result<(), ()> { panic!("unneeded write") }
            )
            .is_none());
        assert_eq!(
            updater.update(&mut applied, 0.75, now + Duration::from_secs(1), |_| Ok::<
                _,
                (),
            >(
                ()
            )),
            Some(Ok(()))
        );
    }
}
