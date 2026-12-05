//! 每个连接独立保存预测帧，显示器共享编码服务；浏览器真正解码后回传确认。
use crate::{Frame, YD_ERR_ARG, YD_ERR_EMPTY, YD_ERR_STATE, YD_OK};
use librustdesk::{
    input_service::MouseCursorSub, PublicGenericService, PublicService, PublicServiceTmpl,
};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Condvar, Mutex, OnceLock},
    time::{Duration, Instant},
};
type Packet = (Vec<u8>, bool, i64, crate::video_codec_tag::VideoCodec, Option<crate::video_reference_map::MappedReference>);
struct Cache {
    decoding: crate::video_negotiation::Decoding,
    codec: Option<crate::video_codec_tag::VideoCodec>,
    display: i32,
    frames: VecDeque<Packet>,
    cursors: VecDeque<Vec<u8>>,
    last_key: Option<Packet>,
    last_cursor: Option<Vec<u8>>,
    pending: crate::video_window::Window,
    references: crate::video_reference_map::ReferenceMap,
    feedback: crate::video_feedback::Feedback,
    metrics: crate::video_metrics::Metrics,
    epoch: Instant,
    last_pts: i64,
    refresh_at: Instant,
    waiting_key: bool,
    closed: bool,
}
type Shared = Arc<(Mutex<Cache>, Condvar)>;
impl Cache {
    fn invalidate_video(&mut self) {
        self.frames.clear();self.last_key=None;self.pending.clear();self.waiting_key=true;
        self.references.reset();
    }
    fn push_picture(&mut self, message: &Arc<base::message_proto::Message>,
        picture: (Vec<u8>, bool, i64, crate::video_codec_tag::VideoCodec), pts: i64)
    {
        let (bytes,key,source_pts,codec)=picture;
        let source_reference=librustdesk::video_service::desk_adapter_video_reference_metadata(message,source_pts);
        let reference=self.references.map(source_pts,pts,key,source_reference);
        self.last_pts=pts;
        if key {
            self.waiting_key=false;
            self.last_key=Some((bytes.clone(),key,pts,codec,reference));
        }
        self.frames.push_back((bytes,key,pts,codec,reference));
    }
    fn accept_video(&mut self, codec: crate::video_codec_tag::VideoCodec, source_at: Instant) -> bool {
        source_at >= self.refresh_at && self.accept_codec(codec)
    }
    fn accept_codec(&mut self, codec: crate::video_codec_tag::VideoCodec) -> bool {
        if !self.decoding.allows(codec) { return false; }
        if self.codec.is_some_and(|previous|previous!=codec) {
            self.invalidate_video();
        }
        self.codec=Some(codec);true
    }
}

pub fn update_codecs(conn: i32, decoding: crate::video_negotiation::Decoding) -> i32 {
    let _lifecycle=LIFECYCLE.lock().unwrap();
    let state=driver().lock().unwrap();
    let Some(shared)=state.connections.get(&conn).cloned() else {return YD_ERR_STATE;};
    {
        let cache=shared.0.lock().unwrap();
        if cache.closed { return YD_ERR_STATE; }
    }
    let viewers:Vec<_>=state.connections.iter().map(|(id,cache)|if *id==conn {decoding} else {cache.0.lock().unwrap().decoding}).collect();
    let Some((common,chosen))=crate::video_negotiation::select(&viewers,crate::video_negotiation::available()) else {return YD_ERR_STATE;};
    let mut refresh=crate::video_negotiation::current()!=Some(chosen);
    {
        let mut cache=shared.0.lock().unwrap();
        refresh |= cache.codec.is_some_and(|codec|!decoding.allows(codec)) || cache.frames.iter().any(|p|!decoding.allows(p.3));
        if cache.decoding==decoding && !refresh { return YD_OK; }
        cache.decoding=decoding;
    }
    crate::video_negotiation::apply(common,chosen);
    drop(state);
    if refresh { request_refresh(conn) } else { YD_OK }
}
struct Driver {
    reference_policy: bool,
    displays: HashMap<i32, PublicGenericService>,
    connections: HashMap<i32, Shared>,
    cursor: Option<PublicServiceTmpl<MouseCursorSub>>,
    position: Option<PublicGenericService>,
    cursor_recorder: Option<std::thread::JoinHandle<()>>,
    #[cfg(target_os = "linux")]
    layout: Option<PublicGenericService>,
}
static DRIVER: OnceLock<Mutex<Driver>> = OnceLock::new();
// 最后一名观众退出时要完成原生线程回收，再允许同名显示服务重建。
static LIFECYCLE: Mutex<()> = Mutex::new(());
fn driver() -> &'static Mutex<Driver> {
    DRIVER.get_or_init(|| {
        Mutex::new(Driver {
            reference_policy: false,
            displays: HashMap::new(),
            connections: HashMap::new(),
            cursor: None,
            position: None,
            cursor_recorder: None,
            #[cfg(target_os = "linux")]
            layout: None,
        })
    })
}
// Serialize policy changes with subscribe/unsubscribe so a capture service can
// never start between validation and policy publication.
pub fn configure_reference_policy(version: u32, mode: u32, reserved: u32) -> i32 {
    if version != 1 || mode > 1 || reserved != 0 { return YD_ERR_ARG; }
    let _lifecycle = LIFECYCLE.lock().unwrap();
    let mut state = driver().lock().unwrap();
    let active = !state.connections.is_empty();
    set_reference_policy(&mut state.reference_policy, mode == 1, active)
}
fn set_reference_policy(current: &mut bool, requested: bool, active: bool) -> i32 {
    if active && *current != requested { return YD_ERR_STATE; }
    *current = requested;
    YD_OK
}

fn cache(conn: i32) -> Option<Shared> {
    driver().lock().unwrap().connections.get(&conn).cloned()
}

/// DRM已启用时几何来自已认证helper缓存，禁止先触发Display::all的Portal授权。
#[cfg(target_os = "linux")]
fn display_dimensions(display: i32) -> Result<(usize, usize), String> {
    #[cfg(target_os = "linux")]
    if let Some(displays) = crate::privileged::capture_geometry()? {
        let geometry = displays
            .get(usize::try_from(display).map_err(|_| "invalid display")?)
            .ok_or("DRM display not found")?;
        return Ok((geometry[0] as usize, geometry[1] as usize));
    }
    let displays = scrap::Display::all().map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    crate::privileged::refresh_user_input(&displays)?;
    let geometry = displays
        .get(usize::try_from(display).map_err(|_| "invalid display")?)
        .ok_or("display not found")?;
    Ok((geometry.width(), geometry.height()))
}

pub fn subscribe(display: i32, conn: i32, fps: u32, bitrate: u32, decoding: crate::video_negotiation::Decoding) -> i32 {
    let _lifecycle = LIFECYCLE.lock().unwrap();
    if !(1..=144).contains(&fps) || !(200_000..=100_000_000).contains(&bitrate) {
        return YD_ERR_ARG;
    }
    #[cfg(target_os = "linux")]
    let (width, height) = match display_dimensions(display) {
        Ok(geometry) => geometry,
        Err(error) => {
            log::error!("display geometry: {error}");
            return YD_ERR_STATE;
        }
    };
    #[cfg(not(target_os = "linux"))]
    let (width, height) = {
        let Ok(displays) = scrap::Display::all() else {
            return YD_ERR_STATE;
        };
        let Some(geometry) = displays.get(display as usize) else {
            return YD_ERR_ARG;
        };
        (geometry.width(), geometry.height())
    };
    let mut state = driver().lock().unwrap();
    if state.connections.contains_key(&conn) { return YD_ERR_ARG; }
    let mut viewers: Vec<_> = state.connections.values().map(|cache|cache.0.lock().unwrap().decoding).collect();
    viewers.push(decoding);
    let Some((common,chosen))=crate::video_negotiation::select(&viewers,crate::video_negotiation::available()) else {return YD_ERR_STATE;};
    // The codec context now receives the configured FPS, including its H.264
    // timing/level and per-frame rate-control budget. No nominal-30fps correction.
    let target = bitrate as f32 / 1000.0;
    let (mut low, mut high) = (0.2f32, 40.0f32);
    for _ in 0..16 {
        let mid = (low + high) * 0.5;
        let k = scrap::hwcodec::HwRamEncoder::bitrate("libx264", width, height, mid) as f32;
        if k < target {
            low = mid
        } else {
            high = mid
        }
    }
    {
        let mut qos = librustdesk::video_service::VIDEO_QOS.lock().unwrap();
        qos.on_connection_open(conn);
        qos.user_custom_fps(conn, fps);
        qos.user_auto_adjust_fps(conn, fps);
        qos.user_image_quality(conn, ((high * 50.0).round() as i32) << 8);
    }
    let shared = Arc::new((
        Mutex::new(Cache {
            decoding,codec:None,
            display,
            frames: VecDeque::new(),
            cursors: VecDeque::new(),
            last_key: None,
            last_cursor: None,
            pending: crate::video_window::Window::new(fps, bitrate / 1000),
            references: Default::default(),
            feedback: crate::video_feedback::Feedback::default(),
            metrics: crate::video_metrics::Metrics::default(),
            epoch: Instant::now(),
            last_pts: -1,
            refresh_at: Instant::now(),
            waiting_key: true,
            closed: false,
        }),
        Condvar::new(),
    ));
    crate::video_negotiation::apply(common,chosen);
    if state.connections.is_empty() {
        state.cursor_recorder = librustdesk::input_service::try_start_record_cursor_pos();
    }
    let service = state
        .displays
        .entry(display)
        .or_insert_with(|| {
            librustdesk::video_service::new(
                librustdesk::video_service::VideoSource::Monitor,
                display as usize,
            )
        })
        .clone();
    let cursor = state
        .cursor
        .get_or_insert_with(librustdesk::input_service::new_cursor)
        .clone();
    let position = state
        .position
        .get_or_insert_with(librustdesk::input_service::new_pos)
        .clone();
    state.connections.insert(conn, shared.clone());
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let (tv, mut rv) = tokio::sync::mpsc::unbounded_channel();
    let sub = librustdesk::ConnInner::new(conn, Some(tx), Some(tv));
    // 复用上游显示服务持续维护Wayland布局/uinput范围，而不是自建刷新线程。
    #[cfg(target_os = "linux")]
    if std::env::var(format!("{}_ENGINE_USER_UINPUT", env!("PRODUCT_ID").replace('-', "_"))).as_deref() == Ok("1") {
        let layout = state
            .layout
            .get_or_insert_with(librustdesk::display_service::new)
            .clone();
        PublicService::on_subscribe(&layout, sub.clone());
    }
    // Apply before the first subscriber starts capture. Existing viewers share
    // the same immutable process policy, including encoder rebuilds.
    service.set_option_bool(librustdesk::video_service::DESK_REFERENCE_CONTROL_OPTION,
        state.reference_policy);
    PublicService::on_subscribe(&service, sub.clone());
    PublicService::on_subscribe(&cursor, sub.clone());
    PublicService::on_subscribe(&position, sub);
    drop(state);
    crate::endpoint::subscribe(conn);
    std::thread::spawn(move || {
        #[cfg(windows)]
        let _capture_priority = if fps > 60 { crate::video_capture_priority::Guard::new() } else { None };
        let Ok(rt) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            return;
        };
        rt.block_on(async move {
            let mut timer = tokio::time::interval_at(
                tokio::time::Instant::now() + crate::video_feedback::INTERVAL,
                crate::video_feedback::INTERVAL,
            );
            timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                let msg = tokio::select! {
                    _ = timer.tick() => {
                        let mut c = shared.0.lock().unwrap();
                        if c.closed { break; }
                        let oldest = c.pending.oldest();
                        let (sample, stalled) = c.feedback.tick(oldest, Instant::now());
                        let summary = c.metrics.summary();
                        let (frames, bytes, blocked) = c.pending.usage();
                        let (budget, frame_limit, decoder_reserve) = (c.pending.budget_bytes(), c.pending.frame_limit(), c.pending.decoder_reserve());
                        let pacing_budget = c.pending.pacing_budget_bytes();
                        let (acked_frames, acked_bytes) = (c.metrics.frames, c.metrics.bytes);
                        drop(c);
                        let mut qos = librustdesk::video_service::VIDEO_QOS.lock().unwrap();
                        if let Some(delay) = sample { qos.user_network_delay(conn, delay); }
                        if let Some(elapsed) = stalled { qos.user_delay_response_elapsed(conn, elapsed); }
                        if std::env::var_os("DESK_VIDEO_QOS_DIAGNOSTICS").is_some() {
                            eprintln!("Desk video QoS: conn={conn} fps={} ack_delay_ms={sample:?} stalled_ms={stalled:?}", qos.fps());
                        }
                        if std::env::var_os("DESK_VIDEO_METRICS").is_some() {
                            eprintln!("Desk video metrics: {}", serde_json::json!({
                                "v": 1, "conn": conn, "fpsTarget": qos.fps(), "encoderTargetKbps": qos.bitrate(),
                                "atMs": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64,
                                "inflightFrames": frames, "inflightBytes": bytes, "blocked": blocked,
                                "windowBudgetBytes": budget, "windowFrameLimit": frame_limit, "decoderReserveFrames": decoder_reserve,
                                "windowPacingBudgetBytes": pacing_budget,
                                "ackedFrames": acked_frames, "ackedBytes": acked_bytes,
                                "samples": summary.samples, "sourceAckP50Ms": summary.p50_ms,
                                "sourceAckP95Ms": summary.p95_ms, "sourceAckMaxMs": summary.max_ms,
                                "ackGapP95Ms": summary.gap_p95_ms, "ackGapMaxMs": summary.gap_max_ms,
                                "stalledMs": stalled,
                            }));
                        }
                        let bitrate = qos.bitrate();
                        drop(qos);
                        let released = shared.0.lock().unwrap().pending.set_bitrate(bitrate);
                        if released {
                            librustdesk::video_service::notify_video_frame_fetched(display as usize, conn, None);
                        }
                        continue;
                    },
                    m=rx.recv()=>m,
                    m=rv.recv()=>m,
                };
                let Some((source_at, msg)) = msg else {
                    break;
                };
                let source_at = source_at.into_std();
                if let Some((bytes, shape)) = super::cursor_message(&msg) {
                    let mut c = shared.0.lock().unwrap();
                    if shape {
                        c.last_cursor = Some(bytes.clone());
                    }
                    if c.cursors.len() >= 8 {
                        c.cursors.pop_front();
                    }
                    c.cursors.push_back(bytes);
                    shared.1.notify_all();
                    continue;
                }
                if let Some(mut pictures) = super::encoded_pictures_from(&msg) {
                    let codec = pictures[0].3;
                    let mut c = shared.0.lock().unwrap();
                    if c.closed {
                        break;
                    }
                    if !c.accept_video(codec, source_at) {
                        drop(c);
                        librustdesk::video_service::notify_video_frame_fetched(display as usize,conn,None);
                        continue;
                    }
                    if c.waiting_key {
                        if let Some(first_key) = pictures.iter().position(|p| p.1) {
                            pictures.drain(..first_key);
                        } else {
                            drop(c);
                            librustdesk::video_service::notify_video_frame_fetched(display as usize,conn,None);
                            continue;
                        }
                    }
                    let first_pts = (c.epoch.elapsed().as_millis() as i64).max(c.last_pts + 1);
                    let reservations: Vec<_> = pictures.iter().enumerate().map(|(index,p)|
                        (first_pts + index as i64,source_at,p.0.len())).collect();
                    let credit = if pictures.len() > crate::video_window::MAX_FRAMES.saturating_sub(c.frames.len()) {
                        None
                    } else { c.pending.admit_batch(&reservations) };
                    let Some(release_sdk) = credit else {
                        if std::env::var_os("DESK_VIDEO_QOS_DIAGNOSTICS").is_some() {
                            let (frames, bytes, blocked) = c.pending.usage();
                            eprintln!("Desk video window reject: {}", serde_json::json!({
                                "atMs":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis(),
                                "pendingFrames":frames,"pendingBytes":bytes,"blocked":blocked,
                                "frameLimit":c.pending.frame_limit(),"queuedFrames":c.frames.len(),
                                "incomingPictures":reservations.len(),
                                "incomingBytes":reservations.iter().map(|picture|picture.2).sum::<usize>(),
                                "oldestAgeMs":c.pending.oldest().map(|at|Instant::now().saturating_duration_since(at).as_millis())
                            }));
                        }
                        c.invalidate_video();
                        drop(c);
                        request_refresh(conn);
                        continue;
                    };
                    for (picture,(pts,_,_)) in pictures.into_iter().zip(reservations) {
                        c.push_picture(&msg,picture,pts);
                    }
                    shared.1.notify_all();
                    drop(c);
                    if release_sdk {
                        librustdesk::video_service::notify_video_frame_fetched(display as usize, conn, None);
                    }
                } else if matches!(&msg.union,Some(base::message_proto::message::Union::VideoFrame(_))) {
                    // Invalid/oversized video must not strand the source credit.
                    // Releasing fetch ownership is not a browser decoded ACK.
                    request_refresh(conn);
                }
            }
        });
    });
    // X11 静止画面会持续 WouldBlock；上游仅在采到变化帧时处理 new_subscribes。
    // 业务层先拿首帧才开放 WS，原生订阅时就请求独立可解码的关键帧。
    // 是否需要重建由关键帧接口能力决定，不等 WS 加入再触发。
    request_refresh(conn)
}

pub fn ack(conn: i32, pts: i64) -> i32 {
    ack_inner(conn, pts, false)
}

pub fn ack_strict(conn: i32, pts: i64) -> i32 {
    ack_inner(conn, pts, true)
}

/// Versioned outcome: 0=decoded, 1=reset-retired, negative=rejected.
pub fn ack_v2(conn: i32, pts: i64) -> i32 {
    let Some(shared)=cache(conn) else { trace_ack_rejection(("cache-unavailable",0,0,0));return YD_ERR_STATE; };
    let mut c=shared.0.lock().unwrap();
    if c.closed {
        let (_,pending,retired,evictions)=c.pending.ack_diagnostics(pts);
        trace_ack_rejection(("closed",pending,retired,evictions));return YD_ERR_STATE;
    }
    if c.pending.take_retired(pts) { return 1; }
    let Some(ack)=c.pending.ack(pts) else {
        trace_ack_rejection(c.pending.ack_diagnostics(pts));
        return YD_ERR_STATE;
    };
    let display=c.display;let now=Instant::now();
    c.feedback.ack(ack.at,now);c.metrics.ack(ack.at,now,ack.frames,ack.bytes);
    drop(c);
    if ack.release_sdk { librustdesk::video_service::notify_video_frame_fetched(display as usize,conn,None); }
    YD_OK
}

fn trace_ack_rejection((relation,pending,retired,evictions):(&'static str,usize,usize,u64)) {
    if std::env::var(format!("{}_MEDIA_V2_DIAGNOSTICS", env!("PRODUCT_ID").replace('-', "_"))).as_deref()!=Ok("1") {return;}
    static REPORTS: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
    let ordinal=REPORTS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
    if ordinal<128 {
        eprintln!("media_v2_sdk_ack_rejection {}",serde_json::json!({"v":1,"ordinal":ordinal+1,
            "relation":relation,"pending":pending,"retired":retired,"retiredEvictions":evictions,
            "atUnixMs":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()}));
    }
}

fn ack_inner(conn: i32, pts: i64, strict: bool) -> i32 {
    let Some(shared) = cache(conn) else {
        return YD_ERR_STATE;
    };
    let mut c = shared.0.lock().unwrap();
    let Some(ack) = c.pending.ack(pts) else {
        return if strict { YD_ERR_STATE } else { YD_OK };
    };
    let display = c.display;
    let now = Instant::now();
    c.feedback.ack(ack.at, now);
    c.metrics.ack(ack.at, now, ack.frames, ack.bytes);
    drop(c);
    if ack.release_sdk {
        librustdesk::video_service::notify_video_frame_fetched(display as usize, conn, None);
    }
    YD_OK
}

// Host ledger validation must precede this internal operation. It is not an ACK:
// do not update feedback, decoded metrics, timestamps or latency samples.
pub fn discard(conn: i32, pts: &[i64]) -> i32 {
    let Some(shared) = cache(conn) else { return YD_ERR_STATE; };
    let mut c = shared.0.lock().unwrap();
    let Some(discard) = c.pending.settle_discard_batch(pts) else { return YD_ERR_STATE; };
    let display = c.display;
    drop(c);
    if discard.release_sdk {
        librustdesk::video_service::notify_video_frame_fetched(display as usize, conn, None);
    }
    YD_OK
}

pub fn is_fetched(conn: i32, pts: i64) -> i32 {
    let Some(shared) = cache(conn) else { return YD_ERR_STATE; };
    let c = shared.0.lock().unwrap();
    if c.closed { return YD_ERR_STATE; }
    i32::from(c.pending.is_fetched(pts))
}

pub fn request_refresh(conn: i32) -> i32 {
    let state = driver().lock().unwrap();
    let Some(current) = state.connections.get(&conn) else {
        return YD_ERR_STATE;
    };
    let display = current.0.lock().unwrap().display;
    let Some(service) = state.displays.get(&display) else {
        return YD_ERR_STATE;
    };
    let refresh_at = Instant::now();
    let mut affected = Vec::new();
    #[cfg(target_os = "linux")]
    let mut recently_healthy = false;
    // 刷新共享参考链时，所有观众都从新 IDR 开始，旧 delta 不再混进来。
    for (&id, shared) in &state.connections {
        let mut c = shared.0.lock().unwrap();
        if c.display != display {
            continue;
        }
        #[cfg(target_os = "linux")]
        if c.last_pts >= 0
            && c.epoch
                .elapsed()
                .as_millis()
                .saturating_sub(c.last_pts as u128)
                < 1000
        {
            recently_healthy = true;
        }
        c.invalidate_video();
        c.refresh_at = refresh_at;
        affected.push(id);
    }
    #[cfg(target_os = "linux")]
    if recently_healthy && std::env::var(format!("{}_ENGINE_DRM_ENABLED", env!("PRODUCT_ID").replace('-', "_"))).as_deref() == Ok("1") {
        // 仅已有观众一秒内实收有效帧时标记主动重建；不清除零帧/失败降级状态。
        librustdesk::desk_adapter_drm_note_healthy_client_refresh(display as usize);
    }
    // 先清理所有观众，再唤醒编码器。反过来会把刚产生的新 IDR 误判成旧包而丢掉。
    service.set_option_bool(librustdesk::video_service::OPTION_REQUEST_IDR, true);
    for id in affected {
        librustdesk::video_service::notify_video_frame_fetched(display as usize, id, None);
    }
    YD_OK
}
pub fn replay(conn: i32) -> i32 {
    let Some(shared) = cache(conn) else {
        return YD_ERR_STATE;
    };
    let mut c = shared.0.lock().unwrap();
    if let Some(key) = c.last_key.clone() {
        if c.pending.only(key.2) && (key.4.is_none() || c.references.can_replay_key(key.2)) {
            c.frames.clear();
            c.frames.push_back(key);
            shared.1.notify_all();
            return YD_OK;
        }
    }
    drop(c);
    request_refresh(conn)
}
pub fn replay_cursor(conn: i32) -> i32 {
    let Some(shared) = cache(conn) else {
        return YD_ERR_STATE;
    };
    let mut c = shared.0.lock().unwrap();
    if let Some(shape) = c.last_cursor.clone() {
        if c.cursors.len() >= 8 {
            c.cursors.pop_back();
        }
        c.cursors.push_front(shape);
        shared.1.notify_all();
    }
    YD_OK
}
pub fn poll_cursor(conn: i32, data: *mut u8, cap: usize) -> i32 {
    if data.is_null() {
        return YD_ERR_ARG;
    }
    let Some(shared) = cache(conn) else {
        return YD_ERR_STATE;
    };
    let mut c = shared.0.lock().unwrap();
    let Some(bytes) = c.cursors.front() else {
        return YD_ERR_EMPTY;
    };
    if bytes.len() > cap {
        return YD_ERR_ARG;
    }
    let len = bytes.len();
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), data, len);
    }
    c.cursors.pop_front();
    len as i32
}
pub fn poll(conn: i32, data: *mut u8, cap: usize, frame: *mut Frame, timeout: u64) -> i32 {
    poll_inner(conn, data, cap, frame, std::ptr::null_mut(), std::ptr::null_mut(), timeout)
}

pub fn poll_v2(conn: i32, data: *mut u8, cap: usize, frame: *mut Frame, codec: *mut u32, timeout: u64) -> i32 {
    if codec.is_null() { return YD_ERR_ARG; }
    poll_inner(conn, data, cap, frame, codec, std::ptr::null_mut(), timeout)
}

pub fn poll_v3(conn: i32, data: *mut u8, cap: usize, frame: *mut crate::FrameV3, timeout: u64) -> i32 {
    if frame.is_null() { return YD_ERR_ARG; }
    poll_inner(conn,data,cap,std::ptr::null_mut(),std::ptr::null_mut(),frame,timeout)
}

fn poll_inner(conn: i32, data: *mut u8, cap: usize, frame: *mut Frame, codec: *mut u32,
    reference_frame: *mut crate::FrameV3, timeout: u64) -> i32 {
    if data.is_null() || (frame.is_null() && reference_frame.is_null()) {
        return YD_ERR_ARG;
    }
    let Some(shared) = cache(conn) else {
        return YD_ERR_STATE;
    };
    let Some(deadline) = Instant::now().checked_add(Duration::from_millis(timeout)) else { return YD_ERR_ARG; };
    let mut c = shared.0.lock().unwrap();
    loop {
        if let Some(p) = c.frames.front() {
            // The legacy ABI is H.264-only. Never silently relabel another codec.
            if codec.is_null() && reference_frame.is_null() && p.3 != crate::video_codec_tag::VideoCodec::H264 { return YD_ERR_STATE; }
            if p.0.len() > cap {
                return YD_ERR_ARG;
            }
            unsafe {
                std::ptr::copy_nonoverlapping(p.0.as_ptr(), data, p.0.len());
                if !frame.is_null() { *frame = Frame {
                    len: p.0.len(),
                    key: i32::from(p.1),
                    pts: p.2,
                }; }
                if !codec.is_null() { *codec = p.3 as u32; }
                if !reference_frame.is_null() {
                    *reference_frame=crate::FrameV3::from_output(p.0.len(),p.1,p.3 as u32,p.2,p.4);
                }
            }
            let pts = p.2;
            c.frames.pop_front();
            c.pending.fetched(pts);
            return YD_OK;
        }
        if c.closed {
            return YD_ERR_STATE;
        }
        if Instant::now() >= deadline {
            return YD_ERR_EMPTY;
        }
        let (pair, _) = shared
            .1
            .wait_timeout(c, deadline.saturating_duration_since(Instant::now()))
            .unwrap();
        c = pair;
    }
}
pub fn unsubscribe(conn: i32) -> i32 {
    let _lifecycle = LIFECYCLE.lock().unwrap();
    crate::endpoint::unsubscribe(conn);
    let mut state = driver().lock().unwrap();
    let Some(shared) = state.connections.remove(&conn) else {
        return YD_OK;
    };
    let mut c = shared.0.lock().unwrap();
    let display = c.display;
    #[cfg(target_os = "linux")]
    let recently_healthy = c.last_pts >= 0
        && c.epoch
            .elapsed()
            .as_millis()
            .saturating_sub(c.last_pts as u128)
            < 1000;
    c.closed = true;
    shared.1.notify_all();
    drop(c);
    if let Some(s) = state.displays.get(&display) {
        PublicService::on_unsubscribe(s, conn);
    }
    if let Some(s) = &state.cursor {
        PublicService::on_unsubscribe(s, conn);
    }
    if let Some(s) = &state.position {
        PublicService::on_unsubscribe(s, conn);
    }
    #[cfg(target_os = "linux")]
    if let Some(s) = &state.layout {
        PublicService::on_unsubscribe(s, conn);
    }
    let viewers: Vec<_> = state.connections.values().map(|cache|cache.0.lock().unwrap().decoding).collect();
    if let Some((common,chosen))=crate::video_negotiation::select(&viewers,crate::video_negotiation::available()) {
        crate::video_negotiation::apply(common,chosen);
    }
    let mut retired: Vec<Box<dyn PublicService>> = Vec::new();
    if !state
        .connections
        .values()
        .any(|s| s.0.lock().unwrap().display == display)
    {
        if let Some(service) = state.displays.remove(&display) {
            retired.push(Box::new(service));
        }
    }
    let mut recorder = None;
    if state.connections.is_empty() {
        librustdesk::input_service::try_stop_record_cursor_pos();
        recorder = state.cursor_recorder.take();
        if let Some(service) = state.cursor.take() {
            retired.push(Box::new(service));
        }
        if let Some(service) = state.position.take() {
            retired.push(Box::new(service));
        }
        #[cfg(target_os = "linux")]
        {
            if let Some(service) = state.layout.take() {
                retired.push(Box::new(service));
            }
        }
    }
    drop(state);
    #[cfg(target_os = "linux")]
    if recently_healthy && std::env::var(format!("{}_ENGINE_DRM_ENABLED", env!("PRODUCT_ID").replace('-', "_"))).as_deref() == Ok("1") {
        // 已实收新帧的正常退出也不是故障，否则无保留观众的重复连接同样误触发flapping。
        librustdesk::desk_adapter_drm_note_healthy_client_refresh(display as usize);
    }
    // 上游按发送时的连接集合等待ACK；移除订阅不会自动释放该集合。
    // 关闭观众必须走其公开关闭通知，否则每次断连都会等待3秒流控期限，拖住其他观众。
    librustdesk::video_service::notify_video_frame_fetched_by_conn_id(conn, None);
    // 仅drop Arc并不会停止上游active循环，显式join避免每轮连接泄漏服务线程。
    // 已释放driver锁，接收线程可处理剩余消息；生命周期锁阻止新服务与旧清理竞态。
    for service in retired {
        service.join();
    }
    if let Some(recorder) = recorder {
        let _ = recorder.join();
    }
    librustdesk::video_service::VIDEO_QOS
        .lock()
        .unwrap()
        .on_connection_close(conn);
    YD_OK
}
pub fn close_all() -> i32 {
    let ids: Vec<_> = driver()
        .lock()
        .unwrap()
        .connections
        .keys()
        .copied()
        .collect();
    for id in ids {
        unsubscribe(id);
    }
    YD_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_policy_conflicts_leave_the_shared_mode_unchanged() {
        let mut mode = false;
        assert_eq!(set_reference_policy(&mut mode, true, false), YD_OK);
        assert_eq!(set_reference_policy(&mut mode, true, true), YD_OK);
        assert_eq!(set_reference_policy(&mut mode, false, true), YD_ERR_STATE);
        assert!(mode);
        // Closing the last viewer preserves the setting until explicitly changed.
        assert_eq!(set_reference_policy(&mut mode, true, false), YD_OK);
        assert_eq!(set_reference_policy(&mut mode, false, false), YD_OK);
        assert!(!mode);
        assert_eq!(set_reference_policy(&mut mode, true, true), YD_ERR_STATE);
        assert!(!mode);
    }

    #[test]
    fn reference_policy_rejects_invalid_ffi_values_before_accessing_driver() {
        for (version,mode,reserved) in [(0,0,0),(2,1,0),(1,2,0),(1,u32::MAX,0),(1,1,1)] {
            assert_eq!(crate::yd_engine_video_policy_v1(version,mode,reserved), YD_ERR_ARG);
        }
    }

    #[test]
    fn v3_poll_keeps_payload_and_reference_atomic_and_does_not_consume_failures() {
        use crate::{FrameV3,YD_ENGINE_REFERENCE_KNOWN,YD_ENGINE_REFERENCE_DISPOSABLE};
        use crate::video_codec_tag::VideoCodec;
        let now=Instant::now();let conn=987659;
        let mut pending=crate::video_window::Window::default();
        pending.admit(100,now,3).unwrap();pending.admit(101,now,2).unwrap();
        let known=Some(crate::video_reference_map::MappedReference {disposable:true,required_predecessor_pts:Some(90)});
        let shared=Arc::new((Mutex::new(Cache {
            decoding:crate::video_negotiation::Decoding::parse(7,3).unwrap(),codec:Some(VideoCodec::Av1),display:0,
            frames:VecDeque::from([(vec![1,2,3],false,100,VideoCodec::Av1,known),
                (vec![4,5],true,101,VideoCodec::Av1,None)]),cursors:VecDeque::new(),last_key:None,last_cursor:None,
            pending,references:Default::default(),feedback:Default::default(),metrics:Default::default(),
            epoch:now,last_pts:101,refresh_at:now,waiting_key:false,closed:false,
        }),Condvar::new()));
        driver().lock().unwrap().connections.insert(conn,shared.clone());
        let mut bytes=[77u8;8];
        let sentinel=FrameV3 {len:99,key:7,codec:77,pts:700,reference_flags:99,reserved:88,required_predecessor_pts:66};
        let mut output=sentinel;
        assert_eq!(crate::yd_engine_poll_v3(conn,bytes.as_mut_ptr(),1,&mut output,0),YD_ERR_ARG);
        assert_eq!(output,sentinel);assert_eq!(bytes,[77;8]);
        assert!(!shared.0.lock().unwrap().pending.is_fetched(100));
        assert_eq!(crate::yd_engine_poll_v3(conn,bytes.as_mut_ptr(),bytes.len(),std::ptr::null_mut(),0),YD_ERR_ARG);
        assert_eq!(crate::yd_engine_poll_v3(conn,std::ptr::null_mut(),bytes.len(),&mut output,0),YD_ERR_ARG);
        assert_eq!(output,sentinel);
        assert_eq!(crate::yd_engine_poll_v3(conn,bytes.as_mut_ptr(),bytes.len(),&mut output,0),YD_OK);
        assert_eq!(&bytes[..output.len],&[1,2,3]);
        assert_eq!((output.codec,output.pts,output.reference_flags,output.required_predecessor_pts,output.reserved),
            (3,100,YD_ENGINE_REFERENCE_KNOWN|YD_ENGINE_REFERENCE_DISPOSABLE,90,0));
        assert!(shared.0.lock().unwrap().pending.is_fetched(100));
        assert_eq!(crate::yd_engine_poll_v3(conn,bytes.as_mut_ptr(),bytes.len(),&mut output,0),YD_OK);
        assert_eq!(&bytes[..output.len],&[4,5]);
        assert_eq!((output.pts,output.key,output.reference_flags,output.required_predecessor_pts),(101,1,0,-1));
        let previous=output;let previous_bytes=bytes;
        assert_eq!(crate::yd_engine_poll_v3(conn,bytes.as_mut_ptr(),bytes.len(),&mut output,0),YD_ERR_EMPTY);
        assert_eq!(output,previous);assert_eq!(bytes,previous_bytes);
        shared.0.lock().unwrap().closed=true;
        assert_eq!(crate::yd_engine_poll_v3(conn,bytes.as_mut_ptr(),bytes.len(),&mut output,0),YD_ERR_STATE);
        assert_eq!(output,previous);assert_eq!(bytes,previous_bytes);
        driver().lock().unwrap().connections.remove(&conn);
    }

    #[test]
    fn shared_encoded_metadata_is_translated_into_each_viewer_queue_and_invalidated() {
        use scrap::codec::{Encoder,EncoderCfg};
        let now=Instant::now();
        let mut viewers=[100i64,900].map(|first|Cache {
            decoding:crate::video_negotiation::Decoding::parse(7,3).unwrap(),codec:None,display:0,
            frames:VecDeque::new(),cursors:VecDeque::new(),last_key:None,last_cursor:None,
            pending:Default::default(),references:Default::default(),feedback:Default::default(),
            metrics:Default::default(),epoch:now,last_pts:first-1,refresh_at:now,waiting_key:true,closed:false,
        });
        let mut encoder=Encoder::new(EncoderCfg::AOM(scrap::aom::AomEncoderConfig {
            width:64,height:64,quality:1.0,keyframe_interval:None,
        }),false).unwrap();
        assert!(encoder.codec.configure_non_reference().unwrap());
        let layout=encoder.yuvfmt();let pixels=vec![128u8;layout.stride.iter().sum::<usize>()*layout.h];
        for index in 0..4i64 {
            if index==2 {assert!(encoder.codec.request_non_reference().unwrap());}
            let video=encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels),index*10).unwrap();
            let mut message=base::message_proto::Message::new();message.set_video_frame(video);
            let shared=librustdesk::video_service::desk_adapter_video_reference_message(message,&encoder);
            for (viewer,first) in viewers.iter_mut().zip([100i64,900]) {
                let picture=super::super::encoded_pictures_from(&shared).unwrap().remove(0);
                assert!(viewer.accept_video(picture.3,now));
                viewer.pending.admit(first+index,now,picture.0.len()).unwrap();
                viewer.push_picture(&shared,picture,first+index);
                let reference=viewer.frames.back().unwrap().4.unwrap();
                assert_eq!(reference.disposable,index==2);
                let expected=match index {0=>None,1=>Some(first),_=>Some(first+1)};
                assert_eq!(reference.required_predecessor_pts,expected);
            }
        }
        for viewer in &mut viewers {
            assert!(!viewer.references.can_replay_key(viewer.last_key.as_ref().unwrap().2));
            viewer.invalidate_video();
            assert!(viewer.frames.is_empty());assert!(viewer.last_key.is_none());
            assert!(viewer.waiting_key);assert_eq!(viewer.pending.usage().0,0);
            assert!(viewer.references.map(40,viewer.last_pts+1,false,Some(scrap::codec::EncodedReferenceMetadata {
                key:false,disposable:true,required_predecessor_pts:Some(30),
            })).is_none());
            assert!(viewer.references.map(0,viewer.last_pts+2,true,Some(scrap::codec::EncodedReferenceMetadata {
                key:true,disposable:false,required_predecessor_pts:None,
            })).is_some());
        }
    }

    #[test]
    fn codec_tagged_poll_preserves_codec_and_legacy_poll_never_relabels_it() {
        use crate::video_codec_tag::VideoCodec;
        let conn = 987658;
        let now = Instant::now();
        let mut pending = crate::video_window::Window::default();
        pending.admit(111, now, 3).unwrap();
        let shared = Arc::new((Mutex::new(Cache {
            decoding:crate::video_negotiation::Decoding::LEGACY,codec:None,
            display:0, frames:VecDeque::from([(vec![1,2,3],true,111,VideoCodec::Hevc,None)]),
            cursors:VecDeque::new(),last_key:None,last_cursor:None,pending,
            references:Default::default(),
            feedback:Default::default(),metrics:Default::default(),epoch:now,last_pts:111,
            refresh_at:now,waiting_key:false,closed:false,
        }),Condvar::new()));
        driver().lock().unwrap().connections.insert(conn,shared.clone());
        let mut data=[0u8;8];let mut frame=Frame {len:99,key:0,pts:0};let mut codec=77u32;
        assert_eq!(poll(conn,data.as_mut_ptr(),data.len(),&mut frame,0),YD_ERR_STATE);
        assert!(!shared.0.lock().unwrap().pending.is_fetched(111));
        assert_eq!(poll_v2(conn,data.as_mut_ptr(),1,&mut frame,&mut codec,0),YD_ERR_ARG);
        assert_eq!((frame.len,codec),(99,77));
        assert!(!shared.0.lock().unwrap().pending.is_fetched(111));
        assert_eq!(poll_v2(conn,data.as_mut_ptr(),data.len(),&mut frame,std::ptr::null_mut(),0),YD_ERR_ARG);
        assert_eq!(poll_v2(conn,data.as_mut_ptr(),data.len(),&mut frame,&mut codec,0),YD_OK);
        assert_eq!(codec,VideoCodec::Hevc as u32);assert_eq!(&data[..frame.len],&[1,2,3]);
        assert!(shared.0.lock().unwrap().pending.is_fetched(111));
        {
            let mut cache=shared.0.lock().unwrap();
            cache.pending.admit(112,now,2).unwrap();
            cache.frames.push_back((vec![4,5],false,112,VideoCodec::H264,None));
        }
        assert_eq!(poll(conn,data.as_mut_ptr(),data.len(),&mut frame,0),YD_OK);
        assert_eq!(&data[..frame.len],&[4,5]);assert_eq!(frame.pts,112);
        {
            let mut cache=shared.0.lock().unwrap();
            cache.codec=Some(VideoCodec::H264);
            assert!(!cache.accept_codec(VideoCodec::Hevc));
            assert!(cache.pending.is_fetched(112));
            cache.decoding=crate::video_negotiation::Decoding::parse(3,2).unwrap();
            assert!(!cache.accept_video(VideoCodec::Hevc,now-Duration::from_millis(1)));
            assert_eq!(cache.codec,Some(VideoCodec::H264));
            assert!(cache.pending.is_fetched(112));
            assert!(cache.accept_codec(VideoCodec::Hevc));
            assert!(!cache.pending.is_fetched(112));assert!(cache.waiting_key);
            assert!(cache.frames.is_empty());assert!(cache.last_key.is_none());
        }
        assert_eq!(ack_v2(conn,112),1);
        assert_eq!(ack_v2(conn,112),YD_ERR_STATE);
        assert_eq!(shared.0.lock().unwrap().metrics.frames,0);
        driver().lock().unwrap().connections.remove(&conn);
    }

    #[test]
    fn strict_ack_and_discard_do_not_forge_decode_feedback() {
        let conn = 987655;
        let now = Instant::now();
        let mut pending = crate::video_window::Window::default();
        for pts in [10,20,30] { pending.admit(pts,now,100).unwrap(); }
        pending.fetched(10); pending.fetched(20);
        let shared = Arc::new((Mutex::new(Cache {
            decoding:crate::video_negotiation::Decoding::LEGACY,codec:None,
            display:0, frames:VecDeque::new(), cursors:VecDeque::new(), last_key:None,
            last_cursor:None, pending, feedback:Default::default(), metrics:Default::default(),
            references:Default::default(),
            epoch:now, last_pts:30, refresh_at:now, waiting_key:false, closed:false,
        }),Condvar::new()));
        driver().lock().unwrap().connections.insert(conn,shared.clone());
        assert_eq!(is_fetched(conn,10),1);
        assert_eq!(is_fetched(conn,30),0);
        assert_eq!(is_fetched(conn,9),0);
        assert_eq!(ack_strict(conn,9),YD_ERR_STATE);
        assert_eq!(ack(conn,9),YD_OK); // Historical v1 semantics remain intact.
        assert_eq!(discard(conn,&[20]),YD_ERR_STATE); // No genuine bootstrap ACK.
        assert_eq!(ack_strict(conn,10),YD_OK);
        assert_eq!(is_fetched(conn,10),0);
        {
            let mut c = shared.0.lock().unwrap();
            assert_eq!((c.metrics.frames,c.metrics.bytes),(1,100));
            assert!(c.feedback.tick(None,now).0.is_some());
        }
        assert_eq!(discard(conn,&[20,30]),YD_ERR_STATE); // Entire batch: 30 unfetched.
        assert_eq!(shared.0.lock().unwrap().pending.usage().0,2);
        assert_eq!(discard(conn,&[20]),YD_OK);
        assert_eq!(is_fetched(conn,20),0);
        assert_eq!(discard(conn,&[20]),YD_ERR_STATE);
        assert_eq!(ack_strict(conn,20),YD_ERR_STATE);
        assert_eq!(ack_strict(conn,30),YD_ERR_STATE);
        {
            let mut c = shared.0.lock().unwrap();
            assert_eq!((c.metrics.frames,c.metrics.bytes),(1,100));
            assert!(c.feedback.tick(None,now).0.is_none());
            c.pending.fetched(30);
        }
        assert_eq!(ack_strict(conn,30),YD_OK);
        assert_eq!(shared.0.lock().unwrap().metrics.frames,2);
        {
            let mut c=shared.0.lock().unwrap();
            c.pending.admit(40,now,100).unwrap();c.pending.fetched(40);
            c.pending.clear();
            c.pending.admit(50,now,100).unwrap();c.pending.fetched(50);
        }
        assert_eq!(ack_v2(conn,40),1);
        assert_eq!(ack_v2(conn,40),YD_ERR_STATE);
        assert_eq!(ack_v2(conn,999),YD_ERR_STATE);
        assert_eq!(shared.0.lock().unwrap().metrics.frames,2);
        assert_eq!(shared.0.lock().unwrap().pending.usage().0,1);
        assert_eq!(ack_v2(conn,50),YD_OK);
        assert_eq!(shared.0.lock().unwrap().metrics.frames,3);
        driver().lock().unwrap().connections.remove(&conn);
        assert_eq!(is_fetched(conn,30),YD_ERR_STATE);
        assert_eq!(ack_strict(conn,30),YD_ERR_STATE);
    }

    #[test]
    fn shared_qos_recovers_after_the_slow_viewer_leaves() {
        fn fresh<T: Default>(_: &T) -> T { T::default() }
        let mut qos = fresh(&*librustdesk::video_service::VIDEO_QOS.lock().unwrap());
        let (fast, slow) = (987652, 987653);
        for conn in [fast, slow] {
            qos.on_connection_open(conn);
            qos.user_custom_fps(conn, 144);
            qos.user_auto_adjust_fps(conn, 144);
            qos.user_image_quality(conn, 100 << 8);
        }
        qos.new_display("shared-feedback-test".into());
        qos.set_support_changing_quality("shared-feedback-test", true);
        qos.store_bitrate(8000);
        // The pinned controller's startup guard uses wall time. This private
        // instance neither starts capture nor mutates the global controller.
        std::thread::sleep(Duration::from_millis(3100));
        for _ in 0..12 {
            qos.user_network_delay(fast, 25);
            qos.user_network_delay(slow, 25);
        }
        assert_eq!(qos.fps(), 144);
        // First healthy replies can initialize bitrate adaptation. Let its
        // existing cooldown elapse before demanding a congestion response.
        std::thread::sleep(Duration::from_millis(3100));
        let healthy_ratio = qos.ratio();
        for _ in 0..6 {
            qos.user_network_delay(fast, 25);
            qos.user_network_delay(slow, 425);
        }
        assert!(qos.ratio() < healthy_ratio, "shared QoS must reduce bitrate first");
        assert!(qos.fps() < 144, "slow viewer must reduce the shared capture rate");
        for _ in 0..12 { qos.user_network_delay(fast, 25); }
        assert!(qos.fps() < 144, "fast replies must not hide the remaining slow viewer");
        qos.on_connection_close(slow);
        assert_eq!(qos.fps(), 144, "departed viewer must not leave a stale shared FPS limit");
        qos.on_connection_close(fast);
    }

    #[test]
    fn video_feedback_drives_sdk_full_rate_congestion_timeout_and_recovery() {
        fn fresh<T: Default>(_: &T) -> T { T::default() }
        // A private instance of the actual pinned SDK controller, not a copy of its rules.
        let mut qos = fresh(&*librustdesk::video_service::VIDEO_QOS.lock().unwrap());
        let conn = 987654;
        qos.on_connection_open(conn);
        qos.user_custom_fps(conn, 144);
        qos.user_auto_adjust_fps(conn, 144);
        qos.user_image_quality(conn, 100 << 8);
        qos.new_display("feedback-test".into());
        qos.set_support_changing_quality("feedback-test", true);
        qos.store_bitrate(8000);
        // SDK uses a wall clock for its startup guard and bitrate cooldown.
        std::thread::sleep(Duration::from_millis(3100));
        let mut feedback = crate::video_feedback::Feedback::default();
        let start = Instant::now();
        let mut tick = 0;
        let mut reply = |feedback: &mut crate::video_feedback::Feedback, delay: u64| {
            tick += 1;
            let now = start + Duration::from_secs(tick);
            feedback.ack(now - Duration::from_millis(delay), now);
            let (sample, stalled) = feedback.tick(None, now);
            assert!(stalled.is_none());
            sample.unwrap()
        };
        for _ in 0..12 {
            let delay = reply(&mut feedback, 25);
            qos.user_network_delay(conn, delay);
        }
        assert_eq!(qos.fps(), 144, "healthy feedback must retain the configured cap");
        std::thread::sleep(Duration::from_millis(3100));
        let initial_ratio = qos.ratio();
        for _ in 0..6 {
            let delay = reply(&mut feedback, 425);
            qos.user_network_delay(conn, delay);
        }
        assert!(qos.ratio() < initial_ratio, "SDK must reduce bitrate on sustained queueing");
        assert!(qos.fps() < 144, "persistent congestion must also reduce capture FPS");
        for _ in 0..12 {
            let delay = reply(&mut feedback, 25);
            qos.user_network_delay(conn, delay);
        }
        assert_eq!(qos.fps(), 144);
        let stopped_at = start + Duration::from_secs(tick);
        let (_, stalled) = feedback.tick(Some(stopped_at), stopped_at + Duration::from_secs(4));
        qos.user_delay_response_elapsed(conn, stalled.unwrap());
        assert!(qos.fps() < 144, "missing ACKs must engage the SDK timeout brake");
        // The late reply closes the braked interval; subsequent good replies recover.
        qos.user_network_delay(conn, 4000);
        for _ in 0..12 { qos.user_network_delay(conn, 25); }
        assert_eq!(qos.fps(), 144);
        qos.on_connection_close(conn);
    }
}
