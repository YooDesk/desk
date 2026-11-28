//! 有界的源帧到解码确认、确认间隔统计；不记录画面或用户数据。
use std::{collections::VecDeque, time::Instant};

const SAMPLES: usize = 256;

#[derive(Default)]
pub struct Metrics {
    delays: VecDeque<u32>,
    gaps: VecDeque<u32>,
    last_ack: Option<Instant>,
    pub frames: u64,
    pub bytes: u64,
}

#[derive(Debug, PartialEq)]
pub struct Summary {
    pub samples: usize,
    pub p50_ms: u32,
    pub p95_ms: u32,
    pub max_ms: u32,
    pub gap_p95_ms: u32,
    pub gap_max_ms: u32,
}

fn push(values: &mut VecDeque<u32>, value: u32) {
    if values.len() == SAMPLES { values.pop_front(); }
    values.push_back(value);
}

fn percentile(values: &VecDeque<u32>, percent: usize) -> u32 {
    if values.is_empty() { return 0; }
    let mut sorted: Vec<_> = values.iter().copied().collect();
    sorted.sort_unstable();
    sorted[(sorted.len() * percent).div_ceil(100).saturating_sub(1)]
}

impl Metrics {
    pub fn ack(&mut self, source: Instant, now: Instant, frames: usize, bytes: usize) {
        push(&mut self.delays, now.saturating_duration_since(source).as_millis().min(u32::MAX as u128) as u32);
        if let Some(last) = self.last_ack {
            push(&mut self.gaps, now.saturating_duration_since(last).as_millis().min(u32::MAX as u128) as u32);
        }
        self.last_ack = Some(now);
        self.frames = self.frames.saturating_add(frames as u64);
        self.bytes = self.bytes.saturating_add(bytes as u64);
    }

    pub fn summary(&self) -> Summary {
        Summary { samples: self.delays.len(), p50_ms: percentile(&self.delays, 50),
            p95_ms: percentile(&self.delays, 95), max_ms: self.delays.iter().copied().max().unwrap_or(0),
            gap_p95_ms: percentile(&self.gaps, 95), gap_max_ms: self.gaps.iter().copied().max().unwrap_or(0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn metrics_measure_turnaround_and_gaps_without_unbounded_history() {
        let start = Instant::now();
        let mut metrics = Metrics::default();
        for i in 1..=300 {
            let now = start + Duration::from_millis(i * 10);
            metrics.ack(now - Duration::from_millis(i), now, 1, 1000);
        }
        let s = metrics.summary();
        assert_eq!(s.samples, 256);
        assert_eq!((s.p50_ms, s.p95_ms, s.max_ms), (172, 288, 300));
        assert_eq!((s.gap_p95_ms, s.gap_max_ms), (10, 10));
        assert_eq!((metrics.frames, metrics.bytes), (300, 300000));
    }
}
