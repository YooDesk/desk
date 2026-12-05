
## 2026-12-05 Native file data mode

Aligned binary file I/O with the already-selected execution mode, matching the monorepo correction. Local desktop mode uses its existing native file jobs; Unix service mode continues to use worker IPC and retains fail-closed generation/identity checks. Added a mode-dispatch regression covering both directions and proving operation errors never change execution mode. No wire fields, plugin ABI, authentication authority or worker replacement policy changed.

Validated release builds on Windows x64 and Ubuntu 18.04/glibc 2.27, then exercised the compiled artifacts on the user's local VMware Windows and Ubuntu machines. The monorepo remains self-contained; this split repository retains its independent common submodule design.

## 2026-12-01 Shared SDK QoS regression

Added a local test in desk-engine/src/video_bridge.rs against the pinned SDK's private controller instance, covering shared slowdown, resistance to a fast viewer masking a slow one, and FPS recovery after the slow viewer leaves. This reuses the original QoS rather than copying its rules or adding an algorithm/platform path. The SDK production source and ABI are unchanged. The test respects the existing startup/bitrate cooldown and is not physical multi-viewer acceptance; details and evidence hashes are in PROGRESS and the weak-network handoff.

## 2026-11-12 Android and account devices

Migrated upstream `c0975f27b05dc33dd303742cea519f390552fb4c` from the read-only `E:/YooDesk` checkout.
Android capture, input, consent deadlines and frame ownership live in this plugin. The Android build disables the desktop engine feature, exports the existing plugin ABI plus the Android capture C bridge, and builds pinned RustDesk scrap in an ignored checkout. Browser connection deadlines allow local capture consent.

## 2026-11-20 Viewer carrier resume and binary Desk files

Read-only migration source: `E:/YooDesk`, commit `bdd69273495ec7cfe9b6b2750416959c7777ec39`.

Migrated binary streaming upload/download, file block engine RPC, five-session default and plugin-owned browser assets. The browser enables streaming explicitly. Host authentication callbacks and the versioned plugin ABI remain authoritative.

2026-11-25 shared transport sync: bounded browser receive/resumable windows and current API descriptions synchronized; bundled shared SFTP source aligned. Desk business streaming unchanged. 42 browser tests passed, including real JS/Rust resume replay. No release.
## 2026-11-27 共享采集及文件接纳

文件 I/O 保留 8 个执行槽，增加 32 个异步等待名额，取消等待不启动操作。`scripts/frame_wait.rs` 由构建适配器复制到隔离 RustDesk 工作树使用，同一实现也由引擎单元测试验证；嵌入共享源最多等待真实解码确认 250 ms，独立模式仍为 3 秒，每路缓存上限与隐私检查保留。构建增加对旧原生引擎的拒绝检查；可选择的 QoS 诊断仅输出帧率、时间及延迟，不输出身份或协议内容。
# Hardware-first video adapter (2026-11-27)

The pinned RustDesk `flutter-build.yml` uses the manifest's static vcpkg triplets
and enables `vram` for supported Windows builds. The embedded engine now follows
that selection, probes hardware through RustDesk, and appends software encoders
instead of replacing the probe result. `scripts/patch_video_pipeline.py` applies
the H.264-preserving failure policy and the 144 FPS QoS ceiling only in the
ignored engine worktree. `scripts/patch_hwcodec.py` supplies the pinned codec's
missing encoder-owned GPU-frame repeat adapter and MediaSDK loader compilation.

macOS's isolated FFmpeg port adds libx264 fallback; Android uses a versioned
encoded-frame bridge from a MediaProjection/MediaCodec Surface, preserving the
consent epoch when falling back to raw capture and OpenH264. The host must raise
its matching configuration validation ceiling to 144 FPS.

Native caches use a new generation and a port ABI revision. Archive checks reject
missing native encoders. Windows desktop acceptance and GitHub builds must be
recorded separately from the passing policy/unit regressions; a cap of 144 does
not itself establish 144 FPS throughput.


## Bounded Windows high-FPS pipeline

The Windows NVENC adapter pipelines one frame above 60 FPS without B pictures
or decoder reordering. Three separately allocated NV12 surfaces are retained
by the encoder; FFmpeg's input-reference count prevents reuse while an input
is still pending. CPU submission/output-wait timings no longer represent the
complete latency of an individual GPU encode.

Accepted input without a packet does not produce a video message or decode
acknowledgment. Bounded warm-up and static repeats preserve first and final
images; persistent no-output falls back instead of warming up forever. Static
repeats copy encoder-owned NV12, never a released DXGI pointer. Tests exercise
actual FFmpeg frame-reference ownership, exhaustion, release and partial cleanup.

Capture and SDK receive threads use scoped Windows MMCSS Capture tasks. The
capture frame controller reuses its Tokio runtime. A valid first DXGI snapshot
can seed a static session; fractional acquisition timeouts round up. The native
refresh clock is used only below the requested frame-rate cap. The business
broadcast capacity matches the native 18-frame window (Tokio rounds its storage
to 32 slots), while lagging readers still trigger bounded recovery.

Local validation uses the exact pinned CI dependency SDK. Final Windows
acceptance must also use a plugin artifact matching its successful CI commit;
local diagnostic builds are explicitly labeled separately.
# 2026-11-30 显式角色RTC入口

frontend transport/rtc.js接入可选carrierLane与新增carrier-lane-bootstrap.js，基于现有信令适配与绑定契约；默认连接不变，新路径尚未被业务入口启用。前端完整测试结果与未完成产品接入见PROGRESS.md及弱网交接文档；无发布、部署或协议历史资产改写。

# 2026-11-30 三角色浏览器组

新增carrier-lane-session模块、MediaPeerV2能力等待及rtc媒体角色入口，preferred仅在显式prepare.carrierLanes时选择新组。browser_static文件入口设置本地fetch init路由提示，不增加wire字段。默认产品仍未协商／启用该组，未发布；测试边界及剩余Gateway/真实业务接入见PROGRESS.md和弱网交接。

# 2026-11-30 显式版本化能力等待

浏览器信令协议选择和能力等待对齐Global Gateway，原v2路径及schema保持不变。实验URL选项仅请求版本，三连接取用实际Native确认feature。getTransportState新增可选三角色选路供验收脚本核查；未发布，真实运行与Node/Edge仍待验收。

# 2026-11-30 角色组启动期限与实际联通

修复carrier-lane-session将建立期signal误用于长期会话；新模式固定分类诊断帮助定位真实入口及协议门禁。实际三PC联通已验证，原10%丢包600秒仍失败，不能宣称弱网修复完成；无部署发布，具体证据与范围见PROGRESS.md和交接。

# 2026-11-30 代理数字关联与单次长测

隔离browser_udp_fixture统计新增本地fixturePeer，帮助对应三个角色；不改变丢包、路由、授权或数据内容。记录一次原600秒10%检查通过，同时保留前轮失败及5次stalled卡顿限制，详细范围见PROGRESS.md和交接。

# 2026-11-30 文件角色实际流量及未完门槛

记录三PC文件业务检查和卡顿时序证据，无Desk插件wire／ABI变更。文件通过与新Native媒体路径候选分开记账；物理窗口及TURN资源准入仍待处理，不降低原门槛。详见PROGRESS.md和交接，未发布部署。
# 2026-11-30 协商偏好与TURN资源绑定

浏览器negotiateSession新增可选版本化header，默认无header，body／grant形状不变；Viewer从已授权协商偏好进入三角色。七仓TURN admission契约表对齐，实际Edge目标8／64MiB通过范围和缺失门槛见PROGRESS.md及交接，无插件C ABI变更或发布部署。


## 2026-12-02: Desk business selection and outer carrier approval

Shared SDK now receives the current pathname separately from productID. The lane wrapper opts out of legacy inner initial mixed probing; existing authoritative outer selection owns fresh TURN/WSS approval. No wire format, grant, quota, timeout or legacy resume default changed. Actual bounded recovery tests and unsupported whole-group rotation are recorded in PROGRESS.

## 2026-12-02: WSS-first switchable carriers

Added immediate media-generation publication, decoded-picture promotion fences, scoped one-use recovery ticket preparation, and subscription-generation cleanup fences. The server waits at most 500ms for actual old exclusive/SDK ownership release and immediately interrupts on revocation. Engine library tests: 214 passed, 10 existing conditional ignored; actual host DLL proxy regression passed.

Reuses YCR1 ACK/replay/deduplication and yamux; no replacement reliability algorithm. The optional carrier-lanes.switch.v1 requires base and resume capabilities. Historical v1 protocol assets remain unchanged. New schemas/vectors and the switch-specific RPC wrapper are separate files. See protocol/carrier-lanes-switch-v1.md for authorization, bounded lifecycle and API details. Current validation and environment limits are recorded in PROGRESS.md.
