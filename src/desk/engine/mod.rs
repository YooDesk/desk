//! RustDesk 引擎后端（feature `desk-engine`）。
//!
//! 通过 `desk-engine` 子 crate 的 C ABI 复用 RustDesk 端侧能力；该子 crate 有自己的
//! workspace 与锁文件，因此 RustDesk 的依赖图不会污染本 crate。
//!
//! 运行时要求：`desk_engine` 静态库必须已经链接进二进制（见
//! `build.rs` 的 `desk-engine` 分支与 `scripts/build_engine.py`）。

#![allow(unsafe_code)]

use std::collections::HashSet;
use std::time::Duration;

use crate::desk::input::{KeyInput, MouseButton, MouseInput};
use crate::desk::{
    Backend, CaptureMode, Capturer, DeskCapabilities, DisplayGeometry, InputSink, RgbaFrame,
};
use crate::json::{codes, ApiError};
use serde_json::{json, Value};

pub mod rpc;
mod video_poll;
mod video_policy;
pub(crate) mod worker;
pub(crate) use crate::desk::video_codec_tag::VideoCodec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct VideoDecoding {
    mask: u32,
    preferred: u32,
}

impl VideoDecoding {
    pub(crate) fn parse(mask: u32, preferred: u32) -> Result<Self, ApiError> {
        let bit = match preferred { 0 => 0, 1 => 1, 2 => 2, 3 => 4, _ => 8 };
        if mask == 0 || mask & !7 != 0 || bit & !mask != 0 {
            return Err(ApiError::new(400, codes::INVALID_REQUEST, "invalid video decoder capabilities"));
        }
        Ok(Self { mask, preferred })
    }
}

/// Codec-tagged native packet. Only negotiated formats may reach a browser.
pub(crate) struct VideoPacket {
    pub data: Vec<u8>,
    pub key: bool,
    pub pts: i64,
    pub codec: VideoCodec,
    pub reference: Option<video_poll::VideoReference>,
}

fn video_reply_error() -> ApiError {
    ApiError::new(503, codes::DESK_ENGINE, "invalid codec-tagged video reply")
}

fn checked_video_packet(data: Vec<u8>, key: bool, pts: i64, tag: u32) -> Result<VideoPacket, ApiError> {
    if data.is_empty() || pts < 0 { return Err(video_reply_error()); }
    let codec = VideoCodec::from_tag(tag).ok_or_else(video_reply_error)?;
    Ok(VideoPacket {data,key,pts,codec,reference:None})
}

fn decode_video_reply(reply: rpc::Reply) -> Result<Option<VideoPacket>, ApiError> {
    match reply.value["present"].as_bool() {
        Some(false) if reply.bytes.is_empty() => Ok(None),
        Some(true) if !reply.bytes.is_empty() => {
            let codec = reply.value["codec"].as_u64().and_then(|v| u32::try_from(v).ok()).ok_or_else(video_reply_error)?;
            let key = reply.value["key"].as_bool().ok_or_else(video_reply_error)?;
            let pts = reply.value["pts"].as_i64().ok_or_else(video_reply_error)?;
            checked_video_packet(reply.bytes,key,pts,codec).map(Some)
        }
        _ => Err(video_reply_error()),
    }
}

fn h264_packet(packet: VideoPacket) -> Result<(Vec<u8>, bool, i64), ApiError> {
    if packet.codec != VideoCodec::H264 {
        return Err(ApiError::new(503, codes::DESK_ENGINE, "video codec was not negotiated"));
    }
    Ok((packet.data, packet.key, packet.pts))
}

#[cfg(test)]
mod codec_reply_tests {
    use super::*;
    fn reply(value: Value, bytes: Vec<u8>) -> rpc::Reply { rpc::Reply {value,bytes} }

    #[test]
    fn tagged_reply_preserves_format_and_legacy_output_requires_h264() {
        let packet=decode_video_reply(reply(json!({"present":true,"codec":2,"key":true,"pts":7}),vec![1,2])).unwrap().unwrap();
        assert_eq!(packet.codec,VideoCodec::Hevc);
        assert!(h264_packet(packet).is_err());
        let packet=decode_video_reply(reply(json!({"present":true,"codec":1,"key":false,"pts":8}),vec![3])).unwrap().unwrap();
        assert_eq!(h264_packet(packet).unwrap(),(vec![3],false,8));
        assert!(decode_video_reply(reply(json!({"present":false}),Vec::new())).unwrap().is_none());
    }

    #[test]
    fn malformed_codec_or_frame_metadata_never_defaults_to_h264() {
        for value in [
            json!({"present":true,"key":true,"pts":7}),
            json!({"present":true,"codec":0,"key":true,"pts":7}),
            json!({"present":true,"codec":6,"key":true,"pts":7}),
            json!({"present":true,"codec":u64::MAX,"key":true,"pts":7}),
            json!({"present":true,"codec":"1","key":true,"pts":7}),
            json!({"present":true,"codec":1,"key":1,"pts":7}),
            json!({"present":true,"codec":1,"key":true,"pts":-1}),
            json!({"present":false}),Value::Null,
        ] { assert!(decode_video_reply(reply(value,vec![1])).is_err()); }
        assert!(decode_video_reply(reply(json!({"present":true,"codec":1,"key":true,"pts":7}),Vec::new())).is_err());
    }
}

extern "C" {
    #[cfg(target_os = "linux")]
    fn yd_engine_wayland_flags() -> u32;
    fn yd_engine_init() -> i32;
    fn yd_engine_list_displays(out: *mut [i32; 5], capacity: usize) -> i32;
    fn yd_engine_video_policy_v1(version: u32, mode: u32, reserved: u32) -> i32;
    fn yd_engine_subscribe(display: i32, conn: i32, fps: u32, bitrate: u32) -> i32;
    fn yd_engine_subscribe_v2(display: i32, conn: i32, fps: u32, bitrate: u32, mask: u32, preferred: u32) -> i32;
    fn yd_engine_video_codecs_v2(conn: i32, mask: u32, preferred: u32) -> i32;
    fn yd_engine_unsubscribe() -> i32;
    fn yd_engine_replay_keyframe(conn: i32) -> i32;
    fn yd_engine_unsubscribe_conn(conn: i32) -> i32;
    fn yd_engine_poll_cursor(conn: i32, data: *mut u8, capacity: usize) -> i32;
    fn yd_engine_replay_cursor(conn: i32) -> i32;
    fn yd_engine_video_ack(conn: i32, pts: i64) -> i32;
    fn yd_engine_video_ack_strict(conn: i32, pts: i64) -> i32;
    fn yd_engine_video_ack_v2(conn: i32, pts: i64) -> i32;
    fn yd_engine_video_is_fetched(conn: i32, pts: i64) -> i32;
    fn yd_engine_video_discard(conn: i32, pts: *const i64, len: usize) -> i32;
    fn yd_engine_video_refresh(conn: i32) -> i32;
    fn yd_engine_poll_v2(
        conn: i32,
        data: *mut u8,
        capacity: usize,
        frame: *mut RawFrame,
        codec: *mut u32,
        timeout_ms: u64,
    ) -> i32;
    fn yd_engine_poll_v3(conn:i32,data:*mut u8,capacity:usize,frame:*mut RawFrameV3,timeout_ms:u64)->i32;
    fn yd_engine_set_input_enabled(enabled: i32);
    fn yd_engine_mouse(mask: i32, x: i32, y: i32) -> i32;
    fn yd_engine_key_with_modifiers(code: i32, down: i32, modifiers: u32) -> i32;
    fn yd_engine_layout(code: u32, down: i32, modifiers: u32) -> i32;
    fn yd_engine_text(text: *const std::ffi::c_char) -> i32;
    fn yd_engine_version() -> *const std::ffi::c_char;
    fn yd_engine_endpoint(conn: i32, input: *const u8, len: usize, out: *mut u8, cap: usize)
        -> i32;
    fn yd_engine_poll_audio(conn: i32, replay: i32, out: *mut u8, cap: usize) -> i32;
}

/// 与引擎 `Frame` 的 C 布局一致。
#[repr(C)]
struct RawFrame {
    len: usize,
    key: i32,
    pts: i64,
}

#[repr(C)]
struct RawFrameV3 {
    len:usize,key:i32,codec:u32,pts:i64,reference_flags:u32,reserved:u32,required_predecessor_pts:i64,
}

/// 引擎成功码。
const YD_OK: i32 = 0;
/// 引擎“暂无数据”。
const YD_ERR_EMPTY: i32 = 1;

/// 独立Linux root helper初始化；普通桌面worker不调用此入口。
#[cfg(target_os = "linux")]
pub fn initialize_privileged(uid: u32, gid: u32) -> Result<(), ApiError> {
    extern "C" {
        fn yd_engine_linux_privileged_init(uid: u32, gid: u32) -> i32;
    }
    check(unsafe { yd_engine_linux_privileged_init(uid, gid) })
}

/// Linux 内部 Wayland 自探测短子进程；由 main 在配置解析前按唯一参数分派。
#[cfg(target_os = "linux")]
pub fn run_wayland_display_probe() -> i32 {
    extern "C" {
        fn yd_engine_linux_wayland_probe() -> !;
    }
    unsafe { yd_engine_linux_wayland_probe() }
}

/// Linux用户态uinput专用子进程，不初始化桌面Portal或HTTP。
#[cfg(target_os = "linux")]
pub fn run_user_input_service() -> i32 {
    extern "C" {
        fn yd_engine_linux_user_input_service() -> i32;
    }
    unsafe { yd_engine_linux_user_input_service() }
}

/// 引擎后端。
pub struct EngineBackend;

static NATIVE_VIDEO_POLICY_TRANSACTION: std::sync::Mutex<()> = std::sync::Mutex::new(());

impl EngineBackend {
    pub(crate) fn video_reference_policy(&self, mode: u32) -> Result<(), ApiError> {
        video_policy::parse(&video_policy::args(mode))?;
        if let Some(result) = rpc::configure_video_policy(mode) { return result.map(|_| ()); }
        let _transaction=NATIVE_VIDEO_POLICY_TRANSACTION.lock().unwrap_or_else(|e|e.into_inner());
        match unsafe { yd_engine_video_policy_v1(1, mode, 0) } {
            0 => Ok(()),
            _ => Err(ApiError::new(503,codes::DESK_ENGINE,"video reference policy unavailable or active")),
        }
    }

    /// 初始化引擎；幂等。
    pub fn new() -> Self {
        if rpc::enabled() {
            // 服务父进程仅装配代理，不能为探测能力初始化桌面/音频服务。
            return Self;
        }
        let rc = unsafe { yd_engine_init() };
        if rc != YD_OK {
            tracing::error!(rc, "RustDesk 引擎初始化失败");
        } else {
            tracing::info!(version = %Self::version(), "RustDesk 引擎已初始化");
        }
        Self
    }

    /// 引擎版本字符串。
    pub fn version() -> String {
        unsafe {
            let pointer = yd_engine_version();
            if pointer.is_null() {
                return "unknown".to_owned();
            }
            std::ffi::CStr::from_ptr(pointer)
                .to_string_lossy()
                .into_owned()
        }
    }
}

impl Default for EngineBackend {
    fn default() -> Self {
        Self::new()
    }
}

/// 引擎采集器。
///
/// 引擎内部完成采集与编码，`next_frame` 因此不返回像素；实际码流由
/// [`EngineBackend::poll`] 拉取。保留 `Capturer` 是为了让会话层统一处理几何与模式。
pub struct EngineCapturer {
    geometry: DisplayGeometry,
}

impl Capturer for EngineCapturer {
    fn geometry(&self) -> &DisplayGeometry {
        &self.geometry
    }

    fn next_frame(&mut self, _timeout: Duration) -> std::io::Result<RgbaFrame> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "engine encodes internally; use EngineBackend::poll",
        ))
    }

    fn mode(&self) -> CaptureMode {
        CaptureMode::Native
    }
}

// 用户 Wayland 缺设备授权时仍保留画面，不能宣称已经具备输入或静默丢弃事件。
fn local_input_available() -> bool {
    #[cfg(target_os = "macos")]
    {
        extern "C" {
            fn yd_engine_macos_input_available() -> i32;
        }
        return unsafe { yd_engine_macos_input_available() } != 0;
    }
    #[cfg(target_os = "linux")]
    if std::env::var_os(format!("{}_ENGINE_NAMESPACE", env!("PRODUCT_ID").replace('-', "_"))).is_some()
        && std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland")
    {
        let flags = unsafe { yd_engine_wayland_flags() };
        if flags & 1 != 0 && flags & 2 == 0 {
            return false;
        }
        return std::env::var(format!("{}_ENGINE_USER_UINPUT", env!("PRODUCT_ID").replace('-', "_"))).as_deref() == Ok("1")
            || flags & 12 == 12;
    }
    #[cfg(not(target_os = "macos"))]
    true
}
impl Backend for EngineBackend {
    fn name(&self) -> &'static str {
        "rustdesk-engine"
    }

    fn as_any_engine(&self) -> Option<&EngineBackend> {
        Some(self)
    }

    fn capabilities(&self) -> DeskCapabilities {
        if let Some(result) = rpc::call("capabilities", json!({})) {
            return result
                .ok()
                .and_then(|r| serde_json::from_value(r.value).ok())
                .unwrap_or_else(DeskCapabilities::none);
        }
        let displays = self.displays();
        let count = displays.as_ref().map(|list| list.len()).unwrap_or(0);
        #[cfg(target_os = "linux")]
        let clipboard_available = {
            let flags = unsafe { yd_engine_wayland_flags() };
            flags & 1 == 0 || flags & 18 == 18
        };
        #[cfg(not(target_os = "linux"))]
        let clipboard_available = true;
        DeskCapabilities {
            capture: true,
            displays: displays.is_ok(),
            h264: true,
            pointer: local_input_available(),
            keyboard: local_input_available(),
            cursor: true,
            clipboard_read: clipboard_available,
            clipboard_write: clipboard_available,
            audio: true,
            chat: true,
            file_transfer: true,
            hdr: self
                .endpoint(0, &json!({"action":"capabilities"}))
                .map(|v| v["hdr"] == true)
                .unwrap_or(false),
            privacy_screen: self
                .endpoint(0, &json!({"action":"capabilities"}))
                .map(|v| v["privacy_screen"] == true)
                .unwrap_or(false),
            multi_display: count > 1,
        }
    }

    fn displays(&self) -> Result<Vec<DisplayGeometry>, ApiError> {
        if let Some(result) = rpc::call("displays", json!({})) {
            return result.and_then(|r| {
                serde_json::from_value(r.value)
                    .map_err(|_| ApiError::new(503, codes::DESK_ENGINE, "invalid worker displays"))
            });
        }
        #[cfg(target_os = "linux")]
        {
            let flags = unsafe { yd_engine_wayland_flags() };
            if flags & 1 != 0 && flags & 2 == 0 {
                return Err(ApiError::new(
                    if flags & 64 != 0 { 403 } else { 409 },
                    codes::DESK_ENGINE,
                    if flags & 64 != 0 {
                        "Wayland screen sharing authorization failed"
                    } else {
                        "Waiting for Wayland screen sharing authorization"
                    },
                ));
            }
        }
        let mut raw = [[0i32; 5]; 8];
        let count = unsafe { yd_engine_list_displays(raw.as_mut_ptr(), raw.len()) };
        if count < 0 {
            return Err(ApiError::new(
                503,
                codes::DESK_ENGINE,
                "display enumeration failed",
            ));
        }
        let mut result = Vec::with_capacity(count as usize);
        for entry in raw.iter().take(count as usize) {
            result.push(DisplayGeometry {
                index: entry[0] as u32,
                width: entry[1].max(0) as u32,
                height: entry[2].max(0) as u32,
                x: entry[3],
                y: entry[4],
                name: format!("display-{}", entry[0]),
                primary: entry[0] == 0,
            });
        }
        if result.is_empty() {
            return Err(ApiError::new(
                503,
                codes::DESK_ENGINE,
                "no attached display",
            ));
        }
        Ok(result)
    }

    fn create_capturer(&self, display: u32) -> Result<Box<dyn Capturer>, ApiError> {
        let geometry = self
            .displays()?
            .into_iter()
            .find(|candidate| candidate.index == display)
            .ok_or_else(|| ApiError::new(404, codes::NOT_FOUND, "display not found"))?;
        Ok(Box::new(EngineCapturer { geometry }))
    }

    fn create_input(&self) -> Result<Box<dyn InputSink>, ApiError> {
        if rpc::enabled() {
            return rpc::input();
        }
        if !local_input_available() {
            #[cfg(target_os = "macos")]
            let message = concat!(
                "请在 Mac 系统设置的辅助功能中允许 ",
                env!("PRODUCT_DISPLAY_NAME"),
                " 控制键鼠。"
            );
            #[cfg(not(target_os = "macos"))]
            let message = "Wayland input unavailable: uinput access was not granted";
            return Err(ApiError::new(503, codes::DESK_ENGINE, message));
        }
        Ok(Box::new(EngineInput::new()))
    }

    fn supports_input(&self) -> bool {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if rpc::enabled() {
            let capabilities = self.capabilities();
            return capabilities.pointer || capabilities.keyboard;
        }
        local_input_available()
    }

    fn supports_h264(&self) -> bool {
        true
    }

    fn capture_mode(&self) -> CaptureMode {
        CaptureMode::Native
    }

    fn clipboard(&self) -> Option<Box<dyn crate::desk::Clipboard>> {
        if rpc::enabled() {
            return Some(rpc::clipboard());
        }
        Some(Box::new(EngineClipboard))
    }
}

struct EngineClipboard;
impl crate::desk::Clipboard for EngineClipboard {
    fn read(&mut self) -> Result<Option<crate::desk::ClipboardContent>, ApiError> {
        let input = crate::http::clipboard_to_binary(None)?;
        crate::http::clipboard_from_binary(&clipboard_packet_native(&input)?)
    }
    fn write(&mut self, content: &crate::desk::ClipboardContent) -> Result<(), ApiError> {
        let input = crate::http::clipboard_to_binary(Some(content))?;
        clipboard_packet_native(&input).map(|_| ())
    }
}

pub(crate) fn clipboard_packet_native(input: &[u8]) -> Result<Vec<u8>, ApiError> {
    crate::clipboard_wire::decode(input).map_err(|message| ApiError::new(400, codes::INVALID_REQUEST, message))?;
    let mut output = vec![0u8; 24 << 20];
    let rc = unsafe { yd_engine_endpoint(0, input.as_ptr(), input.len(), output.as_mut_ptr(), output.len()) };
    if rc <= 0 || rc as usize > output.len() { return Err(ApiError::new(503, codes::DESK_ENGINE, "clipboard endpoint failed")); }
    output.truncate(rc as usize);
    if output.starts_with(crate::clipboard_wire::MAGIC) {
        crate::clipboard_wire::decode(&output).map_err(|message| ApiError::new(503, codes::DESK_ENGINE, message))?;
        Ok(output)
    } else {
        let value = serde_json::from_slice(&output).map_err(|_| ApiError::new(503, codes::DESK_ENGINE, "invalid clipboard reply"))?;
        decode_endpoint(value)?;
        Err(ApiError::new(503, codes::DESK_ENGINE, "invalid clipboard reply"))
    }
}

impl EngineBackend {
    /// C ABI 仅传字节，不跨运行时传递 Rust 对象。输出大小受剪贴板图像上限约束。
    pub fn endpoint(&self, conn: i32, value: &Value) -> Result<Value, ApiError> {
        if rpc::enabled()
            && value["action"]
                .as_str()
                .is_some_and(|a| a.starts_with("files."))
        {
            return rpc::files(conn, value);
        }
        if let Some(result) = rpc::call("endpoint", json!({"conn":conn,"value":value})) {
            return result.map(|r| r.value);
        }
        let input = serde_json::to_vec(value)
            .map_err(|e| ApiError::new(400, codes::INVALID_REQUEST, e.to_string()))?;
        let mut output = vec![0u8; 24 << 20];
        let rc = unsafe {
            yd_engine_endpoint(
                conn,
                input.as_ptr(),
                input.len(),
                output.as_mut_ptr(),
                output.len(),
            )
        };
        if rc <= 0 || rc as usize > output.len() {
            return Err(ApiError::new(
                503,
                codes::DESK_ENGINE,
                "engine endpoint failed",
            ));
        }
        let envelope: Value = serde_json::from_slice(&output[..rc as usize])
            .map_err(|e| ApiError::new(503, codes::DESK_ENGINE, e.to_string()))?;
        decode_endpoint(envelope)
    }

    /// 拉取会话的 Opus 包或重放格式，空队列返回 None。
    pub fn poll_audio(&self, conn: i32, replay: bool) -> Result<Option<Vec<u8>>, ApiError> {
        if let Some(result) = rpc::call("poll_audio", json!({"conn":conn,"replay":replay})) {
            return result.map(|r| {
                if r.value["present"] == true {
                    Some(r.bytes)
                } else {
                    None
                }
            });
        }
        let mut output = vec![0u8; 65536];
        let rc = unsafe {
            yd_engine_poll_audio(conn, i32::from(replay), output.as_mut_ptr(), output.len())
        };
        if rc == 0 {
            return Ok(None);
        }
        if rc < 0 || rc as usize > output.len() {
            return Err(ApiError::new(503, codes::DESK_ENGINE, "audio poll failed"));
        }
        output.truncate(rc as usize);
        Ok(Some(output))
    }
}

fn decode_endpoint(envelope: Value) -> Result<Value, ApiError> {
    if let Some(error) = envelope["error"].as_str() {
        let status = envelope["status"].as_u64().unwrap_or(503) as u16;
        let code = match status {
            400 => codes::INVALID_REQUEST,
            404 => codes::NOT_FOUND,
            409 => codes::STATE_CONFLICT,
            429 => codes::CAPACITY_EXCEEDED,
            413 => codes::INVALID_REQUEST,
            501 => codes::UNSUPPORTED_FEATURE,
            _ => codes::DESK_ENGINE,
        };
        return Err(ApiError::new(status, code, error));
    }
    Ok(envelope["data"].clone())
}

impl EngineBackend {
    /// 订阅显示器并开始编码；`conn` 必须唯一。
    pub fn subscribe(
        &self,
        display_index: u32,
        conn: i32,
        settings: crate::desk::encode::EncoderSettings,
    ) -> Result<(), ApiError> {
        self.subscribe_decoding(display_index, conn, settings, None, None)
    }

    pub(crate) fn subscribe_v2(&self, display_index: u32, conn: i32,
        settings: crate::desk::encode::EncoderSettings, decoding: VideoDecoding) -> Result<(), ApiError> {
        if conn <= 0 { return Err(ApiError::new(400,codes::INVALID_REQUEST,"invalid video connection")); }
        self.subscribe_decoding(display_index, conn, settings, Some(decoding), None)
    }

    /// Operator policy path; private until Host settings propagation is wired.
    pub(crate) fn subscribe_reference_policy(&self, display_index:u32,conn:i32,
        settings:crate::desk::encode::EncoderSettings,decoding:Option<VideoDecoding>,mode:u32)
        -> Result<(),ApiError> {
        video_policy::parse(&video_policy::args(mode))?;
        if conn<=0 {return Err(ApiError::new(400,codes::INVALID_REQUEST,"invalid video connection"));}
        self.subscribe_decoding(display_index,conn,settings,decoding,Some(mode))
    }

    fn subscribe_decoding(&self, display_index: u32, conn: i32,
        settings: crate::desk::encode::EncoderSettings, decoding: Option<VideoDecoding>, policy:Option<u32>) -> Result<(), ApiError> {
        video_policy::parse(&video_policy::args(settings.reference_policy_v1))?;
        let policy=policy.or_else(||(settings.reference_policy_v1!=0).then_some(settings.reference_policy_v1));
        let display = i32::try_from(display_index).map_err(|_| ApiError::new(400,codes::INVALID_REQUEST,"invalid display index"))?;
        let mut args = json!({"display":display_index,"conn":conn,"fps":settings.fps,"bitrate":settings.bitrate_bps});
        if let Some(decoding) = decoding {
            args["mask"] = json!(decoding.mask);
            args["preferred"] = json!(decoding.preferred);
        }
        let op=if decoding.is_some() {"subscribe_v2"}else{"subscribe"};
        let proxied=match policy {
            Some(mode)=>rpc::subscribe_video_policy(mode,op,args),
            None=>rpc::call(op,args),
        };
        if let Some(result) = proxied {
            return result.map(|_| ());
        }
        let _transaction=NATIVE_VIDEO_POLICY_TRANSACTION.lock().unwrap_or_else(|e|e.into_inner());
        if let Some(mode)=policy {
            if unsafe {yd_engine_video_policy_v1(1,mode,0)}!=0 {
                return Err(ApiError::new(503,codes::DESK_ENGINE,"video reference policy unavailable or active"));
            }
        }
        let rc = unsafe {
            match decoding {
                Some(decoding) => yd_engine_subscribe_v2(display,conn,settings.fps,settings.bitrate_bps,decoding.mask,decoding.preferred),
                None => yd_engine_subscribe(display,conn,settings.fps,settings.bitrate_bps),
            }
        };
        #[cfg(target_os = "macos")]
        if rc == -3 {
            return Err(ApiError::new(
                403,
                codes::FORBIDDEN,
                concat!(
                    "请在 Mac 系统设置中允许 ",
                    env!("PRODUCT_DISPLAY_NAME"),
                    " 录屏，重启 ",
                    env!("PRODUCT_DISPLAY_NAME"),
                    " 服务后再连接。"
                ),
            ));
        }
        tracing::info!(
            "引擎订阅结果 display={} conn={} rc={}",
            display_index,
            conn,
            rc
        );
        if rc == YD_OK {
            unsafe { yd_engine_set_input_enabled(1) };
            Ok(())
        } else {
            Err(ApiError::new(
                503,
                codes::DESK_ENGINE,
                "engine subscribe failed",
            ))
        }
    }

    pub(crate) fn video_codecs_v2(&self, conn: i32, decoding: VideoDecoding) -> Result<(), ApiError> {
        if conn <= 0 { return Err(ApiError::new(400,codes::INVALID_REQUEST,"invalid video connection")); }
        if let Some(result) = rpc::call("video_codecs_v2",json!({"conn":conn,"mask":decoding.mask,"preferred":decoding.preferred})) {
            return result.map(|_| ());
        }
        let rc = unsafe { yd_engine_video_codecs_v2(conn,decoding.mask,decoding.preferred) };
        if rc == YD_OK { Ok(()) } else {
            Err(ApiError::new(503,codes::DESK_ENGINE,"engine video capability update failed"))
        }
    }

    /// 取消指定 conn 的订阅；不是当前订阅者时无操作。
    pub fn unsubscribe_conn(&self, conn: i32) -> Result<(), ApiError> {
        if rpc::enabled() {
            rpc::close_files(conn);
        }
        if let Some(result) = rpc::call("unsubscribe_conn", json!({"conn":conn})) {
            return result.map(|_| ());
        }
        let rc = unsafe { yd_engine_unsubscribe_conn(conn) };
        if rc == YD_OK {
            Ok(())
        } else {
            Err(ApiError::new(
                503,
                codes::DESK_ENGINE,
                "engine unsubscribe failed",
            ))
        }
    }

    /// 取消订阅。
    pub fn unsubscribe(&self) -> Result<(), ApiError> {
        if let Some(result) = rpc::call("unsubscribe", json!({})) {
            return result.map(|_| ());
        }
        let rc = unsafe { yd_engine_unsubscribe() };
        if rc == YD_OK {
            Ok(())
        } else {
            Err(ApiError::new(
                503,
                codes::DESK_ENGINE,
                "engine unsubscribe failed",
            ))
        }
    }

    /// 请求引擎重放最近的关键帧（新观众需要 SPS/PPS + IDR 才能解码）。
    pub fn replay_keyframe(&self, conn: i32) -> Result<(), ApiError> {
        if let Some(result) = rpc::call("replay_keyframe", json!({"conn":conn})) {
            return result.map(|_| ());
        }
        let rc = unsafe { yd_engine_replay_keyframe(conn) };
        if rc == YD_OK {
            Ok(())
        } else {
            Err(ApiError::new(
                503,
                codes::DESK_ENGINE,
                "engine keyframe replay failed",
            ))
        }
    }

    /// 请求引擎重放最近的光标形状（新观众需要它才能绘制）。
    pub fn replay_cursor(&self, conn: i32) -> Result<(), ApiError> {
        if let Some(result) = rpc::call("replay_cursor", json!({"conn":conn})) {
            return result.map(|_| ());
        }
        let rc = unsafe { yd_engine_replay_cursor(conn) };
        if rc == YD_OK {
            Ok(())
        } else {
            Err(ApiError::new(
                503,
                codes::DESK_ENGINE,
                "engine cursor replay failed",
            ))
        }
    }

    /// 拉取下一条光标消息；没有则返回 `Ok(None)`。
    ///
    /// 返回 `(bytes, is_shape)`：形状与位置在会话层分别计数，
    /// 形状只在变化时产生，位置则是每次移动一条。
    pub fn poll_cursor(&self, conn: i32) -> Result<Option<(Vec<u8>, bool)>, ApiError> {
        if let Some(result) = rpc::call("poll_cursor", json!({"conn":conn})) {
            return result.map(|r| {
                if r.value["present"] == true {
                    Some((r.bytes, r.value["shape"] == true))
                } else {
                    None
                }
            });
        }
        let mut buffer = vec![0u8; 64 * 1024];
        let rc = unsafe { yd_engine_poll_cursor(conn, buffer.as_mut_ptr(), buffer.len()) };
        if rc == YD_ERR_EMPTY {
            return Ok(None);
        }
        if rc > 0 {
            // 首字节是 protobuf tag：字段 12 为 CursorData，13 为 CursorPosition。
            let is_shape = buffer.first().map(|tag| *tag == 0x62).unwrap_or(false);
            buffer.truncate(rc as usize);
            return Ok(Some((buffer, is_shape)));
        }
        Err(ApiError::new(
            503,
            codes::DESK_ENGINE,
            "engine cursor poll failed",
        ))
    }

    /// 拉取一帧 H.264；超时或暂无数据返回 `Ok(None)`。
    pub fn poll(
        &self,
        conn: i32,
        timeout: Duration,
    ) -> Result<Option<(Vec<u8>, bool, i64)>, ApiError> {
        self.poll_encoded(conn, timeout)?.map(h264_packet).transpose()
    }

    pub(crate) fn poll_encoded(&self, conn: i32, timeout: Duration) -> Result<Option<VideoPacket>, ApiError> {
        if let Some(result)=rpc::poll_video(conn) {
            return result.and_then(|reply|match reply {
                rpc::VideoPollReply::V2(reply)=>decode_video_reply(reply),
                rpc::VideoPollReply::V3 {reply,generation}=>{
                    let result=video_poll::decode(reply);
                    if result.is_err() {rpc::invalidate_video_reply(generation);}
                    result
                }
            });
        }
        self.poll_encoded_native_v3(conn,timeout)
    }

    fn poll_encoded_native_v3(&self,conn:i32,timeout:Duration)->Result<Option<VideoPacket>,ApiError> {
        let mut buffer=vec![0u8;8<<20];
        let mut frame=RawFrameV3 {len:0,key:0,codec:0,pts:0,reference_flags:0,reserved:0,required_predecessor_pts:-1};
        let rc=unsafe {yd_engine_poll_v3(conn,buffer.as_mut_ptr(),buffer.len(),&mut frame,
            timeout.as_millis().try_into().map_err(|_|video_reply_error())?)};
        match rc {
            YD_OK=>{
                if frame.len>buffer.len()||!matches!(frame.key,0|1) {return Err(video_reply_error());}
                buffer.truncate(frame.len);
                let mut packet=checked_video_packet(buffer,frame.key!=0,frame.pts,frame.codec)?;
                packet.reference=video_poll::checked_reference(frame.reference_flags,frame.reserved,
                    frame.required_predecessor_pts,packet.key,packet.pts)?;
                Ok(Some(packet))
            }
            YD_ERR_EMPTY=>Ok(None),
            _=>Err(video_reply_error()),
        }
    }

    fn poll_encoded_native_v2(&self,conn:i32,timeout:Duration)->Result<Option<VideoPacket>,ApiError> {
        let mut buffer = vec![0u8; 8 << 20];
        let mut frame = RawFrame {
            len: 0,
            key: 0,
            pts: 0,
        };
        let mut codec = 0u32;
        let rc = unsafe {
            yd_engine_poll_v2(
                conn,
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut frame,
                &mut codec,
                timeout.as_millis() as u64,
            )
        };
        match rc {
            YD_OK => {
                if frame.len > buffer.len() || !matches!(frame.key,0|1) { return Err(video_reply_error()); }
                buffer.truncate(frame.len);
                checked_video_packet(buffer,frame.key!=0,frame.pts,codec).map(Some)
            }
            YD_ERR_EMPTY => Ok(None),
            other => {
                tracing::warn!(rc = other, "引擎轮询失败");
                Err(ApiError::new(503, codes::DESK_ENGINE, "engine poll failed"))
            }
        }
    }

    /// 网页真实解码完成后释放对应帧，不能用发送成功代替。
    pub fn ack_video(&self, conn: i32, pts: i64) -> Result<(), ApiError> {
        if let Some(result) = rpc::call("ack_video", json!({"conn":conn,"pts":pts})) {
            return result.map(|_| ());
        }
        check(unsafe { yd_engine_video_ack(conn, pts) })
    }

    /// Internal v2 ACK; success requires the SDK to accept the fetched PTS.
    pub(crate) fn ack_video_strict(&self, conn: i32, pts: i64) -> Result<(), ApiError> {
        if let Some(result) = rpc::call("ack_video_strict", json!({"conn":conn,"pts":pts})) {
            return result.map(|_| ());
        }
        check(unsafe { yd_engine_video_ack_strict(conn, pts) })
    }

    pub(crate) fn ack_video_v2(&self, conn: i32, pts: i64) -> Result<bool, ApiError> {
        if let Some(result)=rpc::call("ack_video_v2",json!({"conn":conn,"pts":pts})) {
            return result.and_then(|reply|reply.value.as_bool().ok_or_else(||ApiError::new(503,codes::DESK_ENGINE,"invalid ACK outcome")));
        }
        match unsafe { yd_engine_video_ack_v2(conn,pts) } {
            0=>Ok(true),1=>Ok(false),status=>{check(status)?;Err(ApiError::new(503,codes::DESK_ENGINE,"invalid ACK outcome"))}
        }
    }

    /// Host-ledger-authorized discard only; never a decoded ACK or client PTS API.
    pub(crate) fn discard_video(&self, conn: i32, pts: &[i64]) -> Result<(), ApiError> {
        if pts.is_empty() || pts.len() > 16 || pts[0] < 0 || pts.windows(2).any(|p| p[0] >= p[1]) {
            return Err(ApiError::new(400, codes::DESK_ENGINE, "invalid internal discard batch"));
        }
        if let Some(result) = rpc::call("discard_video", json!({"conn":conn,"pts":pts})) {
            return result.map(|_| ());
        }
        check(unsafe { yd_engine_video_discard(conn, pts.as_ptr(), pts.len()) })
    }

    /// Internal ownership check; cached poll success is insufficient for v2 admission.
    pub(crate) fn video_is_fetched(&self, conn: i32, pts: i64) -> Result<bool, ApiError> {
        if let Some(result) = rpc::call("video_is_fetched", json!({"conn":conn,"pts":pts})) {
            return result.and_then(|reply| reply.value.as_bool().ok_or_else(||
                ApiError::new(503, codes::DESK_ENGINE, "invalid ownership reply")));
        }
        match unsafe { yd_engine_video_is_fetched(conn, pts) } {
            0 => Ok(false), 1 => Ok(true),
            _ => Err(ApiError::new(503, codes::DESK_ENGINE, "video ownership unavailable")),
        }
    }

    /// 丢失预测帧后重建编码器，所有观众从新 IDR 开始。
    pub fn refresh_video(&self, conn: i32) -> Result<(), ApiError> {
        if let Some(result) = rpc::call("refresh_video", json!({"conn":conn})) {
            return result.map(|_| ());
        }
        check(unsafe { yd_engine_video_refresh(conn) })
    }
}

/// 引擎输入注入。
pub struct EngineInput {
    pressed: HashSet<MouseButton>,
    keys: HashSet<char>,
    controls: HashSet<i32>,
    modifiers: u32,
}

impl EngineInput {
    /// 创建注入器。
    pub fn new() -> Self {
        Self {
            pressed: HashSet::new(),
            keys: HashSet::new(),
            controls: HashSet::new(),
            modifiers: 0,
        }
    }
}

impl Default for EngineInput {
    fn default() -> Self {
        Self::new()
    }
}

impl InputSink for EngineInput {
    fn mouse(&mut self, event: MouseInput) -> Result<(), ApiError> {
        let mask = match event {
            MouseInput::Move { x, y } => {
                return check(unsafe { yd_engine_mouse(crate::desk::input::MOUSE_TYPE_MOVE, x, y) })
            }
            MouseInput::MoveRelative { dx, dy } => {
                return check(unsafe {
                    yd_engine_mouse(crate::desk::input::MOUSE_TYPE_MOVE_RELATIVE, dx, dy)
                })
            }
            MouseInput::Down { button } => {
                if self.pressed.contains(&button) {
                    return Err(ApiError::new(
                        409,
                        codes::STATE_CONFLICT,
                        "mouse button already pressed",
                    ));
                }
                self.pressed.insert(button);
                (button_bit(button) << 3) | crate::desk::input::MOUSE_TYPE_DOWN
            }
            MouseInput::Up { button } => {
                self.pressed.remove(&button);
                (button_bit(button) << 3) | crate::desk::input::MOUSE_TYPE_UP
            }
            MouseInput::Wheel {
                horizontal,
                vertical,
            } => {
                return check(unsafe {
                    yd_engine_mouse(crate::desk::input::MOUSE_TYPE_WHEEL, horizontal, vertical)
                })
            }
        };
        check(unsafe { yd_engine_mouse(mask, 0, 0) })
    }

    fn key(&mut self, event: KeyInput) -> Result<(), ApiError> {
        match event {
            KeyInput::Text(text) => {
                if text.len() > 4096 {
                    return Err(ApiError::new(400, codes::INVALID_REQUEST, "text too long"));
                }
                let Ok(cstring) = std::ffi::CString::new(text) else {
                    return Err(ApiError::new(
                        400,
                        codes::INVALID_REQUEST,
                        "text contains NUL",
                    ));
                };
                check(unsafe { yd_engine_text(cstring.as_ptr()) })
            }
            KeyInput::Control { code, down } => {
                let bit = match code {
                    4 => 1,
                    25 => 2,
                    1 => 4,
                    18 => 8,
                    30 => 16,
                    31 => 32,
                    32 => 64,
                    33 => 128,
                    _ => 0,
                };
                let modifiers = if down {
                    self.modifiers | bit
                } else {
                    self.modifiers & !bit
                };
                check(unsafe { yd_engine_key_with_modifiers(code, i32::from(down), modifiers) })?;
                self.modifiers = modifiers;
                if down {
                    self.controls.insert(code);
                } else {
                    self.controls.remove(&code);
                }
                Ok(())
            }
            KeyInput::Layout { ch, down } => {
                check(unsafe { yd_engine_layout(ch as u32, i32::from(down), self.modifiers) })?;
                if down {
                    self.keys.insert(ch);
                } else {
                    self.keys.remove(&ch);
                }
                Ok(())
            }
        }
    }

    fn release_all(&mut self) {
        for key in self.keys.drain() {
            let _ = unsafe { yd_engine_layout(key as u32, 0, self.modifiers) };
        }
        for code in self.controls.drain() {
            let _ = unsafe { yd_engine_key_with_modifiers(code, 0, 0) };
        }
        self.modifiers = 0;
        let buttons: Vec<_> = self.pressed.drain().collect();
        for button in buttons {
            let mask = (button_bit(button) << 3) | crate::desk::input::MOUSE_TYPE_UP;
            let _ = unsafe { yd_engine_mouse(mask, 0, 0) };
        }
    }
}

fn button_bit(button: MouseButton) -> i32 {
    match button {
        MouseButton::Left => crate::desk::input::MOUSE_BUTTON_LEFT,
        MouseButton::Right => crate::desk::input::MOUSE_BUTTON_RIGHT,
        MouseButton::Middle => crate::desk::input::MOUSE_BUTTON_WHEEL,
        MouseButton::Back => crate::desk::input::MOUSE_BUTTON_BACK,
        MouseButton::Forward => crate::desk::input::MOUSE_BUTTON_FORWARD,
    }
}

fn check(rc: i32) -> Result<(), ApiError> {
    if rc == YD_OK {
        Ok(())
    } else {
        Err(ApiError::new(
            400,
            codes::INVALID_REQUEST,
            "engine rejected input",
        ))
    }
}
