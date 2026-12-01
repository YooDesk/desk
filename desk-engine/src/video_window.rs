//! Bound SDK fetch credits independently from true browser decode acknowledgments.
use std::{collections::VecDeque, time::{Duration, Instant}};

// H.264 permits up to16 DPB pictures. Leave two slots for decode/output work;
// a zero-reorder decoder normally uses only one, rather than filling the window.
pub const MAX_FRAMES: usize = 64;
const BOOTSTRAP_FRAMES: usize = 18;
const MAX_BYTES: usize = 32 << 20;
const MAX_BUDGET_BYTES: usize = 4 << 20;
const MIN_BUDGET_BYTES: usize = 64 << 10;
const QUEUE_ALLOWANCE_MS: u64 = 50;
const BASE_WINDOW: Duration = Duration::from_secs(10);

struct Pending { pts: i64, at: Instant, bytes: usize, fetched: bool }

#[derive(Default)]
struct CapacityProbe {
    last: Option<(Instant, Instant)>,
    start: Option<Instant>,
    active_us: u128,
    bytes: usize,
    samples: usize,
    min_ms: u32,
    max_ms: u32,
}

impl CapacityProbe {
    fn observe(&mut self, source: Instant, now: Instant, ms: u32, bytes: usize,
               frames: usize, fps: u32, required_kbps: u64) -> Option<u32> {
        let previous = self.last.replace((source, now));
        let start = *self.start.get_or_insert(now);
        self.min_ms = if self.samples == 0 { ms } else { self.min_ms.min(ms) };
        self.max_ms = self.max_ms.max(ms);
        self.samples += 1;
        if let Some((old_source, old_now)) = previous {
            // 生产端等待额度造成的空档不能当作链路带宽不足。只量连续源帧的
            // 交付时间；仍要求跨越 100 ms 的稳定样本，避免把一个 ACK 突发当容量。
            let source_gap = source.saturating_duration_since(old_source).as_micros();
            let gap = now.saturating_duration_since(old_now).as_micros();
            if gap != 0 && source_gap <= 2_000_000 * frames.max(1) as u128 / u128::from(fps) {
                self.active_us += gap;
                self.bytes = self.bytes.saturating_add(bytes);
            }
        }
        if now.saturating_duration_since(start) < Duration::from_millis(100) { return None; }
        let rate = self.bytes as u128 * 8 * 1000 / self.active_us.max(1);
        let enough = self.samples >= 3 && self.active_us >= 20_000 && rate * 100 >= u128::from(required_kbps) * 85;
        let stable = self.max_ms - self.min_ms <= (self.min_ms / 5).max(25);
        let baseline = (enough && stable).then_some(self.min_ms);
        self.start = Some(now); self.active_us = 0; self.bytes = 0;
        self.samples = 0; self.min_ms = 0; self.max_ms = 0;
        baseline
    }
}

pub struct Window {
    pending: VecDeque<Pending>,
    retired: VecDeque<i64>,
    // Diagnostic history only; never accepted as ownership or decode credit.
    evicted_retired: VecDeque<i64>,
    retired_evictions: u64,
    bytes: usize,
    blocked: bool,
    fps: u32,
    kbps: u32,
    bootstrap: bool,
    decoder_reserve: usize,
    last_frame_bytes: usize,
    latency: VecDeque<(Instant, u32)>,
    baseline_ms: Option<u32>,
    average_frame_bytes: usize,
    capacity: CapacityProbe,
}

impl Default for Window {
    fn default() -> Self { Self::new(144, 4000) }
}

pub struct Ack { pub at: Instant, pub release_sdk: bool, pub frames: usize, pub bytes: usize }

/// A validated disposable-picture receipt releases ownership, not decode/QoS evidence.
pub struct Discard { pub release_sdk: bool, pub bytes: usize }

impl Window {
    pub fn new(fps: u32, kbps: u32) -> Self {
        Self { pending: VecDeque::new(), retired: VecDeque::new(), evicted_retired: VecDeque::new(), retired_evictions: 0,
            bytes: 0, blocked: false, fps: fps.clamp(1, 144),
            kbps: kbps.max(1), bootstrap: true, decoder_reserve: BOOTSTRAP_FRAMES,
            last_frame_bytes: 0, latency: VecDeque::new(), baseline_ms: None,
            average_frame_bytes: 0, capacity: CapacityProbe::default() }
    }

    fn base_ms(&self) -> u64 { u64::from(self.baseline_ms.unwrap_or(100)) }

    pub fn budget_bytes(&self) -> usize {
        if self.bootstrap { return MAX_BYTES; }
        (u64::from(self.kbps) * (self.base_ms() + QUEUE_ALLOWANCE_MS) / 8)
            .clamp(MIN_BUDGET_BYTES as u64, MAX_BUDGET_BYTES as u64) as usize
    }

    pub fn frame_limit(&self) -> usize {
        if self.bootstrap { return BOOTSTRAP_FRAMES; }
        ((u64::from(self.fps) * (self.base_ms() + QUEUE_ALLOWANCE_MS)).div_ceil(1000) as usize + 2)
            .clamp(BOOTSTRAP_FRAMES, MAX_FRAMES)
    }

    pub fn pacing_budget_bytes(&self) -> usize {
        // 两张普通帧覆盖编码/获取额度交接的离散步长。关键帧不能用自身大小
        // 放大余量：按 SDK 目标码率和配置帧率限制每张普通帧的预算。
        let ordinary = (u64::from(self.kbps) * 1000 / 8 / u64::from(self.fps)).min(MAX_BYTES as u64) as usize;
        self.budget_bytes().saturating_add(self.last_frame_bytes.min(ordinary).saturating_mul(2)).min(MAX_BYTES)
    }

    fn room(&self) -> bool {
        self.pending.len() < self.frame_limit() && self.bytes < MAX_BYTES &&
            (self.bootstrap || self.pending.len() < self.decoder_reserve ||
             self.bytes.saturating_add(self.last_frame_bytes) <= self.pacing_budget_bytes())
    }

    fn release_if_ready(&mut self) -> bool {
        let release = self.blocked && self.room();
        if release { self.blocked = false; }
        release
    }

    /// 只使用 SDK 当前的编码目标码率；不另建竞争性的码率控制器。
    pub fn set_bitrate(&mut self, kbps: u32) -> bool {
        if kbps != 0 { self.kbps = kbps; }
        self.release_if_ready()
    }

    // SDK receive credit can advance after taking bounded ownership, before
    // the host polls. Decoded ACKs still require a real host fetch below.
    pub fn admit(&mut self, pts: i64, at: Instant, bytes: usize) -> Option<bool> {
        // SDK 的 fetched 通知按连接而非帧匹配。旧额度和已经在编码的一帧可能
        // 在软预算暂停后到达；仍收下并停止发新额度，不把正常竞争误判为参考链损坏。
        // frame_limit controls future fetch credit. Already encoded pictures
        // may still arrive after that pause; retain their chain within the
        // unchanged hard ownership limits instead of forcing another reset.
        if self.pending.len() >= MAX_FRAMES || bytes > MAX_BYTES.saturating_sub(self.bytes) { return None; }
        if self.pending.back().is_some_and(|p| pts <= p.pts) { return None; }
        self.pending.push_back(Pending { pts, at, bytes, fetched: false });
        self.bytes += bytes;
        // 帧大小无法提前精确预测，允许当前一帧越过软预算；随后暂停 SDK 额度。
        // 不能丢掉已经进入参考链的这一帧，也不能阻止单个大关键帧恢复画面。
        self.last_frame_bytes = bytes;
        self.average_frame_bytes = if self.average_frame_bytes == 0 { bytes }
            else { (self.average_frame_bytes * 7 + bytes) / 8 };
        let room = self.room();
        self.blocked = !room;
        Some(room)
    }

    pub fn fetched(&mut self, pts: i64) {
        if let Some(pending) = self.pending.iter_mut().find(|p| p.pts == pts) {
            pending.fetched = true;
        }
    }

    /// One SDK message can contain several pictures. Reserve all of them before
    /// committing ownership, and return just one source-message fetch credit.
    pub fn admit_batch(&mut self, pictures: &[(i64, Instant, usize)]) -> Option<bool> {
        if pictures.is_empty() || pictures.len() > MAX_FRAMES.saturating_sub(self.pending.len()) { return None; }
        let mut last = self.pending.back().map(|p| p.pts);
        let mut total = self.bytes;
        for &(pts, _, bytes) in pictures {
            if bytes == 0 || last.is_some_and(|last| pts <= last) { return None; }
            total = total.checked_add(bytes)?;
            if total > MAX_BYTES { return None; }
            last = Some(pts);
        }
        let mut release = false;
        for &(pts, at, bytes) in pictures {
            release = self.admit(pts,at,bytes).expect("validated batch reservation");
        }
        Some(release)
    }

    /// Snapshot of actual fetched ownership, without releasing credit or feedback.
    pub fn is_fetched(&self, pts: i64) -> bool {
        self.pending.iter().any(|pending| pending.pts == pts && pending.fetched)
    }

    /// Host-proved disposable settlement, including reset-retired fetched proofs.
    /// The Host must validate stream/message identity and original decoded-epoch
    /// qualification first. Retired proof consumption never releases new credit.
    pub fn settle_discard_batch(&mut self, pts: &[i64]) -> Option<Discard> {
        if pts.is_empty() || pts.len()>16 || pts.windows(2).any(|p|p[0]>=p[1]) {return None;}
        let mut current=Vec::with_capacity(pts.len());
        for &pts in pts {
            match self.pending.iter().position(|p|p.pts==pts) {
                Some(index)=>{
                    if self.bootstrap || !self.pending[index].fetched || self.retired.contains(&pts) {return None;}
                    current.push(index);
                }
                None=>if !self.retired.contains(&pts) {return None;},
            }
        }
        // Full batch validation precedes mutation of either proof set.
        let mut bytes=0;
        for index in current.into_iter().rev() {bytes+=self.pending.remove(index).unwrap().bytes;}
        self.retired.retain(|retired|!pts.contains(retired));
        self.bytes-=bytes;
        let release_sdk=if bytes>0 {
            self.capacity=CapacityProbe::default();self.release_if_ready()
        }else{false};
        Some(Discard {release_sdk,bytes})
    }

    pub fn ack(&mut self, pts: i64) -> Option<Ack> {
        self.ack_at(pts, Instant::now())
    }

    /// Internal primitive only. The caller must first validate the authenticated
    /// stream/epoch ledger and prove this picture disposable. Never use for a
    /// reference picture, or expose a raw client-supplied PTS directly here.
    pub fn discard_fetched(&mut self, pts: i64) -> Option<Discard> {
        self.discard_batch_fetched(&[pts])
    }

    /// Atomically retire a validated receipt batch; a missing/duplicate member
    /// must not partially release credit before a later error is discovered.
    pub fn discard_batch_fetched(&mut self, pts: &[i64]) -> Option<Discard> {
        // A discard cannot stand in for the first genuine decoder output.
        if self.bootstrap || pts.is_empty() || pts.len() > 16 || pts.windows(2).any(|p|p[0]>=p[1]) { return None; }
        let mut indices=Vec::with_capacity(pts.len());
        for &pts in pts {
            indices.push(self.pending.iter().position(|p| p.pts == pts && p.fetched)?);
        }
        let mut bytes=0;
        for index in indices.into_iter().rev() { bytes+=self.pending.remove(index).unwrap().bytes; }
        self.bytes -= bytes;
        // Missing pictures invalidate a contiguous capacity measurement. Do not
        // change the latency baseline, decoder reserve, or synthesize an ACK.
        self.capacity = CapacityProbe::default();
        Some(Discard { release_sdk: self.release_if_ready(), bytes })
    }

    fn ack_at(&mut self, pts: i64, now: Instant) -> Option<Ack> {
        let index = self.pending.iter().position(|p| p.pts == pts && p.fetched)?;
        if self.pending.iter().take(index + 1).any(|p| !p.fetched) { return None; }
        let at = self.pending[index].at;
        let acked_bytes: usize = self.pending.iter().take(index + 1).map(|p| p.bytes).sum();
        if self.bootstrap {
            // 首次输出前的在途深度是解码重排需求的保守上界，也含网络在途。
            // 保留它避免缩窗后解码器缺输入、发送端缺确认的相互等待。
            self.decoder_reserve = self.pending.len().min(BOOTSTRAP_FRAMES).max(1);
            self.bootstrap = false;
        }
        let mut expired = false;
        while self.latency.front().is_some_and(|(time, _)| now.saturating_duration_since(*time) >= BASE_WINDOW) {
            self.latency.pop_front();
            expired = true;
        }
        let ms = now.saturating_duration_since(at).as_micros().div_ceil(1000).clamp(1, u32::MAX as u128) as u32;
        // 持续满窗时不能仅因旧的最小值过期就把排队当成传播耗时，反过来扩窗。
        // 更快的样本立即生效；更慢的路径须由容量探测或无积压的过期样本证明。
        let quiet = !self.blocked && self.pending.len() == 1;
        if self.baseline_ms.is_none_or(|base| ms < base) || (quiet && expired) {
            self.baseline_ms = Some(ms);
        }
        let required = (self.average_frame_bytes as u64 * u64::from(self.fps) * 8 / 1000).min(u64::from(self.kbps)).max(1);
        if let Some(stable) = self.capacity.observe(at, now, ms, acked_bytes, index + 1, self.fps, required) {
            if u64::from(stable) > self.base_ms() + 30 {
                // 带宽已证明足以交付当前画面，但纯延迟增加。重取窗口基线，
                // 避免等旧的十秒最小值过期而人为把健康链路限制到半帧率。
                self.latency.clear();
                self.latency.push_back((now, stable));
                self.baseline_ms = Some(stable);
            }
        }
        while self.latency.back().is_some_and(|(_, value)| *value >= ms) { self.latency.pop_back(); }
        if self.latency.len() == 2048 { self.latency.pop_front(); }
        self.latency.push_back((now, ms));
        let mut bytes = 0;
        for _ in 0..=index { bytes += self.pending.pop_front().unwrap().bytes; }
        self.bytes -= bytes;
        let release_sdk = self.release_if_ready();
        Some(Ack { at, release_sdk, frames: index + 1, bytes })
    }

    pub fn only(&self, pts: i64) -> bool { self.pending.len() == 1 && self.pending[0].pts == pts }
    pub fn oldest(&self) -> Option<Instant> { self.pending.front().map(|p| p.at) }
    pub fn usage(&self) -> (usize, usize, bool) { (self.pending.len(), self.bytes, self.blocked) }
    pub fn decoder_reserve(&self) -> usize { self.decoder_reserve }
    pub fn clear(&mut self) {
        for entry in &self.pending {
            if entry.fetched {
                if self.retired.len() == MAX_FRAMES {
                    if let Some(pts)=self.retired.pop_front() {
                        if self.evicted_retired.len()==MAX_FRAMES {self.evicted_retired.pop_front();}
                        self.evicted_retired.push_back(pts);
                        self.retired_evictions=self.retired_evictions.saturating_add(1);
                    }
                }
                self.retired.push_back(entry.pts);
            }
        }
        self.pending.clear(); self.bytes = 0; self.blocked = false;
        self.bootstrap = true; self.decoder_reserve = BOOTSTRAP_FRAMES; self.last_frame_bytes = 0;
        self.capacity = CapacityProbe::default();
    }
    /// One-use proof of a fetched credit invalidated by an SDK reset.
    pub fn take_retired(&mut self, pts: i64) -> bool {
        let Some(index) = self.retired.iter().position(|value| *value == pts) else { return false; };
        self.retired.remove(index);true
    }
    pub fn ack_diagnostics(&self,pts:i64)->(&'static str,usize,usize,u64) {
        let relation=if let Some(index)=self.pending.iter().position(|entry|entry.pts==pts) {
            if !self.pending[index].fetched {"unfetched"}
            else if self.pending.iter().take(index).any(|entry|!entry.fetched) {"blocked-by-unfetched"}
            else {"pending-fetched"}
        } else if self.retired.contains(&pts) {"reset-retired"}
        else if self.evicted_retired.contains(&pts) {"evicted-reset-retired"}
        else {"unmapped"};
        (relation,self.pending.len(),self.retired.len(),self.retired_evictions)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn diagnostic_classes_do_not_change_fetched_ownership() {
        let mut window=Window::default();let now=Instant::now();
        window.admit(1,now,100).unwrap();window.admit(2,now,100).unwrap();window.fetched(2);
        let before=window.usage();
        assert_eq!(window.ack_diagnostics(1).0,"unfetched");
        assert_eq!(window.ack_diagnostics(2).0,"blocked-by-unfetched");
        assert_eq!(window.ack_diagnostics(3).0,"unmapped");
        assert_eq!(window.usage(),before);assert!(window.ack(2).is_none());
        window.fetched(1);assert_eq!(window.ack_diagnostics(2).0,"pending-fetched");
        assert_eq!(window.ack(2).unwrap().frames,2);
        assert_eq!(window.ack_diagnostics(2).0,"unmapped");
    }
    #[test]
    fn batch_ownership_is_atomic_and_each_picture_requires_fetch() {
        let now=std::time::Instant::now();
        let mut window=super::Window::default();
        for pictures in [vec![(1,now,10),(1,now,20)],vec![(1,now,10),(2,now,super::MAX_BYTES)],
            vec![(1,now,0)],(0..super::MAX_FRAMES as i64+1).map(|pts|(pts,now,1)).collect()] {
            assert!(window.admit_batch(&pictures).is_none());
            assert_eq!(window.usage(),(0,0,false));
        }
        assert_eq!(window.admit_batch(&[(1,now,10),(2,now,20)]),Some(true));
        assert_eq!(window.usage().0,2);
        assert!(window.ack(2).is_none());
        window.fetched(2);
        assert!(window.ack(2).is_none());
        window.fetched(1);
        let ack=window.ack(1).unwrap();
        assert_eq!((ack.frames,ack.bytes),(1,10));
        assert_eq!(window.usage().0,1);
        let ack=window.ack(2).unwrap();
        assert_eq!((ack.frames,ack.bytes),(1,20));
    }
    use super::*;

    #[test]
    fn reset_discard_proofs_are_atomic_and_cannot_unlock_new_bootstrap() {
        let mut window=Window::default();let now=Instant::now();
        window.admit(0,now,100).unwrap();window.fetched(0);window.ack(0).unwrap();
        window.admit(1,now,100).unwrap();window.fetched(1);
        window.admit(2,now,100).unwrap(); // never fetched: no retirement proof
        window.clear();window.admit(10,now,300).unwrap();window.fetched(10);
        window.admit(11,now,200).unwrap();window.fetched(11);
        let before=window.usage();let baseline=window.baseline_ms;
        for batch in [&[1,10][..],&[1,2][..],&[1,99][..],&[1,1][..]] {
            assert!(window.settle_discard_batch(batch).is_none());
            assert_eq!(window.usage(),before);assert!(window.retired.contains(&1));
        }
        let settled=window.settle_discard_batch(&[1]).unwrap();
        assert_eq!(settled.bytes,0);assert!(!settled.release_sdk);
        assert_eq!(window.usage(),before);assert_eq!(window.baseline_ms,baseline);
        assert!(window.bootstrap);assert!(window.settle_discard_batch(&[1]).is_none());
        assert!(!window.take_retired(1));assert!(window.ack(1).is_none());
        window.ack(10).unwrap();assert!(!window.bootstrap);
        assert_eq!(window.settle_discard_batch(&[11]).unwrap().bytes,200);
        assert_eq!(window.usage().0,0);
    }

    #[test]
    fn reset_retains_only_bounded_once_fetched_proofs() {
        let mut window=Window::default();let now=Instant::now();
        for pts in 0..130 {
            window.admit(pts,now,100).unwrap();
            if pts!=129 { window.fetched(pts); }
            window.clear();
        }
        assert_eq!(window.ack_diagnostics(64),("evicted-reset-retired",0,64,65));
        assert!(window.ack(64).is_none(),"diagnostic history must not restore ownership");
        assert_eq!(window.ack_diagnostics(65).0,"reset-retired");
        assert!(!window.take_retired(64));assert!(window.take_retired(65));
        assert_eq!(window.ack_diagnostics(65).0,"unmapped");
        assert!(!window.take_retired(65));assert!(!window.take_retired(129));
        window.admit(130,now,100).unwrap();window.fetched(130);
        assert!(!window.take_retired(130));
        assert_eq!(window.ack(130).unwrap().frames,1);
        assert!(window.take_retired(128));assert!(!window.take_retired(999));
    }

    #[test]
    fn discard_requires_real_startup_and_fetch_and_never_creates_decode_samples() {
        let mut window = Window::default();
        window.admit(1, Instant::now(), 1000).unwrap();
        window.fetched(1);
        assert!(window.discard_fetched(1).is_none());
        assert!(window.bootstrap);
        window.ack(1).unwrap();
        window.admit(2, Instant::now(), 2000).unwrap();
        window.admit(3, Instant::now(), 3000).unwrap();
        assert!(window.discard_fetched(2).is_none());
        window.fetched(2); window.fetched(3);
        let baseline = window.baseline_ms;
        let latency = window.latency.clone();
        let reserve = window.decoder_reserve;
        assert_eq!(window.discard_fetched(2).unwrap().bytes,2000);
        assert_eq!(window.usage().0,1);
        assert!(window.discard_fetched(2).is_none());
        assert_eq!(window.baseline_ms,baseline);
        assert_eq!(window.latency,latency);
        assert_eq!(window.decoder_reserve,reserve);
        let ack = window.ack(3).unwrap();
        assert_eq!((ack.frames,ack.bytes),(1,3000));
    }

    #[test]
    fn discards_release_a_blocked_sdk_once_without_retiring_other_frames() {
        let mut window = Window::default();
        window.admit(0, Instant::now(), 1000).unwrap();window.fetched(0);window.ack(0).unwrap();
        for pts in 1..=18 {
            window.admit(pts, Instant::now(), 1000).unwrap();window.fetched(pts);
        }
        assert!(window.blocked);
        assert!(window.discard_fetched(1).unwrap().release_sdk);
        assert!(!window.discard_fetched(2).unwrap().release_sdk);
        assert!(window.discard_fetched(99).is_none());
        assert_eq!(window.usage().0,16);
        let ack=window.ack(18).unwrap();
        assert_eq!((ack.frames,ack.bytes),(16,16000));
    }

    #[test]
    fn invalid_discard_batch_leaves_every_member_and_credit_unchanged() {
        let mut window=Window::default();
        window.admit(0,Instant::now(),100).unwrap();window.fetched(0);window.ack(0).unwrap();
        for pts in 1..=4 {window.admit(pts,Instant::now(),1000).unwrap();window.fetched(pts);}
        let before=window.usage();
        for batch in [&[1,99][..],&[1,1][..],&[2,1][..],&[][..]] {
            assert!(window.discard_batch_fetched(batch).is_none());assert_eq!(window.usage(),before);
        }
        assert_eq!(window.discard_batch_fetched(&[1,3]).unwrap().bytes,2000);
        assert_eq!(window.pending.iter().map(|p|p.pts).collect::<Vec<_>>(),vec![2,4]);
        let ack=window.ack(4).unwrap();assert_eq!((ack.frames,ack.bytes),(2,2000));
    }

    #[test]
    fn buffered_decoder_can_receive_its_initial_pictures_without_claiming_decode() {
        let mut window = Window::default();
        for pts in 0..16 {
            assert_eq!(window.admit(pts, Instant::now(), 1000), Some(true));
            assert!(window.ack(pts).is_none());
            window.fetched(pts);
        }
        assert_eq!(window.pending.len(), 16); // Fetch is not a decoded-frame ACK.
        assert!(!window.ack(0).unwrap().release_sdk); // Credit was already granted once.
        assert_eq!(window.pending.len(), 15);
    }

    #[test]
    fn already_encoded_tail_after_soft_pause_remains_ackable_without_new_credit() {
        let now = Instant::now();
        let mut window = Window::default();
        for pts in 0..BOOTSTRAP_FRAMES as i64 {
            assert_eq!(window.admit(pts, now, 1000), Some(pts + 1 < BOOTSTRAP_FRAMES as i64));
            window.fetched(pts);
        }
        let tail = BOOTSTRAP_FRAMES as i64;
        assert_eq!(window.admit_batch(&[(tail, now, 1000), (tail + 1, now, 1000)]), Some(false));
        assert_eq!(window.usage(), (BOOTSTRAP_FRAMES + 2, (BOOTSTRAP_FRAMES + 2) * 1000, true));
        assert!(window.ack(tail + 1).is_none());
        window.fetched(tail); window.fetched(tail + 1);
        let ack = window.ack(tail + 1).unwrap();
        assert_eq!(ack.frames, BOOTSTRAP_FRAMES + 2);
        assert!(ack.release_sdk);
        assert!(window.ack(tail + 1).is_none());
    }

    #[test]
    fn ignored_soft_pause_still_cannot_exceed_hard_frame_ownership() {
        let now = Instant::now();
        let mut window = Window::default();
        for pts in 0..MAX_FRAMES as i64 {
            assert_eq!(window.admit(pts, now, 1), Some(pts + 1 < BOOTSTRAP_FRAMES as i64));
        }
        let before = window.usage();
        assert_eq!(before, (MAX_FRAMES, MAX_FRAMES, true));
        assert!(window.admit(MAX_FRAMES as i64, now, 1).is_none());
        assert!(window.admit_batch(&[(MAX_FRAMES as i64, now, 1)]).is_none());
        assert_eq!(window.usage(), before);
        assert!(window.ack(MAX_FRAMES as i64 - 1).is_none());
    }

    #[test]
    fn slow_viewer_is_bounded_and_only_real_fetched_acks_release_credit_once() {
        let mut window = Window::default();
        for pts in 0..BOOTSTRAP_FRAMES as i64 {
            assert_eq!(window.admit(pts, Instant::now(), 1000), Some(pts + 1 < BOOTSTRAP_FRAMES as i64));
            assert!(window.admit(pts, Instant::now(), 1000).is_none());
            window.fetched(pts);
            window.fetched(pts);
        }
        assert_eq!(window.admit(BOOTSTRAP_FRAMES as i64, Instant::now(), 1), Some(false));
        window.fetched(BOOTSTRAP_FRAMES as i64);
        assert!(window.ack(100).is_none());
        assert!(window.ack(2).unwrap().release_sdk);
        assert!(window.ack(2).is_none());
        assert!(!window.ack(3).unwrap().release_sdk);
        assert_eq!(window.admit(100, Instant::now(), 1), Some(true));
        assert!(window.ack(100).is_none()); // Not fetched, even if its timestamp is guessed.
    }

    #[test]
    fn byte_limit_and_refresh_invalidate_pending_credits() {
        let mut window = Window::default();
        assert_eq!(window.admit(1, Instant::now(), MAX_BYTES), Some(false));
        window.fetched(1);
        assert!(window.admit(2, Instant::now(), 1).is_none());
        window.clear();
        assert!(window.ack(1).is_none());
        assert_eq!(window.admit(2, Instant::now(), 1), Some(true));
        window.fetched(2);
    }

    #[test]
    fn healthy_144_fps_does_not_run_out_of_credit() {
        let start = Instant::now();
        let mut window = Window::new(144, 40000);
        let mut delivered = VecDeque::new();
        for pts in 0..1440 {
            let now = start + Duration::from_micros(pts as u64 * 1_000_000 / 144);
            while delivered.front().is_some_and(|(_, due)| *due <= now) {
                let (seq, due) = delivered.pop_front().unwrap();
                window.ack_at(seq, due).unwrap();
            }
            assert_eq!(window.admit(pts, now, 35000), Some(true));
            window.fetched(pts);
            delivered.push_back((pts, now + Duration::from_millis(10)));
        }
        assert!(window.usage().1 < window.budget_bytes());
    }

    #[test]
    fn bitrate_drop_shrinks_budget_without_discarding_reference_frames() {
        let start = Instant::now();
        let mut window = Window::new(144, 40000);
        window.admit(0, start, 1000).unwrap();
        window.fetched(0);
        window.ack_at(0, start + Duration::from_millis(10)).unwrap();
        let old_budget = window.budget_bytes();
        let mut last = 0;
        for pts in 1..100 {
            last = pts;
            let room = window.admit(pts, start, 20000).unwrap();
            window.fetched(pts);
            if !room { break; }
        }
        let old_bytes = window.usage().1;
        assert!(!window.set_bitrate(4000));
        assert!(window.budget_bytes() < old_budget);
        assert_eq!(window.usage().1, old_bytes);
        assert_eq!(window.admit(last + 1, start, 20000), Some(false));
        window.fetched(last + 1);
        let ack = window.ack_at(last + 1, start + Duration::from_millis(20)).unwrap();
        assert!(ack.release_sdk);
        assert_eq!(ack.bytes, old_bytes + 20000);
    }

    #[test]
    fn buffered_decoder_keeps_its_required_input_after_first_output() {
        let start = Instant::now();
        let mut window = Window::new(144, 200);
        for pts in 0..BOOTSTRAP_FRAMES as i64 {
            window.admit(pts, start, 10000).unwrap();
            window.fetched(pts);
        }
        assert!(window.ack_at(0, start + Duration::from_millis(1)).unwrap().release_sdk);
        assert!(window.usage().1 > window.budget_bytes());
        for pts in 18..30 {
            // 下一张输入使重排解码器能够交出下一张输出，不能被过小的字节窗挡住。
            assert_eq!(window.admit(pts, start, 10000), Some(false));
            window.fetched(pts);
            assert!(window.ack_at(pts - 17, start + Duration::from_millis(2)).unwrap().release_sdk);
        }
        assert!(window.usage().1 <= BOOTSTRAP_FRAMES * 10000);
    }

    #[test]
    fn large_recovery_frame_and_high_rtt_have_bounded_escape_routes() {
        let start = Instant::now();
        let mut window = Window::new(144, 40000);
        window.admit(0, start, 1000).unwrap();
        window.fetched(0);
        window.ack_at(0, start + Duration::from_millis(200)).unwrap();
        assert!(window.frame_limit() >= 30 && window.frame_limit() <= MAX_FRAMES);
        assert!(window.budget_bytes() <= MAX_BUDGET_BYTES);
        assert_eq!(window.admit(1, start, 8 << 20), Some(false));
        assert!(window.pacing_budget_bytes() <= window.budget_bytes() + 2 * (40000 * 1000 / 8 / 144));
        window.fetched(1);
        assert!(window.ack_at(1, start + Duration::from_millis(210)).unwrap().release_sdk);
        assert!(window.admit(2, start, MAX_BYTES + 1).is_none());
        window.clear();
        assert_eq!(window.frame_limit(), BOOTSTRAP_FRAMES);
        assert_eq!(window.budget_bytes(), MAX_BYTES);
        assert!(window.ack(1).is_none());
    }

    #[test]
    fn old_fast_baseline_expires_after_a_route_changes() {
        let start = Instant::now();
        let mut window = Window::new(144, 4000);
        window.admit(0, start, 1000).unwrap();
        window.fetched(0);
        window.ack_at(0, start + Duration::from_millis(10)).unwrap();
        let old = window.budget_bytes();
        let later = start + Duration::from_secs(11);
        window.admit(1, later, 1000).unwrap();
        window.fetched(1);
        window.ack_at(1, later + Duration::from_secs(1)).unwrap();
        assert!(window.budget_bytes() > old);
    }

    #[test]
    fn pure_delay_increase_can_rebase_when_busy_delivery_proves_capacity() {
        let start = Instant::now();
        let mut window = Window::new(144, 40000);
        window.admit(0, start, 35000).unwrap();
        window.fetched(0);
        window.ack_at(0, start + Duration::from_millis(1)).unwrap();
        let small = window.budget_bytes();
        for pts in 1..=30 {
            // 小窗口下的生产空档与连续交付分开：每批 7 帧，源批次间停 50 ms。
            let batch = (pts - 1) / 7;
            let offset = (pts - 1) % 7;
            let source = start + Duration::from_millis(7 + batch as u64 * 100 + offset as u64 * 7);
            window.admit(pts, source, 35000).unwrap();
            window.fetched(pts);
            window.ack_at(pts, source + Duration::from_millis(100)).unwrap();
        }
        assert!(window.budget_bytes() > small * 2);
        assert!(window.base_ms() >= 100);
    }

    #[test]
    fn actual_bandwidth_loss_and_ack_bursts_cannot_prove_a_faster_path() {
        let start = Instant::now();
        let mut window = Window::new(144, 40000);
        window.admit(0, start, 35000).unwrap();
        window.fetched(0);
        window.ack_at(0, start + Duration::from_millis(1)).unwrap();
        let small = window.budget_bytes();
        for pts in 1..=30 {
            let source = start + Duration::from_millis(pts as u64 * 7);
            window.admit(pts, source, 35000).unwrap();
            window.fetched(pts);
            window.ack_at(pts, start + Duration::from_millis(100 + pts as u64 * 56)).unwrap();
        }
        assert_eq!(window.budget_bytes(), small);
        let mut probe = CapacityProbe::default();
        for i in 0..20 {
            assert!(probe.observe(start, start + Duration::from_micros(i), 100, 35000, 1, 144, 40000).is_none());
        }
    }

    #[test]
    fn a_full_window_does_not_rebase_its_own_queue_when_old_minimum_expires() {
        let start = Instant::now();
        let mut window = Window::new(144, 40000);
        window.admit(0, start, 35000).unwrap();
        window.fetched(0);
        window.ack_at(0, start + Duration::from_millis(1)).unwrap();
        let budget = window.budget_bytes();
        for pts in 1..18 {
            let room = window.admit(pts, start + Duration::from_millis(pts as u64 * 7), 35000).unwrap();
            window.fetched(pts);
            if !room { break; }
        }
        assert!(window.usage().2);
        window.ack_at(1, start + Duration::from_secs(11)).unwrap();
        assert_eq!(window.budget_bytes(), budget);
        assert_eq!(window.base_ms(), 1);
    }
}
