//! WebService：独立的局域网业务进程与 desk 被控端接入。
//!
//! 设计入口见 `docs/design/04-webservice.md` 与 `docs/design/10-revision-v2.md`。
//! 本 crate 不验证 Gateway JWT、不连接云端账号库，没有 Gateway/Connector 也能独立提供本机服务。

#![warn(missing_docs)]

#[path = "../frontend/rust/backend/access.rs"]
pub mod access;
pub mod business;
#[path = "../frontend/rust/backend/config.rs"]
pub mod config;
#[path = "../frontend/rust/backend/connections.rs"]
pub mod connections;
pub mod desk;
pub mod http;
#[path = "../frontend/rust/backend/json.rs"]
pub mod json;
#[path = "../frontend/rust/product_env.rs"]
mod product_env;
pub mod proto;
#[path = "../frontend/rust/backend/timefmt.rs"]
pub mod timefmt;
#[path = "../frontend/rust/backend/tls_policy.rs"]
pub mod tls_policy;
#[cfg(all(any(target_os = "linux", target_os = "macos"), feature = "desk-engine"))]
pub mod unix_worker;
#[cfg(all(windows, feature = "desk-engine"))]
pub mod windows_worker;

#[allow(dead_code)]
#[path = "../frontend/protocol/rust/backend_context.rs"]
mod backend_context;

#[cfg(target_os = "linux")]
#[path = "../frontend/rust/backend/linux_uinput_access.rs"]
mod linux_uinput_access;
#[cfg(all(target_os = "linux", feature = "desk-engine"))]
mod linux_worker_host;
#[cfg(target_os = "linux")]
mod linux_x11_probe;
#[cfg(all(target_os = "macos", feature = "desk-engine"))]
mod macos_worker_host;
#[path = "../frontend/rust/plugin_abi.rs"]
mod plugin_abi;
mod desktop_runtime;
const PLUGIN_ID: &std::ffi::CStr = c"desk";
#[path = "../frontend/rust/plugin_runtime.rs"]
mod plugin_runtime;
#[path = "../frontend/rust/backend/remote_access.rs"]
mod remote_access;
#[cfg(all(windows, feature = "desk-engine"))]
mod windows_worker_host;

#[path = "../frontend/protocol/rust/clipboard_wire.rs"]
mod clipboard_wire;

#[allow(dead_code)]
#[path = "../frontend/protocol/rust/media_lane.rs"]
mod media_wire;
#[path = "../frontend/protocol/rust/media_dependency_v2.rs"]
pub mod media_wire_v2;
