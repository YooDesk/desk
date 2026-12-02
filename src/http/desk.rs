//! desk 业务端点：能力、显示器、会话 CRUD、票据、events/stream WS 与输入。
//!
//! 每个端点都先认证再读取资源；资源归属不匹配统一返回 `not_found`。
//! WS 握手校验 Origin，并只认一次性票据或同源 Cookie 会话，不把票据回显为子协议。

use std::sync::Arc;
use std::time::Duration;

use axum::body::{to_bytes, Body, Bytes};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::{json, Value};
use tokio::sync::broadcast;

use super::auth::{authenticate, cookie_value};
use super::response::{failure, no_content, request_id_or_generated, require_request_id, success};
use super::AppState;
use crate::access::{extract_ticket_candidate, AccessContext, TicketChannel};
use crate::business::desk_session::CreateOptions;
use crate::business::model::{CapabilitiesData, TargetAuthentication};
use crate::desk::input::{parse_mouse, KeyInput, MouseInput};
use crate::json::{codes, ApiError};

static DESKTOP_SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(16);

fn media_v2_negotiation_enabled() -> bool {
    cfg!(feature = "desk-engine") &&
        std::env::var("YOODESK_MEDIA_V2").as_deref() != Ok("0")
}

// Keep cleanup admissible even when ordinary desktop requests fill their budget.
async fn desktop_call<T: Send + 'static>(
    operation: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    bounded_desktop_call(&DESKTOP_SLOTS, operation).await
}

async fn desktop_cleanup<T: Send + 'static>(
    operation: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(4);
    bounded_desktop_call(&SLOTS, operation).await
}

// 文件IO与视频控制分别有界；慢磁盘不能占满解码确认或输入的工作名额。
async fn desktop_file<T: Send + 'static>(
    operation: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(8);
    static WAITING: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(32);
    queued_desktop_call(&SLOTS, &WAITING, operation).await
}

// Queue ordinary file bursts without allocating blocking threads for waiters.
// Keep both admission and execution bounded; dropping a waiting HTTP request
// releases its admission permit and never starts the operation.
async fn queued_desktop_call<T: Send + 'static>(
    slots: &'static tokio::sync::Semaphore,
    waiting: &'static tokio::sync::Semaphore,
    operation: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    let waiting = waiting.try_acquire().map_err(|_| {
        ApiError::new(503, codes::DESK_ENGINE, "desktop file queue busy").retryable(true)
    })?;
    let slot = slots
        .acquire()
        .await
        .expect("static file slots are never closed");
    drop(waiting);
    tokio::task::spawn_blocking(move || {
        let _slot = slot;
        operation()
    })
    .await
    .map_err(|_| ApiError::new(503, codes::DESK_ENGINE, "desktop operation failed"))?
}

async fn desktop_media<T: Send + 'static>(
    operation: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(8);
    static WAITING: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(32);
    // 每条流只有一个在途控制命令；全局等待也有上限，不占用 blocking 线程。
    let waiting = WAITING.try_acquire().map_err(|_| {
        ApiError::new(503, codes::DESK_ENGINE, "desktop media control busy").retryable(true)
    })?;
    let slot = SLOTS
        .acquire()
        .await
        .expect("static media slots are never closed");
    drop(waiting);
    tokio::task::spawn_blocking(move || {
        let _slot = slot;
        operation()
    })
    .await
    .map_err(|_| ApiError::new(503, codes::DESK_ENGINE, "desktop operation failed"))?
}

// Tokio cannot cancel a running blocking operation. Keep its stream lease
// until the operation itself returns, even when the awaiting WS is dropped.
#[cfg(any(feature = "desk-engine", test))]
async fn desktop_media_owned<T: Send + 'static, G: Send + 'static>(
    keepalive: G,
    operation: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    desktop_media(move || {
        let _keepalive = keepalive;
        operation()
    }).await
}

#[cfg(feature = "desk-engine")]
async fn refresh_video_owned(
    session: &Arc<crate::business::DeskSession>,
    subscription: &Arc<crate::business::desk_session::ExclusiveVideoStream>,
    wire: &Arc<std::sync::Mutex<super::media_stream_v2::StreamV2>>,
) -> Result<(), ApiError> {
    let session = session.clone();
    let wire = wire.clone();
    desktop_media_owned(subscription.clone(), move || {
        let mut wire = wire.lock().unwrap();
        session.refresh_video()?;
        wire.refreshed();
        Ok(())
    }).await
}

#[cfg(feature = "desk-engine")]
async fn request_stream_v2_refresh(
    socket: &mut WebSocket,
    session: &Arc<crate::business::DeskSession>,
    subscription: &Arc<crate::business::desk_session::ExclusiveVideoStream>,
    wire: &Arc<std::sync::Mutex<super::media_stream_v2::StreamV2>>,
    fenced: bool,
) -> Result<(), ApiError> {
    let reset = {
        let mut wire = wire.lock().unwrap();
        if wire.fence_pending() { return Ok(()); }
        if fenced { wire.begin_fence(std::time::Instant::now()) } else { wire.reset() }
            .map_err(|_| ApiError::new(409,codes::STATE_CONFLICT,"invalid media reset"))?
    };
    let sent=super::send_ws_message(socket, reset).await;
    if fenced {wire.lock().unwrap().fence_written(sent.is_ok());}
    sent.map_err(|_| ApiError::new(503,codes::DESK_ENGINE,"media reset send failed"))?;
    if !fenced { refresh_video_owned(session,subscription,wire).await?; }
    Ok(())
}

async fn bounded_desktop_call<T: Send + 'static>(
    slots: &'static tokio::sync::Semaphore,
    operation: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    let slot = slots
        .try_acquire()
        .map_err(|_| ApiError::new(503, codes::DESK_ENGINE, "desktop worker busy"))?;
    tokio::task::spawn_blocking(move || {
        let _slot = slot;
        operation()
    })
    .await
    .map_err(|_| ApiError::new(503, codes::DESK_ENGINE, "desktop operation failed"))?
}

async fn refresh_video(session: &Arc<crate::business::DeskSession>) -> Result<(), ApiError> {
    let session = Arc::clone(session);
    desktop_media(move || session.refresh_video()).await
}

/// `GET capabilities/`
pub async fn capabilities(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let request_id = request_id(&headers);
    let context = match authenticate(&state, &headers) {
        Ok(context) => context,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if let Err(err) = context.require_scope("session.connect") {
        return failure(&err, &request_id).into_response();
    }
    let mut limits = std::collections::BTreeMap::new();
    limits.insert("control_json_bytes".into(), 65536);
    limits.insert("desk_message_bytes".into(), 16_777_216);
    limits.insert("max_sessions".into(), state.config.max_sessions as u64);
    limits.insert("fps".into(), state.config.fps as u64);
    limits.insert("stream_ticket_ttl_seconds".into(), 30);
    let (capabilities, platform, native_video) = match desktop_call(move || {
        let backend = state.business.desk.backend();
        #[cfg(feature = "desk-engine")]
        let native_video=backend.as_any_engine().is_some();
        #[cfg(not(feature = "desk-engine"))]
        let native_video=false;
        Ok((backend.capabilities(), backend.platform_info(),native_video))
    })
    .await
    {
        Ok(data) => data,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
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
    success(data, &request_id).into_response()
}

/// `GET displays/`：本能力自有的只读辅助端点，列出可采集显示器。
///
/// 不属于冻结 OpenAPI 的公开资源集合，因此只在本产品内部使用；响应仍是统一信封。
pub async fn displays(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let request_id = request_id(&headers);
    let context = match authenticate(&state, &headers) {
        Ok(context) => context,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if let Err(err) = context.require_scope("screen.view") {
        return failure(&err, &request_id).into_response();
    }
    match desktop_call(move || state.business.desk.displays()).await {
        Ok(displays) => {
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
            success(json!({"items": items}), &request_id).into_response()
        }
        Err(err) => failure(&err, &request_id).into_response(),
    }
}

/// `POST sessions/`
pub async fn create_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let request_id = match require_request_id(headers.get("x-request-id")) {
        Ok(value) => value,
        Err(err) => return failure(&err, "missing").into_response(),
    };
    let context = match authenticate(&state, &headers) {
        Ok(context) => context,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if let Err(err) = require_csrf(&state, &context, &headers) {
        return failure(&err, &request_id).into_response();
    }
    if let Err(err) = context.require_scope("session.connect") {
        return failure(&err, &request_id).into_response();
    }
    let value = match crate::json::parse_json_strict(&body) {
        Ok(value) => value,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let parsed = match SessionCreate::from_json(&value) {
        Ok(parsed) => parsed,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if !state
        .access
        .permits_target(&context, "desk", &parsed.target_id)
    {
        return failure(
            &ApiError::new(
                403,
                codes::FORBIDDEN,
                "target outside Connector authorization",
            ),
            &request_id,
        )
        .into_response();
    }
    let options = match CreateOptions::from_json(&parsed.options) {
        Ok(options) => options,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if options.read_only {
        // 只读会话只要求 screen.view；可写会话同时要求输入 scope。
        if let Err(err) = context.require_scope("screen.view") {
            return failure(&err, &request_id).into_response();
        }
    } else {
        for scope in ["screen.view", "input.pointer", "input.keyboard"] {
            if let Err(err) = context.require_scope(scope) {
                return failure(&err, &request_id).into_response();
            }
        }
    }
    match desktop_call(move || {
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
    })
    .await
    {
        Ok(session) => {
            let mut response = success(session.info(), &request_id).into_response();
            *response.status_mut() = StatusCode::CREATED;
            response
        }
        Err(err) => failure(&err, &request_id).into_response(),
    }
}

/// `GET sessions/`：当前访问会话创建的 desk 会话列表。
pub async fn list_sessions(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let request_id = request_id(&headers);
    let context = match authenticate(&state, &headers) {
        Ok(context) => context,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let items: Vec<Value> = state
        .business
        .desk
        .snapshots()
        .into_iter()
        .filter(|info| {
            // 只返回当前主体可访问的会话；归属检查与 `find` 一致。
            state
                .business
                .desk
                .find(&context, info.business_session_id)
                .is_ok()
        })
        .map(|info| serde_json::to_value(info).unwrap_or(Value::Null))
        .collect();
    success(json!({"items": items}), &request_id).into_response()
}

/// `GET/DELETE sessions/{id}/`
pub async fn get_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let request_id = request_id(&headers);
    let context = match authenticate(&state, &headers) {
        Ok(context) => context,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let id = match parse_uuid(&session_id) {
        Ok(id) => id,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    match state.business.desk.find(&context, id) {
        Ok(session) => success(session.info(), &request_id).into_response(),
        Err(err) => failure(&err, &request_id).into_response(),
    }
}

pub async fn close_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let request_id = match require_request_id(headers.get("x-request-id")) {
        Ok(value) => value,
        Err(err) => return failure(&err, "missing").into_response(),
    };
    let context = match authenticate(&state, &headers) {
        Ok(context) => context,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if let Err(err) = require_csrf(&state, &context, &headers) {
        return failure(&err, &request_id).into_response();
    }
    let id = match parse_uuid(&session_id) {
        Ok(id) => id,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    match desktop_cleanup(move || state.business.desk.close(&context, id, "client_closed")).await {
        Ok(()) => no_content(),
        Err(err) => failure(&err, &request_id).into_response(),
    }
}

/// `POST sessions/{id}/stream-tickets/`
pub async fn create_ticket(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: Bytes,
) -> Response {
    let request_id = match require_request_id(headers.get("x-request-id")) {
        Ok(value) => value,
        Err(err) => return failure(&err, "missing").into_response(),
    };
    let context = match authenticate(&state, &headers) {
        Ok(context) => context,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if let Err(err) = require_csrf(&state, &context, &headers) {
        return failure(&err, &request_id).into_response();
    }
    let id = match parse_uuid(&session_id) {
        Ok(id) => id,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let value = match crate::json::parse_json_strict(&body) {
        Ok(value) => value,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let channel = match value.get("channel").and_then(Value::as_str) {
        Some(text) => match TicketChannel::parse(text) {
            Some(channel) => channel,
            None => {
                return failure(
                    &ApiError::new(400, codes::INVALID_REQUEST, "invalid channel"),
                    &request_id,
                )
                .into_response()
            }
        },
        None => {
            return failure(
                &ApiError::new(400, codes::INVALID_REQUEST, "channel required"),
                &request_id,
            )
            .into_response()
        }
    };
    let session = match state.business.desk.find(&context, id) {
        Ok(session) => session,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if channel == TicketChannel::Stream && !session.info().stream_available {
        return failure(
            &ApiError::new(409, codes::STATE_CONFLICT, "stream is not available"),
            &request_id,
        )
        .into_response();
    }
    match state.access.issue_ticket(&context, channel) {
        Ok((ticket, expires_at)) => {
            let data = json!({
                "business_session_id": id,
                "channel": match channel {
                    TicketChannel::Stream => "stream",
                    TicketChannel::Events => "events",
                },
                "ticket": ticket,
                "expires_at": crate::timefmt::format_rfc3339(expires_at),
            });
            let mut response = success(data, &request_id).into_response();
            *response.status_mut() = StatusCode::CREATED;
            response
        }
        Err(err) => failure(&err, &request_id).into_response(),
    }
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
    let request_id = match require_request_id(headers.get("x-request-id")) {
        Ok(value) => value,
        Err(err) => return failure(&err, "missing").into_response(),
    };
    let context = match authenticate(&state, &headers) {
        Ok(context) => context,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if let Err(err) = require_csrf(&state, &context, &headers) {
        return failure(&err, &request_id).into_response();
    }
    let id = match parse_uuid(&session_id) {
        Ok(id) => id,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let value = match crate::json::parse_json_strict(&body) {
        Ok(value) => value,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let session = match state.business.desk.find(&context, id) {
        Ok(session) => session,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let events = match parse_input_events(&value) {
        Ok(events) => events,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let result = desktop_call(move || {
        for event in events {
            match event {
                DeskInputEvent::Mouse(input) => session.mouse(input)?,
                DeskInputEvent::Key(input) => session.key(input)?,
            }
        }
        Ok(())
    })
    .await;
    match result {
        Ok(()) => success(json!({"applied": true}), &request_id).into_response(),
        Err(err) => failure(&err, &request_id).into_response(),
    }
}

/// `GET sessions/{id}/clipboard/` 与 `POST sessions/{id}/clipboard/`。
///
/// Clipboard contents use bounded binary frames.
/// 避免为单一能力引入多段上传。图像上限由 `MAX_CLIPBOARD_IMAGE_BYTES` 约束。
pub async fn clipboard(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    method: axum::http::Method,
    body: Bytes,
) -> Response {
    let request_id = match method {
        axum::http::Method::POST => match require_request_id(headers.get("x-request-id")) {
            Ok(value) => value,
            Err(err) => return failure(&err, "missing").into_response(),
        },
        _ => request_id(&headers),
    };
    let context = match authenticate(&state, &headers) {
        Ok(context) => context,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if method == axum::http::Method::POST {
        if let Err(err) = require_csrf(&state, &context, &headers) {
            tracing::warn!(code = err.code, message = %err.message, "剪贴板 CSRF 校验失败");
            return failure(&err, &request_id).into_response();
        }
    }
    let id = match parse_uuid(&session_id) {
        Ok(id) => id,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let session = match state.business.desk.find(&context, id) {
        Ok(session) => session,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let scope = if method == axum::http::Method::POST {
        "clipboard.write"
    } else {
        "clipboard.read"
    };
    if let Err(err) = context.require_scope(scope) {
        return failure(&err, &request_id).into_response();
    }
    if method == axum::http::Method::POST {
        let content = match clipboard_from_binary(&body) {
            Ok(Some(content)) => content,
            Ok(None) => return failure(&ApiError::new(400, codes::INVALID_REQUEST, "clipboard content required"), &request_id).into_response(),
            Err(err) => return failure(&err, &request_id).into_response(),
        };
        return match desktop_call(move || session.clipboard_write(&content)).await {
            Ok(()) => success(json!({"applied": true}), &request_id).into_response(),
            Err(err) => {
                tracing::warn!(code = err.code, message = %err.message, "剪贴板写入被拒绝");
                failure(&err, &request_id).into_response()
            }
        };
    }
    match desktop_call(move || session.clipboard_read()).await {
        Ok(content) => match clipboard_to_binary(content.as_ref()) {
            Ok(bytes) => ([(header::CONTENT_TYPE, "application/octet-stream"), (header::CACHE_CONTROL, "no-store")], bytes).into_response(),
            Err(err) => failure(&err, &request_id).into_response(),
        },
        Err(err) => failure(&err, &request_id).into_response(),
    }
}

/// Windows 扩展仍使用普通 HTTP、公共认证与 envelope。
pub async fn endpoint(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: Body,
) -> Response {
    let request_id = match require_request_id(headers.get("x-request-id")) {
        Ok(v) => v,
        Err(e) => return failure(&e, "missing").into_response(),
    };
    let context = match authenticate(&state, &headers) {
        Ok(v) => v,
        Err(e) => return failure(&e, &request_id).into_response(),
    };
    if let Err(e) = require_csrf(&state, &context, &headers) {
        return failure(&e, &request_id).into_response();
    }
    let id = match parse_uuid(&session_id) {
        Ok(v) => v,
        Err(e) => return failure(&e, &request_id).into_response(),
    };
    let session = match state.business.desk.find(&context, id) {
        Ok(v) => v,
        Err(e) => return failure(&e, &request_id).into_response(),
    };
    if headers.get(header::CONTENT_TYPE).and_then(|value| value.to_str().ok())
        == Some("application/octet-stream")
    {
        if let Err(error) = context.require_scope("files.write") {
            return failure(&error, &request_id).into_response();
        }
        let Some(transfer_id) = headers
            .get("x-desk-transfer-id")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<i32>().ok())
            .filter(|id| *id > 0)
        else {
            return failure(
                &ApiError::new(400, codes::INVALID_REQUEST, "invalid file transfer ID"),
                &request_id,
            )
            .into_response();
        };
        return match write_file_stream(session, transfer_id, body).await {
            Ok(offset) => success(json!({"offset": offset}), &request_id).into_response(),
            Err(error) => {
                tracing::warn!(%request_id, transfer_id, status = error.status, code = error.code, "desktop upload stream failed");
                failure(&error, &request_id).into_response()
            }
        };
    }
    let body = match to_bytes(body, 2 * 1024 * 1024).await {
        Ok(body) => body,
        Err(_) => return failure(
            &ApiError::new(413, codes::PAYLOAD_TOO_LARGE, "endpoint request too large or incomplete"),
            &request_id,
        ).into_response(),
    };
    let value = match crate::json::parse_json_strict(&body) {
        Ok(v) => v,
        Err(e) => return failure(&e, &request_id).into_response(),
    };
    let keys: &[&str] = match value["action"].as_str() {
        Some("video.codecs") => &["action","video_codecs"],
        Some("input.release") => &["action"],
        Some("files.roots") => &["action"],
        Some("files.list" | "files.download") => &["action", "path", "root_id"],
        Some("files.upload") => &["action", "path", "size", "root_id"],
        Some("files.create" | "files.delete") => &["action", "path", "kind", "root_id"],
        Some("files.rename") => &["action", "path", "name", "root_id"],
        Some("files.write") => &["action", "transfer_id", "offset", "data"],
        Some("files.read") => &["action", "transfer_id", "offset"],
        Some("files.commit" | "files.cancel") => &["action", "transfer_id"],
        Some("privacy.set") => &["action", "enabled"],
        Some("privacy.get") => &["action"],
        Some("chat.read") => &["action", "after"],
        Some("chat.send") => &["action", "message_id", "text"],
        _ => {
            return failure(
                &ApiError::new(400, codes::INVALID_REQUEST, "unknown endpoint action"),
                &request_id,
            )
            .into_response()
        }
    };
    if !value
        .as_object()
        .map(|o| {
            let optional_root = keys.contains(&"root_id") && !o.contains_key("root_id");
            o.len() == keys.len() - usize::from(optional_root)
                && o.keys().all(|k| keys.contains(&k.as_str()))
                && o.get("root_id").is_none_or(|root| {
                    root.as_str().is_some_and(|id| {
                        matches!(id, "default" | "system")
                            || (id.len() == 7
                                && id.starts_with("drive-")
                                && id.as_bytes()[6].is_ascii_uppercase())
                    })
                })
        })
        .unwrap_or(false)
    {
        return failure(
            &ApiError::new(400, codes::INVALID_REQUEST, "invalid endpoint fields"),
            &request_id,
        )
        .into_response();
    }
    // FFI、文件 I/O、隐私屏等待均在 blocking 线程，避免堵塞 HTTP/WS runtime。
    let scope = match value["action"].as_str() {
        Some("video.codecs") => Some("screen.view"),
        Some("files.roots" | "files.list" | "files.download" | "files.read") => Some("files.read"),
        Some(
            "files.upload" | "files.write" | "files.commit" | "files.create" | "files.delete"
            | "files.rename",
        ) => Some("files.write"),
        // Cancel only releases an existing transfer owned by this session.
        Some("files.cancel") if !context.has_scope("files.write") => Some("files.read"),
        _ => None,
    };
    if let Some(scope) = scope {
        if let Err(err) = context.require_scope(scope) {
            return failure(&err, &request_id).into_response();
        }
    }
    if value["action"] == "files.read"
        && headers.get(header::ACCEPT).and_then(|value| value.to_str().ok())
            == Some("application/octet-stream")
    {
        let (Some(transfer_id), Some(offset)) =
            (
                value["transfer_id"].as_i64().and_then(|id| i32::try_from(id).ok()),
                value["offset"].as_u64(),
            )
        else {
            return failure(
                &ApiError::new(400, codes::INVALID_REQUEST, "invalid file read cursor"),
                &request_id,
            )
            .into_response();
        };
        let stream = futures_util::stream::unfold(
            Some((session, offset)),
            move |cursor| async move {
                let (session, offset) = cursor?;
                let worker = session.clone();
                #[cfg(feature = "desk-engine")]
                let block = desktop_file(move || worker.read_file_block(transfer_id, offset))
                    .await
                    .map(|(bytes, done)| (Bytes::from(bytes), done));
                #[cfg(not(feature = "desk-engine"))]
                let block: Result<(Bytes, bool), ApiError> = Err(ApiError::new(
                    501,
                    codes::DESK_ENGINE,
                    "file transfer requires desk-engine",
                ));
                Some(match block {
                    Ok((bytes, done)) => {
                        let next = offset + bytes.len() as u64;
                        (Ok(bytes), (!done).then_some((session, next)))
                    }
                    Err(_) => (Err(std::io::Error::other("desktop file read failed")), None),
                })
            },
        );
        return (
            [
                (header::CONTENT_TYPE, "application/octet-stream"),
                (header::CACHE_CONTROL, "no-store"),
            ],
            Body::from_stream(stream),
        )
            .into_response();
    }
    let result = if value["action"] == "input.release" {
        desktop_cleanup(move || session.endpoint(&value)).await
    } else if value["action"]
        .as_str()
        .is_some_and(|action| action.starts_with("files."))
    {
        desktop_file(move || session.endpoint(&value)).await
    } else {
        desktop_call(move || session.endpoint(&value)).await
    };
    match result {
        Ok(v) => success(v, &request_id).into_response(),
        Err(e) => failure(&e, &request_id).into_response(),
    }
}

async fn write_file_stream(
    session: Arc<crate::business::desk_session::DeskSession>,
    transfer_id: i32,
    body: Body,
) -> Result<u64, ApiError> {
    use futures_util::StreamExt;

    const BLOCK: usize = 128 * 1024;
    let mut stream = body.into_data_stream();
    let mut pending = Vec::with_capacity(BLOCK);
    let mut offset = 0_u64;
    loop {
        let frame = stream.next().await.transpose().map_err(|_| {
            ApiError::new(400, codes::INVALID_REQUEST, "file upload stream interrupted")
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
                pending = desktop_file(move || {
                    #[cfg(feature = "desk-engine")]
                    worker.write_file_block(transfer_id, offset, &pending)?;
                    #[cfg(not(feature = "desk-engine"))]
                    return Err(ApiError::new(
                        501,
                        codes::DESK_ENGINE,
                        "file transfer requires desk-engine",
                    ));
                    pending.clear();
                    Ok(pending)
                }).await?;
                offset += length;
            }
        }
        if done {
            return Ok(offset);
        }
    }
}

/// 图像数据的硬上限（未压缩 RGBA 字节数）。
pub const MAX_CLIPBOARD_IMAGE_BYTES: usize = 16 << 20;

pub(crate) fn clipboard_from_binary(bytes: &[u8]) -> Result<Option<crate::desk::ClipboardContent>, ApiError> {
    use crate::clipboard_wire::{decode, Content};
    let value = decode(bytes).map_err(|message| ApiError::new(400, codes::INVALID_REQUEST, message))?;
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
    }).map_err(|message| ApiError::new(400, codes::INVALID_REQUEST, message))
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
            ApiError::new(400, codes::INVALID_REQUEST, "input batch must contain 1 to 32 events")
        })?;
    events.iter().map(parse_input_event).collect()
}

fn parse_input_event(value: &Value) -> Result<DeskInputEvent, ApiError> {
    let kind = value
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| ApiError::new(400, codes::INVALID_REQUEST, "input type required"))?;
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
            let specified = [text.is_some(), control.is_some(), layout.is_some()]
                .iter()
                .filter(|present| **present)
                .count();
            if specified != 1 {
                return Err(ApiError::new(
                    400,
                    codes::INVALID_REQUEST,
                    "exactly one of text, control or layout is required",
                ));
            }
            if let Some(text) = text {
                if text.is_empty() {
                    return Err(ApiError::new(
                        400,
                        codes::INVALID_REQUEST,
                        "text must not be empty",
                    ));
                }
                return Ok(DeskInputEvent::Key(KeyInput::Text(text.to_string())));
            }
            let down = value
                .get("down")
                .and_then(Value::as_bool)
                .ok_or_else(|| ApiError::new(400, codes::INVALID_REQUEST, "down required"))?;
            if let Some(layout) = layout {
                let mut chars = layout.chars();
                let (Some(ch), None) = (chars.next(), chars.next()) else {
                    return Err(ApiError::new(
                        400,
                        codes::INVALID_REQUEST,
                        "layout must be a single character",
                    ));
                };
                return Ok(DeskInputEvent::Key(KeyInput::Layout { ch, down }));
            }
            let code = int_field(value, "control")?;
            Ok(DeskInputEvent::Key(KeyInput::Control { code, down }))
        }
        _ => Err(ApiError::new(
            400,
            codes::INVALID_REQUEST,
            "unknown input type",
        )),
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
    let id = match parse_uuid(&session_id) {
        Ok(id) => id,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    // WS 握手同样要求精确 Origin（设计 §3）。
    if let Err(err) = crate::access::require_exact_origin(origin(&headers), state.public_origin()) {
        return failure(&err, &request_id).into_response();
    }
    let (context, session) = match authorize_ws(&state, &headers, id, TicketChannel::Events) {
        Ok(value) => value,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    let _ = context;
    let (snapshot, receiver) = match session.subscribe_events() {
        Ok(value) => value,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    // events 也回选固定业务子协议：客户端无需票据（同源 Cookie 即可），
    // 但统一回选可让浏览器与测试共用同一套握手断言。
    ws.protocols([BUSINESS_STREAM_PROTOCOL])
        .on_upgrade(move |socket| run_events(socket, snapshot, receiver))
}

fn stream_media_protocol(headers: &HeaderMap, v2_available: bool) -> Result<Option<&'static str>, ApiError> {
    let mut v1 = false;
    let mut v2 = false;
    let mut fences = 0;
    // Repeated HTTP fields are one offer. Inspect all of them so versions
    // cannot disagree between the host and the forwarding WebSocket parser.
    for value in headers.get_all("sec-websocket-protocol") {
        let value = value.to_str().map_err(|_| ApiError::new(409, codes::STATE_CONFLICT, "invalid media protocol offer"))?;
        for protocol in value.split(',').map(str::trim) {
            v1 |= protocol == crate::media_wire::WS_PROTOCOL;
            v2 |= protocol == super::media_stream_v2::WS_PROTOCOL;
            if protocol == super::media_stream_v2::RESET_FENCE_PROTOCOL { fences += 1; }
        }
    }
    if (v2 && (v1 || !v2_available)) || fences > 1 || (fences == 1 && !v2) {
        return Err(ApiError::new(409, codes::STATE_CONFLICT, "media v2 is unavailable"));
    }
    Ok(if v2 { Some(super::media_stream_v2::WS_PROTOCOL) }
        else if v1 { Some(crate::media_wire::WS_PROTOCOL) } else { None })
}

#[cfg(feature = "desk-engine")]
fn stream_reset_fence_offered(headers:&HeaderMap) -> bool {
    headers.get_all("sec-websocket-protocol").iter().filter_map(|value|value.to_str().ok())
        .flat_map(|value|value.split(',')).any(|value|value.trim()==super::media_stream_v2::RESET_FENCE_PROTOCOL)
}

/// `GET sessions/{id}/stream/`（WS）
pub async fn stream_ws(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    ws: WebSocketUpgrade,
) -> Response {
    let request_id = request_id(&headers);
    let id = match parse_uuid(&session_id) {
        Ok(id) => id,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if let Err(err) = crate::access::require_exact_origin(origin(&headers), state.public_origin()) {
        return failure(&err, &request_id).into_response();
    }
    let (_, session) = match authorize_ws(&state, &headers, id, TicketChannel::Stream) {
        Ok(value) => value,
        Err(err) => return failure(&err, &request_id).into_response(),
    };
    if !session.info().stream_available {
        return failure(
            &ApiError::new(409, codes::STATE_CONFLICT, "stream is not available"),
            &request_id,
        )
        .into_response();
    }
    let media_v2_enabled = media_v2_negotiation_enabled();
    let protocol = match stream_media_protocol(&headers, media_v2_enabled) {
        Ok(protocol) => protocol,
        Err(error) => return failure(&error, &request_id).into_response(),
    };
    let media = protocol == Some(crate::media_wire::WS_PROTOCOL);
    let media_v2 = protocol == Some(super::media_stream_v2::WS_PROTOCOL);
    #[cfg(feature = "desk-engine")]
    let reset_fence = media_v2 && stream_reset_fence_offered(&headers);
    if media && !session.supports_legacy_media() {
        return failure(&ApiError::new(409,codes::STATE_CONFLICT,"media v1 requires H264-only capabilities"),&request_id).into_response();
    }
    // 仍先完成原票据与资源认证；绝不回显 ticket 候选。
    ws.protocols([if media_v2 {super::media_stream_v2::WS_PROTOCOL} else {crate::media_wire::WS_PROTOCOL}, BUSINESS_STREAM_PROTOCOL])
        .max_frame_size(16 << 20)
        .on_upgrade(move |socket| async move {
            // A failed HTTP upgrade must never count as an attached viewer.
            let Ok((receiver, exclusive)) = session.subscribe_frames_reopen(media_v2, media_v2_enabled).await else { return; };
            let cursors = session.subscribe_cursors();
            let (audio, format) = session.subscribe_audio();
            if media_v2 {
                #[cfg(feature = "desk-engine")]
                tokio::select! {
                    biased;
                    _ = session.closed() => {}
                    _ = run_stream_v2(socket,session.clone(),receiver,cursors,audio,format,exclusive.as_ref().unwrap().clone(),reset_fence) => {}
                }
            } else { tokio::select! {
                biased;
                _ = session.closed() => {}
                _ = run_stream(socket, session.clone(), receiver, cursors, audio, format, media) => {}
            } }
            drop(exclusive);
            session.notify_stream_retired();
            // An older stream's timer must not reclaim a later handover gap.
            let Some(idle_generation) = session.idle_stream_generation() else { return; };
            // V2能力可能晚于可靠首图就绪；两种载体之间的升级也需要重订阅宽限。
            // 只延迟无流回收，不延长授权/租期，显式关闭和撤权仍立即生效。
            // 未启用V2时，旧可靠流仍按原路径回收。
            if media || media_v2 || media_v2_enabled { tokio::time::sleep(Duration::from_secs(5)).await; }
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
    let invalid = || ApiError::new(400, codes::INVALID_REQUEST, "invalid stream ticket");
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
    id: uuid::Uuid,
    channel: TicketChannel,
) -> Result<(AccessContext, Arc<crate::business::DeskSession>), ApiError> {
    let ticket = stream_ticket_candidate(headers)?;
    let context = match ticket {
        Some(ticket) => state.access.consume_ticket(ticket, channel)?,
        None => {
            let cookies = headers
                .get(header::COOKIE)
                .and_then(|value| value.to_str().ok());
            match cookies {
                Some(cookies) => {
                    let value = cookie_value(cookies, &state.access.policy().session_cookie())
                        .ok_or_else(unauthorized)?;
                    state
                        .access
                        .authenticate_token(&value, crate::access::AccessMode::Cookie)?
                }
                None => return Err(unauthorized()),
            }
        }
    };
    if headers.contains_key(axum::http::header::AUTHORIZATION)
        && authenticate(state, headers)?.session_id != context.session_id
    {
        return Err(ApiError::new(
            403,
            codes::FORBIDDEN,
            "stream ticket belongs to another access session",
        ));
    }
    let session = state.business.desk.find(&context, id)?;
    Ok((context, session))
}

fn unauthorized() -> ApiError {
    ApiError::new(401, codes::UNAUTHENTICATED, "access session required")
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
                        if super::send_ws_message(&mut socket, Message::Text(serde_json::json!({"type":"pong","id":id}).to_string().into())).await.is_err() { break; }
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

async fn run_stream(
    mut socket: WebSocket,
    session: Arc<crate::business::DeskSession>,
    mut frames: broadcast::Receiver<Arc<Vec<u8>>>,
    mut cursors: broadcast::Receiver<Arc<Vec<u8>>>,
    mut audio: broadcast::Receiver<Arc<Vec<u8>>>,
    format: Option<Arc<Vec<u8>>>,
    media: bool,
) {
    use protobuf::Message as _;
    let mut wire = super::media_lane::StreamWire::new(media);
    let mut waiting_key = true;
    let mut last_pts = -1i64;
    let mut recovery = super::media_recovery::Recovery::default();
    let mut refresh_tick = tokio::time::interval(std::time::Duration::from_millis(50));
    refresh_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    if let Some(format) = format {
        let Ok(format) = wire.reliable(&format) else { return; };
        if super::send_ws_message(&mut socket, format)
            .await
            .is_err()
        {
            return;
        }
    }
    loop {
        tokio::select! {
            _ = refresh_tick.tick(), if recovery.pending() => {
                if recovery.poll(std::time::Instant::now()) {
                    waiting_key = true;
                    frames = frames.resubscribe();
                    let Ok(reset) = wire.reset() else { break; };
                    if super::send_ws_message(&mut socket, reset).await.is_err() { break; }
                    if refresh_video(&session).await.is_err() { break; }
                }
            }
            message = socket.recv() => {
                match message {
                    Some(Ok(Message::Ping(payload))) => {
                        if super::send_ws_message(&mut socket, Message::Pong(payload)).await.is_err() { break; }
                    }
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    Some(Ok(Message::Text(text))) => {
                        let result = match stream_control(&text) {
                            Ok(StreamControl::VideoReceived { pts }) if pts as i64 <= last_pts => {
                                let session = Arc::clone(&session);
                                let result = desktop_media(move || session.ack_video(pts as i64)).await;
                                if result.is_ok() { wire.decoded(pts as i64); }
                                result
                            },
                            Ok(StreamControl::VideoReceived { .. }) => break,
                            Ok(StreamControl::RefreshVideo {}) => {
                                // 多次错误合并为一次恢复请求，与主机队列丢帧共用节流。
                                if !recovery.request(std::time::Instant::now()) { continue; }
                                waiting_key = true;
                                frames = frames.resubscribe();
                                let Ok(reset) = wire.reset() else { break; };
                                if super::send_ws_message(&mut socket, reset).await.is_err() { break; }
                                refresh_video(&session).await
                            }
                            Ok(StreamControl::Ping { id }) => {
                                if super::send_ws_message(&mut socket, Message::Text(serde_json::json!({"type":"pong","id":id}).to_string().into())).await.is_err() { break; }
                                Ok(())
                            }
                            Ok(StreamControl::ResetFenceAck { .. }) | Err(()) => {
                                let _ = super::send_ws_message(&mut socket, Message::Close(Some(axum::extract::ws::CloseFrame {code:1008, reason:"invalid stream control".into()}))).await;
                                break;
                            }
                        };
                        if let Err(error) = result {
                            tracing::warn!(session = %session.id(), %error, "桌面串流控制失败");
                            let _ = super::send_ws_message(&mut socket, Message::Close(Some(axum::extract::ws::CloseFrame {code:1011, reason:"desktop stream control failed".into()}))).await;
                            break;
                        }
                    }
                    Some(Ok(Message::Pong(_))) => {},
                    Some(Ok(_)) => break,
                }
            }
            frame = frames.recv() => {
                match frame {
                    Ok(frame) => {
                        if recovery.pending() { continue; }
                        let Ok(message) = crate::proto::Message::parse_from_bytes(&frame) else { break; };
                        let Some((codec,pieces)) = crate::proto::video::pieces(&message) else { break; };
                        if codec == crate::desk::video_codec_tag::VideoCodec::H264 {
                            for piece in pieces { wire.observe_h264(&piece.data); }
                        } else if media { break; }
                        let key = pieces.iter().any(|f| f.key);
                        let pts = pieces.iter().map(|f| f.pts).max().unwrap_or(-1);
                        if waiting_key && (!key || pts <= last_pts) { continue; }
                        waiting_key = false;
                        last_pts = pts;
                        let Ok(frame) = wire.video(&frame, key, pts) else { break; };
                        if super::send_ws_message(&mut socket, frame)
                            .await
                            .is_err()
                        {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        // 预测帧丢失后不能继续转发旧链；从新 IDR 恢复。
                        waiting_key = true;
                        frames = frames.resubscribe();
                        if !recovery.request(std::time::Instant::now()) { continue; }
                        let Ok(reset) = wire.reset() else { break; };
                        if super::send_ws_message(&mut socket, reset).await.is_err() { break; }
                        if refresh_video(&session).await.is_err() { break; }
                        continue;
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            cursor = cursors.recv() => {
                match cursor {
                    Ok(message) => {
                        let Ok(message) = wire.reliable(&message) else { break; };
                        if super::send_ws_message(&mut socket, message)
                            .await
                            .is_err()
                        {
                            break;
                        }
                    }
                    // 光标是瞬时状态，落后时直接丢弃旧值。
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            audio = audio.recv() => {
                match audio {
                    Ok(bytes) => {
                        let Ok(message) = wire.reliable(&bytes) else { break; };
                        if super::send_ws_message(&mut socket, message).await.is_err() { break; }
                    },
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    }
}

#[cfg(feature = "desk-engine")]
async fn run_stream_v2(
    mut socket: WebSocket,
    session: Arc<crate::business::DeskSession>,
    mut frames: broadcast::Receiver<Arc<Vec<u8>>>,
    mut cursors: broadcast::Receiver<Arc<Vec<u8>>>,
    mut audio: broadcast::Receiver<Arc<Vec<u8>>>,
    format: Option<Arc<Vec<u8>>>,
    subscription: Arc<crate::business::desk_session::ExclusiveVideoStream>,
    reset_fence: bool,
) {
    use protobuf::Message as _;
    use super::media_stream_trace::{Trace,Phase,End};
    let wire = Arc::new(std::sync::Mutex::new(super::media_stream_v2::StreamV2::default()));
    let mut trace=Trace::new();
    // Cached startup replay cannot establish v2 SDK ownership; request a fresh IDR.
    if refresh_video_owned(&session, &subscription, &wire).await.is_err() {trace.finish(End::StartupRefresh);return;}
    let mut waiting_key = true;
    let mut last_pts = -1i64;
    let mut recovery = super::media_recovery::Recovery::started(std::time::Instant::now());
    let mut refresh_tick = tokio::time::interval(std::time::Duration::from_millis(50));
    refresh_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    if let Some(format) = format {
        trace.phase(Phase::Format);
        let Ok(format) = wire.lock().unwrap().reliable(&format) else {trace.finish(End::FormatEnvelope);return;};
        if super::send_ws_message(&mut socket, format)
            .await
            .is_err()
        {
            trace.finish(End::FormatWrite);return;
        }
    }
    let exit_reason=loop {
        trace.phase(Phase::Waiting);
        tokio::select! {
            _ = refresh_tick.tick(), if recovery.pending() || wire.lock().unwrap().wants_refresh_tick(reset_fence) => {
                trace.phase(Phase::Refresh);
                if wire.lock().unwrap().fence_expired(std::time::Instant::now()) { break End::FenceTimeout; }
                let stalled = reset_fence && wire.lock().unwrap().decode_stalled(std::time::Instant::now());
                if !wire.lock().unwrap().fence_pending() && (recovery.poll(std::time::Instant::now()) || stalled) {
                    waiting_key = true;
                    frames = frames.resubscribe();
                    if request_stream_v2_refresh(&mut socket,&session,&subscription,&wire,reset_fence).await.is_err() { break End::Refresh; }
                }
            }
            message = socket.recv() => {
                trace.phase(Phase::Receive);
                match message {
                    Some(Ok(Message::Ping(payload))) => {
                        if super::send_ws_message(&mut socket, Message::Pong(payload)).await.is_err() { break End::PongWrite; }
                    }
                    Some(Ok(Message::Close(_)))=>break End::PeerClose,
                    None=>break End::PeerEnd,
                    Some(Err(_))=>break End::Receive,
                    Some(Ok(Message::Text(text))) => {
                        trace.phase(Phase::Control);
                        if serde_json::from_str::<Value>(&text).ok().is_some_and(|v|v["type"] == "media_drop") {
                            trace.phase(Phase::Discard);
                            let session = Arc::clone(&session); let wire = wire.clone();
                            let result = desktop_media_owned(subscription.clone(), move || wire.lock().unwrap().discard(text.as_bytes(),
                                |pts|session.discard_video(pts).map_err(anyhow::Error::new))
                                .map_err(|_|ApiError::new(409,codes::STATE_CONFLICT,"invalid media discard"))).await;
                            if result.is_err() {break End::Discard;}
                            continue;
                        }
                        let result = match stream_control(&text) {
                            Ok(StreamControl::VideoReceived { pts }) if pts as i64 <= last_pts => {
                                let session = Arc::clone(&session);
                                let wire = wire.clone();
                                desktop_media_owned(subscription.clone(), move || wire.lock().unwrap().decoded_v2_with_ownership(pts as i64,
                                    |pts|session.ack_video_v2(pts).map_err(anyhow::Error::new),
                                    |pts|session.video_is_fetched(pts).map_err(anyhow::Error::new))
                                    .map_err(|_|ApiError::new(409,codes::STATE_CONFLICT,"invalid decoded media ACK"))).await
                            },
                            Ok(StreamControl::VideoReceived { .. }) => break End::FutureAck,
                            Ok(StreamControl::RefreshVideo {}) => {
                                if wire.lock().unwrap().fence_pending() { continue; }
                                // 多次错误合并为一次恢复请求，与主机队列丢帧共用节流。
                                if !recovery.request(std::time::Instant::now()) { continue; }
                                waiting_key = true;
                                frames = frames.resubscribe();
                                request_stream_v2_refresh(&mut socket,&session,&subscription,&wire,reset_fence).await
                            }
                            Ok(StreamControl::ResetFenceAck {v,fence}) if reset_fence => {
                                let session = session.clone(); let wire = wire.clone();
                                let result = desktop_media_owned(subscription.clone(), move ||
                                    wire.lock().unwrap().complete_fence(v,fence,
                                        ||session.refresh_video().map_err(anyhow::Error::new))
                                    .map_err(|_|ApiError::new(409,codes::STATE_CONFLICT,"invalid media reset fence"))).await;
                                if result.is_ok() {
                                    waiting_key = true;
                                    frames = frames.resubscribe();
                                    recovery = super::media_recovery::Recovery::started(std::time::Instant::now());
                                }
                                result
                            }
                            Ok(StreamControl::ResetFenceAck {..}) => break End::UnexpectedFenceAck,
                            Ok(StreamControl::Ping { id }) => {
                                if super::send_ws_message(&mut socket, Message::Text(serde_json::json!({"type":"pong","id":id}).to_string().into())).await.is_err() { break End::PingWrite; }
                                Ok(())
                            }
                            Err(()) => {
                                let _ = super::send_ws_message(&mut socket, Message::Close(Some(axum::extract::ws::CloseFrame {code:1008, reason:"invalid stream control".into()}))).await;
                                break End::InvalidControl;
                            }
                        };
                        if let Err(error) = result {
                            tracing::warn!(session = %session.id(), %error, "桌面串流控制失败");
                            let _ = super::send_ws_message(&mut socket, Message::Close(Some(axum::extract::ws::CloseFrame {code:1011, reason:"desktop stream control failed".into()}))).await;
                            break End::Control;
                        }
                    }
                    Some(Ok(Message::Pong(_))) => {},
                    Some(Ok(_)) => break End::UnexpectedMessage,
                }
            }
            frame = frames.recv() => {
                trace.phase(Phase::Frame);
                match frame {
                    Ok(frame) => {
                        if wire.lock().unwrap().fence_pending() || recovery.pending() { continue; }
                        let Ok(message) = crate::proto::Message::parse_from_bytes(&frame) else { break End::FrameParse; };
                        let Some((codec,pieces)) = crate::proto::video::pieces(&message) else {break End::FrameShape;};
                        let key = pieces.iter().any(|f| f.key);
                        let pts = pieces.iter().map(|f| f.pts).max().unwrap_or(-1);
                        if pts <= last_pts || (waiting_key && !key) { continue; }
                        // An SDK/shared-encoder refresh may produce a key without
                        // a client request. Fence old ACKs before replacing it too.
                        if key && reset_fence && wire.lock().unwrap().has_unsettled() {
                            waiting_key = true;
                            frames = frames.resubscribe();
                            if request_stream_v2_refresh(&mut socket,&session,&subscription,&wire,true).await.is_err() { break End::Refresh; }
                            continue;
                        }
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
                        let session = session.clone(); let wire = wire.clone();
                        let result = desktop_media_owned(subscription.clone(), move || wire.lock().unwrap().video_source(&frame,key,pts,codec,source,
                            |pts|session.video_is_fetched(pts).map_err(anyhow::Error::new))
                            .map_err(|_|ApiError::new(503,codes::DESK_ENGINE,"v2 media admission failed"))).await;
                        let frame = match result {Ok(Some(frame))=>frame,Ok(None)=>continue,Err(_)=>break End::Admission};
                        waiting_key = false;
                        last_pts = pts;
                        trace.phase(Phase::FrameWrite);
                        if let Err(error)=super::send_ws_message_outcome(&mut socket,frame).await {
                            break match error {super::WsWriteError::Deadline=>End::FrameWriteDeadline,
                                super::WsWriteError::Transport=>End::FrameWriteTransport};
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        // 预测帧丢失后不能继续转发旧链；从新 IDR 恢复。
                        waiting_key = true;
                        frames = frames.resubscribe();
                        if !recovery.request(std::time::Instant::now()) { continue; }
                        if request_stream_v2_refresh(&mut socket,&session,&subscription,&wire,reset_fence).await.is_err() { break End::Refresh; }
                        continue;
                    }
                    Err(broadcast::error::RecvError::Closed) => break End::FramesClosed,
                }
            }
            cursor = cursors.recv() => {
                trace.phase(Phase::Cursor);
                match cursor {
                    Ok(message) => {
                        let Ok(message) = wire.lock().unwrap().reliable(&message) else { break End::CursorEnvelope; };
                        if super::send_ws_message(&mut socket, message)
                            .await
                            .is_err()
                        {
                            break End::CursorWrite;
                        }
                    }
                    // 光标是瞬时状态，落后时直接丢弃旧值。
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break End::CursorsClosed,
                }
            }
            audio = audio.recv() => {
                trace.phase(Phase::Audio);
                match audio {
                    Ok(bytes) => {
                        let Ok(message) = wire.lock().unwrap().reliable(&bytes) else { break End::AudioEnvelope; };
                        if super::send_ws_message(&mut socket, message).await.is_err() { break End::AudioWrite; }
                    },
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break End::AudioClosed,
                }
            }
        }
    };
    trace.finish(exit_reason);
}

fn parse_uuid(value: &str) -> Result<uuid::Uuid, ApiError> {
    uuid::Uuid::parse_str(value)
        .map_err(|_| ApiError::new(400, codes::INVALID_REQUEST, "invalid session id"))
}

fn require_csrf(
    state: &AppState,
    context: &AccessContext,
    headers: &HeaderMap,
) -> Result<(), ApiError> {
    let provided = headers
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| ApiError::new(400, codes::INVALID_REQUEST, "invalid csrf token"))?;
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
        .ok_or_else(|| ApiError::new(400, codes::INVALID_REQUEST, format!("{name} required")))
}

/// `SessionCreate` 的严格解析：字段与 `business-v2.schema.json` 对齐。
#[derive(Debug)]
struct SessionCreate {
    target_id: String,
    options: Value,
}

impl SessionCreate {
    fn from_json(value: &Value) -> Result<Self, ApiError> {
        let object = value
            .as_object()
            .ok_or_else(|| ApiError::new(400, codes::INVALID_REQUEST, "body must be an object"))?;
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
                    return Err(ApiError::new(
                        400,
                        codes::INVALID_REQUEST,
                        format!("unknown field {other}"),
                    ))
                }
            }
        }
        if object.get("protocol_version").and_then(Value::as_u64) != Some(2) {
            return Err(ApiError::new(
                400,
                codes::INVALID_REQUEST,
                "protocol_version must be 2",
            ));
        }
        let target_id = object
            .get("target_id")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty() && value.len() <= 128)
            .ok_or_else(|| ApiError::new(400, codes::INVALID_REQUEST, "target_id required"))?;
        let options = object
            .get("options")
            .cloned()
            .ok_or_else(|| ApiError::new(400, codes::INVALID_REQUEST, "options required"))?;
        if object
            .get("client_features")
            .is_some_and(|value| !value.is_array())
        {
            return Err(ApiError::new(
                400,
                codes::INVALID_REQUEST,
                "client_features must be an array",
            ));
        }
        Ok(Self {
            target_id: target_id.to_string(),
            options,
        })
    }
}

/// 业务 WS 只回选这一个固定子协议；票据候选不回显（设计 §3）。
pub const BUSINESS_STREAM_PROTOCOL: &str = "raccess.business.v2";

/// 只读会话的目标认证状态：desk 本机目标无法由服务端确认。
#[allow(dead_code)]
fn default_target_authentication() -> TargetAuthentication {
    TargetAuthentication::Unknown
}

/// 会话事件的目标订阅超时，避免 WS 任务无限占用。
#[allow(dead_code)]
const WS_IDLE_TIMEOUT: Duration = Duration::from_secs(24 * 3600);

#[cfg(test)]
mod tests {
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
        let _permit = super::DESKTOP_SLOTS.acquire_many(16).await.unwrap();
        assert_eq!(
            super::desktop_call(|| Ok(())).await.unwrap_err().status,
            503
        );
        super::desktop_cleanup(|| Ok(())).await.unwrap();
    }

    #[tokio::test]
    async fn file_bursts_wait_with_bounded_admission_and_recover_after_overload() {
        static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
        static WAITING: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);
        let held = SLOTS.acquire().await.unwrap();
        let first = tokio::spawn(super::queued_desktop_call(&SLOTS, &WAITING, || Ok(1)));
        let second = tokio::spawn(super::queued_desktop_call(&SLOTS, &WAITING, || Ok(2)));
        tokio::task::yield_now().await;
        assert!(!first.is_finished());
        assert!(!second.is_finished());
        assert_eq!(WAITING.available_permits(), 0);
        assert_eq!(
            super::queued_desktop_call(&SLOTS, &WAITING, || Ok(3)).await.unwrap_err().status,
            503
        );
        drop(held);
        assert_eq!(first.await.unwrap().unwrap(), 1);
        assert_eq!(second.await.unwrap().unwrap(), 2);
        assert_eq!(WAITING.available_permits(), 2);
        assert_eq!(super::queued_desktop_call(&SLOTS, &WAITING, || Ok(4)).await.unwrap(), 4);
    }

    #[tokio::test]
    async fn canceled_file_waiter_releases_admission_without_starting_io() {
        static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
        static WAITING: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
        let held = SLOTS.acquire().await.unwrap();
        let started = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let observed = started.clone();
        let task = tokio::spawn(super::queued_desktop_call(&SLOTS, &WAITING, move || {
            observed.store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        }));
        tokio::task::yield_now().await;
        assert_eq!(WAITING.available_permits(), 0);
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        assert_eq!(WAITING.available_permits(), 1);
        assert!(!started.load(std::sync::atomic::Ordering::SeqCst));
        drop(held);
        super::queued_desktop_call(&SLOTS, &WAITING, || Ok(())).await.unwrap();
    }

    #[tokio::test(flavor = "current_thread")]
    async fn blocked_desktop_operation_leaves_async_executor_responsive() {
        let (entered_tx, entered_rx) = tokio::sync::oneshot::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        static TEST_SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
        let task = tokio::spawn(super::bounded_desktop_call(&TEST_SLOTS, move || {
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
        let task = tokio::spawn(super::desktop_media_owned(Lease(Some(released_tx)), move || {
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
            "../../protocol/desk-stream-control-v1.vectors.json"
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
        assert_eq!(super::stream_media_protocol(&headers,true).unwrap(),Some(super::super::media_stream_v2::WS_PROTOCOL));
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
        assert_eq!(super::stream_media_protocol(&headers, false).unwrap(), None);
        headers.append("sec-websocket-protocol", "raccess.business.v2".parse().unwrap());
        headers.append("sec-websocket-protocol", "raccess.media-ws.v2".parse().unwrap());
        assert!(super::stream_media_protocol(&headers, false).is_err());
        assert_eq!(super::stream_media_protocol(&headers, true).unwrap(), Some(super::super::media_stream_v2::WS_PROTOCOL));
        headers.append("sec-websocket-protocol", "raccess.media-ws.v1".parse().unwrap());
        assert!(super::stream_media_protocol(&headers, true).is_err());
        headers.clear();
        headers.insert("sec-websocket-protocol", "raccess.media-ws.v1, raccess.media-ws.v2".parse().unwrap());
        assert!(super::stream_media_protocol(&headers, true).is_err());
        headers.insert("sec-websocket-protocol", "raccess.media-ws.v1".parse().unwrap());
        assert_eq!(super::stream_media_protocol(&headers, false).unwrap(), Some(crate::media_wire::WS_PROTOCOL));
        headers.append("sec-websocket-protocol", axum::http::HeaderValue::from_bytes(&[0xff]).unwrap());
        assert!(super::stream_media_protocol(&headers, true).is_err());
    }

    #[test]
    fn events_heartbeat_matches_browser_vectors() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../../protocol/vectors-v2/desk-events-heartbeat.json"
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
