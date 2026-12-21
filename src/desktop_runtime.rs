use crate::{business::BusinessHub, config::Config, json::ApiError, plugin_runtime::error};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::watch;

pub(crate) fn accepts_policy(config: &Config) -> bool {
    cfg!(feature = "desk-engine") || config.video_reference_policy_v1 == 0
}

pub(crate) fn business(config: &Config, service: bool) -> BusinessHub {
    #[cfg(feature = "desk-engine")]
    if service {
        crate::desk::engine::rpc::set_transport(None);
    }
    #[cfg(not(feature = "desk-engine"))]
    let _ = service;
    #[cfg(any(feature = "desk-engine", target_os = "android"))]
    return BusinessHub::with_config(crate::desk::default_backend(), config);
    #[cfg(not(any(feature = "desk-engine", target_os = "android")))]
    {
        let _ = config;
        BusinessHub::new(crate::desk::default_backend())
    }
}

pub(crate) fn supervise(
    service: bool,
    business: Arc<BusinessHub>,
    shutdown: watch::Receiver<bool>,
    events: watch::Receiver<u32>,
) -> Option<tokio::task::JoinHandle<()>> {
    #[cfg(all(feature = "desk-engine", target_os = "linux"))]
    use crate::linux_worker_host::supervise;
    #[cfg(all(feature = "desk-engine", windows))]
    use crate::windows_worker_host::supervise;
    #[cfg(all(feature = "desk-engine", any(windows, target_os = "linux")))]
    return service.then(|| tokio::spawn(supervise(business, shutdown, events)));
    #[cfg(all(feature = "desk-engine", target_os = "macos"))]
    {
        let _ = events;
        return service
            .then(|| tokio::spawn(crate::macos_worker_host::supervise(business, shutdown)));
    }
    #[cfg(not(all(
        feature = "desk-engine",
        any(windows, target_os = "linux", target_os = "macos")
    )))]
    {
        let _ = (service, business, shutdown, events);
        None
    }
}

pub(crate) fn close_all(business: &BusinessHub) {
    business.remote.close_all();
    #[cfg(any(feature = "desk-engine", target_os = "android"))]
    business.desk.close_all("server_shutdown");
}

pub(crate) fn command(
    business: &BusinessHub,
    sessions: &watch::Sender<u32>,
    request: Value,
) -> Result<Value, ApiError> {
    let id = request["id"].as_u64().unwrap_or(0);

    match request["op"].as_str() {
        #[cfg(any(feature = "desk-engine", target_os = "android"))]
        Some("desk.file-approval.v1") => return Ok(json!(true)),
        #[cfg(any(feature = "desk-engine", target_os = "android"))]
        Some("desk.audit.v2") => {
            let filter = request["filter"].as_str().filter(|value| matches!(*value, "all" | "lifecycle" | "end"))
                .ok_or_else(|| error("invalid audit filter"))?;
            return Ok(business.desk.audit.take_next(request["ack"].as_str(), filter));
        }
        #[cfg(any(feature = "desk-engine", target_os = "android"))]
        Some("desk.policy.v1") => {
            let seconds = request["idle_seconds"].as_u64().ok_or_else(|| error("invalid idle policy"))?;
            let fps = u32::try_from(request["fps"].as_u64().unwrap_or(u64::MAX)).map_err(|_| error("invalid frame rate"))?;
            let bitrate = u32::try_from(request["bitrate_kbps"].as_u64().unwrap_or(u64::MAX)).map_err(|_| error("invalid bitrate"))?;
            business.desk.set_managed_policy(seconds, fps, bitrate)?;
            return Ok(json!({"idle_seconds":seconds, "fps":fps, "bitrate_kbps":bitrate}));
        }
        Some("close.owner") => {
            business.remote.close_owner(id);
            #[cfg(any(feature = "desk-engine", target_os = "android"))]
            business
                .desk
                .close_all_for(id, request["reason"].as_str().unwrap_or("access_revoked"));
        }
        Some("close.all") => close_all(business),
        Some("access.renew") => {
            #[cfg(any(feature = "desk-engine", target_os = "android"))]
            {
                let expires: std::time::SystemTime =
                    serde_json::from_value(request["expires"].clone())
                        .map_err(|_| error("invalid access deadline"))?;
                business.desk.update_access_expiry_for(
                    id,
                    expires,
                    request["revision"].as_u64().unwrap_or(0),
                );
            }
        }
        Some("session.event") => {
            sessions.send_replace(u32::try_from(id).map_err(|_| error("invalid session event"))?);
        }
        Some("ready") => {
            #[cfg(any(feature = "desk-engine", target_os = "android"))]
            return Ok(json!(business.desk.backend().accepts_capture_request()));
            #[cfg(not(any(feature = "desk-engine", target_os = "android")))]
            return Ok(json!(true));
        }
        #[cfg(feature = "desk-engine")]
        Some("chat.rooms") => return Ok(business.desk.chat_rooms()),
        #[cfg(feature = "desk-engine")]
        Some("chat.reply") => {
            let conversation = request["conversation"]
                .as_str()
                .ok_or_else(|| error("invalid conversation"))?;
            let id: uuid::Uuid = serde_json::from_value(request["id"].clone())
                .map_err(|_| error("invalid message id"))?;
            let text = request["text"]
                .as_str()
                .ok_or_else(|| error("invalid message"))?;
            return business.desk.chat_reply(conversation, id, text);
        }
        _ => return Err(error("unsupported plugin operation")),
    }

    Ok(Value::Null)
}

pub(crate) fn worker(args: Vec<String>) -> Result<Value, ApiError> {
    #[cfg(feature = "desk-engine")]
    {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let mode = args.first().map(String::as_str).unwrap_or("");
        #[cfg(target_os = "linux")]
        match mode {
            "--x11-capture-probe" => return Ok(json!(crate::linux_x11_probe::run())),
            "--user-input-service" => {
                return Ok(json!(crate::desk::engine::run_user_input_service()))
            }
            "--wayland-display-probe" => {
                return Ok(json!(crate::desk::engine::run_wayland_display_probe()))
            }
            _ => {}
        }
        // 独立探测进程只查询录屏权限；宿主用退出码选择是否重开 worker。
        #[cfg(target_os = "macos")]
        if mode == "--macos-check-screen-access" {
            return Ok(json!(i32::from(
                crate::unix_worker::macos_screen_available()
            )));
        }
        // LoginWindow LaunchAgent 由系统直接启动，不带 --pipe/--parent-pid；
        // 它自行等待 root 服务写入交接文件。
        #[cfg(target_os = "macos")]
        if mode == "--macos-loginwindow-agent" {
            return crate::macos_worker_host::run_loginwindow_agent()
                .map(|()| json!(0))
                .map_err(|_| error("desk worker failed"));
        }
        let flag = |name: &str| {
            args.windows(2)
                .find(|pair| pair[0] == name)
                .map(|pair| pair[1].as_str())
                .ok_or_else(|| error("missing desk worker argument"))
        };
        let pipe = flag("--pipe")?;
        let parent = flag("--parent-pid")?
            .parse::<u32>()
            .map_err(|_| error("invalid worker parent"))?;
        #[cfg(windows)]
        let result = crate::windows_worker::run_worker(pipe, parent);
        #[cfg(target_os = "macos")]
        let result = crate::macos_worker_host::run_worker(pipe, parent);
        #[cfg(target_os = "linux")]
        let result = if mode == "--privileged-worker" {
            crate::unix_worker::run_privileged_worker(pipe, parent)
        } else {
            crate::unix_worker::run_worker(pipe, parent)
        };
        result.map_err(|_| error("desk worker failed"))?;
        return Ok(json!(0));
    }
    #[cfg(not(feature = "desk-engine"))]
    {
        let _ = args;
        Err(error("this plugin has no desktop worker"))
    }
}

#[cfg(test)]
pub(crate) fn check_routes(address: std::net::SocketAddr) {
    use std::{
        io::{Read, Write},
        time::Duration,
    };
    let product = env!("PRODUCT_ID");
    let token = "a".repeat(64);
    for (method, suffix) in [
        ("POST", ""),
        ("DELETE", "invalid/"),
        ("POST", "invalid/stream-tickets/"),
        ("POST", "invalid/input/"),
        ("POST", "invalid/endpoint/"),
    ] {
        for (header, status, expected_id) in [
            ("", 400, "missing"),
            ("X-Request-ID: check\r\n", 401, "check"),
        ] {
            let mut socket =
                std::net::TcpStream::connect_timeout(&address, Duration::from_secs(10)).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            write!(
                socket,
                "{method} /{product}/webclient/desk/api/v2/sessions/{suffix} HTTP/1.1\r\n\
                    Host: localhost\r\nX-{product}-Plugin-Token: {token}\r\n{header}\
                    Authorization: Bearer denied\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            let mut reply = String::new();
            socket.read_to_string(&mut reply).unwrap();
            assert!(
                reply.starts_with(&format!("HTTP/1.1 {status} ")),
                "{method} {suffix}: {reply}"
            );
            let (_, body) = reply.split_once("\r\n\r\n").unwrap();
            assert_eq!(
                serde_json::from_str::<Value>(body).unwrap()["request_id"],
                expected_id
            );
        }
    }
}
