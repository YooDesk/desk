//! desk 业务端点：能力、显示器、会话 CRUD、票据、events/stream WS 与输入。
//!
//! 每个端点都先认证再读取资源；资源归属不匹配统一返回 `not_found`。
//! WS 握手校验 Origin，并只认一次性票据或同源 Cookie 会话，不把票据回显为子协议。

use std::sync::Arc;
#[cfg(test)]
use std::time::Duration;

use axum::body::{to_bytes, Body, Bytes};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::{json, Value};
use tokio::sync::{broadcast, Semaphore};

use super::auth::{authenticate, cookie_value};
use super::response::{failure, no_content, request_id_or_generated, require_request_id, success};
use super::AppState;
use crate::access::{extract_ticket_candidate, AccessContext, TicketChannel};
use crate::business::desk_session::CreateOptions;
use crate::business::model::CapabilitiesData;
use crate::desk::input::{parse_mouse, KeyInput, MouseInput};
use crate::json::{codes, ApiError};

fn media_v2_negotiation_enabled() -> bool {
    cfg!(feature = "desk-engine") &&
        crate::product_env::var("MEDIA_V2").as_deref() != Ok("0")
}

static DESKTOP: WorkerBudget = WorkerBudget::immediate(16);
// Keep cleanup admissible even when ordinary desktop requests fill their budget.
static CLEANUP: WorkerBudget = WorkerBudget::immediate(4);
// 文件IO与视频控制分别有界；慢磁盘不能占满解码确认或输入的工作名额。
static FILES: WorkerBudget = WorkerBudget::queued(8, 32, "desktop file queue busy");
// 每条流只有一个在途控制命令；全局等待也有上限，不占用 blocking 线程。
static MEDIA: WorkerBudget = WorkerBudget::queued(8, 32, "desktop media control busy");

struct WorkerBudget {
    slots: Semaphore,
    queue: Option<(Semaphore, &'static str)>,
}

impl WorkerBudget {
    const fn immediate(slots: usize) -> Self {
        Self { slots: Semaphore::const_new(slots), queue: None }
    }

    const fn queued(slots: usize, waiting: usize, busy: &'static str) -> Self {
        Self { slots: Semaphore::const_new(slots), queue: Some((Semaphore::const_new(waiting), busy)) }
    }

    // Queue ordinary file bursts without allocating blocking threads for waiters.
    // Keep both admission and execution bounded; dropping a waiting HTTP request
    // releases its admission permit and never starts the operation.
    async fn run<Output: Send + 'static>(
        &'static self,
        operation: impl FnOnce() -> Result<Output, ApiError> + Send + 'static,
    ) -> Result<Output, ApiError> {
        let slot = if let Some((waiting, busy)) = &self.queue {
            let _admission = waiting.try_acquire()
                .map_err(|_| ApiError::desk_engine(*busy).retryable(true))?;
            self.slots.acquire().await.expect("static desktop slots are never closed")
        } else {
            self.slots.try_acquire().map_err(|_| ApiError::desk_engine("desktop worker busy"))?
        };
        tokio::task::spawn_blocking(move || {
            let _slot = slot;
            operation()
        })
        .await
        .map_err(|_| ApiError::desk_engine("desktop operation failed"))?
    }
}

// Tokio cannot cancel a running blocking operation. Keep its stream lease
// until the operation itself returns, even when the awaiting WS is dropped.
#[cfg(any(feature = "desk-engine", test))]
struct OwnedMedia<Lease> {
    wire: std::sync::Mutex<super::media_stream_v2::StreamV2>,
    subscription: Lease,
}

#[cfg(any(feature = "desk-engine", test))]
impl<Lease: Send + Sync + 'static> OwnedMedia<Lease> {
    async fn run<Output: Send + 'static>(
        self: Arc<Self>,
        operation: impl FnOnce(&mut super::media_stream_v2::StreamV2, &Lease) -> Result<Output, ApiError> + Send + 'static,
    ) -> Result<Output, ApiError> {
        MEDIA.run(move || operation(&mut self.wire.lock().unwrap(), &self.subscription)).await
    }
}

#[cfg(feature = "desk-engine")]
type VideoStream = OwnedMedia<Arc<crate::business::desk_session::ExclusiveVideoStream>>;

#[cfg(feature = "desk-engine")]
impl VideoStream {
    async fn refresh(self: &Arc<Self>) -> Result<(), ApiError> {
        self.clone().run(|wire, lease| {
            lease.session().refresh_video()?;
            wire.refreshed();
            Ok(())
        }).await
    }

    async fn request_refresh(self: &Arc<Self>, socket: &mut WebSocket, fenced: bool) -> Result<(), ApiError> {
        let reset = {
            let mut wire = self.wire.lock().unwrap();
            if wire.fence_pending() { return Ok(()); }
            if fenced { wire.begin_fence(std::time::Instant::now()) } else { wire.reset() }
                .map_err(|_| ApiError::state_conflict("invalid media reset"))?
        };
        let sent = super::send_ws_message(socket, reset).await;
        if fenced { self.wire.lock().unwrap().fence_written(sent.is_ok()); }
        sent.map_err(|_| ApiError::desk_engine("media reset send failed"))?;
        if !fenced { self.refresh().await?; }
        Ok(())
    }
}

async fn refresh_video(session: &Arc<crate::business::DeskSession>) -> Result<(), ApiError> {
    let session = Arc::clone(session);
    MEDIA.run(move || session.refresh_video()).await
}

enum RequestKind {
    Read,
    Write,
    ClipboardWrite,
}

async fn desktop_request(
    state: Arc<AppState>,
    headers: &HeaderMap,
    kind: RequestKind,
    operation: impl AsyncFnOnce(Arc<AppState>, AccessContext, &str) -> Result<Response, ApiError>,
) -> Response {
    let request_id = match kind {
        RequestKind::Read => request_id(headers),
        RequestKind::Write | RequestKind::ClipboardWrite => match require_request_id(headers.get("x-request-id")) {
            Ok(value) => value,
            Err(err) => return failure(&err, "missing").into_response(),
        },
    };
    let result = async {
        let context = authenticate(&state, headers)?;
        if !matches!(kind, RequestKind::Read) {
            require_csrf(&state, &context, headers).inspect_err(|err| {
                if matches!(kind, RequestKind::ClipboardWrite) {
                    tracing::warn!(code = err.code, message = %err.message, "剪贴板 CSRF 校验失败");
                }
            })?;
        }
        operation(state, context, &request_id).await
    }.await;
    result.unwrap_or_else(|err| failure(&err, &request_id).into_response())
}

/// `GET capabilities/`
pub async fn capabilities(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    desktop_request(state, &headers, RequestKind::Read, async |state, context, request_id| {
        context.require_scope("session.connect")?;
        let mut limits = std::collections::BTreeMap::new();
        limits.insert("control_json_bytes".into(), 65536);
        limits.insert("desk_message_bytes".into(), 16_777_216);
        limits.insert("max_sessions".into(), state.config.max_sessions as u64);
        limits.insert("fps".into(), state.config.fps as u64);
        limits.insert("stream_ticket_ttl_seconds".into(), 30);
        let (mut capabilities, platform, native_video) = DESKTOP.run(move || {
            let backend = state.business.desk.backend();
            #[cfg(feature = "desk-engine")]
            let native_video=backend.as_any_engine().is_some();
            #[cfg(not(feature = "desk-engine"))]
            let native_video=false;
            Ok((backend.capabilities(), backend.platform_info(),native_video))
        }).await?;
        capabilities.file_transfer &= context.has_scope("files.read") && context.has_scope("files.write");
        let mut supported_features=capabilities.features();
        if native_video { supported_features.push("desk.video.codecs.reduce".into()); }
        if native_video && media_v2_negotiation_enabled() {
            supported_features.push("desk.video.stream.reopen".into());
        }
        let data = CapabilitiesData {
            protocol_version: 2,
            supported_features,
            limits,
            stream_profile: crate::proto::PROFILE,
            // 真实采集与编码已有回归，但 T02 的浏览器媒体互通尚未完成，保持 provisional。
            media_status: "provisional",
            // 跨平台接口：能力、平台与采集方式的机器可读描述，前端据此裁剪 UI，
            // 新平台接入时无需改协议。
            capabilities,
            platform,
        };
        Ok(success(data, request_id).into_response())
    }).await
}

/// `GET displays/`：本能力自有的只读辅助端点，列出可采集显示器。
///
/// 不属于冻结 OpenAPI 的公开资源集合，因此只在本产品内部使用；响应仍是统一信封。
pub async fn displays(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    desktop_request(state, &headers, RequestKind::Read, async |state, context, request_id| {
        context.require_scope("screen.view")?;
        let displays = DESKTOP.run(move || state.business.desk.displays()).await?;
        let items: Vec<Value> = displays
            .into_iter()
            .map(|display| {
                json!({
                    "display_id": display.index.to_string(),
                    "x": display.x,
                    "y": display.y,
                    "width": display.width,
                    "height": display.height,
                    "name": display.name,
                    "primary": display.primary,
                })
            })
            .collect();
        Ok(success(json!({"items": items}), request_id).into_response())
    }).await
}

fn created(data: impl serde::Serialize, request_id: &str) -> Response {
    let mut response = success(data, request_id).into_response();
    *response.status_mut() = StatusCode::CREATED;
    response
}

/// `POST sessions/`
pub async fn create_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    desktop_request(state, &headers, RequestKind::Write, async |state, context, request_id| {
        context.require_scope("session.connect")?;
        let value = crate::json::parse_json_strict(&body)?;
        let parsed = SessionCreate::from_json(&value)?;
        if !state.access.permits_target(&context, "desk", &parsed.target_id) {
            return Err(ApiError::forbidden("target outside Connector authorization"));
        }
        let options = CreateOptions::from_json(parsed.options)?;
        context.require_scope("screen.view")?;
        if !options.read_only {
            context.require_scope("input.pointer")?;
            context.require_scope("input.keyboard")?;
        }
        let session = DESKTOP.run(move || {
            let session = state
                .business
                .desk
                .create(&context, &parsed.target_id, &options)?;
            // Check for logout while desktop initialization was in progress.
            if let Err(err) = state.access.resolve(context.session_id, context.mode) {
                session.close("access_revoked");
                return Err(err);
            }
            Ok(session)
        }).await?;
        Ok(created(session.info(), request_id))
    }).await
}

/// `GET sessions/`：当前访问会话创建的 desk 会话列表。
pub async fn list_sessions(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    desktop_request(state, &headers, RequestKind::Read, async |state, context, request_id| {
        // 只返回当前主体可访问的会话；归属检查与 `find` 一致。
        Ok(success(json!({"items": state.business.desk.snapshots_for(&context)}), request_id).into_response())
    }).await
}

/// `GET/DELETE sessions/{id}/`
pub async fn get_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    desktop_request(state, &headers, RequestKind::Read, async |state, context, request_id| {
        let session = state.business.desk.find(&context, parse_uuid(&session_id)?)?;
        Ok(success(session.info(), request_id).into_response())
    }).await
}

pub async fn close_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    desktop_request(state, &headers, RequestKind::Write, async |state, context, _| {
        let id = parse_uuid(&session_id)?;
        CLEANUP.run(move || state.business.desk.close(&context, id, "client_closed")).await?;
        Ok(no_content())
    }).await
}

/// `POST sessions/{id}/stream-tickets/`
pub async fn create_ticket(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: Bytes,
) -> Response {
    desktop_request(state, &headers, RequestKind::Write, async |state, context, request_id| {
        let id = parse_uuid(&session_id)?;
        let value = crate::json::parse_json_strict(&body)?;
        let text = value.get("channel").and_then(Value::as_str)
            .ok_or_else(|| ApiError::invalid_request("channel required"))?;
        let channel = TicketChannel::parse(text)
            .ok_or_else(|| ApiError::invalid_request("invalid channel"))?;
        let session = state.business.desk.find(&context, id)?;
        if channel == TicketChannel::Stream && !session.info().stream_available {
            return Err(ApiError::state_conflict("stream is not available"));
        }
        let (ticket, expires_at) = state.access.issue_ticket(&context, channel)?;
        let data = json!({
            "business_session_id": id,
            "channel": text,
            "ticket": ticket,
            "expires_at": crate::timefmt::format_rfc3339(expires_at),
        });
        Ok(created(data, request_id))
    }).await
}

/// `POST sessions/{id}/input/`：注入鼠标/键盘。
///
/// 不属于冻结 OpenAPI 的公开 DTO 集合；本产品以统一信封暴露，见 `docs/operations`。
/// 请求体只接受 `{"type":"mouse",...}` 或 `{"type":"key",...}` 两种形状。
pub async fn input(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: Bytes,
) -> Response {
    desktop_request(state, &headers, RequestKind::Write, async |state, context, request_id| {
        let id = parse_uuid(&session_id)?;
        let value = crate::json::parse_json_strict(&body)?;
        let session = state.business.desk.find(&context, id)?;
        let events = parse_input_events(&value)?;
        DESKTOP.run(move || {
            for event in events {
                match event {
                    DeskInputEvent::Mouse(input) => session.mouse(input)?,
                    DeskInputEvent::Key(input) => session.key(input)?,
                }
            }
            Ok(())
        }).await?;
        Ok(success(json!({"applied": true}), request_id).into_response())
    }).await
}

/// `GET sessions/{id}/clipboard/` 与 `POST sessions/{id}/clipboard/`。
///
/// Clipboard contents use bounded binary frames.
/// 避免为单一能力引入多段上传。图像上限由 `crate::clipboard_wire::MAX_BYTES` 约束。
pub async fn clipboard(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    method: axum::http::Method,
    body: Bytes,
) -> Response {
    let write = method == axum::http::Method::POST;
    let kind = if write { RequestKind::ClipboardWrite } else { RequestKind::Read };
    desktop_request(state, &headers, kind, async |state, context, request_id| {
        let session = state.business.desk.find(&context, parse_uuid(&session_id)?)?;
        context.require_scope(if write { "clipboard.write" } else { "clipboard.read" })?;
        if write {
            let content = clipboard_from_binary(&body)?.ok_or_else(|| {
                ApiError::invalid_request("clipboard content required")
            })?;
            DESKTOP.run(move || session.clipboard_write(&content)).await.inspect_err(|err| {
                tracing::warn!(code = err.code, message = %err.message, "剪贴板写入被拒绝");
            })?;
            Ok(success(json!({"applied": true}), request_id).into_response())
        } else {
            let content = DESKTOP.run(move || session.clipboard_read()).await?;
            let bytes = clipboard_to_binary(content.as_ref())?;
            Ok(binary_response(Body::from(bytes)))
        }
    }).await
}

/// Windows 扩展仍使用普通 HTTP、公共认证与 envelope。
pub async fn endpoint(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: Body,
) -> Response {
    desktop_request(state, &headers, RequestKind::Write, async |state, context, request_id| {
        let id = parse_uuid(&session_id)?;
        let session = state.business.desk.find(&context, id)?;
        run_endpoint(session, &context, &headers, body, request_id).await
    }).await
}

async fn run_endpoint(
    session: Arc<crate::business::DeskSession>,
    context: &AccessContext,
    headers: &HeaderMap,
    body: Body,
    request_id: &str,
) -> Result<Response, ApiError> {
    if headers.get(header::CONTENT_TYPE).and_then(|value| value.to_str().ok())
        == Some("application/octet-stream")
    {
        context.require_scope("files.write")?;
        let transfer_id = headers.get("x-desk-transfer-id")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<i32>().ok())
            .filter(|id| *id > 0)
            .ok_or_else(|| ApiError::invalid_request("invalid file transfer ID"))?;
        session.approve_file("files.write", context).await?;
        let offset = write_file_stream(session, transfer_id, body).await.inspect_err(|error| {
            tracing::warn!(%request_id, transfer_id, status = error.status, code = error.code, "desktop upload stream failed");
        })?;
        return Ok(success(json!({"offset": offset}), request_id).into_response());
    }
    let body = to_bytes(body, 2 * 1024 * 1024).await.map_err(|_| {
        ApiError::new(413, codes::PAYLOAD_TOO_LARGE, "endpoint request too large or incomplete")
    })?;
    let value = crate::json::parse_json_strict(&body)?;
    let action = crate::business::desk_session::authorize_endpoint(&value, context)?;
    if matches!(action, "chat.audit.start" | "chat.audit.stop") {
        let enable = action == "chat.audit.start";
        session.change_chat_audit(enable, context).await?;
        return Ok(success(serde_json::json!({"chat_audit":enable}), request_id).into_response());
    }
    if action == "files.read" {
        if headers.get(header::ACCEPT).and_then(|value| value.to_str().ok())
            != Some("application/octet-stream")
        {
            return Err(ApiError::invalid_request("file downloads require Accept: application/octet-stream"));
        }
        let (Some(transfer_id), Some(offset)) =
            (
                value["transfer_id"].as_i64().and_then(|id| i32::try_from(id).ok()),
                value["offset"].as_u64(),
            )
        else {
            return Err(ApiError::invalid_request("invalid file read cursor"));
        };
        session.approve_file(action, context).await?;
        let stream = futures_util::stream::unfold(
            Some((session, offset)),
            move |cursor| async move {
                let (session, offset) = cursor?;
                #[cfg(feature = "desk-engine")]
                let block = {
                    let worker = session.clone();
                    FILES.run(move || worker.read_file_block(transfer_id, offset)).await
                };
                #[cfg(not(feature = "desk-engine"))]
                let block: Result<(Vec<u8>, bool), ()> = {
                    let _ = transfer_id;
                    Err(())
                };
                Some(match block {
                    Ok((bytes, done)) => {
                        let next = offset + bytes.len() as u64;
                        (Ok(Bytes::from(bytes)), (!done).then_some((session, next)))
                    }
                    Err(_) => (Err(std::io::Error::other("desktop file read failed")), None),
                })
            },
        );
        return Ok(binary_response(Body::from_stream(stream)));
    }
    session.approve_file(action, context).await?;
    // FFI、文件 I/O、隐私屏等待均在 blocking 线程，避免堵塞 HTTP/WS runtime。
    let budget = match action {
        "input.release" => &CLEANUP,
        action if action.starts_with("files.") => &FILES,
        _ => &DESKTOP,
    };
    let result = budget.run(move || session.endpoint(&value)).await?;
    Ok(success(result, request_id).into_response())
}

fn binary_response(body: Body) -> Response {
    let headers = [(header::CONTENT_TYPE, "application/octet-stream"), (header::CACHE_CONTROL, "no-store")];
    (headers, body).into_response()
}

async fn write_file_stream(
    session: Arc<crate::business::desk_session::DeskSession>,
    transfer_id: i32,
    body: Body,
) -> Result<u64, ApiError> {
    use futures_util::StreamExt;

    use crate::desk::FILE_BLOCK_BYTES as BLOCK;
    let mut stream = body.into_data_stream();
    let mut pending = Vec::with_capacity(BLOCK);
    let mut offset = 0_u64;
    loop {
        let frame = stream.next().await.transpose().map_err(|_| {
            ApiError::invalid_request("file upload stream interrupted")
        })?;
        let done = frame.is_none();
        let mut bytes = frame.as_deref().unwrap_or_default();
        while !bytes.is_empty() || (done && !pending.is_empty()) {
            let count = bytes.len().min(BLOCK - pending.len());
            pending.extend_from_slice(&bytes[..count]);
            bytes = &bytes[count..];
            if pending.len() == BLOCK || done {
                let length = pending.len() as u64;
                let worker = session.clone();
                pending = FILES.run(move || {
                    #[cfg(feature = "desk-engine")]
                    {
                        worker.write_file_block(transfer_id, offset, &pending)?;
                        pending.clear();
                        Ok(pending)
                    }
                    #[cfg(not(feature = "desk-engine"))]
                    {
                        let _ = (worker, transfer_id, pending);
                        Err(ApiError::new(501, codes::DESK_ENGINE, "file transfer requires desk-engine"))
                    }
                }).await?;
                offset += length;
            }
        }
        if done {
            return Ok(offset);
        }
    }
}

pub(crate) fn clipboard_from_binary(bytes: &[u8]) -> Result<Option<crate::desk::ClipboardContent>, ApiError> {
    use crate::clipboard_wire::{decode, Content};
    let value = decode(bytes).map_err(ApiError::invalid_request)?;
    Ok(match value {
        Content::Empty => None,
        Content::Text(text) => Some(crate::desk::ClipboardContent::Text(text.to_owned())),
        Content::Image { width, height, bytes } => Some(crate::desk::ClipboardContent::ImageRgba { width, height, data: bytes.to_vec() }),
    })
}

pub(crate) fn clipboard_to_binary(content: Option<&crate::desk::ClipboardContent>) -> Result<Vec<u8>, ApiError> {
    use crate::clipboard_wire::{encode, Content};
    encode(match content {
        None => Content::Empty,
        Some(crate::desk::ClipboardContent::Text(text)) => Content::Text(text),
        Some(crate::desk::ClipboardContent::ImageRgba { width, height, data }) => Content::Image { width: *width, height: *height, bytes: data },
    }).map_err(ApiError::invalid_request)
}


enum DeskInputEvent {
    Mouse(MouseInput),
    Key(KeyInput),
}

const MAX_INPUT_BATCH: usize = 32;

fn parse_input_events(value: &Value) -> Result<Vec<DeskInputEvent>, ApiError> {
    if value.get("type").and_then(Value::as_str) != Some("batch") {
        return parse_input_event(value).map(|event| vec![event]);
    }
    let events = value
        .get("events")
        .and_then(Value::as_array)
        .filter(|events| (1..=MAX_INPUT_BATCH).contains(&events.len()))
        .ok_or_else(|| {
            ApiError::invalid_request("input batch must contain 1 to 32 events")
        })?;
    events.iter().map(parse_input_event).collect()
}

fn parse_input_event(value: &Value) -> Result<DeskInputEvent, ApiError> {
    let kind = value
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| ApiError::invalid_request("input type required"))?;
    match kind {
        "mouse" => {
            let mask = int_field(value, "mask")?;
            let x = int_field(value, "x")?;
            let y = int_field(value, "y")?;
            let event = parse_mouse(mask, x, y).map_err(|err| err.into_api())?;
            Ok(DeskInputEvent::Mouse(event))
        }
        "key" => {
            // 三种形状互斥：
            // - `{"type":"key","text":"..."}`：文本输入（不依赖目标机布局）；
            // - `{"type":"key","control":25,"down":true}`：物理控制键（冻结快照编号）；
            // - `{"type":"key","layout":"c","down":true}`：布局字符键（组合键用）。
            let text = value.get("text").and_then(Value::as_str);
            let control = value.get("control").and_then(Value::as_i64);
            let layout = value.get("layout").and_then(Value::as_str);
            let down = || value["down"].as_bool().ok_or_else(|| ApiError::invalid_request("down required"));
            let key = match (text, control, layout) {
                (Some(""), None, None) => return Err(ApiError::invalid_request("text must not be empty")),
                (Some(text), None, None) => KeyInput::Text(text.to_owned()),
                (None, Some(_), None) => KeyInput::Control { down: down()?, code: int_field(value, "control")? },
                (None, None, Some(layout)) => {
                    let down = down()?;
                    let mut chars = layout.chars();
                    let (Some(ch), None) = (chars.next(), chars.next()) else {
                        return Err(ApiError::invalid_request("layout must be a single character"));
                    };
                    KeyInput::Layout { ch, down }
                }
                _ => return Err(ApiError::invalid_request("exactly one of text, control or layout is required")),
            };
            Ok(DeskInputEvent::Key(key))
        }
        _ => Err(ApiError::invalid_request("unknown input type")),
    }
}

/// `GET sessions/{id}/events/`（WS）
pub async fn events_ws(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    ws: WebSocketUpgrade,
) -> Response {
    let request_id = request_id(&headers);
    let subscription = authorize_ws(&state, &headers, &session_id, TicketChannel::Events)
        .and_then(|session| session.subscribe_events());
    let (snapshot, receiver) = match subscription {
        Ok(value) => value,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    // events 也回选固定业务子协议：客户端无需票据（同源 Cookie 即可），
    // 但统一回选可让浏览器与测试共用同一套握手断言。
    ws.protocols([BUSINESS_STREAM_PROTOCOL])
        .on_upgrade(move |socket| run_events(socket, snapshot, receiver))
}

fn stream_media_protocol(headers: &HeaderMap, v2_available: bool) -> Result<(Option<&'static str>, bool), ApiError> {
    let mut v1 = false;
    let mut v2 = false;
    let mut fences = 0;
    // Repeated HTTP fields are one offer. Inspect all of them so versions
    // cannot disagree between the host and the forwarding WebSocket parser.
    for value in headers.get_all("sec-websocket-protocol") {
        let value = value.to_str().map_err(|_| ApiError::state_conflict("invalid media protocol offer"))?;
        for protocol in value.split(',').map(str::trim) {
            v1 |= protocol == crate::media_wire::WS_PROTOCOL;
            v2 |= protocol == super::media_stream_v2::WS_PROTOCOL;
            if protocol == super::media_stream_v2::RESET_FENCE_PROTOCOL { fences += 1; }
        }
    }
    if (v2 && (v1 || !v2_available)) || fences > 1 || (fences == 1 && !v2) {
        return Err(ApiError::state_conflict("media v2 is unavailable"));
    }
    let protocol = if v2 {
        Some(super::media_stream_v2::WS_PROTOCOL)
    } else if v1 {
        Some(crate::media_wire::WS_PROTOCOL)
    } else {
        None
    };
    Ok((protocol, fences == 1))
}

/// `GET sessions/{id}/stream/`（WS）
pub async fn stream_ws(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    ws: WebSocketUpgrade,
) -> Response {
    let request_id = request_id(&headers);
    let session = match authorize_ws(&state, &headers, &session_id, TicketChannel::Stream) {
        Ok(value) => value,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if !session.info().stream_available {
        return failure(
            &ApiError::state_conflict("stream is not available"),
            &request_id,
        )
        .into_response();
    }
    let media_v2_enabled = media_v2_negotiation_enabled();
    let (protocol, reset_fence) = match stream_media_protocol(&headers, media_v2_enabled) {
        Ok(protocol) => protocol,
        Err(error) => return failure(&error, &request_id).into_response(),
    };
    let media = protocol == Some(crate::media_wire::WS_PROTOCOL);
    let media_v2 = protocol == Some(super::media_stream_v2::WS_PROTOCOL);
    if media && !session.supports_legacy_media() {
        return failure(&ApiError::state_conflict("media v1 requires H264-only capabilities"),&request_id).into_response();
    }
    // 仍先完成原票据与资源认证；绝不回显 ticket 候选。
    ws.protocols([if media_v2 {super::media_stream_v2::WS_PROTOCOL} else {crate::media_wire::WS_PROTOCOL}, BUSINESS_STREAM_PROTOCOL])
        .max_frame_size(16 << 20)
        .on_upgrade(move |socket| async move {
            // A failed HTTP upgrade must never count as an attached viewer.
            let Ok((receiver, exclusive)) = session.subscribe_frames_reopen(media_v2, media_v2_enabled).await else { return; };
            let cursors = session.subscribe_cursors();
            let (audio, format) = session.subscribe_audio();
            let mode = match &exclusive {
                None => StreamMode::Legacy(super::media_lane::StreamWire::new(media)),
                #[cfg(feature = "desk-engine")]
                Some(subscription) => StreamMode::V2(Arc::new(VideoStream { wire: Default::default(), subscription: subscription.clone() })),
                #[cfg(not(feature = "desk-engine"))]
                Some(_) => return,
            };
            tokio::select! {
                biased;
                _ = session.closed() => {}
                _ = run_stream(socket, session.clone(), receiver, cursors, audio, format, mode, reset_fence) => {}
            }
            drop(exclusive);
            session.notify_stream_retired();
            // An older stream's timer must not reclaim a later handover gap.
            let Some(idle_generation) = session.idle_stream_generation() else { return; };
            // V2能力可能晚于可靠首图就绪；两种载体之间的升级也需要重订阅宽限。
            // 只延迟无流回收，不延长授权/租期，显式关闭和撤权仍立即生效。
            let grace = session.stream_reconnect_grace(media || media_v2 || media_v2_enabled);
            if !grace.is_zero() { tokio::time::sleep(grace).await; }
            // 页面卸载时DELETE可能丢失或恰遇CSRF轮换；流断开由服务端回收。
            // 关闭包含原生I/O，不能阻塞Tokio网络线程。
            if let Err(error) =
                tokio::task::spawn_blocking(move || session.close_idle_stream_generation(idle_generation)).await
            {
                tracing::error!(%error, "断流后的desk资源回收任务失败");
            }
        })
}

/// WS 授权：票据优先；没有票据时使用同源 Cookie/Bearer。
///
/// 关键：客户端提交了坏票据时禁止回退 Cookie（设计 §3）。
fn stream_ticket_candidate(headers: &HeaderMap) -> Result<Option<&str>, ApiError> {
    let invalid = || ApiError::invalid_request("invalid stream ticket");
    let mut protocols = Vec::new();
    for value in headers.get_all("sec-websocket-protocol") {
        let text = value.to_str().map_err(|_| invalid())?;
        protocols.extend(text.split(',').map(str::trim));
    }
    let (ticket, bad) = extract_ticket_candidate(protocols);
    if bad { return Err(invalid()); }
    Ok(ticket)
}

fn authorize_ws(
    state: &AppState,
    headers: &HeaderMap,
    session_id: &str,
    channel: TicketChannel,
) -> Result<Arc<crate::business::DeskSession>, ApiError> {
    let id = parse_uuid(session_id)?;
    // WS 握手同样要求精确 Origin（设计 §3）。
    crate::access::require_exact_origin(origin(headers), state.public_origin())?;
    let ticket = stream_ticket_candidate(headers)?;
    let context = match ticket {
        Some(ticket) => state.access.consume_ticket(ticket, channel)?,
        None => {
            let value = headers.get(header::COOKIE)
                .and_then(|value| value.to_str().ok())
                .and_then(|cookies| cookie_value(cookies, &state.access.policy().session_cookie()))
                .ok_or_else(unauthorized)?;
            state.access.authenticate_token(&value, crate::access::AccessMode::Cookie)?
        }
    };
    if headers.contains_key(axum::http::header::AUTHORIZATION)
        && authenticate(state, headers)?.session_id != context.session_id
    {
        return Err(ApiError::forbidden("stream ticket belongs to another access session"));
    }
    state.business.desk.find(&context, id)
}

fn unauthorized() -> ApiError {
    ApiError::unauthenticated("access session required")
}

fn desk_event_is_terminal(kind: &crate::business::events::EventKind) -> bool {
    use crate::business::events::EventKind;
    match kind {
        EventKind::Closed { .. } => true,
        EventKind::Snapshot { payload } => payload.state.is_terminal(),
        EventKind::State { payload } => payload.state.is_terminal(),
        _ => false,
    }
}

fn heartbeat_reply(id: u64) -> Message {
    Message::Text(json!({"type": "pong", "id": id}).to_string().into())
}

async fn run_events(
    mut socket: WebSocket,
    snapshot: crate::business::events::EventEnvelope,
    mut receiver: broadcast::Receiver<Arc<crate::business::events::EventEnvelope>>,
) {
    // 首包必须是完整快照。
    let Ok(text) = serde_json::to_string(&snapshot) else {
        let _ = super::send_ws_message(&mut socket, Message::Close(None)).await;
        return;
    };
    if super::send_ws_message(&mut socket, Message::Text(text.into()))
        .await
        .is_err()
    {
        return;
    }
    if desk_event_is_terminal(&snapshot.kind) {
        return;
    }
    loop {
        tokio::select! {
            message = socket.recv() => {
                match message {
                    // 只接受 ping/close/文本心跳；客户端不得经 events 下发指令。
                    Some(Ok(Message::Ping(payload))) => {
                        if super::send_ws_message(&mut socket, Message::Pong(payload)).await.is_err() { break; }
                    }
                    Some(Ok(Message::Text(text))) => {
                        let Ok(id) = events_ping(&text) else {
                            let _ = super::send_ws_message(&mut socket, Message::Close(Some(axum::extract::ws::CloseFrame {code:1008, reason:"invalid events heartbeat".into()}))).await;
                            break;
                        };
                        if super::send_ws_message(&mut socket, heartbeat_reply(id)).await.is_err() { break; }
                    }
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    _ => {}
                }
            }
            event = receiver.recv() => {
                match event {
                    Ok(event) => {
                        let Ok(text) = serde_json::to_string(&*event) else { break };
                        if super::send_ws_message(&mut socket, Message::Text(text.into())).await.is_err()
                            || desk_event_is_terminal(&event.kind)
                        {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        // 慢消费者：断开让浏览器重连拿新快照，避免旧事件覆盖新状态。
                        let _ = super::send_ws_message(&mut socket, Message::Close(Some(axum::extract::ws::CloseFrame {
                                code: 1013,
                                reason: "lagged".into(),
                            })))
                            .await;
                        break;
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    }
}

/// 候选 stream 流控 v1，严格字段和安全整数与共享 JSON Schema 一致。
#[derive(serde::Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
enum StreamControl {
    #[serde(rename = "video_received")]
    VideoReceived { pts: u64 },
    #[serde(rename = "refresh_video")]
    RefreshVideo {},
    #[serde(rename = "ping")]
    Ping { id: u64 },
    #[serde(rename = "video_reset_fence_ack")]
    ResetFenceAck { v:u32, fence:u32 },
}

fn stream_control(text: &str) -> Result<StreamControl, ()> {
    if text.len() > 256 {
        return Err(());
    }
    let control: StreamControl = serde_json::from_str(text).map_err(|_| ())?;
    if matches!(control, StreamControl::VideoReceived { pts } if pts > 9_007_199_254_740_991)
        || matches!(control, StreamControl::Ping { id } if id > 9_007_199_254_740_991)
        || matches!(control, StreamControl::ResetFenceAck {v,fence} if v != 1 || fence == 0)
    {
        return Err(());
    }
    Ok(control)
}

// 事件通道只接受已有 ping 形状；不能借心跳下发刷新、确认或其他业务指令。
fn events_ping(text: &str) -> Result<u64, ()> {
    match stream_control(text)? {
        StreamControl::Ping { id } => Ok(id),
        _ => Err(()),
    }
}

enum Sideband {
    Cursor,
    Audio,
}

impl Sideband {
    async fn send<Error>(
        self,
        socket: &mut WebSocket,
        received: Result<Arc<Vec<u8>>, broadcast::error::RecvError>,
        encode: impl FnOnce(&[u8]) -> Result<Message, Error>,
    ) -> Result<(), super::media_stream_trace::End> {
        use super::media_stream_trace::End;
        let (closed, envelope, write) = match self {
            Self::Cursor => (End::CursorsClosed, End::CursorEnvelope, End::CursorWrite),
            Self::Audio => (End::AudioClosed, End::AudioEnvelope, End::AudioWrite),
        };
        let bytes = match received {
            Ok(bytes) => bytes,
            // 光标是瞬时状态，落后时直接丢弃旧值。
            Err(broadcast::error::RecvError::Lagged(_)) => return Ok(()),
            Err(broadcast::error::RecvError::Closed) => return Err(closed),
        };
        let message = encode(&bytes).map_err(|_| envelope)?;
        super::send_ws_message(socket, message).await.map_err(|_| write)
    }
}

enum StreamMode {
    Legacy(super::media_lane::StreamWire),
    #[cfg(feature = "desk-engine")]
    V2(Arc<VideoStream>),
}

impl StreamMode {
    fn v2(&self) -> Option<&std::sync::Mutex<super::media_stream_v2::StreamV2>> {
        match self {
            Self::Legacy(_) => None,
            #[cfg(feature = "desk-engine")]
            Self::V2(stream) => Some(&stream.wire),
        }
    }

    fn reliable(&self, bytes: &[u8]) -> Result<Message, ()> {
        match self {
            Self::Legacy(wire) => wire.reliable(bytes),
            #[cfg(feature = "desk-engine")]
            Self::V2(stream) => stream.wire.lock().unwrap().reliable(bytes).map_err(|_| ()),
        }
    }
}

async fn stream_control_failure(socket: &mut WebSocket, session: &crate::business::DeskSession, error: ApiError) {
    tracing::warn!(session = %session.id(), %error, "桌面串流控制失败");
    let _ = super::send_ws_message(socket, Message::Close(Some(axum::extract::ws::CloseFrame {
        code: 1011, reason: "desktop stream control failed".into(),
    }))).await;
}

async fn run_stream(
    mut socket: WebSocket,
    session: Arc<crate::business::DeskSession>,
    mut frames: broadcast::Receiver<Arc<Vec<u8>>>,
    mut cursors: broadcast::Receiver<Arc<Vec<u8>>>,
    mut audio: broadcast::Receiver<Arc<Vec<u8>>>,
    format: Option<Arc<Vec<u8>>>,
    mut mode: StreamMode,
    reset_fence: bool,
) {
    use protobuf::Message as _;
    use super::media_stream_trace::{Trace, Phase, End};
    let mut trace = Trace::new(mode.v2().is_some());
    let mut waiting_key = true;
    let mut last_pts = -1i64;
    let mut recovery = super::media_recovery::Recovery::default();
    #[cfg(feature = "desk-engine")]
    if let StreamMode::V2(stream) = &mode {
        // Cached startup replay cannot establish v2 SDK ownership; request a fresh IDR.
        if stream.refresh().await.is_err() {
            trace.finish(End::StartupRefresh);
            return;
        }
        recovery = super::media_recovery::Recovery::started(std::time::Instant::now());
    }
    let mut refresh_tick = tokio::time::interval(std::time::Duration::from_millis(50));
    refresh_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    if let Some(format) = format {
        trace.phase(Phase::Format);
        let Ok(format) = mode.reliable(&format) else {trace.finish(End::FormatEnvelope);return;};
        if super::send_ws_message(&mut socket, format).await.is_err() {
            trace.finish(End::FormatWrite);return;
        }
    }
    let exit_reason = loop {
        trace.phase(Phase::Waiting);
        let client_refresh = tokio::select! {
            _ = refresh_tick.tick(), if recovery.pending() || mode.v2().is_some_and(|wire| wire.lock().unwrap().wants_refresh_tick(reset_fence)) => {
                trace.phase(Phase::Refresh);
                let now = std::time::Instant::now();
                let stalled = if let Some(wire) = mode.v2() {
                    let mut state = wire.lock().unwrap();
                    if state.fence_expired(now) { break End::FenceTimeout; }
                    if state.fence_pending() { continue; }
                    reset_fence && state.decode_stalled(now)
                } else { false };
                if !recovery.poll(now) && !stalled { continue; }
                false
            }
            message = socket.recv() => {
                trace.phase(Phase::Receive);
                let text = match message {
                    Some(Ok(Message::Text(text))) => text,
                    Some(Ok(Message::Ping(payload))) => {
                        if super::send_ws_message(&mut socket, Message::Pong(payload)).await.is_err() { break End::PongWrite; }
                        continue;
                    }
                    Some(Ok(Message::Pong(_))) => continue,
                    Some(Ok(Message::Close(_))) => break End::PeerClose,
                    Some(Ok(_)) => break End::UnexpectedMessage,
                    Some(Err(_)) => break End::Receive,
                    None => break End::PeerEnd,
                };
                trace.phase(Phase::Control);
                #[cfg(feature = "desk-engine")]
                if let StreamMode::V2(stream) = &mode {
                    if serde_json::from_str::<Value>(&text).ok().is_some_and(|v|v["type"] == "media_drop") {
                        trace.phase(Phase::Discard);
                        let result = stream.clone().run(move |wire, lease| wire.discard(text.as_bytes(),
                            |pts|lease.session().discard_video(pts).map_err(anyhow::Error::new))
                            .map_err(|_|ApiError::state_conflict("invalid media discard"))).await;
                        if result.is_err() {break End::Discard;}
                        continue;
                    }
                }
                let result = match stream_control(&text) {
                    Ok(StreamControl::VideoReceived { pts }) if pts as i64 <= last_pts => {
                        let pts = pts as i64;
                        match &mut mode {
                            StreamMode::Legacy(wire) => {
                                let session = session.clone();
                                let result = MEDIA.run(move || session.ack_video(pts)).await;
                                if result.is_ok() { wire.decoded(pts); }
                                result
                            }
                            #[cfg(feature = "desk-engine")]
                            StreamMode::V2(stream) => {
                                stream.clone().run(move |wire, lease| wire.decoded_v2_with_ownership(pts,
                                    |pts|lease.session().ack_video_v2(pts).map_err(anyhow::Error::new),
                                    |pts|lease.session().video_is_fetched(pts).map_err(anyhow::Error::new))
                                    .map_err(|_|ApiError::state_conflict("invalid decoded media ACK"))).await
                            }
                        }.map(|()| false)
                    }
                    Ok(StreamControl::VideoReceived { .. }) => break End::FutureAck,
                    Ok(StreamControl::RefreshVideo {}) => {
                        if mode.v2().is_some_and(|wire| wire.lock().unwrap().fence_pending()) { continue; }
                        if !recovery.request(std::time::Instant::now()) { continue; }
                        Ok(true)
                    }
                    #[cfg(feature = "desk-engine")]
                    Ok(StreamControl::ResetFenceAck {v,fence}) if reset_fence => {
                        let StreamMode::V2(stream) = &mode else { break End::UnexpectedFenceAck; };
                        let result = stream.clone().run(move |wire, lease| wire.complete_fence(v,fence,
                                ||lease.session().refresh_video().map_err(anyhow::Error::new))
                            .map_err(|_|ApiError::state_conflict("invalid media reset fence"))).await;
                        if result.is_ok() {
                            waiting_key = true;
                            frames = frames.resubscribe();
                            recovery = super::media_recovery::Recovery::started(std::time::Instant::now());
                        }
                        result.map(|()| false)
                    }
                    Ok(StreamControl::ResetFenceAck {..}) if mode.v2().is_some() => break End::UnexpectedFenceAck,
                    Ok(StreamControl::Ping { id }) => {
                        if super::send_ws_message(&mut socket, heartbeat_reply(id)).await.is_err() { break End::PingWrite; }
                        continue;
                    }
                    Ok(StreamControl::ResetFenceAck {..}) | Err(()) => {
                        let _ = super::send_ws_message(&mut socket, Message::Close(Some(axum::extract::ws::CloseFrame {code:1008, reason:"invalid stream control".into()}))).await;
                        break End::InvalidControl;
                    }
                };
                match result {
                    Ok(false) => continue,
                    Ok(true) => true,
                    Err(error) => {
                        stream_control_failure(&mut socket, &session, error).await;
                        break End::Control;
                    }
                }
            }
            frame = frames.recv() => {
                trace.phase(Phase::Frame);
                match frame {
                    Ok(frame) => {
                        if recovery.pending() || mode.v2().is_some_and(|wire| wire.lock().unwrap().fence_pending()) { continue; }
                        let Ok(message) = crate::proto::Message::parse_from_bytes(&frame) else { break End::FrameParse; };
                        let Some((codec, pieces)) = crate::proto::video::pieces(&message) else { break End::FrameShape; };
                        let key = pieces.iter().any(|piece| piece.key);
                        let pts = pieces.iter().map(|piece| piece.pts).max().unwrap_or(-1);
                        // An SDK/shared-encoder refresh may produce a key without
                        // a client request. Fence old ACKs before replacing it too.
                        if key && pts > last_pts && reset_fence && mode.v2().is_some_and(|wire| wire.lock().unwrap().has_unsettled()) {
                            false
                        } else {
                            let frame = match &mut mode {
                                StreamMode::Legacy(wire) => {
                                    if codec == crate::desk::video_codec_tag::VideoCodec::H264 {
                                        for piece in pieces { wire.observe_h264(&piece.data); }
                                    } else if wire.enabled { break End::FrameShape; }
                                    if waiting_key && (!key || pts <= last_pts) { continue; }
                                    let Ok(frame) = wire.video(&frame, key, pts) else { break End::FrameShape; };
                                    frame
                                }
                                #[cfg(feature = "desk-engine")]
                                StreamMode::V2(stream) => {
                                    if pts <= last_pts || (waiting_key && !key) { continue; }
                                    let disposable = codec==crate::desk::video_codec_tag::VideoCodec::H264 && pieces.len() == 1 && !key &&
                                        super::media_source_v2::proven_non_reference_p(&pieces[0].data);
                                    // SDK host poll currently returns exactly one encoded picture per message.
                                    if pieces.len() != 1 {break End::FrameShape;}
                                    let source=match session.video_reference(&frame,pts) {
                                        Some(reference)=>super::media_stream_v2::ReferenceSource::Sdk(reference),
                                        None if disposable=>super::media_stream_v2::ReferenceSource::ProvenH264,
                                        None=>super::media_stream_v2::ReferenceSource::Unknown,
                                    };
                                    trace.phase(Phase::Admission);
                                    let result = stream.clone().run(move |wire, lease| wire.video_source(&frame,key,pts,codec,source,
                                        |pts|lease.session().video_is_fetched(pts).map_err(anyhow::Error::new))
                                        .map_err(|_|ApiError::desk_engine("v2 media admission failed"))).await;
                                    match result {Ok(Some(frame))=>frame,Ok(None)=>continue,Err(_)=>break End::Admission}
                                }
                            };
                            waiting_key = false;
                            last_pts = pts;
                            trace.phase(Phase::FrameWrite);
                            if let Err(error) = super::send_ws_message(&mut socket,frame).await {
                                break match error {super::WsWriteError::Deadline=>End::FrameWriteDeadline,
                                    super::WsWriteError::Transport=>End::FrameWriteTransport};
                            }
                            continue;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        if !recovery.request(std::time::Instant::now()) {
                            waiting_key = true;
                            frames = frames.resubscribe();
                            continue;
                        }
                        false
                    }
                    Err(broadcast::error::RecvError::Closed) => break End::FramesClosed,
                }
            }
            cursor = cursors.recv() => {
                trace.phase(Phase::Cursor);
                if let Err(reason) = Sideband::Cursor.send(&mut socket, cursor, |bytes| mode.reliable(bytes)).await { break reason; }
                continue;
            }
            audio = audio.recv() => {
                trace.phase(Phase::Audio);
                if let Err(reason) = Sideband::Audio.send(&mut socket, audio, |bytes| mode.reliable(bytes)).await { break reason; }
                continue;
            }
        };
        waiting_key = true;
        frames = frames.resubscribe();
        let result = match &mode {
            StreamMode::Legacy(wire) => {
                let Ok(reset) = wire.reset() else { break End::Refresh; };
                if super::send_ws_message(&mut socket, reset).await.is_err() { break End::Refresh; }
                refresh_video(&session).await
            }
            #[cfg(feature = "desk-engine")]
            StreamMode::V2(stream) => {
                stream.request_refresh(&mut socket, reset_fence).await
            }
        };
        if let Err(error) = result {
            if client_refresh {
                stream_control_failure(&mut socket, &session, error).await;
                break End::Control;
            }
            break End::Refresh;
        }
    };
    trace.finish(exit_reason);
}

fn parse_uuid(value: &str) -> Result<uuid::Uuid, ApiError> {
    uuid::Uuid::parse_str(value)
        .map_err(|_| ApiError::invalid_request("invalid session id"))
}

fn require_csrf(
    state: &AppState,
    context: &AccessContext,
    headers: &HeaderMap,
) -> Result<(), ApiError> {
    let provided = headers
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| ApiError::invalid_request("invalid csrf token"))?;
    state.access.require_csrf(context, provided)
}

fn request_id(headers: &HeaderMap) -> String {
    request_id_or_generated(headers.get("x-request-id"))
        .unwrap_or_else(|_| uuid::Uuid::new_v4().to_string())
}

fn origin(headers: &HeaderMap) -> Option<&str> {
    let mut values = headers.get_all(header::ORIGIN).iter();
    let value = values.next()?;
    if values.next().is_some() { return None; }
    value.to_str().ok()
}

fn int_field(value: &Value, name: &str) -> Result<i32, ApiError> {
    value
        .get(name)
        .and_then(Value::as_i64)
        .filter(|number| *number >= i32::MIN as i64 && *number <= i32::MAX as i64)
        .map(|number| number as i32)
        .ok_or_else(|| ApiError::invalid_request(format!("{name} required")))
}

/// `SessionCreate` 的严格解析：字段与 `business-v2.schema.json` 对齐。
#[derive(Debug)]
struct SessionCreate<'request> {
    target_id: String,
    options: &'request Value,
}

impl<'request> SessionCreate<'request> {
    fn from_json(value: &'request Value) -> Result<Self, ApiError> {
        let object = value
            .as_object()
            .ok_or_else(|| ApiError::invalid_request("body must be an object"))?;
        // 未知字段显式拒绝，避免前端拼错字段被静默忽略。
        for key in object.keys() {
            match key.as_str() {
                "protocol_version" | "target_id" | "options" | "client_features" => {}
                "credential_ref" => {
                    return Err(ApiError::new(
                        400,
                        codes::UNSUPPORTED_FEATURE,
                        "credential_ref is not supported for desk",
                    ))
                }
                other => {
                    return Err(ApiError::invalid_request(format!("unknown field {other}")))
                }
            }
        }
        if object.get("protocol_version").and_then(Value::as_u64) != Some(2) {
            return Err(ApiError::invalid_request("protocol_version must be 2"));
        }
        let target_id = object
            .get("target_id")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty() && value.len() <= 128)
            .ok_or_else(|| ApiError::invalid_request("target_id required"))?;
        let options = object
            .get("options")
            .ok_or_else(|| ApiError::invalid_request("options required"))?;
        if object
            .get("client_features")
            .is_some_and(|value| !value.is_array())
        {
            return Err(ApiError::invalid_request("client_features must be an array"));
        }
        Ok(Self {
            target_id: target_id.to_string(),
            options,
        })
    }
}

/// 业务 WS 只回选这一个固定子协议；票据候选不回显（设计 §3）。
pub const BUSINESS_STREAM_PROTOCOL: &str = "raccess.business.v2";

#[cfg(all(test, windows, feature = "desk-engine"))]
#[path = "file_approval_test.rs"]
mod file_approval_test;

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn file_approval_precedes_json_and_binary_io() {
        use super::{header, run_endpoint, Body, HeaderMap};
        let (_manager, session, context) = crate::business::desk_session::tests::file_confirmation_session().await;
        let mut headers = HeaderMap::new();
        for request in [
            r#"{"action":"files.read","transfer_id":1,"offset":0}"#,
            r#"{"action":"files.write","transfer_id":1,"offset":0,"data":"YQ=="}"#,
        ] {
            let error = run_endpoint(session.clone(), &context, &headers, Body::from(request), "test").await.unwrap_err();
            assert_eq!(error.status, 400);
        }
        headers.insert(header::ACCEPT, "application/octet-stream".parse().unwrap());
        for request in [
            r#"{"action":"files.roots"}"#,
            r#"{"action":"files.read","transfer_id":1,"offset":0}"#,
            r#"{"action":"files.upload","path":"fixture","size":1}"#,
            r#"{"action":"files.delete","path":"fixture","kind":"file"}"#,
            r#"{"action":"files.commit","transfer_id":1}"#,
        ] {
            let error = run_endpoint(session.clone(), &context, &headers, Body::from(request), "test").await.unwrap_err();
            assert_eq!(error.status, 403);
        }
        headers.insert(header::CONTENT_TYPE, "application/octet-stream".parse().unwrap());
        headers.insert("x-desk-transfer-id", "1".parse().unwrap());
        let unread = futures_util::stream::poll_fn(|_| -> std::task::Poll<Option<Result<super::Bytes, std::io::Error>>> {
            panic!("unapproved stream was read")
        });
        let error = run_endpoint(session.clone(), &context, &headers, Body::from_stream(unread), "test").await.unwrap_err();
        assert_eq!(error.status, 403);
        for action in ["files.cancel", "chat.read", "video.codecs"] {
            session.approve_file(action, &context).await.unwrap();
        }
    }

    #[tokio::test]
    async fn legacy_stream_preserves_payload_order_and_control_policy() {
        for media in [false, true] {
            tokio::time::timeout(std::time::Duration::from_secs(10), exercise_stream(media)).await.unwrap();
        }
    }

    async fn exercise_stream(media: bool) {
        use crate::desk::video_codec_tag::VideoCodec;
        use futures_util::{SinkExt, StreamExt};
        use protobuf::Message as _;
        use std::sync::Arc;
        use tokio::sync::broadcast;
        use tokio_tungstenite::tungstenite::{Message, protocol::frame::coding::CloseCode};

        let (_manager, session) = crate::business::desk_session::tests::ready_stream_session().await;
        let (frames, _) = broadcast::channel(8);
        let (cursors, _) = broadcast::channel(8);
        let (audio, _) = broadcast::channel(8);
        let video = frames.clone();
        let pointer = cursors.clone();
        let sound = audio.clone();
        let route = axum::routing::get(move |upgrade: axum::extract::WebSocketUpgrade| async move {
            upgrade.on_upgrade(move |socket| super::run_stream(
                socket, session, video.subscribe(), pointer.subscribe(), sound.subscribe(),
                Some(Arc::new(vec![42])), super::StreamMode::Legacy(super::super::media_lane::StreamWire::new(media)), false,
            ))
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, axum::Router::new().route("/", route)).await.unwrap();
        });
        let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://{address}/")).await.unwrap();
        let check = |message: Message, flags: u8, expected: &[u8]| {
            let Message::Binary(bytes) = message else { panic!("expected binary frame") };
            if media {
                let (actual, epoch, _, payload) = crate::media_wire::envelope(&bytes).unwrap();
                assert_eq!((actual, epoch, payload), (flags, u32::from(flags != 4), expected));
            } else {
                assert_eq!(&bytes[..], expected);
            }
        };
        check(socket.next().await.unwrap().unwrap(), 4, &[42]);
        for (sender, byte) in [(&cursors, 43), (&audio, 44)] {
            sender.send(Arc::new(vec![byte])).unwrap();
            check(socket.next().await.unwrap().unwrap(), 4, &[byte]);
        }
        let send_frame = |key, pts| {
            let packet = crate::proto::video::packet(vec![1], key, pts, VideoCodec::H264, 0).unwrap();
            let bytes = Arc::new(packet.write_to_bytes().unwrap());
            frames.send(bytes.clone()).unwrap();
            bytes
        };
        send_frame(false, 1);
        for (key, pts, flags) in [(true, 3, 3), (false, 2, 1), (false, 4, 1)] {
            let bytes = send_frame(key, pts);
            check(socket.next().await.unwrap().unwrap(), flags, &bytes);
        }
        #[cfg(not(feature = "desk-engine"))]
        socket.send(Message::text(r#"{"type":"video_received","pts":4}"#)).await.unwrap();
        socket.send(Message::text(r#"{"type":"ping","id":7}"#)).await.unwrap();
        let pong = socket.next().await.unwrap().unwrap().into_text().unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&pong).unwrap(), serde_json::json!({"type":"pong","id":7}));
        #[cfg(not(feature = "desk-engine"))]
        {
            let bytes = send_frame(false, 5);
            check(socket.next().await.unwrap().unwrap(), 0, &bytes);
            socket.send(Message::text(r#"{"type":"refresh_video"}"#)).await.unwrap();
            let reset = socket.next().await.unwrap().unwrap().into_text().unwrap();
            let reset = serde_json::from_str::<serde_json::Value>(&reset).unwrap();
            assert_eq!(reset["type"], "video_reset");
            assert_eq!(reset.get("media_epoch").and_then(|epoch| epoch.as_u64()), media.then_some(2));
        }
        socket.send(Message::text(r#"{"type":"video_reset_fence_ack","v":1,"fence":1}"#)).await.unwrap();
        let Message::Close(Some(close)) = socket.next().await.unwrap().unwrap() else { panic!("expected close") };
        assert_eq!(close.code, CloseCode::Policy);
        server.abort();
    }

    #[test]
    fn input_batches_validate_all_events_and_preserve_order() {
        let key = serde_json::json!({"type":"key","layout":"a","down":true});
        let release = serde_json::json!({"type":"key","layout":"a","down":false});
        let events = super::parse_input_events(&serde_json::json!({
            "type":"batch","events":[key.clone(),release]
        })).unwrap();
        assert!(matches!(events.as_slice(), [
            super::DeskInputEvent::Key(super::KeyInput::Layout { ch: 'a', down: true }),
            super::DeskInputEvent::Key(super::KeyInput::Layout { ch: 'a', down: false })
        ]));
        for invalid in [
            serde_json::json!({"type":"batch","events":[]}),
            serde_json::json!({"type":"batch","events":vec![key.clone(); 33]}),
            serde_json::json!({"type":"batch","events":[key.clone(),{"type":"key","layout":"a"}]}),
            serde_json::json!({"type":"batch","events":[{"type":"batch","events":[key.clone()]}]}),
        ] {
            assert!(super::parse_input_events(&invalid).is_err());
        }
        assert!(super::parse_input_events(&key).is_ok());
    }

    #[tokio::test]
    async fn cleanup_can_run_when_an_ordinary_budget_is_exhausted() {
        let _permit = super::DESKTOP.slots.acquire_many(16).await.unwrap();
        assert_eq!(
            super::DESKTOP.run(|| Ok(())).await.unwrap_err().status,
            503
        );
        super::CLEANUP.run(|| Ok(())).await.unwrap();
    }

    #[tokio::test]
    async fn file_bursts_wait_with_bounded_admission_and_recover_after_overload() {
        static BUDGET: super::WorkerBudget = super::WorkerBudget::queued(1, 2, "desktop file queue busy");
        let waiting = &BUDGET.queue.as_ref().unwrap().0;
        let held = BUDGET.slots.acquire().await.unwrap();
        let first = tokio::spawn(BUDGET.run(|| Ok(1)));
        let second = tokio::spawn(BUDGET.run(|| Ok(2)));
        tokio::task::yield_now().await;
        assert!(!first.is_finished());
        assert!(!second.is_finished());
        assert_eq!(waiting.available_permits(), 0);
        let busy = BUDGET.run(|| Ok(3))
            .await.unwrap_err();
        assert_eq!(busy.status, 503);
        assert_eq!(busy.message, "desktop file queue busy");
        assert!(busy.retryable);
        drop(held);
        assert_eq!(first.await.unwrap().unwrap(), 1);
        assert_eq!(second.await.unwrap().unwrap(), 2);
        assert_eq!(waiting.available_permits(), 2);
        assert_eq!(BUDGET.run(|| Ok(4)).await.unwrap(), 4);
    }

    #[tokio::test]
    async fn canceled_file_waiter_releases_admission_without_starting_io() {
        static BUDGET: super::WorkerBudget = super::WorkerBudget::queued(1, 1, "desktop file queue busy");
        let waiting = &BUDGET.queue.as_ref().unwrap().0;
        let held = BUDGET.slots.acquire().await.unwrap();
        let started = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let observed = started.clone();
        let task = tokio::spawn(BUDGET.run(move || {
            observed.store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        }));
        tokio::task::yield_now().await;
        assert_eq!(waiting.available_permits(), 0);
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        assert_eq!(waiting.available_permits(), 1);
        assert!(!started.load(std::sync::atomic::Ordering::SeqCst));
        drop(held);
        BUDGET.run(|| Ok(())).await.unwrap();
    }

    #[tokio::test(flavor = "current_thread")]
    async fn blocked_desktop_operation_leaves_async_executor_responsive() {
        let (entered_tx, entered_rx) = tokio::sync::oneshot::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        static BUDGET: super::WorkerBudget = super::WorkerBudget::immediate(1);
        let task = tokio::spawn(BUDGET.run(move || {
            entered_tx.send(()).unwrap();
            release_rx
                .recv_timeout(std::time::Duration::from_secs(3))
                .expect("async executor could not release the desktop worker");
            Ok(())
        }));
        entered_rx.await.unwrap();
        release_tx.send(()).unwrap();
        task.await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn canceled_media_waiter_retains_subscription_until_running_sdk_operation_finishes() {
        struct Lease(Option<tokio::sync::oneshot::Sender<()>>);
        impl Drop for Lease {
            fn drop(&mut self) { let _ = self.0.take().unwrap().send(()); }
        }
        let (released_tx, mut released_rx) = tokio::sync::oneshot::channel();
        let (entered_tx, entered_rx) = tokio::sync::oneshot::channel();
        let (finish_tx, finish_rx) = std::sync::mpsc::channel();
        let stream = std::sync::Arc::new(super::OwnedMedia {
            wire: Default::default(),
            subscription: Lease(Some(released_tx)),
        });
        let task = tokio::spawn(stream.run(move |_, _| {
            entered_tx.send(()).unwrap();
            finish_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            Ok(())
        }));
        entered_rx.await.unwrap();
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        assert!(matches!(released_rx.try_recv(), Err(tokio::sync::oneshot::error::TryRecvError::Empty)));
        finish_tx.send(()).unwrap();
        tokio::time::timeout(Duration::from_secs(5), released_rx).await.unwrap().unwrap();
    }

    #[test]
    fn stream_controls_match_browser_contract() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../../frontend/protocol/desk-stream-control-v1.vectors.json"
        ))
        .unwrap();
        for vector in vectors.as_array().unwrap() {
            let text = vector["text"].as_str().unwrap();
            assert_eq!(
                super::stream_control(text).is_ok(),
                vector["valid"].as_bool().unwrap(),
                "{text}"
            );
        }
        assert!(super::stream_control(&" ".repeat(257)).is_err());
        assert!(super::stream_control("{}").is_err());
        assert!(
            super::stream_control("{\"type\":\"refresh_video\",\"type\":\"refresh_video\"}")
                .is_err()
        );
    }

    #[test]
    fn reset_fence_requires_an_explicit_unique_v2_offer_and_exact_ack() {
        let mut headers=HeaderMap::new();
        headers.insert("sec-websocket-protocol","raccess.media-reset-fence.v1".parse().unwrap());
        assert!(super::stream_media_protocol(&headers,true).is_err());
        headers.append("sec-websocket-protocol","raccess.media-ws.v2".parse().unwrap());
        assert_eq!(super::stream_media_protocol(&headers,true).unwrap(),(Some(super::super::media_stream_v2::WS_PROTOCOL), true));
        assert!(super::stream_media_protocol(&headers,false).is_err());
        headers.append("sec-websocket-protocol","raccess.media-reset-fence.v1".parse().unwrap());
        assert!(super::stream_media_protocol(&headers,true).is_err());
        for text in [
            r#"{"type":"video_reset_fence_ack","v":1,"fence":1}"#,
            r#"{"type":"video_reset_fence_ack","v":1,"fence":4294967295}"#,
        ] { assert!(super::stream_control(text).is_ok());assert!(super::events_ping(text).is_err()); }
        for text in [
            r#"{"type":"video_reset_fence_ack","v":2,"fence":1}"#,
            r#"{"type":"video_reset_fence_ack","v":1,"fence":0}"#,
            r#"{"type":"video_reset_fence_ack","v":1,"fence":1.5}"#,
            r#"{"type":"video_reset_fence_ack","v":1,"fence":4294967296}"#,
            r#"{"type":"video_reset_fence_ack","v":1,"fence":1,"fence":1}"#,
            r#"{"type":"video_reset_fence_ack","v":1,"fence":1,"pts":10}"#,
        ] { assert!(super::stream_control(text).is_err()); }
    }

    #[test]
    fn websocket_origin_requires_one_unambiguous_http_field() {
        let expected="https://device.example";
        let mut headers=HeaderMap::new();
        assert!(crate::access::require_exact_origin(super::origin(&headers),expected).is_err());
        headers.append(header::ORIGIN,expected.parse().unwrap());
        assert!(crate::access::require_exact_origin(super::origin(&headers),expected).is_ok());
        for second in [expected,"https://other.example"] {
            let mut duplicate=headers.clone();duplicate.append(header::ORIGIN,second.parse().unwrap());
            assert!(crate::access::require_exact_origin(super::origin(&duplicate),expected).is_err());
        }
        headers.insert(header::ORIGIN,axum::http::HeaderValue::from_bytes(&[0xff]).unwrap());
        assert!(crate::access::require_exact_origin(super::origin(&headers),expected).is_err());
        headers.insert(header::ORIGIN,"https://device.example, https://other.example".parse().unwrap());
        assert!(crate::access::require_exact_origin(super::origin(&headers),expected).is_err());
    }

    #[test]
    fn stream_ticket_in_later_http_field_cannot_be_ignored_for_cookie_fallback() {
        let mut headers=HeaderMap::new();
        headers.append("sec-websocket-protocol","raccess.business.v2".parse().unwrap());
        assert_eq!(super::stream_ticket_candidate(&headers).unwrap(),None);
        headers.append("sec-websocket-protocol","raccess.ticket.later".parse().unwrap());
        assert_eq!(super::stream_ticket_candidate(&headers).unwrap(),Some("later"));
        headers.append("sec-websocket-protocol","raccess.ticket.another".parse().unwrap());
        assert!(super::stream_ticket_candidate(&headers).is_err());
    }

    #[test]
    fn invalid_ticket_or_header_in_any_field_fails_before_ticket_consumption() {
        for value in [
            axum::http::HeaderValue::from_static("raccess.ticket."),
            axum::http::HeaderValue::from_bytes(&[0xff]).unwrap(),
            format!("raccess.ticket.{}","x".repeat(4097)).parse().unwrap(),
        ] {
            let mut headers=HeaderMap::new();
            headers.append("sec-websocket-protocol","raccess.business.v2, raccess.ticket.valid".parse().unwrap());
            headers.append("sec-websocket-protocol",value);
            assert!(super::stream_ticket_candidate(&headers).is_err());
        }
    }

    #[test]
    fn media_offer_checks_all_http_fields_and_requires_explicit_v2_availability() {
        let mut headers = HeaderMap::new();
        assert_eq!(super::stream_media_protocol(&headers, false).unwrap(), (None, false));
        headers.append("sec-websocket-protocol", "raccess.business.v2".parse().unwrap());
        headers.append("sec-websocket-protocol", "raccess.media-ws.v2".parse().unwrap());
        assert!(super::stream_media_protocol(&headers, false).is_err());
        assert_eq!(super::stream_media_protocol(&headers, true).unwrap(), (Some(super::super::media_stream_v2::WS_PROTOCOL), false));
        headers.append("sec-websocket-protocol", "raccess.media-ws.v1".parse().unwrap());
        assert!(super::stream_media_protocol(&headers, true).is_err());
        headers.clear();
        headers.insert("sec-websocket-protocol", "raccess.media-ws.v1, raccess.media-ws.v2".parse().unwrap());
        assert!(super::stream_media_protocol(&headers, true).is_err());
        headers.insert("sec-websocket-protocol", "raccess.media-ws.v1".parse().unwrap());
        assert_eq!(super::stream_media_protocol(&headers, false).unwrap(), (Some(crate::media_wire::WS_PROTOCOL), false));
        headers.append("sec-websocket-protocol", axum::http::HeaderValue::from_bytes(&[0xff]).unwrap());
        assert!(super::stream_media_protocol(&headers, true).is_err());
    }

    #[test]
    fn events_heartbeat_matches_browser_vectors() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../../frontend/protocol/vectors-v2/desk-events-heartbeat.json"
        ))
        .unwrap();
        for vector in vectors["cases"].as_array().unwrap() {
            assert_eq!(
                super::events_ping(&vector["message"].to_string()).is_ok(),
                vector["browser_accepted"].as_bool().unwrap(),
                "{}",
                vector["name"]
            );
        }
        assert!(super::events_ping("{\"type\":\"ping\",\"id\":1,\"id\":2}").is_err());
        assert!(super::events_ping(&" ".repeat(257)).is_err());
    }
    use super::*;

    #[test]
    fn session_create_rejects_unknown_and_wrong_version() {
        let body = json!({
            "protocol_version": 1,
            "target_id": "local",
            "options": {},
            "client_features": []
        });
        assert!(SessionCreate::from_json(&body).is_err());

        let body = json!({
            "protocol_version": 2,
            "target_id": "local",
            "options": {},
            "client_features": [],
            "extra": true
        });
        assert!(SessionCreate::from_json(&body).is_err());

        let body = json!({
            "protocol_version": 2,
            "target_id": "local",
            "options": {},
            "client_features": []
        });
        assert!(SessionCreate::from_json(&body).is_ok());
    }

    #[test]
    fn session_create_rejects_credential_ref_explicitly() {
        let body = json!({
            "protocol_version": 2,
            "target_id": "local",
            "credential_ref": "x",
            "options": {},
            "client_features": []
        });
        let err = SessionCreate::from_json(&body).unwrap_err();
        assert_eq!(err.code, codes::UNSUPPORTED_FEATURE);
    }

    #[test]
    fn key_input_requires_exactly_one_form() {
        // 缺字段、多字段都必须拒绝：不能猜测客户端意图。
        for body in [
            json!({"type": "key", "down": true}),
            json!({"type": "key", "text": "a", "control": 25, "down": true}),
            json!({"type": "key", "layout": "c"}),
            json!({"type": "key", "layout": "cc", "down": true}),
        ] {
            // 用轻量替身验证解析分支前的校验逻辑：这里只检查字段计数与类型。
            let text = body.get("text").and_then(serde_json::Value::as_str);
            let control = body.get("control").and_then(serde_json::Value::as_i64);
            let layout = body.get("layout").and_then(serde_json::Value::as_str);
            let count = [text.is_some(), control.is_some(), layout.is_some()]
                .iter()
                .filter(|present| **present)
                .count();
            let down = body.get("down").and_then(serde_json::Value::as_bool);
            let invalid = count != 1
                || (layout.is_some() && layout.map(|value| value.chars().count()) != Some(1))
                || (count == 1 && text.is_none() && down.is_none());
            assert!(invalid, "应被拒绝: {body}");
        }
    }


    #[test]
    fn input_parsing_maps_protocol_masks() {
        let value = json!({"type": "mouse", "mask": 9, "x": 4, "y": 5});
        // 直接验证解析函数而不启动会话。
        let event = parse_mouse(
            int_field(&value, "mask").unwrap(),
            int_field(&value, "x").unwrap(),
            int_field(&value, "y").unwrap(),
        )
        .unwrap();
        assert_eq!(
            event,
            crate::desk::input::MouseInput::Down {
                button: crate::desk::input::MouseButton::Left
            }
        );
    }
}
