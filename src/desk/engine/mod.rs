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
use video_poll::PollVersion;
mod video_policy;
pub(crate) mod worker;
pub(crate) use crate::desk::video_codec_tag::VideoCodec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct VideoDecoding {
    mask: u32,
    preferred: u32,
}

impl VideoDecoding {
    pub(crate) fn from_codecs(codecs: &[VideoCodec]) -> Result<Self, ApiError> {
        let mask = codecs.iter().fold(0, |mask, codec| mask | match codec {
            VideoCodec::H264 => 1,
            VideoCodec::Hevc => 2,
            VideoCodec::Av1 => 4,
            _ => 0,
        });
        Self::parse(mask, codecs.first().map_or(0, |codec| *codec as u32))
    }

    pub(crate) fn parse(mask: u32, preferred: u32) -> Result<Self, ApiError> {
        let bit = match preferred { 0 => 0, 1 => 1, 2 => 2, 3 => 4, _ => 8 };
        if mask == 0 || mask & !7 != 0 || bit & !mask != 0 {
            return Err(ApiError::invalid_request("invalid video decoder capabilities"));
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
    ApiError::desk_engine("invalid codec-tagged video reply")
}

fn checked_video_packet(data: Vec<u8>, key: bool, pts: i64, tag: u32) -> Result<VideoPacket, ApiError> {
    if data.is_empty() || pts < 0 { return Err(video_reply_error()); }
    let codec = VideoCodec::from_tag(tag).ok_or_else(video_reply_error)?;
    Ok(VideoPacket {data,key,pts,codec,reference:None})
}

fn h264_packet(packet: VideoPacket) -> Result<(Vec<u8>, bool, i64), ApiError> {
    if packet.codec != VideoCodec::H264 {
        return Err(ApiError::desk_engine("video codec was not negotiated"));
    }
    Ok((packet.data, packet.key, packet.pts))
}

#[cfg(test)]
mod codec_reply_tests {
    use super::*;
    fn reply(value: Value, bytes: Vec<u8>) -> rpc::Reply { rpc::Reply {value,bytes} }

    #[test]
    fn tagged_reply_preserves_format_and_legacy_output_requires_h264() {
        let packet=PollVersion::V2.decode(reply(json!({"present":true,"codec":2,"key":true,"pts":7}),vec![1,2])).unwrap().unwrap();
        assert_eq!(packet.codec,VideoCodec::Hevc);
        assert!(h264_packet(packet).is_err());
        let packet=PollVersion::V2.decode(reply(json!({"present":true,"codec":1,"key":false,"pts":8}),vec![3])).unwrap().unwrap();
        assert_eq!(h264_packet(packet).unwrap(),(vec![3],false,8));
        assert!(PollVersion::V2.decode(reply(json!({"present":false}),Vec::new())).unwrap().is_none());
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
        ] { assert!(PollVersion::V2.decode(reply(value,vec![1])).is_err()); }
        assert!(PollVersion::V2.decode(reply(json!({"present":true,"codec":1,"key":true,"pts":7}),Vec::new())).is_err());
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
#[derive(Default)]
#[repr(C)]
struct RawFrame {
    len: usize,
    key: i32,
    pts: i64,
}

#[derive(Default)]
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
            _ => Err(ApiError::desk_engine("video reference policy unavailable or active")),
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
    if crate::product_env::var_os("ENGINE_NAMESPACE").is_some()
        && std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland")
    {
        let flags = unsafe { yd_engine_wayland_flags() };
        if flags & 1 != 0 && flags & 2 == 0 {
            return false;
        }
        return crate::product_env::enabled("ENGINE_USER_UINPUT")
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
        #[cfg(target_os = "linux")]
        let clipboard_available = {
            let flags = unsafe { yd_engine_wayland_flags() };
            flags & 1 == 0 || flags & 18 == 18
        };
        #[cfg(not(target_os = "linux"))]
        let clipboard_available = true;
        let desktop = DeskCapabilities::desktop(displays, local_input_available());
        let features = self
            .endpoint(0, &json!({"action":"capabilities"}))
            .unwrap_or_default();
        DeskCapabilities {
            h264: true,
            cursor: true,
            clipboard_read: clipboard_available,
            clipboard_write: clipboard_available,
            audio: true,
            chat: true,
            file_transfer: true,
            hdr: features["hdr"] == true,
            privacy_screen: features["privacy_screen"] == true,
            ..desktop
        }
    }

    fn displays(&self) -> Result<Vec<DisplayGeometry>, ApiError> {
        if let Some(result) = rpc::call("displays", json!({})) {
            return result.and_then(|r| {
                serde_json::from_value(r.value)
                    .map_err(|_| ApiError::desk_engine("invalid worker displays"))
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
            return Err(ApiError::desk_engine("display enumeration failed"));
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
            return Err(ApiError::desk_engine("no attached display"));
        }
        Ok(result)
    }

    fn create_capturer(&self, display: u32) -> Result<Box<dyn Capturer>, ApiError> {
        let geometry = self
            .displays()?
            .into_iter()
            .find(|candidate| candidate.index == display)
            .ok_or_else(|| ApiError::not_found("display not found"))?;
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
            return Err(ApiError::desk_engine(message));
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

const ENDPOINT_BYTES: usize = 24 << 20;

fn endpoint_output(call: impl FnOnce(&mut [u8]) -> i32) -> Option<Vec<u8>> {
    let mut output = vec![0; ENDPOINT_BYTES];
    let length = usize::try_from(call(&mut output)).ok()?;
    if length == 0 || length > output.len() {
        return None;
    }
    output.truncate(length);
    Some(output)
}

fn native_endpoint(conn: i32, input: &[u8]) -> Option<Vec<u8>> {
    endpoint_output(|output| unsafe {
        yd_engine_endpoint(conn, input.as_ptr(), input.len(), output.as_mut_ptr(), output.len())
    })
}

pub(crate) fn clipboard_packet_native(input: &[u8]) -> Result<Vec<u8>, ApiError> {
    crate::clipboard_wire::decode(input).map_err(ApiError::invalid_request)?;
    let output = native_endpoint(0, input)
        .ok_or_else(|| ApiError::desk_engine("clipboard endpoint failed"))?;
    if output.starts_with(crate::clipboard_wire::MAGIC) {
        crate::clipboard_wire::decode(&output).map_err(ApiError::desk_engine)?;
        Ok(output)
    } else {
        let value = serde_json::from_slice(&output).map_err(|_| ApiError::desk_engine("invalid clipboard reply"))?;
        decode_endpoint(value)?;
        Err(ApiError::desk_engine("invalid clipboard reply"))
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
            .map_err(|e| ApiError::invalid_request(e.to_string()))?;
        let output = native_endpoint(conn, &input)
            .ok_or_else(|| ApiError::desk_engine("engine endpoint failed"))?;
        let envelope = serde_json::from_slice(&output)
            .map_err(|e| ApiError::desk_engine(e.to_string()))?;
        decode_endpoint(envelope)
    }

    /// 拉取会话的 Opus 包或重放格式，空队列返回 None。
    pub fn poll_audio(&self, conn: i32, replay: bool) -> Result<Option<Vec<u8>>, ApiError> {
        if let Some(result) = rpc::call("poll_audio", json!({"conn":conn,"replay":replay})) {
            return result.map(|reply| (reply.value["present"] == true).then_some(reply.bytes));
        }
        let mut output = vec![0u8; 65536];
        let rc = unsafe {
            yd_engine_poll_audio(conn, i32::from(replay), output.as_mut_ptr(), output.len())
        };
        if rc == 0 {
            return Ok(None);
        }
        if rc < 0 || rc as usize > output.len() {
            return Err(ApiError::desk_engine("audio poll failed"));
        }
        output.truncate(rc as usize);
        Ok(Some(output))
    }
}

fn decode_endpoint(mut envelope: Value) -> Result<Value, ApiError> {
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
    Ok(envelope.get_mut("data").map(Value::take).unwrap_or_default())
}

fn engine_command(
    operation: &str,
    args: Value,
    native: impl FnOnce() -> Result<(), ApiError>,
) -> Result<(), ApiError> {
    match rpc::call(operation, args) {
        Some(reply) => reply.map(|_| ()),
        None => native(),
    }
}

fn engine_status(status: i32, failure: &str) -> Result<(), ApiError> {
    if status == YD_OK { Ok(()) } else { Err(ApiError::desk_engine(failure)) }
}

impl EngineBackend {
    /// 订阅显示器并开始编码；`conn` 必须唯一。
    pub fn subscribe(
        &self,
        display_index: u32,
        conn: i32,
        settings: crate::desk::encode::EncoderSettings,
    ) -> Result<(), ApiError> {
        self.subscribe_decoding(display_index, conn, settings, None)
    }

    pub(crate) fn subscribe_v2(&self, display_index: u32, conn: i32,
        settings: crate::desk::encode::EncoderSettings, decoding: VideoDecoding) -> Result<(), ApiError> {
        if conn <= 0 { return Err(ApiError::invalid_request("invalid video connection")); }
        self.subscribe_decoding(display_index, conn, settings, Some(decoding))
    }

    fn subscribe_decoding(&self, display_index: u32, conn: i32,
        settings: crate::desk::encode::EncoderSettings, decoding: Option<VideoDecoding>) -> Result<(), ApiError> {
        video_policy::parse(&video_policy::args(settings.reference_policy_v1))?;
        let policy = (settings.reference_policy_v1 != 0).then_some(settings.reference_policy_v1);
        let display = i32::try_from(display_index).map_err(|_| ApiError::invalid_request("invalid display index"))?;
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
                return Err(ApiError::desk_engine("video reference policy unavailable or active"));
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
            Err(ApiError::desk_engine("engine subscribe failed"))
        }
    }

    pub(crate) fn video_codecs_v2(&self, conn: i32, decoding: VideoDecoding) -> Result<(), ApiError> {
        if conn <= 0 { return Err(ApiError::invalid_request("invalid video connection")); }
        engine_command(
            "video_codecs_v2",
            json!({"conn":conn,"mask":decoding.mask,"preferred":decoding.preferred}),
            || engine_status(unsafe { yd_engine_video_codecs_v2(conn, decoding.mask, decoding.preferred) },
                "engine video capability update failed"),
        )
    }

    /// 取消指定 conn 的订阅；不是当前订阅者时无操作。
    pub fn unsubscribe_conn(&self, conn: i32) -> Result<(), ApiError> {
        if rpc::enabled() {
            rpc::close_files(conn);
        }
        engine_command("unsubscribe_conn", json!({"conn":conn}), || {
            engine_status(unsafe { yd_engine_unsubscribe_conn(conn) }, "engine unsubscribe failed")
        })
    }

    /// 取消订阅。
    pub fn unsubscribe(&self) -> Result<(), ApiError> {
        engine_command("unsubscribe", json!({}), || {
            engine_status(unsafe { yd_engine_unsubscribe() }, "engine unsubscribe failed")
        })
    }

    /// 请求引擎重放最近的关键帧（新观众需要 SPS/PPS + IDR 才能解码）。
    pub fn replay_keyframe(&self, conn: i32) -> Result<(), ApiError> {
        engine_command("replay_keyframe", json!({"conn":conn}), || {
            engine_status(unsafe { yd_engine_replay_keyframe(conn) }, "engine keyframe replay failed")
        })
    }

    /// 请求引擎重放最近的光标形状（新观众需要它才能绘制）。
    pub fn replay_cursor(&self, conn: i32) -> Result<(), ApiError> {
        engine_command("replay_cursor", json!({"conn":conn}), || {
            engine_status(unsafe { yd_engine_replay_cursor(conn) }, "engine cursor replay failed")
        })
    }

    /// 拉取下一条光标消息；没有则返回 `Ok(None)`。
    ///
    /// 返回 `(bytes, is_shape)`：形状与位置在会话层分别计数，
    /// 形状只在变化时产生，位置则是每次移动一条。
    pub fn poll_cursor(&self, conn: i32) -> Result<Option<(Vec<u8>, bool)>, ApiError> {
        if let Some(result) = rpc::call("poll_cursor", json!({"conn":conn})) {
            return result.map(|reply| {
                (reply.value["present"] == true).then(|| (reply.bytes, reply.value["shape"] == true))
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
        Err(ApiError::desk_engine("engine cursor poll failed"))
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
        rpc::poll_video(conn).unwrap_or_else(|| self.poll_encoded_native(conn, timeout, PollVersion::V3))
    }

    fn poll_encoded_native(&self, conn: i32, timeout: Duration, version: PollVersion) -> Result<Option<VideoPacket>, ApiError> {
        let mut buffer = vec![0u8; video_poll::MAX_FRAME_BYTES];
        let mut frame = RawFrameV3 { required_predecessor_pts: -1, ..Default::default() };
        let status = match version {
            PollVersion::V2 => {
                let mut legacy = RawFrame::default();
                let status = unsafe {
                    yd_engine_poll_v2(conn, buffer.as_mut_ptr(), buffer.len(), &mut legacy, &mut frame.codec, timeout.as_millis() as u64)
                };
                (frame.len, frame.key, frame.pts) = (legacy.len, legacy.key, legacy.pts);
                status
            }
            PollVersion::V3 => {
                let millis = timeout.as_millis().try_into().map_err(|_| video_reply_error())?;
                unsafe { yd_engine_poll_v3(conn, buffer.as_mut_ptr(), buffer.len(), &mut frame, millis) }
            }
        };
        match status {
            YD_ERR_EMPTY => return Ok(None),
            YD_OK => {}
            _ if version == PollVersion::V2 => {
                tracing::warn!(rc = status, "引擎轮询失败");
                return Err(ApiError::desk_engine("engine poll failed"));
            }
            _ => return Err(video_reply_error()),
        }
        if frame.len > buffer.len() || !matches!(frame.key, 0 | 1) {
            return Err(video_reply_error());
        }
        buffer.truncate(frame.len);
        let mut packet = checked_video_packet(buffer, frame.key != 0, frame.pts, frame.codec)?;
        packet.reference = video_poll::checked_reference(frame.reference_flags, frame.reserved,
            frame.required_predecessor_pts, packet.key, packet.pts)?;
        Ok(Some(packet))
    }

    /// 网页真实解码完成后释放对应帧，不能用发送成功代替。
    pub fn ack_video(&self, conn: i32, pts: i64) -> Result<(), ApiError> {
        engine_command("ack_video", json!({"conn":conn,"pts":pts}), || {
            check(unsafe { yd_engine_video_ack(conn, pts) })
        })
    }

    /// Internal v2 ACK; success requires the SDK to accept the fetched PTS.
    pub(crate) fn ack_video_strict(&self, conn: i32, pts: i64) -> Result<(), ApiError> {
        engine_command("ack_video_strict", json!({"conn":conn,"pts":pts}), || {
            check(unsafe { yd_engine_video_ack_strict(conn, pts) })
        })
    }

    pub(crate) fn ack_video_v2(&self, conn: i32, pts: i64) -> Result<bool, ApiError> {
        if let Some(result)=rpc::call("ack_video_v2",json!({"conn":conn,"pts":pts})) {
            return result.and_then(|reply|reply.value.as_bool().ok_or_else(||ApiError::desk_engine("invalid ACK outcome")));
        }
        match unsafe { yd_engine_video_ack_v2(conn,pts) } {
            0=>Ok(true),1=>Ok(false),status=>{check(status)?;Err(ApiError::desk_engine("invalid ACK outcome"))}
        }
    }

    /// Host-ledger-authorized discard only; never a decoded ACK or client PTS API.
    pub(crate) fn discard_video(&self, conn: i32, pts: &[i64]) -> Result<(), ApiError> {
        if pts.is_empty() || pts.len() > 16 || pts[0] < 0 || pts.windows(2).any(|p| p[0] >= p[1]) {
            return Err(ApiError::new(400, codes::DESK_ENGINE, "invalid internal discard batch"));
        }
        engine_command("discard_video", json!({"conn":conn,"pts":pts}), || {
            check(unsafe { yd_engine_video_discard(conn, pts.as_ptr(), pts.len()) })
        })
    }

    /// Internal ownership check; cached poll success is insufficient for v2 admission.
    pub(crate) fn video_is_fetched(&self, conn: i32, pts: i64) -> Result<bool, ApiError> {
        if let Some(result) = rpc::call("video_is_fetched", json!({"conn":conn,"pts":pts})) {
            return result.and_then(|reply| reply.value.as_bool().ok_or_else(||
                ApiError::desk_engine("invalid ownership reply")));
        }
        match unsafe { yd_engine_video_is_fetched(conn, pts) } {
            0 => Ok(false), 1 => Ok(true),
            _ => Err(ApiError::desk_engine("video ownership unavailable")),
        }
    }

    /// 丢失预测帧后重建编码器，所有观众从新 IDR 开始。
    pub fn refresh_video(&self, conn: i32) -> Result<(), ApiError> {
        engine_command("refresh_video", json!({"conn":conn}), || {
            check(unsafe { yd_engine_video_refresh(conn) })
        })
    }
}

/// 引擎输入注入。
#[derive(Default)]
pub struct EngineInput {
    pressed: HashSet<MouseButton>,
    keys: HashSet<char>,
    controls: HashSet<i32>,
    modifiers: u32,
}

impl EngineInput {
    /// 创建注入器。
    pub fn new() -> Self {
        Self::default()
    }
}

impl InputSink for EngineInput {
    fn mouse(&mut self, event: MouseInput) -> Result<(), ApiError> {
        use crate::desk::input::{MOUSE_TYPE_DOWN, MOUSE_TYPE_MOVE, MOUSE_TYPE_MOVE_RELATIVE, MOUSE_TYPE_UP, MOUSE_TYPE_WHEEL};
        let (mask, horizontal, vertical) = match event {
            MouseInput::Move { x, y } => (MOUSE_TYPE_MOVE, x, y),
            MouseInput::MoveRelative { dx, dy } => (MOUSE_TYPE_MOVE_RELATIVE, dx, dy),
            MouseInput::Down { button } => {
                if !self.pressed.insert(button) {
                    return Err(ApiError::state_conflict("mouse button already pressed"));
                }
                ((button_bit(button) << 3) | MOUSE_TYPE_DOWN, 0, 0)
            }
            MouseInput::Up { button } => {
                self.pressed.remove(&button);
                ((button_bit(button) << 3) | MOUSE_TYPE_UP, 0, 0)
            }
            MouseInput::Wheel { horizontal, vertical } => (MOUSE_TYPE_WHEEL, horizontal, vertical),
        };
        check(unsafe { yd_engine_mouse(mask, horizontal, vertical) })
    }

    fn key(&mut self, event: KeyInput) -> Result<(), ApiError> {
        match event {
            KeyInput::Text(text) => {
                if text.len() > 4096 {
                    return Err(ApiError::invalid_request("text too long"));
                }
                let Ok(cstring) = std::ffi::CString::new(text) else {
                    return Err(ApiError::invalid_request("text contains NUL"));
                };
                check(unsafe { yd_engine_text(cstring.as_ptr()) })
            }
            KeyInput::Control { code, down } => {
                let bit = crate::desk::control_keys::modifier_bit(code);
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
        for button in self.pressed.drain() {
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
        Err(ApiError::invalid_request("engine rejected input"))
    }
}
