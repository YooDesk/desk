//! Shared bounded desktop-worker codec and native dispatch.
use super::{rpc::Reply, EngineBackend};
use crate::desk::{Backend, InputSink};
use crate::json::{codes, ApiError};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io::{self, Read, Write},
    time::Duration,
};
const LIMIT: usize = 24 << 20;
fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
fn engine_error() -> ApiError {
    ApiError::new(503, codes::DESK_ENGINE, "desktop worker operation failed")
}
fn u32_arg(args: &Value, name: &str) -> Result<u32, ApiError> {
    args[name].as_u64().and_then(|value| u32::try_from(value).ok()).ok_or_else(engine_error)
}
fn video_decoding(args: &Value) -> Result<super::VideoDecoding, ApiError> {
    super::VideoDecoding::parse(u32_arg(args,"mask")?,u32_arg(args,"preferred")?)
}

fn poll_v3_conn(args:&Value)->Result<i32,ApiError> {
    if args.as_object().is_none_or(|object|object.len()!=1) {return Err(engine_error());}
    args["conn"].as_i64().and_then(|conn|i32::try_from(conn).ok()).filter(|conn|*conn>0).ok_or_else(engine_error)
}

fn file_cursor(args: &Value) -> Result<(i32, i32, u64), ApiError> {
    let invalid = || ApiError::new(400, codes::INVALID_REQUEST, "invalid file cursor");
    let object = args.as_object().ok_or_else(invalid)?;
    if object.len() != 3 {
        return Err(invalid());
    }
    let integer = |key: &str| {
        args[key]
            .as_i64()
            .and_then(|value| i32::try_from(value).ok())
            .filter(|value| *value > 0)
            .ok_or_else(invalid)
    };
    let offset = args["offset"]
        .as_u64()
        .filter(|value| *value <= 1 << 30)
        .ok_or_else(invalid)?;
    Ok((integer("conn")?, integer("transfer_id")?, offset))
}
pub(crate) fn write_frame<S: Read + Write>(
    file: &mut S,
    metadata: &Value,
    bytes: &[u8],
) -> io::Result<()> {
    let header = serde_json::to_vec(metadata).map_err(|_| invalid("IPC header"))?;
    if header.len() > 4096 || bytes.len() > LIMIT {
        return Err(invalid("IPC frame limit"));
    }
    file.write_all(&(header.len() as u32).to_le_bytes())?;
    file.write_all(&(bytes.len() as u32).to_le_bytes())?;
    file.write_all(&header)?;
    file.write_all(bytes)
}
pub(crate) fn read_frame<S: Read + Write>(file: &mut S) -> io::Result<(Value, Vec<u8>)> {
    let mut lengths = [0; 8];
    file.read_exact(&mut lengths)?;
    let header = u32::from_le_bytes(lengths[..4].try_into().unwrap()) as usize;
    let size = u32::from_le_bytes(lengths[4..].try_into().unwrap()) as usize;
    if header == 0 || header > 4096 || size > LIMIT {
        return Err(invalid("IPC frame limit"));
    }
    let mut metadata = vec![0; header];
    file.read_exact(&mut metadata)?;
    let mut bytes = vec![0; size];
    file.read_exact(&mut bytes)?;
    Ok((
        serde_json::from_slice(&metadata).map_err(|_| invalid("IPC header"))?,
        bytes,
    ))
}

pub(crate) fn serve<S: Read + Write>(file: &mut S) -> io::Result<()> {
    serve_with_policy(file, false)
}

#[cfg(target_os = "macos")]
pub(crate) fn serve_login_window<S: Read + Write>(file: &mut S) -> io::Result<()> {
    serve_with_policy(file, true)
}

fn serve_with_policy<S: Read + Write>(file: &mut S, login_window: bool) -> io::Result<()> {
    let engine = EngineBackend::new();
    let mut inputs: HashMap<u64, Box<dyn InputSink>> = HashMap::new();
    let mut next_input = 1u64;
    let mut previous = 0;
    let result = (|| loop {
        let (request, bytes) = read_frame(file)?;
        let id = request["id"]
            .as_u64()
            .ok_or_else(|| invalid("IPC sequence"))?;
        if request["v"] != 1 || id <= previous {
            return Err(invalid("IPC sequence"));
        }
        previous = id;
        let op = request["op"].as_str().unwrap_or("");
        let binary = request["binary"] == true;
        let args: Value = if binary {
            let valid = match op {
                "file.write" => cfg!(any(target_os = "linux", target_os = "macos")) && !bytes.is_empty() && bytes.len() <= 128 * 1024,
                "clipboard.write" => crate::clipboard_wire::decode(&bytes).is_ok()
                    && !matches!(crate::clipboard_wire::decode(&bytes), Ok(crate::clipboard_wire::Content::Empty)),
                _ => false,
            };
            if !valid { return Err(invalid("IPC binary payload")); }
            request["args"].clone()
        } else {
            serde_json::from_slice(&bytes).map_err(|_| invalid("IPC args"))?
        };
        // 登录窗口 worker 属于 root；只允许画面和登录输入，不开放系统用户数据。
        let response = if login_window && op == "capabilities" {
            let mut caps = engine.capabilities();
            caps.clipboard_read = false;
            caps.clipboard_write = false;
            caps.privacy_screen = false;
            caps.audio = false;
            caps.file_transfer = false;
            Ok(Reply {
                value: super::video_poll::capability_value(caps),
                bytes: Vec::new(),
            })
        } else if login_window && op == "poll_audio" {
            // 登录窗口明确没有音频，返回空队列，避免媒体轮询持续报错。
            Ok(Reply {
                value: Value::Null,
                bytes: Vec::new(),
            })
        } else if login_window
            && !matches!(
                op,
                "displays"
                    | "subscribe"
                    | "subscribe_v2"
                    | "video_codecs_v2"
                    | "video_policy_v1"
                    | "unsubscribe"
                    | "unsubscribe_conn"
                    | "replay_keyframe"
                    | "replay_cursor"
                    | "ack_video"
                    | "ack_video_strict"
                    | "ack_video_v2"
                    | "video_is_fetched"
                    | "discard_video"
                    | "refresh_video"
                    | "poll"
                    | "poll_v2"
                    | "poll_v3"
                    | "poll_cursor"
                    | "input.create"
                    | "input.mouse"
                    | "input.key"
                    | "input.release"
                    | "input.drop"
            )
            && !(op == "endpoint" && args["value"]["action"] == "capabilities")
        {
            Err(ApiError::new(
                403,
                codes::FORBIDDEN,
                "unavailable at the login window",
            ))
        } else if binary && op == "clipboard.write" {
            super::clipboard_packet_native(&bytes).map(|_| Reply { value: Value::Null, bytes: Vec::new() })
        } else if binary {
            file_cursor(&args)
                .and_then(|(conn, transfer, offset)| {
                    super::rpc::write_file_block_native(conn, transfer, offset, &bytes)
                })
                .map(|()| Reply {
                    value: Value::Null,
                    bytes: Vec::new(),
                })
        } else {
            dispatch(&engine, op, args, &mut inputs, &mut next_input)
        };
        match response {
            Ok(reply) if reply.bytes.is_empty() => write_frame(
                file,
                &json!({"v":1,"id":id,"json":true}),
                &serde_json::to_vec(&reply.value).map_err(|_| invalid("IPC value"))?,
            )?,
            Ok(reply) => write_frame(
                file,
                &json!({"v":1,"id":id,"value":reply.value}),
                &reply.bytes,
            )?,
            Err(error) => write_frame(
                file,
                &json!({"v":1,"id":id,"error":true}),
                &serde_json::to_vec(&json!({"status":error.status,"message":error.message}))
                    .map_err(|_| invalid("IPC error"))?,
            )?,
        }
    })();
    for input in inputs.values_mut() {
        input.release_all();
    }
    let _ = engine.unsubscribe();
    result
}
fn dispatch(
    engine: &EngineBackend,
    op: &str,
    args: Value,
    inputs: &mut HashMap<u64, Box<dyn InputSink>>,
    next_input: &mut u64,
) -> Result<Reply, ApiError> {
    let conn = i32::try_from(args["conn"].as_i64().unwrap_or(0)).map_err(|_| engine_error())?;
    let mut value = Value::Null;
    let mut bytes = Vec::new();
    match op {
        "clipboard.read" => {
            let input = crate::http::clipboard_to_binary(None)?;
            bytes = super::clipboard_packet_native(&input)?;
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        "file.read" => {
            let (conn, transfer, offset) = file_cursor(&args)?;
            let (data, done) = super::rpc::read_file_block_native(conn, transfer, offset)?;
            bytes = data;
            value = json!({"done":done});
        }
        "displays" => {
            value = serde_json::to_value(engine.displays()?).map_err(|_| engine_error())?
        }
        "capabilities" => {
            value = super::video_poll::capability_value(engine.capabilities())
        }
        "subscribe" | "subscribe_v2" => {
            let display = u32_arg(&args,"display")?;
            let settings = crate::desk::encode::EncoderSettings {
                fps: u32_arg(&args,"fps")?,
                bitrate_bps: u32_arg(&args,"bitrate")?,
                ..Default::default()
            };
            if op == "subscribe_v2" { engine.subscribe_v2(display,conn,settings,video_decoding(&args)?)?; }
            else { engine.subscribe(display,conn,settings)?; }
        }
        "video_policy_v1" => {
            engine.video_reference_policy(super::video_policy::parse(&args)?)?;
            value = json!({});
        }
        "video_codecs_v2" => engine.video_codecs_v2(conn,video_decoding(&args)?)?,
        "unsubscribe" => engine.unsubscribe()?,
        "unsubscribe_conn" => engine.unsubscribe_conn(conn)?,
        "replay_keyframe" => engine.replay_keyframe(conn)?,
        "replay_cursor" => engine.replay_cursor(conn)?,
        "ack_video" => engine.ack_video(conn, args["pts"].as_i64().ok_or_else(engine_error)?)?,
        "ack_video_strict" => engine.ack_video_strict(conn, args["pts"].as_i64().ok_or_else(engine_error)?)?,
        "ack_video_v2" => { value=json!(engine.ack_video_v2(conn,args["pts"].as_i64().ok_or_else(engine_error)?)?); }
        "video_is_fetched" => {
            value = json!(engine.video_is_fetched(conn, args["pts"].as_i64().ok_or_else(engine_error)?)?);
        }
        "discard_video" => {
            let values = args["pts"].as_array().filter(|v| !v.is_empty() && v.len() <= 16)
                .ok_or_else(engine_error)?;
            let pts: Vec<i64> = values.iter().map(|v| v.as_i64().ok_or_else(engine_error))
                .collect::<Result<_, _>>()?;
            engine.discard_video(conn, &pts)?;
        }
        "refresh_video" => engine.refresh_video(conn)?,
        "poll" => {
            // 共享IPC还服务输入、剪贴板和解码ACK，不能在锁内等待下一帧。
            if let Some((frame, key, pts)) = engine.poll(conn, Duration::ZERO)? {
                bytes = frame;
                value = json!({"present":true,"key":key,"pts":pts});
            }
        }
        "poll_v2" => {
            if let Some(packet) = engine.poll_encoded_native_v2(conn, Duration::ZERO)? {
                bytes = packet.data;
                value = json!({"present":true,"key":packet.key,"pts":packet.pts,"codec":packet.codec as u32});
            } else { value = json!({"present":false}); }
        }
        "poll_v3" => {
            let conn=poll_v3_conn(&args)?;
            return Ok(super::video_poll::encode(engine.poll_encoded_native_v3(conn,Duration::ZERO)?));
        }
        "poll_cursor" => {
            if let Some((cursor, shape)) = engine.poll_cursor(conn)? {
                bytes = cursor;
                value = json!({"present":true,"shape":shape});
            }
        }
        "poll_audio" => {
            if let Some(audio) = engine.poll_audio(conn, args["replay"] == true)? {
                bytes = audio;
                value = json!({"present":true});
            }
        }
        "input.create" => {
            if inputs.len() >= 64 {
                return Err(ApiError::new(
                    429,
                    codes::CAPACITY_EXCEEDED,
                    "desktop input limit",
                ));
            }
            let id = *next_input;
            *next_input += 1;
            inputs.insert(id, engine.create_input()?);
            value = json!(id);
        }
        "input.mouse" | "input.key" | "input.release" | "input.drop" => {
            let id = args["id"].as_u64().ok_or_else(engine_error)?;
            let input = inputs.get_mut(&id).ok_or_else(engine_error)?;
            if op == "input.mouse" {
                input.mouse(
                    serde_json::from_value(args["event"].clone()).map_err(|_| engine_error())?,
                )?;
            }
            if op == "input.key" {
                input.key(
                    serde_json::from_value(args["event"].clone()).map_err(|_| engine_error())?,
                )?;
            }
            if op == "input.release" || op == "input.drop" {
                input.release_all();
            }
            if op == "input.drop" {
                inputs.remove(&id);
            }
        }
        "endpoint" => {
            let action = args["value"]["action"].as_str().ok_or_else(engine_error)?;
            if action != "capabilities"
                && !action.starts_with("clipboard.")
                && !action.starts_with("privacy.")
                && !(cfg!(any(target_os = "linux", target_os = "macos"))
                    && action.starts_with("files."))
            {
                return Err(ApiError::new(
                    403,
                    codes::FORBIDDEN,
                    "operation belongs to service parent",
                ));
            }
            #[cfg(windows)]
            if matches!(action, "clipboard.read" | "clipboard.write") {
                crate::windows_worker::require_clipboard_desktop()?;
            }
            value = engine.endpoint(conn, &args["value"])?;
        }
        _ => {
            return Err(ApiError::new(
                400,
                codes::INVALID_REQUEST,
                "unknown desktop IPC operation",
            ))
        }
    }
    Ok(Reply { value, bytes })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn v3_poll_args_require_one_positive_bounded_connection() {
        assert_eq!(poll_v3_conn(&json!({"conn":1})).unwrap(),1);
        for value in [json!({}),json!({"conn":0}),json!({"conn":-1}),json!({"conn":true}),
            json!({"conn":2147483648u64}),json!({"conn":1,"extra":0}),Value::Null] {
            assert!(poll_v3_conn(&value).is_err());
        }
    }

    #[test]
    fn video_capabilities_reject_missing_unknown_and_overflow_values() {
        for mask in 1..=7 {
            assert!(video_decoding(&json!({"mask":mask,"preferred":0})).is_ok());
            for (preferred,bit) in [(1,1),(2,2),(3,4)] {
                assert_eq!(video_decoding(&json!({"mask":mask,"preferred":preferred})).is_ok(),mask & bit != 0);
            }
        }
        for args in [json!({}),json!({"mask":1}),json!({"mask":0,"preferred":0}),
            json!({"mask":8,"preferred":0}),json!({"mask":7,"preferred":4}),
            json!({"mask":"7","preferred":0}),json!({"mask":7,"preferred":null}),
            json!({"mask":4294967297_u64,"preferred":1}),json!({"mask":1,"preferred":4294967297_u64})] {
            assert!(video_decoding(&args).is_err());
        }
        assert!(u32_arg(&json!({"display":4294967296_u64}),"display").is_err());
    }

    #[test]
    fn malformed_discard_batches_are_rejected_before_sdk_dispatch() {
        let engine = EngineBackend;
        for pts in [json!([]), json!([1,1]), json!([2,1]), json!([-1]),
            json!([1.5]), json!(["1"]), json!(vec![1;17])] {
            let mut inputs = HashMap::new();
            let mut next = 1;
            assert!(dispatch(&engine,"discard_video",json!({"conn":-1,"pts":pts}),
                &mut inputs,&mut next).is_err());
        }
    }
    use std::sync::{Arc, Mutex};
    #[test]
    fn file_cursor_rejects_missing_extra_overflow_and_non_integral_fields() {
        assert_eq!(
            file_cursor(&json!({"conn":1,"transfer_id":2,"offset":1 << 30})).unwrap(),
            (1, 2, 1 << 30)
        );
        for value in [
            json!({"conn":0,"transfer_id":2,"offset":0}),
            json!({"conn":1,"transfer_id":-2,"offset":0}),
            json!({"conn":2147483648_u64,"transfer_id":2,"offset":0}),
            json!({"conn":1,"transfer_id":2,"offset":(1_u64 << 30)+1}),
            json!({"conn":1,"transfer_id":2,"offset":0.5}),
            json!({"conn":1,"transfer_id":2}),
            json!({"conn":1,"transfer_id":2,"offset":0,"path":"/etc/passwd"}),
        ] {
            assert_eq!(file_cursor(&value).unwrap_err().status, 400);
        }
    }
    struct ObservedInput(Arc<Mutex<Vec<&'static str>>>);
    impl InputSink for ObservedInput {
        fn mouse(&mut self, _: crate::desk::input::MouseInput) -> Result<(), ApiError> {
            self.0.lock().unwrap().push("mouse");
            Ok(())
        }
        fn key(&mut self, _: crate::desk::input::KeyInput) -> Result<(), ApiError> {
            self.0.lock().unwrap().push("key");
            Ok(())
        }
        fn release_all(&mut self) {
            self.0.lock().unwrap().push("release");
        }
    }
    #[test]
    fn input_release_preserves_handle_and_drop_returns_capacity() {
        let engine = EngineBackend;
        let events = Arc::new(Mutex::new(Vec::new()));
        let mut inputs: HashMap<u64, Box<dyn InputSink>> = HashMap::new();
        inputs.insert(1, Box::new(ObservedInput(events.clone())));
        let mut next = 2;
        dispatch(
            &engine,
            "input.release",
            json!({"id":1}),
            &mut inputs,
            &mut next,
        )
        .unwrap();
        dispatch(
            &engine,
            "input.key",
            json!({"id":1,"event":{"Text":"after release"}}),
            &mut inputs,
            &mut next,
        )
        .unwrap();
        dispatch(
            &engine,
            "input.mouse",
            json!({"id":1,"event":{"Move":{"x":0,"y":0}}}),
            &mut inputs,
            &mut next,
        )
        .unwrap();
        dispatch(
            &engine,
            "input.drop",
            json!({"id":1}),
            &mut inputs,
            &mut next,
        )
        .unwrap();
        assert_eq!(
            *events.lock().unwrap(),
            vec!["release", "key", "mouse", "release"]
        );
        assert!(inputs.is_empty());
        assert!(dispatch(
            &engine,
            "input.key",
            json!({"id":1,"event":{"Text":"closed"}}),
            &mut inputs,
            &mut next
        )
        .is_err());
        // 超过一代64句柄额度的反复建立/释放/销毁，验证普通会话关闭不会累积耗尽额度。
        for _ in 0..128 {
            let id = dispatch(&engine, "input.create", json!({}), &mut inputs, &mut next)
                .unwrap()
                .value;
            dispatch(
                &engine,
                "input.release",
                json!({"id":id}),
                &mut inputs,
                &mut next,
            )
            .unwrap();
            dispatch(
                &engine,
                "input.drop",
                json!({"id":id}),
                &mut inputs,
                &mut next,
            )
            .unwrap();
        }
        assert!(inputs.is_empty());
    }
    #[test]
    fn codec_preserves_full_endpoint_payload_and_rejects_untrusted_lengths() {
        let payload = vec![0x5a; 24 << 20];
        let mut cursor = io::Cursor::new(Vec::new());
        write_frame(&mut cursor, &json!({"v":1,"id":7}), &payload).unwrap();
        cursor.set_position(0);
        let (metadata, actual) = read_frame(&mut cursor).unwrap();
        assert_eq!(metadata["id"], 7);
        assert_eq!(actual, payload);
        let mut malformed = Vec::new();
        malformed.extend_from_slice(&2u32.to_le_bytes());
        malformed.extend_from_slice(&((24u32 << 20) + 1).to_le_bytes());
        assert_eq!(
            read_frame(&mut io::Cursor::new(malformed))
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        let mut malformed = Vec::new();
        malformed.extend_from_slice(&4097u32.to_le_bytes());
        malformed.extend_from_slice(&0u32.to_le_bytes());
        assert_eq!(
            read_frame(&mut io::Cursor::new(malformed))
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
    }
}
