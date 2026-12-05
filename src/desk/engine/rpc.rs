//! 服务父进程的桌面代理。首次安装后永久禁止退回父进程原生桌面实现。
use super::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
static REQUESTS: AtomicUsize = AtomicUsize::new(0);
static MEDIA_POLLS: AtomicUsize = AtomicUsize::new(0);
#[cfg(any(test, not(any(target_os = "linux", target_os = "macos"))))]
static FILE_REQUESTS: AtomicUsize = AtomicUsize::new(0);
struct RequestSlot(&'static AtomicUsize);
impl RequestSlot {
    fn acquire(
        counter: &'static AtomicUsize,
        limit: usize,
        message: &'static str,
    ) -> Result<Self, ApiError> {
        counter
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |active| {
                (active < limit).then(|| active + 1)
            })
            .map(|_| Self(counter))
            .map_err(|_| ApiError::new(429, codes::CAPACITY_EXCEEDED, message).retryable(true))
    }
}
impl Drop for RequestSlot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Release);
    }
}

/// 原始媒体与小型元数据分开发送，避免 JSON/base64 放大。
pub struct Reply {
    /// 响应元数据。
    pub value: Value,
    /// 原始编码数据。
    pub bytes: Vec<u8>,
}

/// 单个已验证身份的 worker 代次；实现不得重试命令。
pub trait Transport: Send + Sync {
    /// 仅连接/协议/总期限失效是终态；正常业务错误不能使连接失效。
    fn healthy(&self) -> bool {
        true
    }
    /// 有界同步请求，错误必须关闭该代连接。
    fn request(&self, op: &str, args: Value) -> Result<Reply, ApiError>;
    /// 有界文件数据单独传送，不经过 JSON/base64。
    fn request_binary(&self, _op: &str, _args: Value, _bytes: &[u8]) -> Result<Reply, ApiError> {
        Err(unavailable())
    }
    /// 立即取消正在执行的I/O；服务停止/换会话不等待远端响应。
    fn close(&self);
}

#[derive(Default)]
struct State {
    enabled: bool,
    generation: u64,
    transport: Option<Arc<dyn Transport>>,
    connections: HashMap<i32, u64>,
    video_poll_v3: bool,
    video_reference_policy: bool,
}
static STATE: OnceLock<Mutex<State>> = OnceLock::new();
fn state() -> &'static Mutex<State> {
    STATE.get_or_init(Default::default)
}

/// 安装/撤销某代 worker。None 是明确不可用，绝不在服务父进程初始化引擎。
pub fn set_transport(transport: Option<Arc<dyn Transport>>) {
    let mut state = state().lock().unwrap_or_else(|e| e.into_inner());
    state.enabled = true;
    state.generation = state.generation.wrapping_add(1);
    let old = std::mem::replace(&mut state.transport, transport);
    state.connections.clear();
    state.video_poll_v3=false;state.video_reference_policy=false;
    drop(state);
    if let Some(old) = old {
        old.close();
    }
}

/// 当前进程是否已进入服务代理模式。
pub fn enabled() -> bool {
    state().lock().unwrap_or_else(|e| e.into_inner()).enabled
}
/// worker即使仍存活，已损坏的IPC也必须由宿主回收并重建。
pub fn worker_healthy() -> bool {
    state()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .transport
        .as_ref()
        .is_some_and(|transport| transport.healthy())
}
fn unavailable() -> ApiError {
    ApiError::new(
        503,
        codes::DESK_ENGINE,
        "desktop worker unavailable or replaced",
    )
}

/// 非服务进程返回 None；服务请求成功后再次核验代次，拒绝迟到结果。
pub fn call(op: &str, args: Value) -> Option<Result<Reply, ApiError>> {
    call_expected(None, op, args)
}

// Policy preparation and subscribe share this gate so two subscriptions cannot
// change the process policy between preparation and the first admitted viewer.
static VIDEO_POLICY_TRANSACTION: Mutex<()> = Mutex::new(());

pub(super) fn configure_video_policy(mode:u32)->Option<Result<Reply,ApiError>> {
    let _transaction=VIDEO_POLICY_TRANSACTION.lock().unwrap_or_else(|e|e.into_inner());
    configure_video_policy_expected(None,mode)
}
fn configure_video_policy_expected(expected:Option<u64>,mode:u32)->Option<Result<Reply,ApiError>> {
    let guard=state().lock().unwrap_or_else(|e|e.into_inner());
    if !guard.enabled {return None;}
    if mode>1 {return Some(Err(unavailable()));}
    let generation=guard.generation;
    if expected.is_some_and(|expected|expected!=generation) {return Some(Err(unavailable()));}
    let supported=guard.video_reference_policy && guard.video_poll_v3;
    let legacy_default=mode==0 && !supported;
    if guard.transport.is_none() {return Some(Err(unavailable()));}
    drop(guard);
    if legacy_default {return Some(Ok(Reply {value:serde_json::json!({}),bytes:Vec::new()}));}
    if !supported {return Some(Err(unavailable()));}
    call_expected(Some(generation),"video_policy_v1",super::video_policy::args(mode))
}

/// Prepare policy and admit the viewer against exactly one authenticated worker
/// generation. Replacement at either boundary fails without replay or fallback.
pub(super) fn subscribe_video_policy(mode:u32,op:&str,args:Value)->Option<Result<Reply,ApiError>> {
    let _transaction=VIDEO_POLICY_TRANSACTION.lock().unwrap_or_else(|e|e.into_inner());
    let guard=state().lock().unwrap_or_else(|e|e.into_inner());
    if !guard.enabled {return None;}
    if !matches!(op,"subscribe"|"subscribe_v2") {return Some(Err(unavailable()));}
    let generation=guard.generation;
    drop(guard);
    match configure_video_policy_expected(Some(generation),mode) {
        Some(Ok(_))=>call_expected(Some(generation),op,args),
        Some(Err(error))=>Some(Err(error)),
        None=>Some(Err(unavailable())),
    }
}

pub(super) enum VideoPollReply { V2(Reply), V3 {reply:Reply,generation:u64} }

pub(super) fn poll_video(conn:i32)->Option<Result<VideoPollReply,ApiError>> {
    let guard=state().lock().unwrap_or_else(|e|e.into_inner());
    if !guard.enabled {return None;}
    let generation=guard.generation;let v3=guard.video_poll_v3;
    drop(guard);
    call_expected(Some(generation),if v3 {"poll_v3"}else{"poll_v2"},serde_json::json!({"conn":conn}))
        .map(|result|result.map(|reply|if v3 {VideoPollReply::V3 {reply,generation}}else{VideoPollReply::V2(reply)}))
}

pub(super) fn invalidate_video_reply(generation:u64) {
    let mut guard=state().lock().unwrap_or_else(|e|e.into_inner());
    if guard.generation!=generation {return;}
    guard.generation=guard.generation.wrapping_add(1);guard.video_poll_v3=false;guard.video_reference_policy=false;guard.connections.clear();
    let old=guard.transport.take();drop(guard);
    if let Some(old)=old {old.close();}
}
fn call_expected(expected: Option<u64>, op: &str, args: Value) -> Option<Result<Reply, ApiError>> {
    call_expected_payload(expected, op, args, None)
}
fn call_expected_payload(
    expected: Option<u64>,
    op: &str,
    args: Value,
    bytes: Option<&[u8]>,
) -> Option<Result<Reply, ApiError>> {
    let guard = state().lock().unwrap_or_else(|e| e.into_inner());
    if !guard.enabled {
        return None;
    }
    let generation = guard.generation;
    if expected.is_some_and(|expected| expected != generation) {
        return Some(Err(unavailable()));
    }
    let transport = match guard.transport.clone() {
        Some(t) => t,
        None => return Some(Err(unavailable())),
    };
    if let Some(conn) = args.get("conn").and_then(Value::as_i64) {
        if conn != 0
            && !matches!(op,"subscribe" | "subscribe_v2")
            && guard.connections.get(&(conn as i32)) != Some(&generation)
        {
            return Some(Err(unavailable()));
        }
    }
    drop(guard);
    // 采集轮询可稍后再读；不能占用输入、解码确认和资源回收的名额。
    let slots = if matches!(op, "poll" | "poll_v2" | "poll_v3" | "poll_cursor" | "poll_audio") {
        RequestSlot::acquire(&MEDIA_POLLS, 8, "desktop media poll limit")
    } else {
        RequestSlot::acquire(&REQUESTS, 32, "desktop worker request limit")
    };
    let _slot = match slots {
        Ok(slot) => slot,
        Err(err) => return Some(Err(err)),
    };
    let result = match bytes {
        Some(bytes) => transport.request_binary(op, args.clone(), bytes),
        None => transport.request(op, args.clone()),
    };
    let mut guard = state().lock().unwrap_or_else(|e| e.into_inner());
    if guard.generation != generation {
        return Some(Err(unavailable()));
    }
    if op=="capabilities" {
        if let Ok(reply)=&result {
            let negotiated=if reply.bytes.is_empty() {
                super::video_poll::supports_v3(&reply.value).and_then(|poll|
                    super::video_poll::supports_feature(&reply.value,super::video_policy::FEATURE)
                        .map(|policy|(poll,policy)))
            }else{Err(unavailable())};
            match negotiated {
                Ok((poll,policy))=>{guard.video_poll_v3=poll;guard.video_reference_policy=policy;},
                Err(_)=>{
                    guard.video_poll_v3=false;guard.video_reference_policy=false;guard.generation=guard.generation.wrapping_add(1);
                    guard.connections.clear();let old=guard.transport.take();drop(guard);
                    if let Some(old)=old {old.close();}
                    return Some(Err(unavailable()));
                }
            }
        }
    }
    if op=="video_policy_v1" && result.as_ref().is_ok_and(|reply|!super::video_policy::valid_reply(reply)) {
        drop(guard);invalidate_video_reply(generation);return Some(Err(unavailable()));
    }
    if result.is_ok() {
        if matches!(op,"subscribe" | "subscribe_v2") {
            guard
                .connections
                .insert(args["conn"].as_i64().unwrap_or(0) as i32, generation);
        }
        if op == "unsubscribe_conn" {
            guard
                .connections
                .remove(&(args["conn"].as_i64().unwrap_or(0) as i32));
        }
        if op == "unsubscribe" {
            guard.connections.clear();
        }
    }
    Some(result)
}

fn generation() -> u64 {
    state().lock().unwrap_or_else(|e| e.into_inner()).generation
}
fn call_generation(expected: u64, op: &str, args: Value) -> Result<Reply, ApiError> {
    call_expected(Some(expected), op, args).ok_or_else(unavailable)?
}

/// 建立仅属于当前 worker 的输入句柄，切代后释放也不会打到新用户。
pub fn input() -> Result<Box<dyn InputSink>, ApiError> {
    let generation = generation();
    let reply = call_generation(generation, "input.create", json!({}))?;
    Ok(Box::new(RemoteInput {
        generation,
        id: reply.value.as_u64().ok_or_else(unavailable)?,
    }))
}
struct RemoteInput {
    generation: u64,
    id: u64,
}
impl InputSink for RemoteInput {
    fn mouse(&mut self, event: MouseInput) -> Result<(), ApiError> {
        call_generation(
            self.generation,
            "input.mouse",
            json!({"id":self.id,"event":event}),
        )
        .map(|_| ())
    }
    fn key(&mut self, event: KeyInput) -> Result<(), ApiError> {
        call_generation(
            self.generation,
            "input.key",
            json!({"id":self.id,"event":event}),
        )
        .map(|_| ())
    }
    fn release_all(&mut self) {
        let _ = call_generation(self.generation, "input.release", json!({"id":self.id}));
    }
}
impl Drop for RemoteInput {
    fn drop(&mut self) {
        // release_all 用于失焦/只看切换，句柄必须仍可复用；只有所有者销毁才归还额度。
        let _ = call_generation(self.generation, "input.drop", json!({"id":self.id}));
    }
}

/// 剪贴板对象同样固定在创建它的用户会话代次。
pub fn clipboard() -> Box<dyn crate::desk::Clipboard> {
    Box::new(RemoteClipboard(generation()))
}
struct RemoteClipboard(u64);
impl crate::desk::Clipboard for RemoteClipboard {
    fn read(&mut self) -> Result<Option<crate::desk::ClipboardContent>, ApiError> {
        let result = call_generation(self.0, "clipboard.read", json!({"conn":0}))?;
        crate::http::clipboard_from_binary(&result.bytes)
    }
    fn write(&mut self, content: &crate::desk::ClipboardContent) -> Result<(), ApiError> {
        let bytes = crate::http::clipboard_to_binary(Some(content))?;
        call_expected_payload(Some(self.0), "clipboard.write", json!({"conn":0}), Some(&bytes))
            .ok_or_else(unavailable)?.map(|_| ())
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
extern "C" {
    fn yd_engine_file_endpoint(
        conn: i32,
        input: *const u8,
        len: usize,
        out: *mut u8,
        cap: usize,
    ) -> i32;
    fn yd_engine_file_close(conn: i32) -> i32;
}
extern "C" {
    fn yd_engine_file_write(conn: i32, id: i32, offset: u64, data: *const u8, len: usize) -> i32;
    fn yd_engine_file_read(
        conn: i32,
        id: i32,
        offset: u64,
        out: *mut u8,
        cap: usize,
        done: *mut u8,
    ) -> i32;
}

pub(crate) fn write_file_block(
    conn: i32,
    id: i32,
    offset: u64,
    bytes: &[u8],
) -> Result<(), ApiError> {
    if bytes.is_empty() || bytes.len() > 128 * 1024 {
        return Err(ApiError::new(
            400,
            codes::INVALID_REQUEST,
            "invalid upload block",
        ));
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    return unix_file_operation(
        enabled(),
        || write_file_block_native(conn, id, offset, bytes),
        || {
            call_expected_payload(
                None,
                "file.write",
                json!({"conn":conn,"transfer_id":id,"offset":offset}),
                Some(bytes),
            )
            .ok_or_else(unavailable)?
            .map(|_| ())
        },
    );
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    native_file_operation(conn, || write_file_block_native(conn, id, offset, bytes))
}

pub(crate) fn write_file_block_native(
    conn: i32,
    id: i32,
    offset: u64,
    bytes: &[u8],
) -> Result<(), ApiError> {
    let status = unsafe { yd_engine_file_write(conn, id, offset, bytes.as_ptr(), bytes.len()) };
    match status {
        0 => Ok(()),
        -400 => Err(ApiError::new(
            400,
            codes::INVALID_REQUEST,
            "invalid upload block",
        )),
        -404 => Err(ApiError::new(404, codes::NOT_FOUND, "transfer not found")),
        -409 => Err(ApiError::new(
            409,
            codes::STATE_CONFLICT,
            "upload offset mismatch",
        )),
        _ => Err(unavailable()),
    }
}

pub(crate) fn read_file_block(
    conn: i32,
    id: i32,
    offset: u64,
) -> Result<(Vec<u8>, bool), ApiError> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        return unix_file_operation(
            enabled(),
            || read_file_block_native(conn, id, offset),
            || {
                let reply = call(
                    "file.read",
                    json!({"conn":conn,"transfer_id":id,"offset":offset}),
                )
                .ok_or_else(unavailable)??;
                let done = reply.value["done"].as_bool().ok_or_else(unavailable)?;
                if reply.bytes.len() > 128 * 1024 || (reply.bytes.is_empty() && !done) {
                    return Err(unavailable());
                }
                Ok((reply.bytes, done))
            },
        );
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    native_file_operation(conn, || read_file_block_native(conn, id, offset))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn unix_file_operation<T>(
    proxied: bool,
    native: impl FnOnce() -> Result<T, ApiError>,
    worker: impl FnOnce() -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    if proxied { worker() } else { native() }
}

pub(crate) fn read_file_block_native(
    conn: i32,
    id: i32,
    offset: u64,
) -> Result<(Vec<u8>, bool), ApiError> {
    let mut bytes = vec![0; 128 * 1024];
    let mut done = 0;
    let count = unsafe {
        yd_engine_file_read(conn, id, offset, bytes.as_mut_ptr(), bytes.len(), &mut done)
    };
    match count {
        -400 => return Err(ApiError::new(400, codes::INVALID_REQUEST, "invalid download block")),
        -404 => return Err(ApiError::new(404, codes::NOT_FOUND, "transfer not found")),
        -409 => return Err(ApiError::new(409, codes::STATE_CONFLICT, "download offset mismatch")),
        _ => (),
    }
    if count < 0 || count as usize > bytes.len() || (count == 0 && done == 0) {
        return Err(unavailable());
    }
    bytes.truncate(count as usize);
    Ok((bytes, done != 0))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn native_file_operation<T>(
    conn: i32,
    operation: impl FnOnce() -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    if enabled() {
        files_operation(conn, operation, || close_files(conn))
    } else {
        operation()
    }
}

pub(super) fn close_files(conn: i32) {
    // Linux文件句柄属于普通用户worker，由unsubscribe_conn/worker退出回收。
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let _ = conn;
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let _ = unsafe { yd_engine_file_close(conn) };
}
pub(super) fn files(conn: i32, value: &Value) -> Result<Value, ApiError> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        return call("endpoint", json!({"conn":conn,"value":value}))
            .ok_or_else(unavailable)?
            .map(|reply| reply.value);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    files_operation(conn, || files_native(conn, value), || close_files(conn))
}
// 原生文件IO由独立任务锁串行，不可持全局代理锁；慢文件系统不能阻塞切代或媒体。
#[cfg(any(test, not(any(target_os = "linux", target_os = "macos"))))]
fn files_operation<T>(
    conn: i32,
    operation: impl FnOnce() -> Result<T, ApiError>,
    cleanup: impl FnOnce(),
) -> Result<T, ApiError> {
    let guard = state().lock().unwrap_or_else(|e| e.into_inner());
    if !guard.enabled || guard.connections.get(&conn) != Some(&guard.generation) {
        return Err(unavailable());
    }
    let generation = guard.generation;
    drop(guard);
    // Windows 文件在服务进程执行，不占用 worker 管道，也不与该管道共享名额。
    let _slot = RequestSlot::acquire(&FILE_REQUESTS, 8, "desktop file request limit")?;
    let result = operation();
    let guard = state().lock().unwrap_or_else(|e| e.into_inner());
    let current =
        guard.generation == generation && guard.connections.get(&conn) == Some(&generation);
    drop(guard);
    if !current {
        // conn在父进程内单调分配，不跨代复用；只回收此旧conn，不清空其他代任务。
        cleanup();
        return Err(unavailable());
    }
    result
}
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn files_native(conn: i32, value: &Value) -> Result<Value, ApiError> {
    let input = serde_json::to_vec(value).map_err(|_| unavailable())?;
    if input.len() > 24 << 20 {
        return Err(ApiError::new(
            413,
            codes::INVALID_REQUEST,
            "file request too large",
        ));
    }
    let mut bytes = vec![0; 24 << 20];
    let count = unsafe {
        yd_engine_file_endpoint(
            conn,
            input.as_ptr(),
            input.len(),
            bytes.as_mut_ptr(),
            bytes.len(),
        )
    };
    if count <= 0 || count as usize > bytes.len() {
        return Err(unavailable());
    }
    let envelope: Value =
        serde_json::from_slice(&bytes[..count as usize]).map_err(|_| unavailable())?;
    super::decode_endpoint(envelope)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn file_mode_never_falls_back_after_an_operation_error() {
        assert_eq!(unix_file_operation(false, || Ok(7), || panic!("unexpected worker")).unwrap(), 7);
        assert_eq!(unix_file_operation(true, || panic!("unexpected native operation"), || Ok(9)).unwrap(), 9);
        let native_failure: Result<(), ApiError> = unix_file_operation(
            false, || Err(unavailable()), || panic!("native failure switched to worker"),
        );
        assert!(native_failure.is_err());
        let worker_failure: Result<(), ApiError> = unix_file_operation(
            true, || panic!("worker failure switched to native"), || Err(unavailable()),
        );
        assert!(worker_failure.is_err());
    }
    #[test]
    #[ignore = "run in a dedicated process: changes permanent service proxy mode"]
    fn reference_policy_negotiation_rejects_stale_and_malformed_replies() {
        struct Peer {features:Vec<&'static str>,mode:u8,ops:Mutex<Vec<String>>,
            next:Mutex<Option<Arc<dyn Transport>>>,closed:AtomicUsize}
        impl Transport for Peer {
            fn request(&self,op:&str,_args:Value)->Result<Reply,ApiError> {
                self.ops.lock().unwrap().push(op.into());
                if op=="capabilities" {return Ok(Reply {value:serde_json::json!({"_worker_protocol":{"v":1,"features":self.features}}),bytes:vec![]});}
                if op=="subscribe_v2" && self.mode==4 {
                    if let Some(next)=self.next.lock().unwrap().take() {set_transport(Some(next));}
                }
                if op=="video_policy_v1" {
                    if self.mode!=4 {if let Some(next)=self.next.lock().unwrap().take() {set_transport(Some(next));}}
                    if self.mode==1 {return Err(unavailable());}
                    return Ok(Reply {value:if self.mode==2 {Value::Null}else{serde_json::json!({})},bytes:if self.mode==3 {vec![1]}else{vec![]}});
                }
                Ok(Reply {value:serde_json::json!({}),bytes:vec![]})
            }
            fn close(&self) {self.closed.fetch_add(1,Ordering::SeqCst);}
        }
        let make=|features,mode|Arc::new(Peer {features,mode,ops:Mutex::new(vec![]),next:Mutex::new(None),closed:AtomicUsize::new(0)});
        let features=vec![super::super::video_poll::FEATURE,super::super::video_policy::FEATURE];
        for offered in [vec![],vec![features[0]],vec![features[1]]] {
            let peer=make(offered,0);set_transport(Some(peer.clone()));
            call("capabilities",serde_json::json!({})).unwrap().unwrap();
            assert!(configure_video_policy(0).unwrap().is_ok());
            assert!(configure_video_policy(1).unwrap().is_err());
            assert_eq!(peer.ops.lock().unwrap().as_slice(),["capabilities"]);
        }
        let peer=make(features.clone(),0);set_transport(Some(peer.clone()));
        assert!(configure_video_policy(1).unwrap().is_err(),"no speculative policy request");
        call("capabilities",serde_json::json!({})).unwrap().unwrap();
        assert!(configure_video_policy(1).unwrap().is_ok());
        REQUESTS.store(32,Ordering::SeqCst);
        assert!(configure_video_policy(1).unwrap().is_err());REQUESTS.store(0,Ordering::SeqCst);
        assert_eq!(peer.ops.lock().unwrap().iter().filter(|op|*op=="video_policy_v1").count(),1);
        for mode in 1..=3 {
            let bad=make(features.clone(),mode);set_transport(Some(bad.clone()));
            call("capabilities",serde_json::json!({})).unwrap().unwrap();
            assert!(configure_video_policy(1).unwrap().is_err());
            assert_eq!(bad.ops.lock().unwrap().iter().filter(|op|*op=="video_policy_v1").count(),1,"no retry");
            assert_eq!(bad.closed.load(Ordering::SeqCst),usize::from(mode!=1));
            if mode==1 {assert!(worker_healthy(),"business error preserves worker");}
        }
        let replacement=make(vec![],0);let old=make(features,0);set_transport(Some(old.clone()));
        call("capabilities",serde_json::json!({})).unwrap().unwrap();
        *old.next.lock().unwrap()=Some(replacement.clone());
        assert!(configure_video_policy(1).unwrap().is_err(),"late success cannot configure replacement");
        assert!(configure_video_policy(1).unwrap().is_err());
        assert!(replacement.ops.lock().unwrap().is_empty());
        assert_eq!(replacement.closed.load(Ordering::SeqCst),0);
        let features=vec![super::super::video_poll::FEATURE,super::super::video_policy::FEATURE];
        let peer=make(features.clone(),0);set_transport(Some(peer.clone()));
        call("capabilities",serde_json::json!({})).unwrap().unwrap();
        assert!(EngineBackend::new().subscribe_v2(0,91,
            crate::desk::encode::EncoderSettings {reference_policy_v1:1,..Default::default()},
            super::super::VideoDecoding::parse(7,3).unwrap()).is_ok());
        assert_eq!(peer.ops.lock().unwrap().as_slice(),["capabilities","video_policy_v1","subscribe_v2"]);
        let admitted_generation=generation();
        assert_eq!(state().lock().unwrap().connections.get(&91),Some(&admitted_generation));
        let replacement=make(vec![],0);let peer=make(features.clone(),0);set_transport(Some(peer.clone()));
        call("capabilities",serde_json::json!({})).unwrap().unwrap();
        *peer.next.lock().unwrap()=Some(replacement.clone());
        assert!(subscribe_video_policy(1,"subscribe_v2",serde_json::json!({"conn":92})).unwrap().is_err());
        assert!(!peer.ops.lock().unwrap().iter().any(|op|op=="subscribe_v2"));
        assert!(replacement.ops.lock().unwrap().is_empty());
        assert!(!state().lock().unwrap().connections.contains_key(&92));
        let replacement=make(vec![],0);let peer=make(features,4);set_transport(Some(peer.clone()));
        call("capabilities",serde_json::json!({})).unwrap().unwrap();
        *peer.next.lock().unwrap()=Some(replacement.clone());
        assert!(subscribe_video_policy(1,"subscribe_v2",serde_json::json!({"conn":93})).unwrap().is_err());
        assert!(!state().lock().unwrap().connections.contains_key(&93));
        set_transport(None);
    }

    #[test]
    #[ignore = "run in a dedicated process: changes permanent service proxy mode"]
    fn video_poll_v3_negotiation_is_generation_scoped_and_never_retries_v2() {
        struct Peer {
            declaration:Option<Value>,mode:u8,ops:Mutex<Vec<String>>,closed:AtomicUsize,
            replace_on_caps:Mutex<Option<Arc<dyn Transport>>>,
        }
        impl Transport for Peer {
            fn request(&self,op:&str,_args:Value)->Result<Reply,ApiError> {
                self.ops.lock().unwrap().push(op.into());
                if op=="capabilities" {
                    if let Some(next)=self.replace_on_caps.lock().unwrap().take() {set_transport(Some(next));}
                    let mut value=serde_json::to_value(crate::desk::DeskCapabilities::none()).unwrap();
                    if let Some(declaration)=&self.declaration {value["_worker_protocol"]=declaration.clone();}
                    return Ok(Reply {value,bytes:Vec::new()});
                }
                if op=="poll_v3"&&self.mode==1 {return Err(unavailable());}
                if op=="poll_v3"&&self.mode==2 {
                    return Ok(Reply {value:serde_json::json!({"present":true,"key":false,"pts":100,"codec":3,
                        "reference_flags":3,"reference_reserved":0,"required_predecessor_pts":100}),bytes:vec![1]});
                }
                if op=="poll_v3"&&self.mode==3 {
                    return Ok(Reply {value:serde_json::json!({"present":true,"key":false,"pts":100,"codec":3,
                        "reference_flags":3,"reference_reserved":0,"required_predecessor_pts":70}),bytes:vec![1]});
                }
                Ok(Reply {value:serde_json::json!({"present":false}),bytes:Vec::new()})
            }
            fn close(&self) {self.closed.fetch_add(1,Ordering::SeqCst);}
        }
        let make=|declaration,mode|Arc::new(Peer {declaration,mode,ops:Mutex::new(Vec::new()),
            closed:AtomicUsize::new(0),replace_on_caps:Mutex::new(None)});
        let declaration=serde_json::json!({"v":1,"features":[super::super::video_poll::FEATURE]});
        let legacy=make(None,0);set_transport(Some(legacy.clone()));
        call("subscribe",serde_json::json!({"conn":81})).unwrap().unwrap();
        call("capabilities",serde_json::json!({})).unwrap().unwrap();
        assert!(matches!(poll_video(81).unwrap().unwrap(),VideoPollReply::V2(_)));
        assert!(!legacy.ops.lock().unwrap().iter().any(|op|op=="poll_v3"));

        let modern=make(Some(declaration.clone()),0);set_transport(Some(modern.clone()));
        call("subscribe",serde_json::json!({"conn":81})).unwrap().unwrap();
        assert!(matches!(poll_video(81).unwrap().unwrap(),VideoPollReply::V2(_)),"no speculative v3 before declaration");
        call("capabilities",serde_json::json!({})).unwrap().unwrap();
        assert!(matches!(poll_video(81).unwrap().unwrap(),VideoPollReply::V3 {..}));
        let before=modern.ops.lock().unwrap().len();assert!(poll_video(82).unwrap().is_err());
        assert_eq!(modern.ops.lock().unwrap().len(),before,"unowned connection must not reach worker");
        MEDIA_POLLS.store(8,Ordering::SeqCst);assert!(poll_video(81).unwrap().is_err());
        MEDIA_POLLS.store(0,Ordering::SeqCst);
        assert_eq!(modern.ops.lock().unwrap().len(),before,"v3 must use media quota");
        let old_generation=generation();let downgraded=make(None,0);set_transport(Some(downgraded.clone()));
        invalidate_video_reply(old_generation);assert_eq!(downgraded.closed.load(Ordering::SeqCst),0);
        call("subscribe",serde_json::json!({"conn":81})).unwrap().unwrap();
        assert!(matches!(poll_video(81).unwrap().unwrap(),VideoPollReply::V2(_)),"replacement clears declaration");

        let valid=make(Some(declaration.clone()),3);set_transport(Some(valid));
        call("capabilities",serde_json::json!({})).unwrap().unwrap();
        call("subscribe",serde_json::json!({"conn":81})).unwrap().unwrap();
        let packet=EngineBackend::new().poll_encoded(81,std::time::Duration::ZERO).unwrap().unwrap();
        assert_eq!(packet.data,vec![1]);assert_eq!(packet.pts,100);
        assert_eq!(packet.reference,Some(super::super::video_poll::VideoReference {disposable:true,required_predecessor_pts:Some(70)}));

        let failing=make(Some(declaration.clone()),1);set_transport(Some(failing.clone()));
        call("capabilities",serde_json::json!({})).unwrap().unwrap();
        call("subscribe",serde_json::json!({"conn":81})).unwrap().unwrap();
        assert!(poll_video(81).unwrap().is_err());
        assert_eq!(failing.ops.lock().unwrap().iter().filter(|op|*op=="poll_v3").count(),1);
        assert!(!failing.ops.lock().unwrap().iter().any(|op|op=="poll_v2"));

        let corrupt=make(Some(declaration.clone()),2);set_transport(Some(corrupt.clone()));
        call("capabilities",serde_json::json!({})).unwrap().unwrap();
        call("subscribe",serde_json::json!({"conn":81})).unwrap().unwrap();
        let engine=EngineBackend::new();assert!(engine.poll_encoded(81,std::time::Duration::ZERO).is_err());
        assert_eq!(corrupt.closed.load(Ordering::SeqCst),1);assert!(!worker_healthy());
        assert!(!corrupt.ops.lock().unwrap().iter().any(|op|op=="poll_v2"));

        let replacement=make(None,0);let late=make(Some(declaration.clone()),0);
        *late.replace_on_caps.lock().unwrap()=Some(replacement.clone());set_transport(Some(late));
        assert!(call("capabilities",serde_json::json!({})).unwrap().is_err());
        call("subscribe",serde_json::json!({"conn":81})).unwrap().unwrap();
        assert!(matches!(poll_video(81).unwrap().unwrap(),VideoPollReply::V2(_)));

        let bad=make(Some(serde_json::json!({"v":1,"features":[super::super::video_poll::FEATURE],"extra":1})),0);
        set_transport(Some(bad.clone()));call("subscribe",serde_json::json!({"conn":81})).unwrap().unwrap();
        assert!(call("capabilities",serde_json::json!({})).unwrap().is_err());
        assert_eq!(bad.closed.load(Ordering::SeqCst),1);assert!(poll_video(81).unwrap().is_err());
        set_transport(None);
    }
    #[test]
    #[ignore = "run in a dedicated process: changes permanent service proxy mode"]
    fn codec_subscription_and_updates_obey_worker_ownership() {
        struct CodecTransport { calls: Mutex<Vec<(String,Value)>> }
        impl Transport for CodecTransport {
            fn request(&self, op: &str, args: Value) -> Result<Reply,ApiError> {
                self.calls.lock().unwrap().push((op.to_owned(),args.clone()));
                if op == "subscribe_v2" && args["conn"] == 82 { return Err(unavailable()); }
                Ok(Reply {value:Value::Null,bytes:Vec::new()})
            }
            fn close(&self) {}
        }
        let transport=Arc::new(CodecTransport {calls:Mutex::new(Vec::new())});
        set_transport(Some(transport.clone()));
        let engine=EngineBackend;
        let decoding=VideoDecoding::parse(7,3).unwrap();
        for conn in [0,-1] {
            assert!(engine.subscribe_v2(0,conn,crate::desk::encode::EncoderSettings::default(),decoding).is_err());
            assert!(engine.video_codecs_v2(conn,decoding).is_err());
        }
        assert!(engine.video_codecs_v2(81,decoding).is_err());
        assert!(transport.calls.lock().unwrap().is_empty());
        engine.subscribe_v2(0,81,crate::desk::encode::EncoderSettings::default(),decoding).unwrap();
        engine.video_codecs_v2(81,VideoDecoding::parse(1,1).unwrap()).unwrap();
        {
            let calls=transport.calls.lock().unwrap();
            assert_eq!(calls[0].0,"subscribe_v2");
            assert_eq!(calls[0].1["mask"],7);
            assert_eq!(calls[0].1["preferred"],3);
            assert_eq!(calls[1].0,"video_codecs_v2");
            assert_eq!(calls[1].1["mask"],1);
        }
        assert!(engine.subscribe_v2(0,82,crate::desk::encode::EncoderSettings::default(),decoding).is_err());
        let count=transport.calls.lock().unwrap().len();
        assert!(engine.video_codecs_v2(82,decoding).is_err());
        assert_eq!(transport.calls.lock().unwrap().len(),count);
        engine.unsubscribe_conn(81).unwrap();
        assert!(engine.video_codecs_v2(81,decoding).is_err());
        engine.subscribe_v2(0,83,crate::desk::encode::EncoderSettings::default(),decoding).unwrap();
        let replacement=Arc::new(CodecTransport {calls:Mutex::new(Vec::new())});
        set_transport(Some(replacement.clone()));
        assert!(engine.video_codecs_v2(83,decoding).is_err());
        assert!(replacement.calls.lock().unwrap().is_empty());
        set_transport(None);
    }
    #[test]
    #[ignore = "run in a dedicated process: changes permanent service proxy mode"]
    fn binary_file_payload_preserves_bytes_and_rejects_replaced_worker_reply() {
        use std::sync::mpsc;
        use std::time::Duration;
        struct Binary {
            bytes: Mutex<Vec<u8>>,
            pause: Mutex<Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>>,
        }
        impl Transport for Binary {
            fn request(&self, _: &str, _: Value) -> Result<Reply, ApiError> {
                Ok(Reply {
                    value: Value::Null,
                    bytes: Vec::new(),
                })
            }
            fn request_binary(
                &self,
                op: &str,
                args: Value,
                bytes: &[u8],
            ) -> Result<Reply, ApiError> {
                assert_eq!(op, "file.write");
                assert_eq!(args["conn"], 81);
                *self.bytes.lock().unwrap() = bytes.to_vec();
                let pause = self.pause.lock().unwrap().take();
                if let Some((entered, resume)) = pause {
                    entered.send(()).unwrap();
                    resume.recv_timeout(Duration::from_secs(3)).unwrap();
                }
                Ok(Reply {
                    value: Value::Null,
                    bytes: Vec::new(),
                })
            }
            fn close(&self) {}
        }
        let first = Arc::new(Binary {
            bytes: Mutex::new(Vec::new()),
            pause: Mutex::new(None),
        });
        set_transport(Some(first.clone()));
        call("subscribe", json!({"conn":81})).unwrap().unwrap();
        let payload = [0xff, 0, 0x80, b'{', b'"', b'\\'];
        call_expected_payload(
            None,
            "file.write",
            json!({"conn":81,"transfer_id":1,"offset":0}),
            Some(&payload),
        )
        .unwrap()
        .unwrap();
        assert_eq!(*first.bytes.lock().unwrap(), payload);
        let (entered, started) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        *first.pause.lock().unwrap() = Some((entered, resume));
        let pending = std::thread::spawn(move || {
            call_expected_payload(
                None,
                "file.write",
                json!({"conn":81,"transfer_id":1,"offset":6}),
                Some(&payload),
            )
            .unwrap()
        });
        started.recv_timeout(Duration::from_secs(3)).unwrap();
        let replacement = Arc::new(Fake {
            requests: AtomicUsize::new(0),
            closed: AtomicUsize::new(0),
        });
        set_transport(Some(replacement.clone()));
        release.send(()).unwrap();
        assert!(pending.join().unwrap().is_err());
        assert!(call_expected_payload(
            None,
            "file.write",
            json!({"conn":81,"transfer_id":1,"offset":12}),
            Some(&payload)
        )
        .unwrap()
        .is_err());
        assert_eq!(replacement.requests.load(Ordering::SeqCst), 0);
        set_transport(None);
    }
    struct Fake {
        requests: AtomicUsize,
        closed: AtomicUsize,
    }
    impl Transport for Fake {
        fn request(&self, op: &str, _: Value) -> Result<Reply, ApiError> {
            self.requests.fetch_add(1, Ordering::SeqCst);
            Ok(Reply {
                value: if op == "input.create" {
                    json!(1)
                } else {
                    Value::Null
                },
                bytes: Vec::new(),
            })
        }
        fn close(&self) {
            self.closed.fetch_add(1, Ordering::SeqCst);
        }
    }
    // 永久启用进程代理模式，因此必须单独进程显式执行，不能污染普通引擎回归。
    #[test]
    #[ignore = "run in a dedicated process: changes permanent service proxy mode"]
    fn replaced_worker_rejects_old_connections_inputs_and_clipboard() {
        let first = Arc::new(Fake {
            requests: AtomicUsize::new(0),
            closed: AtomicUsize::new(0),
        });
        set_transport(Some(first.clone()));
        call("subscribe", json!({"conn":81})).unwrap().unwrap();
        let mut input = input().unwrap();
        let mut clipboard = clipboard();
        let second = Arc::new(Fake {
            requests: AtomicUsize::new(0),
            closed: AtomicUsize::new(0),
        });
        set_transport(Some(second.clone()));
        assert_eq!(first.closed.load(Ordering::SeqCst), 1);
        assert!(call("ack_video", json!({"conn":81,"pts":1}))
            .unwrap()
            .is_err());
        assert!(call("ack_video_strict", json!({"conn":81,"pts":1}))
            .unwrap()
            .is_err());
        assert!(call("discard_video", json!({"conn":81,"pts":[1,2]}))
            .unwrap()
            .is_err());
        assert!(call("video_is_fetched", json!({"conn":81,"pts":1}))
            .unwrap()
            .is_err());
        assert!(input.key(KeyInput::Text("must not replay".into())).is_err());
        assert!(clipboard.read().is_err());
        input.release_all();
        assert_eq!(second.requests.load(Ordering::SeqCst), 0);
        set_transport(None);
        assert!(enabled());
        assert!(call("displays", json!({})).unwrap().is_err());
        assert_eq!(second.closed.load(Ordering::SeqCst), 1);
    }
    #[test]
    #[ignore = "run in a dedicated process: changes permanent service proxy mode"]
    fn slow_file_io_does_not_block_worker_replacement_and_rejects_late_result() {
        use std::sync::mpsc;
        use std::time::Duration;
        let first = Arc::new(Fake {
            requests: AtomicUsize::new(0),
            closed: AtomicUsize::new(0),
        });
        set_transport(Some(first));
        call("subscribe", json!({"conn":91})).unwrap().unwrap();
        let (entered, started) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        let cleaned = Arc::new(AtomicUsize::new(0));
        let worker_cleaned = cleaned.clone();
        let file = std::thread::spawn(move || {
            files_operation(
                91,
                || {
                    entered.send(()).unwrap();
                    resume.recv_timeout(Duration::from_secs(5)).unwrap();
                    Ok(json!({"late":true}))
                },
                || {
                    worker_cleaned.fetch_add(1, Ordering::SeqCst);
                },
            )
        });
        started.recv_timeout(Duration::from_secs(2)).unwrap();
        let (done, replaced) = mpsc::channel();
        let replace = std::thread::spawn(move || {
            set_transport(None);
            done.send(()).unwrap();
        });
        let cancelled = replaced.recv_timeout(Duration::from_secs(1));
        // 先放行慢操作再断言，回归失败也不会留下死锁测试线程。
        release.send(()).unwrap();
        replace.join().unwrap();
        assert!(
            cancelled.is_ok(),
            "slow native IO must not hold the global state lock"
        );
        assert!(file.join().unwrap().is_err());
        assert_eq!(cleaned.load(Ordering::SeqCst), 1);
    }

    #[test]
    #[ignore = "run in a dedicated process: changes permanent service proxy mode"]
    fn full_media_poll_lane_does_not_reject_ack_input_or_native_file_read() {
        use std::sync::{mpsc, Barrier};
        use std::time::Duration;

        struct PausedPolls {
            entered: mpsc::Sender<()>,
            resume: Barrier,
        }
        impl Transport for PausedPolls {
            fn request(&self, op: &str, _: Value) -> Result<Reply, ApiError> {
                if op == "poll" {
                    self.entered.send(()).unwrap();
                    self.resume.wait();
                }
                Ok(Reply {
                    value: if op == "input.create" {
                        json!(1)
                    } else {
                        Value::Null
                    },
                    bytes: Vec::new(),
                })
            }
            fn close(&self) {}
        }

        let (entered, started) = mpsc::channel();
        let transport = Arc::new(PausedPolls {
            entered,
            resume: Barrier::new(9),
        });
        set_transport(Some(transport.clone()));
        call("subscribe", json!({"conn":81})).unwrap().unwrap();
        let polls: Vec<_> = (0..8)
            .map(|_| std::thread::spawn(|| call("poll", json!({"conn":81})).unwrap()))
            .collect();
        for _ in &polls {
            started.recv_timeout(Duration::from_secs(3)).unwrap();
        }
        // 用另一种轮询验证相同媒体配额，避免回归时测试也阻塞在模拟的 poll 上。
        let overflow = call("poll_cursor", json!({"conn":81})).unwrap();
        let tagged_overflow = call("poll_v2", json!({"conn":81})).unwrap();
        let ack = call("ack_video", json!({"conn":81,"pts":1})).unwrap();
        let key = input().and_then(|mut sink| sink.key(KeyInput::Text("test".into())));
        let file = files_operation(81, || Ok(json!("block")), || {});
        transport.resume.wait();
        for poll in polls {
            assert!(poll.join().unwrap().is_ok());
        }
        assert!(matches!(overflow, Err(err) if err.status == 429));
        assert!(matches!(tagged_overflow, Err(err) if err.status == 429));
        assert!(ack.is_ok());
        assert!(key.is_ok());
        assert_eq!(file.unwrap(), json!("block"));
        set_transport(None);
    }
}
