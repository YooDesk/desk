//! desk 会话：采集 → 编码 → `hbb.Message` 帧广播，以及输入注入。
//!
//! 状态机（与设计一致）：
//! `created` → `connecting` → `transport_ready` → `active` → `closing` → `closed`
//! 采集/编码初始化失败进入 `failed` 终态；关闭是幂等的。
//!
//! 引擎模式下，同一显示器的会话共享编码服务与 QoS，各自持有 `InputSink` 和有界帧订阅。
//! 慢观众参与共享降级；独立订阅队列不代表独立编码或吞吐隔离。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use tokio::sync::broadcast;

use super::events::{
    initial_snapshot, ClosedPayload, EventBus, EventEnvelope, EventKind, SnapshotSource,
};
use super::model::{SessionInfo, SessionState, SessionStateKind, TargetAuthentication};
use crate::access::{AccessContext, Clock};
use crate::desk::encode::{EncodedFrame, EncoderSettings, H264Encoder};
use crate::desk::{Backend, InputSink};
use crate::desk::video_codec_tag::VideoCodec;
use crate::json::{codes, ApiError};

fn endpoint_rule(action: &str) -> Option<(&'static [&'static str], Option<&'static str>)> {
    let read = Some("files.read");
    let write = Some("files.write");
    Some(match action {
        "video.codecs" => (&["action", "video_codecs"], Some("screen.view")),
        "input.release" | "privacy.get" => (&["action"], None),
        "files.roots" => (&["action"], read),
        "files.list" | "files.download" => (&["action", "path", "root_id"], read),
        "files.upload" => (&["action", "path", "size", "root_id"], write),
        "files.create" | "files.delete" => (&["action", "path", "kind", "root_id"], write),
        "files.rename" => (&["action", "path", "name", "root_id"], write),
        "files.read" => (&["action", "transfer_id", "offset"], read),
        "files.commit" => (&["action", "transfer_id"], write),
        "files.cancel" => (&["action", "transfer_id"], read),
        "privacy.set" => (&["action", "enabled"], None),
        "chat.read" => (&["action", "after"], None),
        "chat.audit.start" | "chat.audit.stop" => (&["action"], None),
        "chat.send" => (&["action", "message_id", "text"], None),
        _ => return None,
    })
}

pub(crate) fn authorize_endpoint<'request>(
    value: &'request serde_json::Value,
    context: &AccessContext,
) -> Result<&'request str, ApiError> {
    let action = value["action"].as_str().unwrap_or_default();
    let (keys, scope) = endpoint_rule(action)
        .ok_or_else(|| ApiError::invalid_request("unknown endpoint action"))?;
    let fields = value.as_object().ok_or_else(|| ApiError::invalid_request("invalid endpoint fields"))?;
    let optional_root = keys.contains(&"root_id") && !fields.contains_key("root_id");
    let valid_root = fields.get("root_id").is_none_or(|root| {
        root.as_str().is_some_and(|id| {
            matches!(id, "default" | "system")
                || id.strip_prefix("drive-").is_some_and(|drive| matches!(drive.as_bytes(), [b'A'..=b'Z']))
        })
    });
    let audit = fields.contains_key("audit") && matches!(action, "files.upload" | "files.download") && value["audit"].is_boolean();
    if !valid_root || fields.len() + usize::from(optional_root) != keys.len() + usize::from(audit)
        || fields.keys().any(|key| !keys.contains(&key.as_str()) && !(audit && key == "audit"))
    {
        return Err(ApiError::invalid_request("invalid endpoint fields"));
    }
    // Cancel only releases an existing transfer owned by this session.
    if let Some(scope) = scope {
        if action != "files.cancel" || !context.has_scope("files.write") {
            context.require_scope(scope)?;
        }
    }
    Ok(action)
}

fn lock_recover<Value>(mutex: &Mutex<Value>) -> std::sync::MutexGuard<'_, Value> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Match the native 18-frame window so brief writer scheduling gaps do not lose H.264 references.
pub const FRAME_CHANNEL_CAPACITY: usize = 18;

/// 光标通道容量：光标变化不需要保留历史，多出的直接丢弃。
pub const CURSOR_CHANNEL_CAPACITY: usize = 4;
/// 音频订阅与已知格式快照：新观众必须先收到格式。
pub type AudioSubscription = (broadcast::Receiver<Arc<Vec<u8>>>, Option<Arc<Vec<u8>>>);

/// 采集轮询超时；超时表示画面无变化，不产生帧。
const CAPTURE_TIMEOUT: Duration = Duration::from_millis(120);
const STREAM_ATTACH_TIMEOUT: Duration = Duration::from_secs(30);
const STREAM_RECONNECT_WINDOW: Duration = Duration::from_secs(5);
const EXCLUSIVE_STREAM_BUSY: &str = "exclusive video stream already attached";

/// 默认会话上限：本机单用户场景，限制并发采集占用。
pub const DEFAULT_MAX_SESSIONS: usize = 5;

/// 会话所有权：只允许创建它的本地访问会话访问。
#[derive(Debug, Clone, PartialEq, Eq)]
struct Owner {
    access_session_id: u64,
    principal_id: String,
}

struct InputDeadline {
    timeout: Option<Duration>,
    last_input: Option<Instant>,
}

impl InputDeadline {
    fn expired(&self) -> bool {
        self.last_input.zip(self.timeout).is_some_and(|(last, timeout)| last.elapsed() >= timeout)
    }

    fn record_success(&mut self) {
        if self.last_input.is_some() && !self.expired() {
            self.last_input = Some(Instant::now());
        }
    }
}

struct InputLease {
    deadline: Arc<Mutex<InputDeadline>>,
    access_session_id: u64,
    expires_at: SystemTime,
}

#[derive(Eq, Hash, PartialEq)]
enum InputOwner {
    Connector(String),
    Local(u64),
}

fn input_timeout() -> Result<Option<Duration>, ApiError> {
    let Some(raw) = crate::product_env::var_os("DESK_IDLE_SECONDS") else {
        return Ok(None);
    };
    match raw.to_str().and_then(|value| value.parse::<u64>().ok()) {
        Some(seconds @ 0..=86400) => Ok(Some(Duration::from_secs(seconds))),
        _ => Err(ApiError::forbidden("invalid desktop idle policy")),
    }
}

/// 会话运行数据。
#[derive(Debug)]
struct Runtime {
    state: SessionStateKind,
    revision: u64,
    stream_available: bool,
    target_authentication: TargetAuthentication,
    closed_reason: Option<String>,
    stream_generation: u64,
    audit_start: Option<(SystemTime, Instant)>,
    audit_disconnect: Option<Instant>,
}

impl Runtime {
    fn new() -> Self {
        Self {
            state: SessionStateKind::Created,
            revision: 1,
            stream_available: false,
            target_authentication: TargetAuthentication::Unknown,
            closed_reason: None,
            stream_generation: 0,
            audit_start: None,
            audit_disconnect: None,
        }
    }

    fn transition(&mut self, state: SessionStateKind, stream_available: bool) -> u64 {
        if state.is_terminal() && self.audit_start.is_some() {
            self.audit_disconnect.get_or_insert_with(Instant::now);
        }
        self.state = state;
        self.stream_available = stream_available;
        self.revision += 1;
        self.revision
    }
}

/// desk 会话。
pub struct DeskSession {
    chat_approval: Option<Arc<super::file_approval::Broker>>,
    chat_change: tokio::sync::Mutex<()>,
    file_approval: Option<(Arc<super::file_approval::Broker>, super::file_approval::Permissions)>,
    encoder_settings: EncoderSettings,
    audit: Option<Arc<super::intranet_audit::AuditQueue>>,
    id: uuid::Uuid,
    owner: Owner,
    url_base: UrlBase,
    target_id: String,
    display: u32,
    read_only: bool,
    video_codecs: Option<Vec<VideoCodec>>,
    reduced_video_codecs: Mutex<Option<Vec<VideoCodec>>>,
    native_video: bool,
    chat: Arc<super::chat::ChatRoom>,
    runtime: Mutex<Runtime>,
    events: EventBus,
    /// 已编码的 `hbb.Message` 字节。
    frames: broadcast::Sender<Arc<Vec<u8>>>,
    frame_references: crate::desk::video_reference::FrameReferences,
    exclusive_video: AtomicBool,
    stream_changes: tokio::sync::Notify,
    /// 光标消息（`hbb.Message.cursor_data`/`cursor_position`），与帧共用同一 WS。
    cursors: broadcast::Sender<Arc<Vec<u8>>>,
    /// 请求采集线程发送一次关键帧快照（新观众需要可解码的起始帧）。
    keyframe_requests: std::sync::mpsc::SyncSender<()>,
    /// 请求采集线程重发当前光标形状（新观众需要可绘制内容）。
    cursor_requests: std::sync::mpsc::SyncSender<()>,
    input: Mutex<Option<Box<dyn InputSink>>>,
    stop: AtomicBool,
    closed: tokio::sync::watch::Sender<bool>,
    /// 采集线程是否已结束（用于关闭时等待资源回收）。
    worker_done: Mutex<Option<std::sync::mpsc::Receiver<()>>>,
    created_at: SystemTime,
    access_expires_at: Mutex<SystemTime>,
    input_deadline: Option<Arc<Mutex<InputDeadline>>>,
    /// 创建时固定的后端能力；会话存续期间不变。
    capabilities: crate::desk::DeskCapabilities,
    /// 剪贴板访问；`None` 表示后端不支持。
    clipboard: Mutex<Option<Box<dyn crate::desk::Clipboard>>>,
    /// 最近一次**从系统读到**的剪贴板内容，用于避免重复上报。
    ///
    /// 只由 `clipboard_read` 更新：写入是控制端→被控端方向，不代表远端用户复制了内容，
    /// 因此写入不能置位这里，否则紧接着的读取会被误判为“未变化”。
    last_clipboard: Mutex<Option<crate::desk::ClipboardContent>>,
    audio: broadcast::Sender<Arc<Vec<u8>>>,
    audio_format: Mutex<Option<Arc<Vec<u8>>>>,
    #[cfg(feature = "desk-engine")]
    engine_conn: i32,
    endpoint_lock: Mutex<super::intranet_audit::Transfers>,
    #[cfg(feature = "desk-engine")]
    media_lock: Mutex<()>,
}

impl std::fmt::Debug for DeskSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeskSession")
            .field("id", &self.id)
            .field("target_id", &self.target_id)
            .field("display", &self.display)
            .finish()
    }
}

/// 会话操作需要的路径前缀信息，用于生成 event/stream URL。
#[derive(Debug, Clone)]
pub struct UrlBase {
    /// 产品前缀，例如 `/<product_id>`。
    pub product_id: String,
}

impl UrlBase {
    fn session_url(&self, id: uuid::Uuid, suffix: &str) -> String {
        format!(
            "/{}/webclient/desk/api/v2/sessions/{}/{}",
            self.product_id, id, suffix
        )
    }
}

impl SnapshotSource for DeskSession {
    fn snapshot(&self) -> Option<SessionInfo> {
        // 已关闭的会话仍可读取快照（幂等 GET），但 stream 不可用。
        Some(self.info())
    }

    fn state(&self) -> Option<(SessionStateKind, u64, bool, TargetAuthentication)> {
        let runtime = lock_recover(&self.runtime);
        Some((
            runtime.state,
            runtime.revision,
            runtime.stream_available,
            runtime.target_authentication,
        ))
    }
}

pub(crate) struct ExclusiveVideoStream(Arc<DeskSession>);
#[cfg(feature = "desk-engine")]
impl ExclusiveVideoStream {
    pub(crate) fn session(&self) -> &DeskSession { &self.0 }
}
impl Drop for ExclusiveVideoStream {
    fn drop(&mut self) {
        self.0.exclusive_video.store(false,Ordering::Release);
        self.0.stream_changes.notify_waiters();
    }
}

impl DeskSession {
    pub(crate) async fn change_chat_audit(self: &Arc<Self>, enable: bool, context: &AccessContext) -> Result<(), ApiError> {
        let broker = self.chat_approval.as_ref().ok_or_else(|| ApiError::forbidden("not a managed session"))?;
        let _change = self.chat_change.try_lock().map_err(|_| ApiError::state_conflict("chat approval pending"))?;
        self.require_active_endpoint()?;
        if enable {
            if self.read_only || self.chat.audit_owner().is_some() {
                return Err(ApiError::state_conflict("chat audit unavailable"));
            }
            let remaining = context.expires_at.min(context.absolute_expires_at).duration_since(SystemTime::now())
                .map_err(|_| ApiError::forbidden("chat access expired"))?;
            let permissions = super::file_approval::Permissions::default();
            tokio::select! {
                biased;
                _ = self.closed() => return Err(ApiError::forbidden("session closed")),
                _ = tokio::time::sleep(remaining) => return Err(ApiError::forbidden("chat access expired")),
                result = permissions.approve(broker, self.id, "chat.audit", "chat.audit.start") => result?,
            }
        }
        let _guard = self.lock_active(&self.endpoint_lock)?;
        self.chat.set_audit(self, enable)
    }

    pub(super) fn record_chat(&self, message: &super::chat::ChatMessage) {
        if let Some(audit) = &self.audit {
            if self.require_active_endpoint().is_ok() {
                audit.record_chat(&self.owner.principal_id, self.id, message);
            }
        }
    }

    pub(crate) async fn approve_file(&self, action: &str, context: &AccessContext) -> Result<(), ApiError> {
        if !action.starts_with("files.") || action == "files.cancel" {
            return Ok(());
        }
        let Some((broker, permissions)) = &self.file_approval else {
            return if context.has_scope("files.confirm") {
                Err(ApiError::forbidden("file approval unavailable"))
            } else {
                Ok(())
            };
        };
        let direction = match action {
            // Binary uploads have no JSON endpoint rule.
            "files.write" => "files.write",
            _ => endpoint_rule(action).and_then(|(_, scope)| scope)
                .ok_or_else(|| ApiError::forbidden("unknown file action"))?,
        };
        self.require_active_endpoint()?;
        if self.read_only && direction == "files.write" {
            return Err(ApiError::forbidden("session is read-only"));
        }
        let remaining = context.expires_at.min(context.absolute_expires_at)
            .duration_since(SystemTime::now()).map_err(|_| ApiError::forbidden("file access expired"))?;
        tokio::select! {
            biased;
            _ = self.closed() => return Err(ApiError::forbidden("session closed")),
            _ = tokio::time::sleep(remaining) => return Err(ApiError::forbidden("file access expired")),
            result = permissions.approve(broker, self.id, direction, action) => result?,
        }
        self.require_active_endpoint()?;
        if SystemTime::now() >= context.expires_at.min(context.absolute_expires_at) {
            return Err(ApiError::forbidden("file access expired"));
        }
        Ok(())
    }

    pub(crate) fn video_reference(&self,frame:&Arc<Vec<u8>>,pts:i64)->Option<crate::desk::video_reference::VideoReference> {
        self.frame_references.get(frame,pts)
    }
    fn reduce_video_codecs(&self, codecs: Vec<VideoCodec>) -> Result<serde_json::Value,ApiError> {
        if !self.native_video { return Err(ApiError::unsupported_feature("video codec updates require native video")); }
        #[cfg(feature = "desk-engine")]
        let _media=lock_recover(&self.media_lock);
        self.require_active_endpoint()?;
        let mut current=lock_recover(&self.reduced_video_codecs);
        require_codec_subset(current.as_deref(),&codecs)?;
        if current.as_ref()==Some(&codecs) { return Ok(serde_json::json!({"changed":false})); }
        #[cfg(feature = "desk-engine")]
        {
            let decoding = crate::desk::engine::VideoDecoding::from_codecs(&codecs)?;
            crate::desk::engine::EngineBackend.video_codecs_v2(self.engine_conn,decoding)?;
            *current=Some(codecs);
            Ok(serde_json::json!({"changed":true}))
        }
        #[cfg(not(feature = "desk-engine"))]
        Err(ApiError::unsupported_feature("video codec updates require native video"))
    }

    pub(crate) fn supports_legacy_media(&self) -> bool {
        self.video_codecs.as_ref().is_none_or(|codecs| codecs.as_slice() == [VideoCodec::H264])
    }

    fn allows_video_codec(&self, codec: VideoCodec) -> bool {
        self.video_codecs.as_ref().map_or(codec == VideoCodec::H264,|codecs| codecs.contains(&codec))
    }
    /// 会话能力（后端能力与只读限制取交集后的结果）。
    pub fn capabilities(&self) -> crate::desk::DeskCapabilities {
        let mut capabilities = self.capabilities.clone();
        if self.read_only {
            capabilities.pointer = false;
            capabilities.keyboard = false;
            capabilities.clipboard_write = false;
            capabilities.privacy_screen = false;
        }
        capabilities
    }

    /// 当前光标通道的订阅者数量（诊断用）。
    pub fn cursor_receiver_count(&self) -> usize {
        self.cursors.receiver_count()
    }

    /// 订阅光标/位置消息。
    ///
    /// 形状只在变化时产生，且可能在订阅之前就已发出（广播不保留历史）；
    /// 因此订阅时主动请求重发一次当前形状，否则新观众永远没有可绘制内容。
    pub fn subscribe_cursors(&self) -> broadcast::Receiver<Arc<Vec<u8>>> {
        let receiver = self.cursors.subscribe();
        let _ = self.cursor_requests.try_send(());
        receiver
    }

    /// 读取目标剪贴板；内容未变化返回 `Ok(None)`。
    pub fn clipboard_read(&self) -> Result<Option<crate::desk::ClipboardContent>, ApiError> {
        self.with_clipboard(false, |reader| {
            let content = reader.read()?;
            if let Some(content) = &content {
                let mut last = lock_recover(&self.last_clipboard);
                if last.as_ref() == Some(content) {
                    return Ok(None);
                }
                *last = Some(content.clone());
            }
            Ok(content)
        })
    }

    /// 写入目标剪贴板；只读会话明确拒绝。
    pub fn clipboard_write(&self, content: &crate::desk::ClipboardContent) -> Result<(), ApiError> {
        self.with_clipboard(true, |writer| writer.write(content))
    }

    fn with_clipboard<Output>(
        &self,
        write: bool,
        operation: impl FnOnce(&mut dyn crate::desk::Clipboard) -> Result<Output, ApiError>,
    ) -> Result<Output, ApiError> {
        self.require_active_endpoint()?;
        if write && self.read_only {
            return Err(ApiError::forbidden("session is read-only"));
        }
        let mut clipboard = lock_recover(&self.clipboard);
        self.require_active_endpoint()?;
        let clipboard = clipboard.as_deref_mut().ok_or_else(|| {
            ApiError::unsupported_feature("clipboard is not available")
        })?;
        operation(clipboard)
    }

    fn lock_active<'lock, State>(&self, lock: &'lock Mutex<State>) -> Result<std::sync::MutexGuard<'lock, State>, ApiError> {
        self.require_active_endpoint()?;
        let guard = lock_recover(lock);
        self.require_active_endpoint()?;
        Ok(guard)
    }

    fn capture_active(&self, attach_deadline: &mut Option<std::time::Instant>) -> bool {
        self.expire_unattached_stream(attach_deadline);
        if self.stop.load(Ordering::SeqCst) {
            return false;
        }
        if self.input_deadline.as_ref().is_some_and(|deadline| lock_recover(deadline).expired()) {
            self.close("input_idle_timeout");
            return false;
        }
        if SystemTime::now() >= *lock_recover(&self.access_expires_at) {
            tracing::info!(session = %self.id, "访问到期，结束 desk 会话");
            self.close("access_expired");
            return false;
        }
        true
    }

    fn poll_cursor(&self, source: &mut dyn crate::desk::CursorSource, replay: bool) {
        if replay {
            source.resend_shape();
        }
        match source.poll() {
            Ok(Some(frame)) => {
                for message in cursor_messages(&frame) {
                    let _ = self.cursors.send(Arc::new(message));
                }
            }
            Ok(None) => {}
            Err(err) => tracing::debug!(session = %self.id, %err, replay, "读取光标失败"),
        }
    }

    /// 扩展操作只允许访问存续且未到期的会话。
    fn require_active_endpoint(&self) -> Result<(), ApiError> {
        if self.stop.load(Ordering::SeqCst)
            || self.input_deadline.as_ref().is_some_and(|deadline| lock_recover(deadline).expired())
            || SystemTime::now() >= *lock_recover(&self.access_expires_at)
        {
            return Err(ApiError::state_conflict("session is closed or expired"));
        }
        Ok(())
    }

    /// 订阅 Opus 数据并返回格式快照。
    pub fn subscribe_audio(&self) -> AudioSubscription {
        let rx = self.audio.subscribe();
        let format = lock_recover(&self.audio_format).clone();
        (rx, format)
    }

    /// 会话拥有扩展操作；关闭与写入串行，不能在收尾后重新打开隐私屏。
    pub fn endpoint(&self, value: &serde_json::Value) -> Result<serde_json::Value, ApiError> {
        let _transfers = self.lock_active(&self.endpoint_lock)?;
        let action = value["action"].as_str().unwrap_or("");
        if action == "video.codecs" {
            let codecs=parse_codec_reduction(value)?;
            return self.reduce_video_codecs(codecs);
        }
        if action == "input.release" {
            if let Some(sink) = lock_recover(&self.input).as_mut()
            {
                sink.release_all();
            }
            return Ok(serde_json::json!({"released": true}));
        }
        if action.starts_with("chat.") {
            let mut response = self.chat.endpoint(value, self.read_only, self.id)?;
            if action == "chat.read" && self.chat_approval.is_some() && !self.read_only {
                response["chat_audit"] = (self.chat.audit_owner() == Some(self.id)).into();
            }
            return Ok(response);
        }
        #[cfg(feature = "desk-engine")]
        {
            if self.read_only && (action == "privacy.set"
                || matches!(endpoint_rule(action), Some((_, Some("files.write")))))
            {
                return Err(ApiError::forbidden("session is read-only"));
            }
            let mut transfers = _transfers;
            let mut request;
            let payload = if value.get("audit").is_some() {
                request = value.clone();
                request.as_object_mut().unwrap().remove("audit");
                &request
            } else { value };
            let mut result = crate::desk::engine::EngineBackend.endpoint(self.engine_conn, payload);
            if self.audit.is_some() && self.file_approval.is_some() {
                match action {
                    "files.list" | "files.roots" => {
                        if let Ok(response) = &mut result {
                            response["file_audit_available"] = true.into();
                        }
                    }
                    "files.upload" | "files.download" if value["audit"] == true => {
                        if let (Some((_, permissions)), Ok(response)) = (&self.file_approval, &result) {
                            if permissions.audit_allowed(action == "files.upload") {
                                transfers.begin(value, response);
                            }
                        }
                    }
                    "files.commit" | "files.cancel" => {
                        if let Some(id) = value["transfer_id"].as_i64().and_then(|id| i32::try_from(id).ok()) {
                            match &result {
                                Ok(reply) if reply["committed"] == true => transfers.finish(id, "success", reply["name"].as_str(), self),
                                Ok(reply) if reply["cancelled"] == true => transfers.finish(id, "cancelled", None, self),
                                Err(_) => transfers.failed(id),
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
            result
        }
        #[cfg(not(feature = "desk-engine"))]
        {
            let _ = value;
            Err(ApiError::unsupported_feature("endpoint extensions require desk-engine"))
        }
    }

    #[cfg(feature = "desk-engine")]
    pub(crate) fn write_file_block(&self, id: i32, offset: u64, bytes: &[u8]) -> Result<(), ApiError> {
        let mut transfers = self.lock_active(&self.endpoint_lock)?;
        if self.read_only {
            return Err(ApiError::forbidden("session is read-only"));
        }
        crate::desk::engine::rpc::write_file_block(self.engine_conn, id, offset, bytes)
            .inspect_err(|_| transfers.failed(id))
    }

    #[cfg(feature = "desk-engine")]
    pub(crate) fn read_file_block(&self, id: i32, offset: u64) -> Result<(Vec<u8>, bool), ApiError> {
        let mut transfers = self.lock_active(&self.endpoint_lock)?;
        let result = crate::desk::engine::rpc::read_file_block(self.engine_conn, id, offset)
            .inspect_err(|_| transfers.failed(id))?;
        if result.1 { transfers.finish(id, "success", None, self); }
        Ok(result)
    }

    pub(super) fn record_file(&self, file: serde_json::Value) {
        if let Some(audit) = &self.audit {
            audit.record_file(&self.owner.principal_id, self.id, file);
        }
    }

    /// 流控绑定本会话，和关闭串行；只读观众也必须能够确认视频。
    pub fn ack_video(&self, pts: i64) -> Result<(), ApiError> {
        #[cfg(feature = "desk-engine")]
        {
            let _guard = self.lock_active(&self.media_lock)?;
            crate::desk::engine::EngineBackend.ack_video(self.engine_conn, pts)
        }
        #[cfg(not(feature = "desk-engine"))]
        {
            let _ = pts;
            self.require_active_endpoint()
        }
    }

    #[cfg(feature = "desk-engine")]
    pub(crate) fn ack_video_v2(&self, pts: i64) -> Result<bool, ApiError> {
        let _guard = self.lock_active(&self.media_lock)?;
        crate::desk::engine::EngineBackend.ack_video_v2(self.engine_conn,pts)
    }

    /// Internal v2 discard after stream ledger validation; no client PTS API.
    #[cfg(feature = "desk-engine")]
    pub(crate) fn discard_video(&self, pts: &[i64]) -> Result<(), ApiError> {
        let _guard = self.lock_active(&self.media_lock)?;
        crate::desk::engine::EngineBackend.discard_video(self.engine_conn, pts)
    }

    /// Snapshot only: discard/ACK operations still revalidate SDK ownership atomically.
    #[cfg(feature = "desk-engine")]
    pub(crate) fn video_is_fetched(&self, pts: i64) -> Result<bool, ApiError> {
        let _guard = self.lock_active(&self.media_lock)?;
        crate::desk::engine::EngineBackend.video_is_fetched(self.engine_conn, pts)
    }

    /// 参考帧链中断时请求完整 IDR，而不是继续播放损坏的 delta。
    pub fn refresh_video(&self) -> Result<(), ApiError> {
        #[cfg(not(feature = "desk-engine"))]
        self.require_active_endpoint()?;
        #[cfg(feature = "desk-engine")]
        {
            let _guard = self.lock_active(&self.media_lock)?;
            crate::desk::engine::EngineBackend.refresh_video(self.engine_conn)?;
        }
        #[cfg(not(feature = "desk-engine"))]
        let _ = self.keyframe_requests.try_send(());
        Ok(())
    }

    /// 会话 id。
    pub fn id(&self) -> uuid::Uuid {
        self.id
    }

    /// 会话创建时刻。
    pub fn created_at(&self) -> SystemTime {
        self.created_at
    }

    /// 当前快照（对外入口）。
    pub fn info(&self) -> SessionInfo {
        let runtime = lock_recover(&self.runtime);
        let stream_available = runtime.stream_available
            && matches!(
                runtime.state,
                SessionStateKind::TransportReady
                    | SessionStateKind::Active
                    | SessionStateKind::Authenticating
                    | SessionStateKind::WaitingChallenge
            );
        SessionInfo {
            business_session_id: self.id,
            capability: "desk",
            target_id: self.target_id.clone(),
            state: runtime.state,
            state_revision: runtime.revision.to_string(),
            stream_available,
            target_authentication: runtime.target_authentication,
            stream_profile: crate::proto::PROFILE,
            features: self.capabilities().features(),
            event_url: self.url_base.session_url(self.id, "events/"),
            stream_url: stream_available.then(|| self.url_base.session_url(self.id, "stream/")),
            access_mode: "local",
            access_expires_at: *lock_recover(&self.access_expires_at),
        }
    }

    /// 订阅事件：先发首包快照，之后接收状态事件。
    pub fn subscribe_events(
        &self,
    ) -> Result<(EventEnvelope, broadcast::Receiver<Arc<EventEnvelope>>), ApiError> {
        let (snapshot, _revision) = initial_snapshot(self)?;
        let envelope = EventEnvelope::new(self.id, 1, EventKind::Snapshot { payload: snapshot });
        Ok((envelope, self.events.subscribe()))
    }

    /// 订阅帧；返回接收者与当前是否可流。
    pub fn subscribe_frames(&self) -> Result<broadcast::Receiver<Arc<Vec<u8>>>, ApiError> {
        self.subscribe_frames_mode(false)
    }

    pub(crate) fn subscribe_frames_v2(self: &Arc<Self>) -> Result<(broadcast::Receiver<Arc<Vec<u8>>>, Arc<ExclusiveVideoStream>), ApiError> {
        let receiver = self.subscribe_frames_mode(true)?;
        Ok((receiver,Arc::new(ExclusiveVideoStream(self.clone()))))
    }

    /// 重订阅只等待旧独占流真实释放；不提前占用订阅，不延长授权。
    pub(crate) async fn subscribe_frames_reopen(self: &Arc<Self>, exclusive: bool, reopen: bool)
        -> Result<(broadcast::Receiver<Arc<Vec<u8>>>, Option<Arc<ExclusiveVideoStream>>), ApiError>
    {
        let deadline = tokio::time::sleep(Duration::from_millis(500));
        tokio::pin!(deadline);
        loop {
            let changed = self.stream_changes.notified();
            tokio::pin!(changed);
            let _ = changed.as_mut().enable();
            let result = if exclusive {
                self.subscribe_frames_v2().map(|(receiver, guard)| (receiver, Some(guard)))
            } else {
                self.subscribe_frames().map(|receiver| (receiver, None))
            };
            match result {
                Ok(subscription) => return Ok(subscription),
                Err(error) => {
                    if !reopen || error.message != EXCLUSIVE_STREAM_BUSY { return Err(error); }
                    tokio::select! {
                        biased;
                        _ = self.closed() => return Err(ApiError::state_conflict("stream is not available")),
                        _ = &mut deadline => return Err(error),
                        _ = &mut changed => {}
                    }
                }
            }
        }
    }

    pub(crate) fn notify_stream_retired(&self) { self.stream_changes.notify_waiters(); }

    fn subscribe_frames_mode(&self, exclusive: bool) -> Result<broadcast::Receiver<Arc<Vec<u8>>>, ApiError> {
        let mut runtime = lock_recover(&self.runtime);
        if self.exclusive_video.load(Ordering::Acquire) || (exclusive && self.frames.receiver_count() != 0) {
            return Err(ApiError::state_conflict(EXCLUSIVE_STREAM_BUSY));
        }
        if !runtime.stream_available || runtime.audit_disconnect.is_some_and(|at| at.elapsed() >= STREAM_RECONNECT_WINDOW) {
            return Err(ApiError::state_conflict("stream is not available"));
        }
        runtime.stream_generation = runtime.stream_generation.checked_add(1)
            .ok_or_else(|| ApiError::state_conflict("stream generation exhausted"))?;
        runtime.audit_disconnect = None;
        let receiver = self.frames.subscribe();
        if runtime.stream_generation == 1 {
            if let Some(audit) = &self.audit {
                let started = SystemTime::now();
                runtime.audit_start = Some((started, Instant::now()));
                audit.record(&self.owner.principal_id, self.id, started, None);
            }
        }
        if exclusive { self.exclusive_video.store(true,Ordering::Release); }
        // 与最后订阅者退出后的关闭判断共用runtime锁，避免检查后新订阅被误关。
        drop(runtime);
        // 静态桌面不会产生增量更新，新观众必须收到一次 IDR 快照才能开画。
        // 请求是有界通道，满了说明采集线程已经在处理，直接复用其结果。
        let _ = self.keyframe_requests.try_send(());
        Ok(receiver)
    }

    /// 最后一条画面流退出后释放采集/输入；events连接不延长业务生命周期。
    pub fn close_if_no_streams(&self) {
        self.close_when("stream_disconnected", true, None);
    }

    /// Only a currently idle subscription generation may start a cleanup grace period.
    pub(crate) fn idle_stream_generation(&self) -> Option<u64> {
        let mut runtime = lock_recover(&self.runtime);
        if self.frames.receiver_count() != 0 || runtime.state.is_terminal() {
            return None;
        }
        if runtime.audit_start.is_some() {
            runtime.audit_disconnect.get_or_insert_with(Instant::now);
        }
        Some(runtime.stream_generation)
    }

    pub(crate) fn stream_reconnect_grace(&self, media: bool) -> Duration {
        if media || self.audit.is_some() { STREAM_RECONNECT_WINDOW } else { Duration::ZERO }
    }

    pub(crate) fn close_idle_stream_generation(&self, generation: u64) {
        self.close_when("stream_disconnected", true, Some(generation));
    }

    /// Wait for a terminal session, including one closed before subscription.
    pub async fn closed(&self) {
        let mut closed = self.closed.subscribe();
        let _ = closed.wait_for(|value| *value).await;
    }

    fn expire_unattached_stream(&self, deadline: &mut Option<std::time::Instant>) {
        if deadline.is_some_and(|deadline| std::time::Instant::now() >= deadline) {
            *deadline = None;
            self.close_when("stream_attach_timeout", true, None);
        }
    }

    /// 注入鼠标输入；只读会话明确拒绝。
    pub fn mouse(&self, input: crate::desk::input::MouseInput) -> Result<(), ApiError> {
        self.with_input(|sink| sink.mouse(input))
    }

    /// 注入键盘输入。
    pub fn key(&self, input: crate::desk::input::KeyInput) -> Result<(), ApiError> {
        self.with_input(|sink| sink.key(input))
    }

    fn with_input(&self, send: impl FnOnce(&mut dyn InputSink) -> Result<(), ApiError>) -> Result<(), ApiError> {
        if self.read_only {
            return Err(ApiError::forbidden("session is read-only"));
        }
        let runtime = lock_recover(&self.runtime);
        if runtime.state != SessionStateKind::Active
            && runtime.state != SessionStateKind::TransportReady
        {
            return Err(ApiError::state_conflict("session is not active"));
        }
        drop(runtime);
        let mut guard = lock_recover(&self.input);
        self.require_active_endpoint()?;
        let sink = guard.as_mut().ok_or_else(|| ApiError::state_conflict("input not available"))?;
        send(sink.as_mut())?;
        if let Some(deadline) = &self.input_deadline {
            lock_recover(deadline).record_success();
        }
        Ok(())
    }

    /// 空闲续期后同步访问截止时间。
    pub fn update_access_expiry(&self, expires_at: SystemTime, lease_version: u64) {
        *lock_recover(&self.access_expires_at) = expires_at;
        let revision = {
            let mut runtime = lock_recover(&self.runtime);
            runtime.revision += 1;
            runtime.revision
        };
        self.events.publish(EventEnvelope::new(
            self.id,
            revision,
            EventKind::AccessRenewed {
                payload: super::events::RenewedPayload {
                    lease_version: lease_version.to_string(),
                    expires_at,
                    state_revision: revision.to_string(),
                },
            },
        ));
    }

    /// 关闭会话：幂等；停止采集、释放输入、广播关闭事件。
    pub fn close(&self, reason: &str) {
        self.close_when(reason, false, None);
    }

    fn close_when(&self, reason: &str, only_without_streams: bool, generation: Option<u64>) {
        let revision = {
            let mut runtime = lock_recover(&self.runtime);
            if generation.is_some_and(|value| value != runtime.stream_generation)
                || (only_without_streams && self.frames.receiver_count() != 0)
                || runtime.state.is_terminal()
            {
                return;
            }
            let revision = runtime.transition(SessionStateKind::Closed, false);
            runtime.closed_reason = Some(reason.to_string());
            self.stop.store(true, Ordering::SeqCst);
            self.closed.send_replace(true);
            revision
        };
        #[cfg(feature = "desk-engine")]
        {
            let _guard = lock_recover(&self.endpoint_lock);
            let engine = crate::desk::engine::EngineBackend;
            if engine.endpoint(self.engine_conn, &serde_json::json!({"action":"privacy.get"}))
                .is_ok_and(|value| value["enabled"] == true)
            {
                if let Err(err) = engine.endpoint(
                    self.engine_conn,
                    &serde_json::json!({"action":"privacy.set","enabled":false}),
                ) {
                    tracing::warn!(%err, "隐私屏恢复失败");
                }
            }
        }
        self.finish_close(revision, reason);
    }

    fn finish_close(&self, revision: u64, reason: &str) {
        if let Some(audit) = &self.audit {
            lock_recover(&self.endpoint_lock).close(self);
            self.chat.stop_audit(self.id);
            let ended = {
                let mut runtime = lock_recover(&self.runtime);
                runtime.audit_start.take().map(|(started, clock)| {
                    started + runtime.audit_disconnect.unwrap_or_else(Instant::now).saturating_duration_since(clock)
                })
            };
            if let Some(ended) = ended {
                audit.record(&self.owner.principal_id, self.id, ended, Some(reason));
            }
        }
        // 释放输入：先抬起所有按下的键/按钮，避免目标机卡住。
        if let Some(mut sink) = lock_recover(&self.input).take() {
            sink.release_all();
        }
        self.events.publish(EventEnvelope::new(
            self.id,
            revision,
            EventKind::Closed {
                payload: ClosedPayload {
                    reason: reason.to_string(),
                },
            },
        ));
    }

    /// 等待采集线程退出（关闭时调用，确保资源回收）。
    pub fn join_worker(&self, timeout: Duration) {
        let receiver = lock_recover(&self.worker_done).take();
        if let Some(receiver) = receiver {
            let _ = receiver.recv_timeout(timeout);
        }
    }

    fn publish_stream_ready(&self) {
        if let Some(deadline) = &self.input_deadline {
            lock_recover(deadline).last_input.get_or_insert_with(Instant::now);
        }
        self.publish_state(SessionStateKind::TransportReady, true);
        self.publish_state(SessionStateKind::Active, true);
    }

    /// 标记流可用并广播状态变化。
    fn publish_state(&self, state: SessionStateKind, stream_available: bool) {
        let (revision, target_authentication) = {
            let mut runtime = lock_recover(&self.runtime);
            if runtime.state.is_terminal() {
                return;
            }
            let revision = runtime.transition(state, stream_available);
            if state.is_terminal() {
                self.closed.send_replace(true);
            }
            (revision, runtime.target_authentication)
        };
        self.events.publish(EventEnvelope::new(
            self.id,
            revision,
            EventKind::State {
                payload: SessionState {
                    state,
                    state_revision: revision.to_string(),
                    stream_available,
                    target_authentication,
                },
            },
        ));
    }

    fn fail(&self, reason: &str) {
        let revision = {
            let mut runtime = lock_recover(&self.runtime);
            if runtime.state.is_terminal() {
                return;
            }
            self.stop.store(true, Ordering::SeqCst);
            self.closed.send_replace(true);
            runtime.target_authentication = TargetAuthentication::Failed;
            runtime.transition(SessionStateKind::Failed, false)
        };
        self.finish_close(revision, reason);
    }

    fn owned_by(&self, context: &AccessContext) -> bool {
        self.owner.access_session_id == context.session_id
            && self.owner.principal_id == context.principal.principal_id
    }
}

#[derive(Clone, Copy)]
struct ManagedPolicy {
    timeout: Option<Duration>,
    encoder: EncoderSettings,
}

/// desk 会话管理器。
pub struct DeskSessionManager {
    pub(crate) file_approvals: Arc<super::file_approval::Broker>,
    pub(crate) audit: Arc<super::intranet_audit::AuditQueue>,
    managed: Mutex<Option<ManagedPolicy>>,
    backend: Arc<dyn Backend>,
    clock: Arc<dyn Clock>,
    sessions: Mutex<HashMap<uuid::Uuid, Arc<DeskSession>>>,
    input_leases: Mutex<HashMap<InputOwner, InputLease>>,
    input_timeout: Result<Option<Duration>, ApiError>,
    chats: Mutex<HashMap<String, Arc<super::chat::ChatRoom>>>,
    max_sessions: usize,
    product_id: String,
    encoder_settings: EncoderSettings,
}

impl std::fmt::Debug for DeskSessionManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeskSessionManager")
            .field("backend", &self.backend.name())
            .field("max_sessions", &self.max_sessions)
            .finish()
    }
}

impl DeskSessionManager {
    /// 创建管理器。
    pub fn new(backend: Arc<dyn Backend>) -> Self {
        Self::with_settings(
            backend,
            EncoderSettings::default(),
            DEFAULT_MAX_SESSIONS,
            env!("PRODUCT_ID"),
        )
    }

    /// 指定编码参数、会话上限与产品 id。
    pub fn with_settings(
        backend: Arc<dyn Backend>,
        encoder_settings: EncoderSettings,
        max_sessions: usize,
        product_id: &str,
    ) -> Self {
        Self {
            backend,
            clock: Arc::new(crate::access::SystemClock),
            sessions: Mutex::new(HashMap::new()),
            audit: Arc::default(),
            file_approvals: Arc::default(),
            managed: Mutex::new(None),
            input_leases: Mutex::new(HashMap::new()),
            input_timeout: input_timeout(),
            chats: Mutex::new(HashMap::new()),
            max_sessions: max_sessions.max(1),
            product_id: product_id.to_string(),
            encoder_settings,
        }
    }

    pub(crate) fn set_managed_policy(&self, seconds: u64, fps: u32, bitrate_kbps: u32) -> Result<(), ApiError> {
        if seconds > 86400 || !matches!(fps, 0 | 10..=120) || !matches!(bitrate_kbps, 0 | 1000..=100000) {
            return Err(ApiError::invalid_request("invalid managed desktop policy"));
        }
        let mut encoder = self.encoder_settings;
        if fps != 0 {
            encoder.fps = fps;
        }
        if bitrate_kbps != 0 {
            encoder.bitrate_bps = bitrate_kbps * 1000;
        }
        // Explicit local zero disables the timer. Only managed desktops default to 15 minutes.
        let timeout = if seconds == 0 {
            self.input_timeout.clone()?.unwrap_or(Duration::from_secs(900))
        } else {
            Duration::from_secs(seconds)
        };
        let timeout = (!timeout.is_zero()).then_some(timeout);
        let leases = lock_recover(&self.input_leases);
        *lock_recover(&self.managed) = Some(ManagedPolicy { timeout, encoder });
        for (owner, lease) in leases.iter() {
            if matches!(owner, InputOwner::Connector(_)) {
                let mut deadline = lock_recover(&lease.deadline);
                if !deadline.expired() {
                    deadline.timeout = timeout;
                }
            }
        }
        Ok(())
    }

    fn managed_policy(&self, context: &AccessContext) -> Option<ManagedPolicy> {
        if context.principal.principal_id.starts_with("connector:") {
            *lock_recover(&self.managed)
        } else {
            None
        }
    }

    fn input_deadline(&self, context: &AccessContext) -> Result<Option<Arc<Mutex<InputDeadline>>>, ApiError> {
        let now = self.clock.now();
        let mut leases = lock_recover(&self.input_leases);
        let key = match context.principal.principal_id.strip_prefix("connector:") {
            Some(remote) => InputOwner::Connector(remote.to_owned()),
            None => InputOwner::Local(context.session_id),
        };
        if let Some(lease) = leases.get_mut(&key) {
            lease.access_session_id = context.session_id;
            lease.expires_at = lease.expires_at.max(context.expires_at);
            if lock_recover(&lease.deadline).expired() {
                return Err(ApiError::forbidden("input_idle_timeout"));
            }
            return Ok(Some(lease.deadline.clone()));
        }
        let managed = self.managed_policy(context);
        let timeout = match managed {
            Some(policy) => policy.timeout,
            None => self.input_timeout.clone()?.filter(|duration| !duration.is_zero()),
        };
        if timeout.is_none() && managed.is_none() {
            return Ok(None);
        }
        leases.retain(|_, lease| lease.expires_at > now || Arc::strong_count(&lease.deadline) > 1);
        if leases.len() >= 4096 {
            return Err(ApiError::forbidden("desktop idle tracking capacity reached"));
        }
        let deadline = Arc::new(Mutex::new(InputDeadline { timeout, last_input: None }));
        leases.insert(key, InputLease {
            deadline: deadline.clone(),
            access_session_id: context.session_id,
            expires_at: context.expires_at,
        });
        Ok(Some(deadline))
    }

    /// 聊天按访问会话隔离，并在业务重连时保留；过期房间不无限积累。
    pub fn chat_for(
        &self,
        context: &AccessContext,
    ) -> Result<Arc<super::chat::ChatRoom>, ApiError> {
        let mut chats = lock_recover(&self.chats);
        chats.retain(|_, room| !room.is_closed());
        if let Some(room) = chats.get(&context.principal.principal_id) {
            room.join(context.session_id, context.expires_at);
            return Ok(room.clone());
        }
        if chats.len() >= 64 {
            return Err(ApiError::new(
                503,
                codes::INTERNAL,
                "chat room limit reached",
            ));
        }
        let room = super::chat::ChatRoom::new(context.expires_at);
        room.join(context.session_id, context.expires_at);
        chats.insert(context.principal.principal_id.clone(), room.clone());
        Ok(room)
    }

    /// 本机管理页读取各主体的有界聊天快照。
    pub fn chat_rooms(&self) -> serde_json::Value {
        let mut chats = lock_recover(&self.chats);
        chats.retain(|_, room| !room.is_closed());
        serde_json::json!({"rooms": chats.iter().filter_map(|(id, room)| room.read(0).ok().map(|history| {
            serde_json::json!({"conversation_id": id, "history": history, "chat_audit": room.audit_owner().is_some()})
        })).collect::<Vec<_>>()})
    }

    /// 本机管理入口只向已经存在的房间发言，不能匿名建立远程会话。
    pub fn chat_reply(
        &self,
        conversation: &str,
        message_id: uuid::Uuid,
        text: &str,
    ) -> Result<serde_json::Value, ApiError> {
        let chats = lock_recover(&self.chats);
        let room = chats
            .get(conversation)
            .ok_or_else(|| ApiError::not_found("chat conversation not found"))?;
        Ok(serde_json::json!({"message": room.append(message_id, "host", text)?}))
    }

    /// 后端引用，用于能力响应。
    pub fn backend(&self) -> &Arc<dyn Backend> {
        &self.backend
    }

    /// 显示器列表。
    pub fn displays(&self) -> Result<Vec<crate::desk::DisplayGeometry>, ApiError> {
        self.backend.displays()
    }

    /// 当前会话数。
    pub fn session_count(&self) -> usize {
        lock_recover(&self.sessions).len()
    }

    fn check_capacity(&self, count: usize) -> Result<(), ApiError> {
        if count >= self.max_sessions {
            return Err(ApiError::capacity_exceeded("too many desk sessions")
                .retryable(true));
        }
        Ok(())
    }

    /// 创建 desk 会话并启动采集线程。
    ///
    /// Options include explicit decoder formats; omission preserves H264.
    pub fn create(
        &self,
        context: &AccessContext,
        target_id: &str,
        options: &CreateOptions,
    ) -> Result<Arc<DeskSession>, ApiError> {
        if target_id != "local" {
            return Err(ApiError::not_found("desk target must be \"local\""));
        }
        #[cfg(feature = "desk-engine")]
        let native_video = self.backend.as_any_engine().is_some();
        #[cfg(not(feature = "desk-engine"))]
        let native_video = false;
        if !native_video && options.video_codecs.as_ref().is_some_and(|codecs| !codecs.contains(&VideoCodec::H264)) {
            return Err(ApiError::new(400,codes::UNSUPPORTED_FEATURE,"backend requires H264 decoding"));
        }
        let input_deadline = self.input_deadline(context)?;
        let display = match &options.display_id {
            None => 0u32,
            Some(value) => value
                .parse::<u32>()
                .map_err(|_| ApiError::invalid_request("invalid display_id"))?,
        };
        if !self.backend.accepts_display(display)? {
            return Err(ApiError::not_found("display not found"));
        }
        {
            let mut sessions = lock_recover(&self.sessions);
            // 清理已关闭会话，保证上限只统计活跃会话。
            sessions.retain(|_, session| {
                let runtime = lock_recover(&session.runtime);
                !runtime.state.is_terminal()
            });
            self.check_capacity(sessions.len())?;
        }

        // 输入注入器与采集器不同：前者只在 HTTP 请求线程上被调用（受 Mutex 保护），
        // 不涉及 D3D11 线程亲和，可以在这里创建并尽早暴露平台错误。
        let input: Option<Box<dyn InputSink>> =
            if options.read_only || !self.backend.supports_input() {
                None
            } else {
                Some(self.backend.create_input()?)
            };
        let id = uuid::Uuid::new_v4();
        let (frame_tx, _) = broadcast::channel(FRAME_CHANNEL_CAPACITY);
        let (cursor_tx, _) = broadcast::channel(CURSOR_CHANNEL_CAPACITY);
        let (keyframe_tx, keyframe_rx) = std::sync::mpsc::sync_channel(1);
        let (cursor_request_tx, cursor_request_rx) = std::sync::mpsc::sync_channel(1);
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        let capabilities = self.backend.capabilities();
        let clipboard = self.backend.clipboard();
        let (audio_tx, _) = broadcast::channel(32);

        let policy = self.managed_policy(context);
        let session = Arc::new(DeskSession {
            chat_approval: policy.map(|_| self.file_approvals.clone()),
            chat_change: Default::default(),
            file_approval: context.has_scope("files.confirm").then(|| (self.file_approvals.clone(), Default::default())),
            encoder_settings: policy.map_or(self.encoder_settings, |policy| policy.encoder),
            audit: policy.map(|_| self.audit.clone()),
            id,
            owner: Owner {
                access_session_id: context.session_id,
                principal_id: context.principal.principal_id.clone(),
            },
            url_base: UrlBase { product_id: self.product_id.clone() },
            target_id: target_id.to_string(),
            display,
            read_only: options.read_only || input.is_none(),
            video_codecs: options.video_codecs.clone(),
            reduced_video_codecs: Mutex::new(options.video_codecs.clone()),
            native_video,
            chat: self.chat_for(context)?,
            runtime: Mutex::new(Runtime::new()),
            events: EventBus::new(16),
            frames: frame_tx,
            frame_references:Default::default(),
            exclusive_video: AtomicBool::new(false),
            stream_changes: tokio::sync::Notify::new(),
            cursors: cursor_tx,
            keyframe_requests: keyframe_tx,
            cursor_requests: cursor_request_tx,
            input: Mutex::new(input),
            stop: AtomicBool::new(false),
            closed: tokio::sync::watch::channel(false).0,
            worker_done: Mutex::new(Some(done_rx)),
            created_at: self.clock.now(),
            access_expires_at: Mutex::new(context.expires_at),
            input_deadline,
            capabilities,
            clipboard: Mutex::new(clipboard),
            last_clipboard: Mutex::new(None),
            audio: audio_tx,
            audio_format: Mutex::new(None),
            #[cfg(feature = "desk-engine")]
            engine_conn: next_engine_conn(),
            endpoint_lock: Mutex::default(),
            #[cfg(feature = "desk-engine")]
            media_lock: Mutex::new(()),
        });

        // 先置为 connecting，再由采集线程在拿到第一帧后置为 transport_ready。
        session.publish_state(SessionStateKind::Connecting, false);
        {
            let mut sessions = lock_recover(&self.sessions);
            // 初始化期间其他请求可能已占满名额；在同一临界区检查并登记，
            // 只有成功登记的会话才能启动采集任务。
            self.check_capacity(sessions.len())?;
            sessions.insert(id, session.clone());
        }
        self.spawn_capture(session.clone(), keyframe_rx, cursor_request_rx, done_tx);
        Ok(session)
    }

    /// 启动采集线程。
    ///
    /// 采集器与编码器都在 blocking 线程内创建：D3D11 设备/上下文与 DXGI duplication
    /// 必须在同一线程创建和轮询，否则在 Windows 上表现为永远收不到帧。
    fn spawn_capture(
        &self,
        session: Arc<DeskSession>,
        keyframe_requests: std::sync::mpsc::Receiver<()>,
        cursor_requests: std::sync::mpsc::Receiver<()>,
        done: std::sync::mpsc::Sender<()>,
    ) {
        let backend = self.backend.clone();
        let encoder_settings = session.encoder_settings;
        tokio::task::spawn_blocking(move || {
            let display_id = session.display;
            let mut capturer = match backend.create_capturer(display_id) {
                Ok(capturer) => capturer,
                Err(err) => {
                    tracing::error!(session = %session.id, %err, "创建采集器失败");
                    session.fail("capture_unavailable");
                    let _ = done.send(());
                    return;
                }
            };
            capturer.configure_encoder(encoder_settings);
            // 引擎后端自带编码：不创建本产品的 H.264 编码器，改为拉取引擎码流。
            #[cfg(feature = "desk-engine")]
            if let Some(engine) = backend.as_any_engine() {
                let engine_conn = session.engine_conn;
                tracing::info!(session = %session.id, display = display_id, conn = engine_conn, "进入引擎采集路径");
                let subscription = if let Some(codecs) = &session.video_codecs {
                    crate::desk::engine::VideoDecoding::from_codecs(codecs)
                        .and_then(|decoding|engine.subscribe_v2(display_id,engine_conn,encoder_settings,decoding))
                } else { engine.subscribe(display_id,engine_conn,encoder_settings) };
                if let Err(err) = subscription {
                    tracing::error!(session = %session.id, %err, "引擎订阅失败");
                    session.fail("capture_unavailable");
                    let _ = done.send(());
                    return;
                }
                run_engine_loop(engine, &session, keyframe_requests, cursor_requests);
                let _ = done.send(());
                return;
            }
            // A platform Surface encoder must not depend on creating a CPU
            // encoder. Allocate software fallback only when raw pixels arrive.
            let mut encoder = None;
            // 光标来源与采集器同线程创建：两者都依赖平台桌面会话状态。
            let mut cursor = backend.cursor_source();
            let mut first_frame = true;
            let media_epoch = std::time::Instant::now();
            let mut last_output_pts = -1i64;
            let display_name = capturer.geometry().name.clone();
            tracing::info!(
                session = %session.id,
                display = session.display,
                %display_name,
                gdi = capturer.is_gdi(),
                "desk 采集开始"
            );
            // A lost create response must not reserve capture until the login expires.
            let started = std::time::Instant::now();
            let first_frame_deadline = capturer
                .first_frame_timeout()
                .map(|timeout| started + timeout);
            let mut attach_deadline = first_frame_deadline
                .is_none()
                .then(|| started + STREAM_ATTACH_TIMEOUT);
            while !session.stop.load(Ordering::SeqCst) {
                if first_frame
                    && first_frame_deadline
                        .is_some_and(|deadline| std::time::Instant::now() >= deadline)
                {
                    session.fail("first_frame_timeout");
                    break;
                }
                if !session.capture_active(&mut attach_deadline) {
                    break;
                }
                // 新观众加入：编码一次当前画面并标记为关键帧。
                while keyframe_requests.try_recv().is_ok() {
                    if capturer.request_encoded_keyframe() { continue; }
                    match capture_snapshot(&mut capturer, &mut encoder, encoder_settings, &session, media_epoch, &mut last_output_pts) {
                        Ok(true) => first_frame = false,
                        Ok(false) => {}
                        Err(err) => {
                            tracing::warn!(session = %session.id, %err, "关键帧快照失败");
                        }
                    }
                }
                // 新观众加入：重发一次当前光标形状（形状不重复发送，订阅者会错过）。
                while cursor_requests.try_recv().is_ok() {
                    if let Some(source) = cursor.as_deref_mut() {
                        session.poll_cursor(source, true);
                    }
                }
                // 光标与画面独立变化：即使画面静止也要上报位置/形状变化。
                if let Some(source) = cursor.as_deref_mut() {
                    session.poll_cursor(source, false);
                }
                let (mut encoded, native) = match capturer.next_encoded(CAPTURE_TIMEOUT) {
                    Some(Ok(encoded)) => (encoded, true),
                    Some(Err(err)) if err.kind() == std::io::ErrorKind::WouldBlock => continue,
                    Some(Err(err)) => {
                        tracing::warn!(session = %session.id, %err, "native encoded capture failed");
                        session.fail("capture_failed");
                        break;
                    }
                    None => {
                        let frame = match capturer.next_frame(CAPTURE_TIMEOUT) {
                            Ok(frame) => frame,
                            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                                tracing::trace!(session = %session.id, "画面无变化");
                                continue;
                            }
                            Err(err) => {
                                tracing::warn!(session = %session.id, %err, "采集失败");
                                session.fail("capture_failed");
                                break;
                            }
                        };
                        let encoder = match software_encoder(&mut encoder, encoder_settings) {
                            Ok(encoder) => encoder,
                            Err(err) => {
                                tracing::error!(session = %session.id, %err, "software fallback initialization failed");
                                session.fail("encode_unavailable");
                                break;
                            }
                        };
                        match encoder.encode(frame.width, frame.height, &frame.data) {
                            Ok(encoded) => (encoded, false),
                            Err(err) => {
                                tracing::warn!(session = %session.id, %err, "编码失败");
                                session.fail("encode_failed");
                                break;
                            }
                        }
                    }
                };
                stamp_encoded(&mut encoded, media_epoch, &mut last_output_pts);
                if first_frame && native && !encoded.key { continue; }
                let Some(message) = to_message(encoded) else { continue; };
                if first_frame {
                    first_frame = false;
                    if native || first_frame_deadline.is_some() {
                        attach_deadline = Some(std::time::Instant::now() + STREAM_ATTACH_TIMEOUT);
                    }
                    session.publish_stream_ready();
                }
                // 无订阅者时 `send` 失败是正常的；丢弃而不是报错。
                let _ = session.frames.send(Arc::new(message));
            }
            session.stop.store(true, Ordering::SeqCst);
            session.publish_state(SessionStateKind::Closed, false);
            tracing::info!(session = %session.id, "desk 采集结束");
            let _ = done.send(());
        });
    }

    /// 按归属查找会话；无权或不存在统一返回 `not_found`，避免枚举。
    pub fn find(
        &self,
        context: &AccessContext,
        id: uuid::Uuid,
    ) -> Result<Arc<DeskSession>, ApiError> {
        lock_recover(&self.sessions)
            .get(&id)
            .filter(|session| session.owned_by(context))
            .cloned()
            .ok_or_else(|| ApiError::not_found("session not found"))
    }

    /// 关闭并移除会话；重复关闭幂等返回。
    pub fn close(
        &self,
        context: &AccessContext,
        id: uuid::Uuid,
        reason: &str,
    ) -> Result<(), ApiError> {
        self.close_targets(&[self.find(context, id)?], reason);
        Ok(())
    }

    fn session_targets(&self, owner: Option<u64>) -> Vec<Arc<DeskSession>> {
        lock_recover(&self.sessions)
            .values()
            .filter(|session| owner.is_none_or(|id| session.owner.access_session_id == id))
            .cloned()
            .collect()
    }

    fn close_targets(&self, targets: &[Arc<DeskSession>], reason: &str) {
        for session in targets {
            session.close(reason);
            session.join_worker(Duration::from_secs(2));
        }
        let mut sessions = lock_recover(&self.sessions);
        for session in targets {
            sessions.remove(&session.id);
        }
    }

    /// 访问会话退出时关闭它创建的全部 desk 会话。
    pub fn close_all_for(&self, access_session_id: u64, reason: &str) {
        self.close_targets(&self.session_targets(Some(access_session_id)), reason);
        let mut chats = lock_recover(&self.chats);
        for room in chats.values() {
            room.leave(access_session_id);
        }
        chats.retain(|_, room| !room.is_closed());
    }

    /// 关闭全部会话（进程关闭路径）。
    ///
    /// 采集线程是 `spawn_blocking` 任务，不随 manager 一起结束：
    /// 不显式关闭会让测试或重启进程留下仍在轮询桌面的线程。
    pub fn close_all(&self, reason: &str) {
        for (_, room) in lock_recover(&self.chats).drain() {
            room.close();
        }
        self.close_targets(&self.session_targets(None), reason);
    }

    /// 访问续期后同步所有该访问会话创建的业务截止时间。
    pub fn update_access_expiry_for(
        &self,
        access_session_id: u64,
        expires_at: SystemTime,
        lease_version: u64,
    ) {
        if let Some(lease) = lock_recover(&self.input_leases).values_mut().find(|lease| lease.access_session_id == access_session_id) {
            lease.expires_at = lease.expires_at.max(expires_at);
        }
        for room in lock_recover(&self.chats).values() {
            room.renew_member(access_session_id, expires_at);
        }
        for session in self.session_targets(Some(access_session_id)) {
            session.update_access_expiry(expires_at, lease_version);
        }
    }

    pub(crate) fn snapshots_for(&self, context: &AccessContext) -> Vec<SessionInfo> {
        lock_recover(&self.sessions)
            .values()
            .filter(|session| session.owned_by(context))
            .map(|session| session.info())
            .collect()
    }

    /// 所有活跃会话的快照，用于状态观测。
    pub fn snapshots(&self) -> Vec<SessionInfo> {
        let sessions = lock_recover(&self.sessions);
        sessions.values().map(|s| s.info()).collect()
    }
}

impl Drop for DeskSessionManager {
    fn drop(&mut self) {
        for room in lock_recover(&self.chats).values() {
            room.close();
        }
        // 只发停止信号，不 join：`Drop` 可能在异步运行时关闭期间执行，
        // 阻塞会放大关闭延迟。采集线程会在下一次轮询后自行退出。
        let sessions = lock_recover(&self.sessions);
        for session in sessions.values() {
            session.stop.store(true, Ordering::SeqCst);
        }
    }
}

fn parse_video_codecs(value: &serde_json::Value) -> Result<Vec<VideoCodec>, ApiError> {
    let values = value.as_array().filter(|values| !values.is_empty() && values.len() <= 3)
        .ok_or_else(||ApiError::invalid_request("video_codecs must contain 1 to 3 formats"))?;
    let mut codecs = Vec::new();
    for value in values {
        let codec = match value.as_str() {
            Some("h264")=>VideoCodec::H264,Some("hevc")=>VideoCodec::Hevc,Some("av1")=>VideoCodec::Av1,
            _=>return Err(ApiError::new(400,codes::UNSUPPORTED_FEATURE,"unsupported video codec")),
        };
        if codecs.contains(&codec) { return Err(ApiError::invalid_request("duplicate video codec")); }
        codecs.push(codec);
    }
    Ok(codecs)
}

/// 创建会话时允许的 options 子集。
fn parse_codec_reduction(value: &serde_json::Value) -> Result<Vec<VideoCodec>,ApiError> {
    if !value.as_object().is_some_and(|object|object.len()==2 && object.contains_key("video_codecs") && object.get("action").and_then(serde_json::Value::as_str)==Some("video.codecs")) {
        return Err(ApiError::invalid_request("invalid video codec update fields"));
    }
    parse_video_codecs(&value["video_codecs"])
}

fn require_codec_subset(current: Option<&[VideoCodec]>, next: &[VideoCodec]) -> Result<(),ApiError> {
    let Some(current)=current else { return Err(ApiError::unsupported_feature("legacy decoder capabilities are fixed")); };
    if next.is_empty() || next.iter().any(|codec| !current.contains(codec)) || (next != current && next.len() >= current.len()) {
        return Err(ApiError::invalid_request("video capabilities can only be reduced"));
    }
    Ok(())
}

/// 创建会话时允许的 options 子集。
#[derive(Debug, Clone, Default)]
pub struct CreateOptions {
    /// 显示器 id（十进制字符串）。
    pub display_id: Option<String>,
    /// 只读会话：不注入输入。
    pub read_only: bool,
    video_codecs: Option<Vec<VideoCodec>>,
}

impl CreateOptions {
    /// 从 `SessionCreate.options` 解析；未知字段已在严格 Schema 层拒绝，
    /// 这里只取本能力实际支持的字段。
    pub fn from_json(options: &serde_json::Value) -> Result<Self, ApiError> {
        let object = options.as_object().ok_or_else(|| {
            ApiError::invalid_request("options must be an object")
        })?;
        let display_id = match &options["display_id"] {
            serde_json::Value::Null => None,
            serde_json::Value::String(value) => Some(value.clone()),
            _ => return Err(ApiError::invalid_request("display_id must be a string")),
        };
        let read_only = match &options["read_only"] {
            serde_json::Value::Null => false,
            serde_json::Value::Bool(value) => *value,
            _ => return Err(ApiError::invalid_request("read_only must be a boolean")),
        };
        let video_codecs = object.get("video_codecs").map(parse_video_codecs).transpose()?;
        Ok(Self {
            display_id,
            read_only,
            video_codecs,
        })
    }
}

/// 引擎订阅 id 的分配器。
///
/// 每个 desk 会话必须有自己的 id：重连时新旧会话会短暂并存，共用同一 id 会让旧会话
/// 的收尾把新会话的订阅一起撤掉。
#[cfg(feature = "desk-engine")]
fn next_engine_conn() -> i32 {
    use std::sync::atomic::{AtomicI32, Ordering};
    static NEXT: AtomicI32 = AtomicI32::new(1);
    NEXT.fetch_add(1, Ordering::SeqCst)
}

/// 引擎轮询窗口。
///
/// x264 在静态桌面上会延迟输出首帧（需要累积参考帧），但窗口太长又会让光标消息
/// 在等待帧期间积压。200ms 是两者的折中：首帧最多多轮几次，光标延迟保持在可感知
/// 范围之外。
#[cfg(feature = "desk-engine")]
const ENGINE_POLL_TIMEOUT: Duration = Duration::from_millis(200);

/// 引擎后端的主循环：直接转发引擎已编码的 H.264。
///
/// 引擎自行完成采集、YUV 转换与编码，这里只负责把码流包装成 `hbb.Message`
/// 并广播给订阅者，因此与自研后端的“采集 + 编码”路径互不复用。
#[cfg(feature = "desk-engine")]
fn run_engine_loop(
    engine: &crate::desk::engine::EngineBackend,
    session: &DeskSession,
    keyframe_requests: std::sync::mpsc::Receiver<()>,
    cursor_requests: std::sync::mpsc::Receiver<()>,
) {
    use crate::proto::Message;
    use protobuf::Message as _;

    let engine_conn = session.engine_conn;
    let mut first_frame = true;
    tracing::info!(session = %session.id, display = session.display, "引擎采集开始");
    let mut attach_deadline = Some(std::time::Instant::now() + STREAM_ATTACH_TIMEOUT);
    while !session.stop.load(Ordering::SeqCst) {
        if !session.capture_active(&mut attach_deadline) {
            break;
        }
        // 新观众需要可解码的起始帧；引擎按 GOP 输出关键帧，这里等到下一帧即可，
        // 不重编码，避免与引擎自身的编码状态冲突。
        // 新观众加入：重放最近的关键帧，否则广播里只有后续小帧（没有 SPS/PPS）。
        while keyframe_requests.try_recv().is_ok() {
            if let Err(err) = engine.replay_keyframe(engine_conn) {
                tracing::debug!("关键帧重放失败: {err}");
            }
        }
        // 新观众加入：重放最近的光标形状。RustDesk 对每个形状只发一次 CursorData，
        // 错过就只剩 CursorId 引用，浏览器画不出光标。
        while cursor_requests.try_recv().is_ok() {
            if let Err(err) = engine.replay_cursor(engine_conn) {
                tracing::debug!("光标重放失败: {err}");
            }
        }
        // 光标与帧共用一条业务流。每轮最多取少量光标消息：光标可能持续到达，
        // 无上限的排干会让帧轮询永远轮不到。
        for _ in 0..8 {
            match engine.poll_cursor(engine_conn) {
                Ok(Some((cursor, _))) => {
                    let _ = session.cursors.send(Arc::new(cursor));
                }
                Ok(None) => break,
                Err(err) => {
                    tracing::debug!("光标轮询失败: {err}");
                    break;
                }
            }
        }
        for _ in 0..32 {
            match engine.poll_audio(engine_conn, false) {
                Ok(Some(bytes)) => {
                    // 上游与冻结快照的音频字段兼容；解析保证不会把其它消息误发到音频通道。
                    if let Ok(msg) = Message::parse_from_bytes(&bytes) {
                        let is_format = matches!(&msg.union, Some(crate::proto::message_v1::message::Union::Misc(m)) if matches!(m.union, Some(crate::proto::message_v1::misc::Union::AudioFormat(_))));
                        let bytes = Arc::new(bytes);
                        if is_format {
                            *lock_recover(&session.audio_format) = Some(bytes.clone());
                        }
                        let _ = session.audio.send(bytes);
                    } else {
                        tracing::warn!(session = %session.id, "引擎音频消息不符合冻结协议");
                        session.fail("audio_protocol_error");
                        break;
                    }
                }
                Ok(None) => break,
                Err(err) => {
                    tracing::warn!(%err,"音频轮询失败");
                    break;
                }
            }
        }
        // 轮询窗口同时决定首帧延迟与光标延迟：太短会让首帧前空转多次，
        // 太长会让光标消息在等待帧时积压。
        match engine.poll_encoded(engine_conn, ENGINE_POLL_TIMEOUT) {
            Ok(Some(packet)) => {
                if !session.allows_video_codec(packet.codec) {
                    session.fail("video_codec_not_negotiated");break;
                }
                let reference=packet.reference;
                let (data,key,pts,codec)=(packet.data,packet.key,packet.pts,packet.codec);
                tracing::trace!(
                    "引擎取到帧 session={} bytes={} key={}",
                    session.id,
                    data.len(),
                    key
                );
                if first_frame {
                    first_frame = false;
                    tracing::info!(session = %session.id, bytes = data.len(), key, "Desk 收到首个视频帧");
                    session.publish_stream_ready();
                }
                let Some(message)=crate::proto::video::packet(data,key,pts,codec,session.display as i32) else {
                    session.fail("video_packet_invalid");break;
                };
                if let Ok(bytes) = message.write_to_bytes() {
                    // 无订阅者时不能伪造解码确认或污染基础耗时。
                    // 原生窗口有界等待，订阅者加入会请求新的完整 IDR 并释放旧链。
                    let frame=Arc::new(bytes);
                    session.frame_references.record(&frame,pts,key,reference);
                    let _ = session.frames.send(frame);
                }
            }
            Ok(None) => {
                if crate::desk::engine::rpc::enabled() {
                    // 在共享IPC锁外维持空帧节奏，让输入、剪贴板和ACK可立即进入。
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
            Err(err) if err.status == 429 => {
                // 未进入 worker 的非破坏性轮询可在下一拍重试，不能因此关闭会话。
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(err) => {
                tracing::warn!(session = %session.id, %err, "引擎采集失败");
                session.fail("capture_failed");
                break;
            }
        }
    }
    {
        let _guard = lock_recover(&session.endpoint_lock);
        let _media = lock_recover(&session.media_lock);
        if let Err(err) = engine.unsubscribe_conn(engine_conn) {
            tracing::warn!(%err, "引擎会话资源回收失败");
        }
    }
    session.stop.store(true, Ordering::SeqCst);
    session.publish_state(SessionStateKind::Closed, false);
    tracing::info!(session = %session.id, "引擎采集结束");
}

/// 读取一次当前画面并作为关键帧广播。
///
/// 返回 `Ok(true)` 表示确实编码并发送了帧；`Ok(false)` 表示编码器没有产出可发送内容。
fn capture_snapshot(
    capturer: &mut Box<dyn crate::desk::Capturer>,
    encoder: &mut Option<H264Encoder>,
    settings: EncoderSettings,
    session: &DeskSession,
    media_epoch: std::time::Instant,
    last_output_pts: &mut i64,
) -> Result<bool, ApiError> {
    let frame = capturer
        .snapshot()
        .map_err(|err| ApiError::new(502, codes::DESK_ENGINE, err.to_string()))?;
    let encoder = software_encoder(encoder, settings)?;
    encoder.request_keyframe();
    let mut encoded = encoder.encode(frame.width, frame.height, &frame.data)?;
    stamp_encoded(&mut encoded, media_epoch, last_output_pts);
    if let Some(message) = to_message(encoded) {
        let _ = session.frames.send(Arc::new(message));
        return Ok(true);
    }
    Ok(false)
}

fn software_encoder(slot: &mut Option<H264Encoder>, settings: EncoderSettings) -> Result<&mut H264Encoder, ApiError> {
    if slot.is_none() { *slot = Some(H264Encoder::new(settings)?); }
    Ok(slot.as_mut().expect("software encoder initialized"))
}

fn stamp_encoded(encoded: &mut EncodedFrame, epoch: std::time::Instant, previous: &mut i64) {
    encoded.pts_ms = (epoch.elapsed().as_millis().min(i64::MAX as u128) as i64).max(previous.saturating_add(1));
    *previous = encoded.pts_ms;
}

/// 把光标状态转换为 `hbb.Message` 列表。
///
/// 形状变化时先发 `cursor_data`（新形状 + 热点），再发 `cursor_position`；
/// 只有位置变化时仅发 `cursor_position`。浏览器据此缓存形状、移动绘制。
fn cursor_messages(frame: &crate::desk::CursorFrame) -> Vec<Vec<u8>> {
    use crate::proto::{CursorData, CursorPosition, Message};
    use protobuf::Message as _;

    let mut messages = Vec::new();
    if let Some(rgba) = &frame.rgba {
        let mut data = CursorData::new();
        data.id = frame.id;
        data.hotx = frame.hotx;
        data.hoty = frame.hoty;
        data.width = frame.width as i32;
        data.height = frame.height as i32;
        // 协议字段名是 `colors`，这里是 RGBA8；浏览器按 width/height 解析。
        data.colors = rgba.clone();
        let mut message = Message::new();
        message.set_cursor_data(data);
        if let Ok(bytes) = message.write_to_bytes() {
            messages.push(bytes);
        }
    }
    if let Some((x, y)) = frame.position {
        let mut position = CursorPosition::new();
        position.x = x;
        position.y = y;
        let mut message = Message::new();
        message.set_cursor_position(position);
        if let Ok(bytes) = message.write_to_bytes() {
            messages.push(bytes);
        }
    }
    messages
}

/// 把编码结果包装为一个 `hbb.Message`（`video_frame.h264s`）。
///
/// WS 每条 binary 就是一个 `hbb.Message`；这里同时设置 `display` 与 `pts`，
/// 浏览器侧不需要再猜测时间基准。
fn to_message(encoded: EncodedFrame) -> Option<Vec<u8>> {
    use protobuf::Message as _;
    crate::proto::video::single_picture(encoded.data, encoded.key, encoded.pts_ms, 0,
        crate::proto::video_frame::Union::H264s).write_to_bytes().ok()
}

#[cfg(test)]
#[path = "managed_video_test.rs"]
mod managed_video_test;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::access::{AccessMode, LocalPrincipal};

    pub(super) fn context() -> AccessContext {
        AccessContext {
            session_id: 7,
            principal: LocalPrincipal {
                principal_id: "local".into(),
                scopes: vec!["session.connect".into(), "screen.view".into()],
            },
            mode: AccessMode::Cookie,
            csrf: "csrf".into(),
            expires_at: SystemTime::UNIX_EPOCH + Duration::from_secs(10_000),
            absolute_expires_at: SystemTime::UNIX_EPOCH + Duration::from_secs(20_000),
            created_at: SystemTime::UNIX_EPOCH,
        }
    }

    #[test]
    fn endpoint_checks_fields_before_scope_and_allows_either_direction_to_cancel() {
        let mut owner = context();
        let cancel = serde_json::json!({"action":"files.cancel", "transfer_id":1});
        assert_eq!(authorize_endpoint(&cancel, &owner).unwrap_err().status, 403);
        for scope in ["files.read", "files.write"] {
            owner.principal.scopes = vec![scope.into()];
            assert!(authorize_endpoint(&cancel, &owner).is_ok());
            for (action, required) in [("files.download", "files.read"), ("files.rename", "files.write")] {
                let mut request = serde_json::json!({"action":action, "path":"file"});
                if action == "files.rename" { request["name"] = "new".into(); }
                assert_eq!(authorize_endpoint(&request, &owner).is_ok(), scope == required);
                request["root_id"] = "drive-C".into();
                assert_eq!(authorize_endpoint(&request, &owner).is_ok(), scope == required);
                request["root_id"] = "drive-c".into();
                assert_eq!(authorize_endpoint(&request, &owner).unwrap_err().status, 400);
            }
        }
    }

    #[test]
    fn operator_reference_policy_reaches_session_encoder_settings() {
        let mut config=crate::config::tests::test_config();
        config.video_reference_policy_v1=1;
        let hub=crate::business::BusinessHub::with_config(
            Arc::new(crate::desk::UnsupportedBackend {platform:"test"}), &config);
        assert_eq!(hub.desk.encoder_settings.reference_policy_v1,1);
        assert_eq!(hub.desk.encoder_settings.fps,config.fps);
    }

    fn manager() -> DeskSessionManager {
        DeskSessionManager::new(Arc::new(crate::desk::UnsupportedBackend {
            platform: "test",
        }))
    }

    // 输入工厂暂停两个并发创建，保证二者都已通过第一次容量检查。
    struct ConcurrentBackend {
        barrier: Option<std::sync::Barrier>,
        fail_input: AtomicBool,
    }

    impl Backend for ConcurrentBackend {
        fn name(&self) -> &'static str {
            "concurrent-test"
        }
        fn displays(&self) -> Result<Vec<crate::desk::DisplayGeometry>, ApiError> {
            Ok(vec![crate::desk::DisplayGeometry {
                index: 0,
                x: 0,
                y: 0,
                width: 1,
                height: 1,
                name: "test".into(),
                primary: true,
            }])
        }
        fn capabilities(&self) -> crate::desk::DeskCapabilities {
            crate::desk::DeskCapabilities {
                pointer: true, keyboard: true, privacy_screen: true,
                clipboard_read: true, clipboard_write: true,
                ..Default::default()
            }
        }
        fn create_capturer(&self, _: u32) -> Result<Box<dyn crate::desk::Capturer>, ApiError> {
            Err(ApiError::new(500, codes::INTERNAL, "test capture failure"))
        }
        fn create_input(&self) -> Result<Box<dyn InputSink>, ApiError> {
            if self.fail_input.swap(false, Ordering::SeqCst) {
                return Err(ApiError::new(500, codes::INTERNAL, "test input failure"));
            }
            if let Some(barrier) = &self.barrier {
                barrier.wait();
            }
            Ok(Box::new(TestInput))
        }
        fn supports_input(&self) -> bool {
            true
        }
        fn supports_h264(&self) -> bool {
            false
        }
    }

    struct TestInput;
    impl InputSink for TestInput {
        fn mouse(&mut self, _: crate::desk::input::MouseInput) -> Result<(), ApiError> {
            Ok(())
        }
        fn key(&mut self, _: crate::desk::input::KeyInput) -> Result<(), ApiError> {
            Ok(())
        }
        fn release_all(&mut self) {}
    }

    #[tokio::test]
    async fn snapshots_and_lookup_require_both_owner_identifiers() {
        let manager = DeskSessionManager::new(Arc::new(ConcurrentBackend {
            barrier: None,
            fail_input: AtomicBool::new(false),
        }));
        let mut owner = context();
        owner.expires_at = SystemTime::now() + Duration::from_secs(60);
        let session = manager.create(&owner, "local", &CreateOptions::default()).unwrap();
        assert_eq!(manager.snapshots_for(&owner)[0].business_session_id, session.id());
        let mut other_session = owner.clone();
        other_session.session_id += 1;
        let mut other_user = owner.clone();
        other_user.principal.principal_id = "other".into();
        for other in [other_session, other_user] {
            assert!(manager.snapshots_for(&other).is_empty());
            assert_eq!(manager.find(&other, session.id()).unwrap_err().status, 404);
        }
        manager.close(&owner, session.id(), "test").unwrap();
        assert!(manager.snapshots_for(&owner).is_empty());
    }

    #[tokio::test]
    async fn concurrent_creates_cannot_exceed_session_limit() {
        let manager = Arc::new(DeskSessionManager::with_settings(
            Arc::new(ConcurrentBackend {
                barrier: Some(std::sync::Barrier::new(2)),
                fail_input: AtomicBool::new(false),
            }),
            EncoderSettings::default(),
            1,
            "test",
        ));
        let mut owner = context();
        owner.expires_at = SystemTime::now() + Duration::from_secs(60);
        let mut tasks = Vec::new();
        for _ in 0..2 {
            let manager = manager.clone();
            let owner = owner.clone();
            tasks.push(tokio::task::spawn_blocking(move || {
                manager.create(&owner, "local", &CreateOptions::default())
            }));
        }
        let mut accepted = 0;
        let mut rejected = 0;
        for task in tasks {
            match task.await.unwrap() {
                Ok(_) => accepted += 1,
                Err(error) => {
                    assert_eq!(error.code, codes::CAPACITY_EXCEEDED);
                    rejected += 1;
                }
            }
        }
        assert_eq!((accepted, rejected), (1, 1));
        assert_eq!(manager.session_count(), 1);
    }

    fn test_manager(capacity: usize, fail_input: bool) -> (DeskSessionManager, AccessContext) {
        let manager = DeskSessionManager::with_settings(
            Arc::new(ConcurrentBackend {
                barrier: None,
                fail_input: AtomicBool::new(fail_input),
            }),
            EncoderSettings::default(),
            capacity,
            "test",
        );
        let mut owner = context();
        owner.expires_at = SystemTime::now() + Duration::from_secs(60);
        (manager, owner)
    }

    async fn joined_session(manager: &DeskSessionManager, owner: &AccessContext) -> Arc<DeskSession> {
        joined_with_options(manager, owner, &CreateOptions::default()).await
    }

    async fn joined_with_options(manager: &DeskSessionManager, owner: &AccessContext, options: &CreateOptions) -> Arc<DeskSession> {
        let session = manager
            .create(owner, "local", options)
            .unwrap();
        let joined = session.clone();
        tokio::task::spawn_blocking(move || joined.join_worker(Duration::from_secs(5)))
            .await
            .unwrap();
        session
    }

    pub(crate) async fn ready_stream_session() -> (DeskSessionManager, Arc<DeskSession>) {
        let (manager, owner) = test_manager(1, false);
        let session = ready_test_session(&manager, &owner).await;
        (manager, session)
    }

    pub(crate) async fn file_confirmation_session() -> (DeskSessionManager, Arc<DeskSession>, AccessContext) {
        let (manager, mut owner) = test_manager(1, false);
        manager.set_managed_policy(0, 0, 0).unwrap();
        owner.absolute_expires_at = owner.expires_at;
        owner.principal.principal_id = "connector:fixture".into();
        owner.principal.scopes.extend(["files.read".into(), "files.write".into(), "files.confirm".into()]);
        let session = ready_test_session(&manager, &owner).await;
        (manager, session, owner)
    }

    #[cfg(all(windows, feature = "desk-engine"))]
    pub(crate) fn file_connection(session: &DeskSession) -> i32 {
        session.engine_conn
    }

    async fn ready_test_session(manager: &DeskSessionManager, owner: &AccessContext) -> Arc<DeskSession> {
        let session = joined_session(manager, owner).await;
        mark_ready(&session);
        session
    }

    fn mark_ready(session: &DeskSession) {
        // 此处只测试已就绪状态下的订阅/关闭锁序，不启动真实采集。
        *session.runtime.lock().unwrap() = Runtime::new();
        session.closed.send_replace(false);
        session.runtime.lock().unwrap().transition(SessionStateKind::TransportReady,true);
        session.stop.store(false, Ordering::SeqCst);
    }

    #[tokio::test]
    async fn file_approval_checks_read_only_and_access_deadline_before_prompting() {
        let (manager, mut owner) = test_manager(1, false);
        owner.absolute_expires_at = owner.expires_at;
        owner.principal.scopes.extend(["files.confirm".into(), "files.read".into(), "files.write".into()]);
        let options = CreateOptions { read_only: true, ..Default::default() };
        let session = joined_with_options(&manager, &owner, &options).await;
        mark_ready(&session);
        for action in ["files.upload", "files.write", "files.commit", "files.create", "files.delete", "files.rename"] {
            let error = session.approve_file(action, &owner).await.unwrap_err();
            assert_eq!(error.status, 403);
            assert_eq!(error.message, "session is read-only");
        }
        assert_eq!(session.approve_file("files.list", &owner).await.unwrap_err().message, "file approval required");
        owner.absolute_expires_at = SystemTime::UNIX_EPOCH;
        assert_eq!(session.approve_file("files.list", &owner).await.unwrap_err().message, "file access expired");
    }

    #[tokio::test]
    async fn snapshot_features_follow_session_permissions() {
        let (manager, owner) = test_manager(2, false);
        for read_only in [false, true] {
            let options = CreateOptions { read_only, ..Default::default() };
            let session = manager.create(&owner, "local", &options).unwrap();
            let info = session.info();
            assert_eq!(info.features, session.capabilities().features());
            assert_eq!(info.event_url, format!("/test/webclient/desk/api/v2/sessions/{}/events/", session.id()));
            if read_only {
                assert_eq!(info.features, ["desk.clipboard.read"]);
            } else {
                assert_eq!(info.features, manager.backend().capabilities().features());
            }
        }
    }

    #[tokio::test]
    async fn failed_initialization_and_capture_release_session_capacity() {
        let (manager, owner) = test_manager(1, true);
        assert_eq!(
            manager
                .create(&owner, "local", &CreateOptions::default())
                .unwrap_err()
                .code,
            codes::INTERNAL
        );
        assert_eq!(manager.session_count(), 0);
        let session = manager
            .create(&owner, "local", &CreateOptions::default())
            .unwrap();
        // blocking采集任务明确失败并发出done后，再验证新创建可以回收名额。
        tokio::task::spawn_blocking(move || session.join_worker(Duration::from_secs(5)))
            .await
            .unwrap();
        assert!(manager
            .create(&owner, "local", &CreateOptions::default())
            .is_ok());
        assert_eq!(manager.session_count(), 1);
    }

    #[test]
    fn create_requires_supported_backend_and_local_target() {
        let manager = manager();
        let err = manager
            .create(&context(), "local", &CreateOptions::default())
            .unwrap_err();
        assert_eq!(err.code, codes::UNSUPPORTED_FEATURE);
        let err = manager
            .create(&context(), "remote-host", &CreateOptions::default())
            .unwrap_err();
        // 目标校验先于后端能力，`local` 才继续到采集。
        assert_eq!(err.code, codes::NOT_FOUND);
    }

    #[tokio::test]
    async fn managed_stream_audit_tracks_first_subscription_and_terminal_close() {
        let (manager, mut owner) = test_manager(2, false);
        manager.set_managed_policy(0, 0, 0).unwrap();
        owner.principal.principal_id = "connector:fixture-session".into();
        let session = joined_session(&manager, &owner).await;
        assert!(manager.audit.next(None)["pending"].is_null());
        *lock_recover(&session.runtime) = Runtime::new();
        session.closed.send_replace(false);
        session.stop.store(false, Ordering::SeqCst);
        session.publish_stream_ready();
        assert!(manager.audit.next(None)["pending"].is_null());
        let _first = session.subscribe_frames().unwrap();
        let _second = session.subscribe_frames().unwrap();
        let start = manager.audit.next(None);
        assert_eq!(start["pending"]["event"]["kind"], "start");
        assert!(!start.to_string().contains("fixture-session"));
        lock_recover(&session.runtime).audit_start.as_mut().unwrap().1 -= Duration::from_secs(60);
        session.close("input_idle_timeout");
        session.close("client_closed");
        assert_eq!(manager.audit.next(Some("wrong")), start);
        let end = manager.audit.next(start["pending"]["id"].as_str());
        assert_eq!(end["pending"]["event"]["kind"], "end");
        let started = start["pending"]["event"]["timestamp_ms"].as_u64().unwrap();
        let ended = end["pending"]["event"]["timestamp_ms"].as_u64().unwrap();
        assert!(ended >= started + 60_000);
        assert_eq!(end["pending"]["event"]["reason"], "input_idle_timeout");
        assert_eq!(end["pending"]["event"]["segment_id"], start["pending"]["event"]["segment_id"]);
        assert!(manager.audit.next(end["pending"]["id"].as_str())["pending"].is_null());
    }

    #[tokio::test]
    async fn managed_reconnect_uses_actual_disconnect_without_grace_time() {
        let (manager, mut owner) = test_manager(2, false);
        manager.set_managed_policy(0, 0, 0).unwrap();
        owner.principal.principal_id = "connector:reconnect".into();
        let session = joined_session(&manager, &owner).await;
        *lock_recover(&session.runtime) = Runtime::new();
        session.closed.send_replace(false);
        session.stop.store(false, Ordering::SeqCst);
        session.publish_stream_ready();
        assert_eq!(session.stream_reconnect_grace(false), Duration::from_secs(5));
        let first = session.subscribe_frames().unwrap();
        let start = manager.audit.next(None);
        drop(first);
        let old = session.idle_stream_generation().unwrap();
        let second = session.subscribe_frames().unwrap();
        assert!(lock_recover(&session.runtime).audit_disconnect.is_none());
        drop(second);
        let current = session.idle_stream_generation().unwrap();
        session.close_idle_stream_generation(old);
        assert_eq!(manager.audit.next(None), start);
        {
            let mut runtime = lock_recover(&session.runtime);
            let disconnect = Instant::now() - Duration::from_secs(5);
            runtime.audit_start.as_mut().unwrap().1 = disconnect - Duration::from_secs(12);
            runtime.audit_disconnect = Some(disconnect);
        }
        assert!(session.subscribe_frames().is_err());
        session.close_idle_stream_generation(current);
        let end = manager.audit.next(start["pending"]["id"].as_str());
        assert_eq!(end["pending"]["event"]["reason"], "stream_disconnected");
        assert_eq!(end["pending"]["event"]["segment_id"], start["pending"]["event"]["segment_id"]);
        let started = start["pending"]["event"]["timestamp_ms"].as_u64().unwrap();
        assert_eq!(end["pending"]["event"]["timestamp_ms"], started + 12_000);
        assert!(manager.audit.next(end["pending"]["id"].as_str())["pending"].is_null());
    }

    #[tokio::test]
    async fn managed_quality_is_snapshotted_only_for_new_remote_sessions() {
        let (manager, mut owner) = test_manager(4, false);
        manager.set_managed_policy(900, 15, 1500).unwrap();
        let local = joined_session(&manager, &owner).await;
        assert_eq!(local.encoder_settings.fps, manager.encoder_settings.fps);
        assert_eq!(local.encoder_settings.bitrate_bps, manager.encoder_settings.bitrate_bps);
        owner.principal.principal_id = "connector:quality".into();
        owner.session_id += 1;
        for (fps, bitrate) in [(9, 1500), (121, 1500), (15, 999), (15, 100001)] {
            assert!(manager.set_managed_policy(20, fps, bitrate).is_err());
        }
        let first = joined_session(&manager, &owner).await;
        manager.set_managed_policy(60, 120, 0).unwrap();
        let second = joined_session(&manager, &owner).await;
        assert_eq!(first.encoder_settings.fps, 15);
        assert_eq!(first.encoder_settings.bitrate_bps, 1_500_000);
        assert_eq!(second.encoder_settings.fps, 120);
        assert_eq!(second.encoder_settings.bitrate_bps, manager.encoder_settings.bitrate_bps);
        manager.set_managed_policy(60, 0, 100000).unwrap();
        let third = joined_session(&manager, &owner).await;
        assert_eq!(third.encoder_settings.fps, manager.encoder_settings.fps);
        assert_eq!(third.encoder_settings.bitrate_bps, 100_000_000);
        assert_eq!(third.encoder_settings.reference_policy_v1, manager.encoder_settings.reference_policy_v1);
    }

    #[tokio::test]
    async fn managed_idle_policy_is_bound_to_remote_authorization() {
        let (mut manager, mut owner) = test_manager(2, false);
        manager.input_timeout = Ok(Some(Duration::from_secs(600)));
        manager.set_managed_policy(30, 0, 0).unwrap();
        assert!(manager.set_managed_policy(86401, 0, 0).is_err());
        let local = manager.input_deadline(&owner).unwrap().unwrap();
        assert_eq!(lock_recover(&local).timeout, Some(Duration::from_secs(600)));
        owner.principal.principal_id = "connector:one".into();
        owner.session_id += 1;
        let active = manager.input_deadline(&owner).unwrap().unwrap();
        assert_eq!(lock_recover(&active).timeout, Some(Duration::from_secs(30)));
        let prior = Instant::now() - Duration::from_secs(15);
        lock_recover(&active).last_input = Some(prior);
        manager.set_managed_policy(0, 0, 0).unwrap();
        assert_eq!(lock_recover(&active).timeout, Some(Duration::from_secs(600)));
        assert_eq!(lock_recover(&active).last_input, Some(prior));
        manager.set_managed_policy(10, 0, 0).unwrap();
        assert!(lock_recover(&active).expired());
        assert_eq!(lock_recover(&local).timeout, Some(Duration::from_secs(600)));
        manager.set_managed_policy(0, 0, 0).unwrap();
        assert!(manager.input_deadline(&owner).is_err());
        owner.principal.principal_id = "connector:two".into();
        owner.session_id += 1;
        let fresh = manager.input_deadline(&owner).unwrap().unwrap();
        assert_eq!(lock_recover(&fresh).timeout, Some(Duration::from_secs(600)));
    }

    #[tokio::test]
    async fn managed_idle_can_be_enabled_after_first_frame_without_resetting_activity() {
        let (mut manager, mut owner) = test_manager(2, false);
        manager.input_timeout = Ok(None);
        assert!(manager.input_deadline(&owner).unwrap().is_none());
        manager.set_managed_policy(0, 0, 0).unwrap();
        assert_eq!(lock_recover(&manager.managed).unwrap().timeout, Some(Duration::from_secs(900)));
        manager.input_timeout = Ok(Some(Duration::ZERO));
        manager.set_managed_policy(0, 0, 0).unwrap();
        owner.principal.principal_id = "connector:live".into();
        let deadline = manager.input_deadline(&owner).unwrap().unwrap();
        let prior = Instant::now() - Duration::from_secs(90);
        lock_recover(&deadline).last_input = Some(prior);
        manager.set_managed_policy(120, 0, 0).unwrap();
        assert!(!lock_recover(&deadline).expired());
        manager.set_managed_policy(0, 0, 0).unwrap();
        assert_eq!(lock_recover(&deadline).timeout, None);
        manager.set_managed_policy(60, 0, 0).unwrap();
        assert!(lock_recover(&deadline).expired());
    }

    #[tokio::test]
    async fn connector_renegotiation_cannot_restart_input_deadline() {
        let (mut manager, mut owner) = test_manager(2, false);
        manager.input_timeout = Ok(Some(Duration::from_secs(30)));
        owner.principal.principal_id = "connector:original".into();
        let first = manager.input_deadline(&owner).unwrap().unwrap();
        owner.session_id += 1;
        assert!(Arc::ptr_eq(&first, &manager.input_deadline(&owner).unwrap().unwrap()));
        lock_recover(&first).last_input = Some(Instant::now() - Duration::from_secs(31));
        owner.session_id += 1;
        assert!(matches!(manager.input_deadline(&owner), Err(error) if error.status == 403));
        owner.session_id += 1;
        owner.principal.principal_id = "connector:fresh".into();
        assert!(manager.input_deadline(&owner).unwrap().is_some());
    }

    #[tokio::test]
    async fn input_idle_deadline_survives_renewal_and_reconnect() {
        let (mut manager, owner) = test_manager(2, false);
        manager.input_timeout = Ok(Some(Duration::from_secs(30)));
        let session = joined_session(&manager, &owner).await;
        let deadline = session.input_deadline.as_ref().unwrap();
        assert!(lock_recover(deadline).last_input.is_none());
        *lock_recover(&session.runtime) = Runtime::new();
        session.closed.send_replace(false);
        session.stop.store(false, Ordering::SeqCst);
        session.publish_stream_ready();
        assert!(lock_recover(deadline).last_input.is_some());
        let prior = Instant::now() - Duration::from_secs(15);
        lock_recover(deadline).last_input = Some(prior);
        session.publish_stream_ready();
        manager.update_access_expiry_for(owner.session_id, SystemTime::now() + Duration::from_secs(300), 2);
        let _frames = session.subscribe_frames().unwrap();
        session.chat.append(uuid::Uuid::new_v4(), "viewer", "test").unwrap();
        assert!(session.capture_active(&mut None));
        assert_eq!(lock_recover(deadline).last_input, Some(prior));
        *lock_recover(&session.input) = Some(Box::new(TestInput));
        assert!(session.with_input(|_| Err(ApiError::forbidden("rejected"))).is_err());
        assert_eq!(lock_recover(deadline).last_input, Some(prior));
        session.mouse(crate::desk::input::MouseInput::Move { x: 1, y: 1 }).unwrap();
        assert!(lock_recover(deadline).last_input.unwrap() > prior);
        lock_recover(deadline).last_input = Some(prior);
        session.key(crate::desk::input::KeyInput::Text("x".into())).unwrap();
        assert!(lock_recover(deadline).last_input.unwrap() > prior);
        assert!(Arc::ptr_eq(deadline, &manager.input_deadline(&owner).unwrap().unwrap()));
        let (_, mut events) = session.subscribe_events().unwrap();
        lock_recover(deadline).last_input = Some(Instant::now() - Duration::from_secs(31));
        assert!(session.key(crate::desk::input::KeyInput::Text("x".into())).is_err());
        assert!(!session.capture_active(&mut None));
        assert!(lock_recover(&session.input).is_none());
        let event = serde_json::to_value(&*events.try_recv().unwrap()).unwrap();
        assert_eq!(event["type"], "session.closed");
        assert_eq!(event["payload"]["reason"], "input_idle_timeout");
        let denied = manager.create(&owner, "local", &CreateOptions::default()).unwrap_err();
        assert_eq!(denied.status, 403);
        assert_eq!(denied.message, "input_idle_timeout");
        let mut other = owner.clone();
        other.session_id += 1;
        assert!(manager.input_deadline(&other).unwrap().is_some());
    }

    #[tokio::test]
    async fn expired_desktop_session_rejects_input_even_before_capture_notices_expiry() {
        let (_manager, session) = ready_stream_session().await;
        *session.input.lock().unwrap() = Some(Box::new(TestInput));
        *session.access_expires_at.lock().unwrap() = SystemTime::UNIX_EPOCH;
        assert_eq!(
            session
                .mouse(crate::desk::input::MouseInput::Move { x: 1, y: 1 })
                .unwrap_err()
                .status,
            409
        );
        assert_eq!(
            session
                .key(crate::desk::input::KeyInput::Text("x".into()))
                .unwrap_err()
                .status,
            409
        );
    }

    #[tokio::test]
    async fn bulk_cleanup_does_not_remove_sessions_created_while_waiting() {
        struct BlockingRelease(std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>);
        impl InputSink for BlockingRelease {
            fn mouse(&mut self, _: crate::desk::input::MouseInput) -> Result<(), ApiError> {
                Ok(())
            }
            fn key(&mut self, _: crate::desk::input::KeyInput) -> Result<(), ApiError> {
                Ok(())
            }
            fn release_all(&mut self) {
                self.0.send(()).unwrap();
                self.1.recv_timeout(Duration::from_secs(5)).unwrap();
            }
        }

        let (manager, owner) = test_manager(2, false);
        let manager = Arc::new(manager);
        let old = joined_session(&manager, &owner).await;
        *old.runtime.lock().unwrap() = Runtime::new();
        let (entered_tx, entered_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        *old.input.lock().unwrap() = Some(Box::new(BlockingRelease(entered_tx, release_rx)));
        let closer = manager.clone();
        let cleanup = tokio::task::spawn_blocking(move || closer.close_all("worker_replaced"));
        tokio::task::spawn_blocking(move || entered_rx.recv_timeout(Duration::from_secs(3)))
            .await
            .unwrap()
            .unwrap();
        let new = manager
            .create(&owner, "local", &CreateOptions::default())
            .unwrap();
        release_tx.send(()).unwrap();
        cleanup.await.unwrap();
        let sessions = manager.sessions.lock().unwrap();
        assert!(!sessions.contains_key(&old.id));
        assert!(sessions.contains_key(&new.id));
    }

    #[tokio::test]
    async fn stream_subscription_and_last_stream_close_are_atomic() {
        let (_manager, session) = ready_stream_session().await;
        let legacy = session.subscribe_frames().unwrap();
        assert!(session.subscribe_frames_v2().is_err());
        drop(legacy);
        let (exclusive,guard) = session.subscribe_frames_v2().unwrap();
        assert!(session.subscribe_frames().is_err());
        assert!(session.subscribe_frames_v2().is_err());
        drop(exclusive);
        // Guard retains ownership through the entire WS cleanup scope.
        assert!(session.subscribe_frames().is_err());
        let operation_guard = guard.clone();
        drop(guard);
        // An SDK operation retains the same lease after its WS is canceled.
        assert!(session.subscribe_frames().is_err());
        assert!(session.subscribe_frames_v2().is_err());
        let reopening = session.clone();
        let waiter = tokio::spawn(async move { reopening.subscribe_frames_reopen(false, true).await });
        tokio::task::yield_now().await;
        assert!(!waiter.is_finished(), "reopening must wait for real SDK ownership release");
        drop(operation_guard);
        let (legacy, no_exclusive_guard) = tokio::time::timeout(Duration::from_secs(2), waiter).await.unwrap().unwrap().unwrap();
        assert!(no_exclusive_guard.is_none());
        let duplicate = session.subscribe_frames_reopen(true, true).await;
        assert!(duplicate.is_err(), "a bounded wait must not steal a live subscription");
        assert!(!session.runtime.lock().unwrap().state.is_terminal());
        assert!(session.idle_stream_generation().is_none());
        drop(legacy);
        let retired_generation = session.idle_stream_generation().unwrap();
        let replacement = session.subscribe_frames().unwrap();
        session.close_idle_stream_generation(retired_generation);
        assert!(!session.runtime.lock().unwrap().state.is_terminal());
        drop(replacement);
        // A previous five-second timer can fire in a subsequent handover gap.
        session.close_idle_stream_generation(retired_generation);
        assert!(!session.runtime.lock().unwrap().state.is_terminal());
        let current_generation = session.idle_stream_generation().unwrap();
        assert_ne!(current_generation, retired_generation);
        session.close_idle_stream_generation(current_generation);
        assert!(session.runtime.lock().unwrap().state.is_terminal());
        for _ in 0..128 {
            *session.runtime.lock().unwrap() = Runtime::new();
            session
                .runtime
                .lock()
                .unwrap()
                .transition(SessionStateKind::TransportReady, true);
            let barrier = std::sync::Barrier::new(2);
            let receiver = std::thread::scope(|scope| {
                let subscriber = scope.spawn(|| {
                    barrier.wait();
                    session.subscribe_frames()
                });
                let closer = scope.spawn(|| {
                    barrier.wait();
                    session.close_if_no_streams();
                });
                let receiver = subscriber.join().unwrap();
                closer.join().unwrap();
                receiver
            });
            let terminal = session.runtime.lock().unwrap().state.is_terminal();
            assert_eq!(
                receiver.is_err(),
                terminal,
                "new subscriber must remain active or be rejected before admission"
            );
            drop(receiver);
        }
        *session.runtime.lock().unwrap() = Runtime::new();
        session.closed.send_replace(false);
        session.runtime.lock().unwrap().transition(SessionStateKind::TransportReady, true);
        let (held, guard) = session.subscribe_frames_v2().unwrap();
        let reopening = session.clone();
        let waiter = tokio::spawn(async move { reopening.subscribe_frames_reopen(false, true).await });
        tokio::task::yield_now().await;
        assert!(!waiter.is_finished());
        session.close("revoked");
        let denied = tokio::time::timeout(Duration::from_millis(250), waiter).await.unwrap().unwrap();
        assert!(denied.is_err(), "revocation must interrupt a pending handover immediately");
        drop((held, guard));
    }

    #[test]
    fn options_parse_rejects_wrong_types() {
        let options = serde_json::json!({"display_id": 1});
        assert!(CreateOptions::from_json(&options).is_err());
        let options = serde_json::json!({"read_only": "yes"});
        assert!(CreateOptions::from_json(&options).is_err());
        let options = serde_json::json!({"display_id": "1", "read_only": true});
        let parsed = CreateOptions::from_json(&options).unwrap();
        assert_eq!(parsed.display_id.as_deref(), Some("1"));
        assert!(parsed.read_only);
    }

    #[test]
    fn video_capabilities_are_explicit_ordered_and_do_not_guess_unknown_formats() {
        let vectors: serde_json::Value=serde_json::from_str(include_str!("../../frontend/protocol/vectors-v2/desk-video-codecs.json")).unwrap();
        for case in vectors["cases"].as_array().unwrap() {
            let parsed=CreateOptions::from_json(&case["options"]);
            assert_eq!(parsed.is_ok(),case["valid"].as_bool().unwrap(),"{}",case["options"]);
            if let Ok(options)=parsed {
                assert_eq!(options.video_codecs.as_ref().is_none_or(|codecs|codecs.as_slice()==[VideoCodec::H264]),case["legacy_media"].as_bool().unwrap());
            }
        }
        assert!(CreateOptions::from_json(&serde_json::json!({})).unwrap().video_codecs.is_none());
        let options=CreateOptions::from_json(&serde_json::json!({"video_codecs":["av1","h264"]})).unwrap();
        assert_eq!(options.video_codecs.unwrap(),vec![VideoCodec::Av1,VideoCodec::H264]);
        for values in [serde_json::json!([]),serde_json::json!(null),serde_json::json!(["vp9"]),
            serde_json::json!(["h264","h264"]),serde_json::json!([1]),serde_json::json!("h264")] {
            assert!(CreateOptions::from_json(&serde_json::json!({"video_codecs":values})).is_err());
        }
    }

    #[test]
    fn codec_reduction_cannot_expand_or_change_legacy_capabilities() {
        let vectors:serde_json::Value=serde_json::from_str(include_str!("../../frontend/protocol/vectors-v2/desk-video-codec-reduction.json")).unwrap();
        for case in vectors["cases"].as_array().unwrap() {
            let parsed=parse_codec_reduction(&case["request"]);
            assert_eq!(parsed.is_ok(),case["schema_valid"].as_bool().unwrap());
            if let Ok(next)=parsed {
                let current=if case["current"].is_null() {None} else {Some(CreateOptions::from_json(&serde_json::json!({"video_codecs":case["current"]})).unwrap().video_codecs.unwrap())};
                assert_eq!(require_codec_subset(current.as_deref(),&next).is_ok(),case["accepted"].as_bool().unwrap());
            }
        }
        assert!(require_codec_subset(None,&[VideoCodec::H264]).is_err());
        let current=[VideoCodec::Av1,VideoCodec::H264];
        assert!(require_codec_subset(Some(&current),&[VideoCodec::H264]).is_ok());
        assert!(require_codec_subset(Some(&current),&current).is_ok());
        assert!(require_codec_subset(Some(&current),&[]).is_err());
        assert!(require_codec_subset(Some(&current),&[VideoCodec::Hevc]).is_err());
        assert!(require_codec_subset(Some(&[VideoCodec::H264]),&current).is_err());
    }

    #[tokio::test]
    async fn session_codec_contract_keeps_legacy_media_h264_only() {
        let manager=DeskSessionManager::new(Arc::new(ConcurrentBackend {barrier:None,fail_input:AtomicBool::new(false)}));
        let options=CreateOptions::from_json(&serde_json::json!({"read_only":true,"video_codecs":["av1","h264"]})).unwrap();
        let session=manager.create(&context(),"local",&options).unwrap();
        assert!(!session.supports_legacy_media());
        assert!(session.allows_video_codec(VideoCodec::H264));
        assert!(session.allows_video_codec(VideoCodec::Av1));
        assert!(!session.allows_video_codec(VideoCodec::Hevc));
        let options=CreateOptions::from_json(&serde_json::json!({"video_codecs":["av1"]})).unwrap();
        assert!(manager.create(&context(),"local",&options).is_err());
    }

    #[test]
    fn state_revision_is_monotonic_and_terminal_is_stable() {
        let runtime = Mutex::new(Runtime::new());
        {
            let mut r = runtime.lock().unwrap();
            assert_eq!(r.transition(SessionStateKind::Connecting, false), 2);
            assert_eq!(r.transition(SessionStateKind::Active, true), 3);
        }
        let manager = manager();
        let _ = manager;
        assert!(SessionStateKind::Closed.is_terminal());
    }

    #[test]
    fn message_encodes_as_hbb_video_frame() {
        use crate::proto::{message::Union, Message};
        use protobuf::Message as _;
        let encoded = EncodedFrame {
            data: vec![0, 0, 0, 1, 0x67, 1, 2, 3],
            key: true,
            pts_ms: 42,
        };
        let bytes = to_message(encoded).unwrap();
        let message = Message::parse_from_bytes(&bytes).unwrap();
        let Some(Union::VideoFrame(video)) = message.union else {
            panic!("expected video frame");
        };
        let Some(crate::proto::video_frame::Union::H264s(frames)) = video.union else {
            panic!("expected h264s");
        };
        assert_eq!(frames.frames.len(), 1);
        assert_eq!(frames.frames[0].pts, 42);
        assert!(frames.frames[0].key);
        assert_eq!(&frames.frames[0].data[..], &[0, 0, 0, 1, 0x67, 1, 2, 3]);
    }
}
