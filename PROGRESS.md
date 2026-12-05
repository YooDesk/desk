# 2026-12-05 Local Windows/Linux verification and file-mode correction

The ordinary-user in-process desktop mode created file jobs locally, but Unix binary reads/writes incorrectly required a service worker. Fixed explicit mode dispatch in `src/desk/engine/rpc.rs` to keep file data with the same local engine in ordinary-user mode. Enabled proxy mode still requires the verified worker; worker failure, missing transport and generation replacement never fall back to native service-process file I/O.

Linux x64 release compilation and 215 library tests passed (11 existing ignores preserved); the dedicated binary-worker replacement regression also passed. Real browser acceptance against the compiled plugin host on the local Linux VM decoded the owned X11 desktop, observed native cursor movement, round-tripped clipboard data and verified all 65,549 file bytes by SHA-256. Windows x64 release compilation and real Windows VM native browser checks passed. See the monorepo's `docs/verification/local-validation-20261205.md` for the complete two-layout acceptance scope and retained failed attempts. No installed services or user credentials were replaced.

# 2026-12-01 Shared QoS departure regression

Added one regression using a private instance of the actual pinned SDK QoS controller: two healthy viewers retain the configured 144 FPS target; persistent delay from one viewer reduces shared bitrate/FPS; good replies from the other viewer do not hide that congestion; removing the slow viewer restores the remaining viewer's FPS target. No production QoS algorithm, capture service, ABI or experiment binary changed. This is controller-state evidence, not rendered FPS, complete bitrate recovery or resource cleanup acceptance.

The first test omitted the SDK's existing bitrate-adjustment cooldown and failed before congestion adaptation. The corrected test honors that cooldown and passes (one passed, 91 filtered); the original failure log is preserved. Source, SDK, lock and test EXE hashes are recorded in artifacts/shared-qos-departure-20261201-summary.json. Existing upstream build/PDB warnings remain; no complete SDK regression or warning-free build claim. No networking/capture program was started.

# 2026-11-12 macOS build follow-up

Run `43131536269` compiled the macOS arm64 engine successfully, but its build
driver failed to recognize the colored `native-static-libs` note from rustc.
The driver now accepts both plain and ANSI-colored notes and disables Cargo
color for the captured invocation. Two focused parser regressions pass locally.
The macOS thread adapter also borrows its owned socket path when invoking the
Unix worker, matching the worker's `&str` interface.

Existing Linux toolchain and published SDK reuse scripts and locks are unchanged.
The LoongArch job in that run restored both tool/native compilation caches and
completed successfully. Other platforms and the repaired macOS flow still need
the subsequent complete workflow result; no desktop runtime claim is made here.

## Android/device migration validation (2026-11-12)

Upstream c0975f2 migrated with standalone repository adapters. Local validation and actual GitHub run/release results are tracked in `E:/YooDeskGroup/.ci-tmp/android-build-state.json` and the final acceptance report.

Local Windows no-default-features Cargo library suite: 100 passed, including actual Android frame delivery, H.264 decode, input queue and consent lifecycle. Desk browser connection lifecycle suite: 11 passed.

## 2026-11-12 final Android/device migration acceptance

Migrated upstream `c0975f27b05dc33dd303742cea519f390552fb4c` with the standalone repository boundaries preserved.
- build-android.yml: success; release `android-v0.1.0-ci.2`; run https://github.com/YooDesk/desk/actions/runs/43189034948; tested commit `66e429c7160867ad35fe338f028d5a9bb98e0296`.
- build.yml: success; release `v0.1.0-ci.134`; run https://github.com/YooDesk/desk/actions/runs/43190276794; tested commit `66e429c7160867ad35fe338f028d5a9bb98e0296`.
Android builds use ARM64, API 24 and NDK 26.1.10909125 with 16 KiB ELF load alignment. Actual Android-device acceptance remains pending.
Original repository visibility and workflow activation were restored after the build. Documentation-only acceptance commits do not change the tested executable source.

## 2026-11-20 local migration validation

Independent release builds and the real five-route concurrent Windows Desk pressure test passed. Each route completed 500 MiB in each direction and 100 small-file round trips with zero decode/chunk errors. The four Gateway routes covered every directed WSS/STUN/TURN switch and in-flight RTC recovery. Native Host media reconnect restored decoding in 1,241 ms. Details: `E:/YooDeskGroup/gateway/docs/acceptance-20261120.md`.


## 2026-11-21 invitation startup and connection diagnostics

Desk invitation startup keeps the password form hidden during automatic validation and reveals it on authentication failure. The connection tooltip shows only TCP, UDP, TCP P2P or UDP P2P, sampled from the current selected carrier and ICE pair rather than the initial WebSocket snapshot. Diagnostics retain 180 credential-free events with transport transitions, ICE candidate types/protocols and byte counters, 10-second video/input timing samples and an export action. No invitation, password, grant, network address or input contents are included.

Validation: browser fixtures passed for valid/invalid invitations, password access, direct access, carrier changes and diagnostic export/redaction. A real isolated Global/Edge, Connector, WebService and released native Desk stack decoded video on LAN, WSS, STUN, TURN and automatic WSS-to-WebRTC upgrade; all five channel labels and diagnostic exports passed. These are local transport tests, not proof of cross-network STUN connectivity.


## 2026-11-21 viewer title and toolbar

After connection becomes active, the tab shows controlled hostName(ip), using backend machine metadata. The hidden top toolbar requires a stationary 1-second pointer dwell; movement resets it, leaving cancels it, and keyboard focus/pinning remain immediate. Browser fixtures cover dwell timing, movement and cancellation as well as invitation/authentication and diagnostics.


## 2026-11-21 reload recovery

Connector viewers retain only a server-issued five-minute refresh proof in per-device sessionStorage, never an access password or invitation secret. After refresh the normal device entry creates a fresh page authorization and the proof unlocks its new signed Connector scope. Proofs refresh with access renewal at most every two minutes, are cleared on logout/failed recovery, and expired proofs fall back to authentication. LAN continues to use its HttpOnly access cookie. Gateway SDK source is synchronized with its standalone Desk navigation fix. Real LAN, WSS, STUN, TURN and resume connections each recovered decoded video after two consecutive reloads; password-based remote WSS did too.


## 2026-11-21 automatic low-FPS diagnostics

The existing ten-second viewer performance snapshot is also sent to the authenticated controlled host. It contains only typed numeric timings/counters and carrier kinds, including safe candidate-pair counters; no password, invitation, SDP, addresses or input content. Older hosts returning 404/405 disable these submissions for the page. This supports investigation without manual diagnostic exports. Existing browser fixtures and real resume/reload sampling passed.


## 2026-11-21 MIPS plugin startup correction

WebService dynamic-plugin acceptance exposed startup failure in released MIPS plugins. Vendor the exact libc 0.2.191 archive with Connector's reviewed five MIPS64 architecture-selector corrections (socket options/types, signals, sigaction and pthread mutex ABI). Keep upstream licenses and PATCHES provenance. Remove the old MIPS socket-test exclusions. Add an exported-C-ABI startup regression that binds the actual plugin loopback listener, verifies missing transport token returns HTTP 403, stops the runtime and checks the listener is released. Full platform builds and WebService dynamic integration remain required before replacing released dependencies.

2026-11-25 shared transport sync: bounded browser receive/resumable windows and current API descriptions synchronized; bundled shared SFTP source aligned. Desk business streaming unchanged. 42 browser tests passed, including real JS/Rust resume replay. No release.

QEMU release acceptance (2026-11-25, explicit user decision): cross-compile, inspect target ABI/static or shared-library dependencies, and perform bounded startup/config/plugin-load smoke checks. Do not run full Rust/Go test suites or throughput gates under emulation. Existing native-runner regression policy is unchanged. Full-suite results and physical throughput must be established on native hardware.
## 2026-11-27 真实五路持续负载通过

12 项桌面端点/文件队列检查、2 项共享帧等待检查及真实旧引擎拒绝检查通过。恢复匹配版本原生 SDK 并重建当前引擎和静态 CRT 插件后，真实五路分别持续 1801.46–1860.66 秒，5/5 通过；累计双向核对 311.77 GiB，解码与文件块错误为 0，最大实际帧间隔 798 ms。包含隐私失败优先、缺失确认不伪造及未知确认不计数的负向检查。证据和阶段构建边界见 `../gateway/docs/stress-30m-20261126.md`。
# 2026-11-30 角色RTC业务握手接入

现有connectRTC新增显式carrierLane入口，使用角色SDP/ICE适配和bootstrap bind/bound，匹配bound后才建立原业务mux与grant绑定。旧默认路径保留，未启用产品入口。新增4项握手／现有驱动失败清理测试；前端全套252项，251通过、0失败、1跳过。尚未完成Native调度、三连接业务路由、跨SDK同步和实际弱网验收，详见docs/video-network-handoff.md。

# 2026-11-30 三连接会话与文件业务路由

新增connectLaneSession并接preferred的显式carrierLanes选项；三角色共享原授权，媒体等待实际v2能力hello后就绪，媒体连接不再误走业务grant绑定。Desk实际rawRequest为文件请求添加仅本地bulk路由标记，普通HTTP仍interactive，可靠媒体控制也走interactive。前端258项：257通过、0失败、1跳过。当前为模拟及代码接线证据；Gateway/prepare尚未传递能力，产品默认未启用，真实三连接业务与弱网仍待验收。详见弱网交接头部。

# 2026-11-30 认证能力确认与三Peer验收检查

SignalControl显式新版本接收一次原Native能力确认，preferred-control等待实际feature后启动三连接；Viewer通过carrier_lanes=1请求新版本，未收到真实确认不能启用。Global及预备附着对应Gateway接线完成；Node/Edge及SDK同步未完成。前端260项：259通过、0失败、1跳过。验收脚本新增三角色实际选路和三个RTC创建检查，但未执行新浏览器／弱网运行；原业务验收仍未通过。

# 2026-11-30 真实三连接与原弱网门槛复跑

三连接组解除就绪后的启动signal监听，避免20秒选择期限误关已建立业务。真实Edge／Native／Host三PC无丢包联通、AV1/v2视频刷新／可靠回退及同业务查询通过；bulk尚无大文件负载，非完整验收。原600s10%seed7823严格丢弃复跑在第7查询request5019.5ms失败，同时Host fence9在5011ms超时，最后452帧在该查询期间未增长。完整目标继续未完成。资源最后观察进程0，仅清理证据；默认Native原哈希保留，未部署推送。最终前端259通过1跳过，详见docs/video-network-handoff.md头部。

# 2026-11-30 单轮原600秒10%检查通过，整体未完成

新增代理统计fixturePeer数字用于对应真实浏览器角色，未改传输策略。实际三PC长测600109ms，115次查询200同business、最大2376.8ms；AV1/v2专用视频无回退／解码错误，625实际丢弃回执，Host完成57次fence。仍记录5次stalled gap，且前轮查询和fence超时有效，不能声称稳定修复或整体完成。资源42样本／39warm、最终观察进程0；完整证据和剩余输入／文件／144FPS／平台矩阵见弱网交接头部。无部署推送。

# 2026-11-30 三连接双向64MiB／5%业务检查通过

旧592c候选实际文件负载通过：64MiB双向并发、两次完整读回一致，bulk实际双向各128MiB以上；978查询max1.36秒，视频及同business保留，2清理请求成功且目录文件0。资源最终观察进程0。本轮明确每PC UDP pacing，不宣称共享物理链路／真实输入／144FPS组合通过。

卡顿附近保留栅栏时序已对齐，这些时段的Native日志预算不足，不能给出统一原因。后续Native媒体选路修正的新09eab候选尚未取得这些旧候选通过结论；物理FPS被Shell_SystemDialog覆盖拦下、Edge TURN第三PC无候选，完整目标继续未完成。详见docs/video-network-handoff.md头部，无部署推送。

# 2026-11-30 Edge目标TURN三连接文件业务通过

SDK显式声明carrier-lanes.v1协商偏好，原JSONbody不变；Gateway按已授权模式从现有池扣足六槽而非提高总上限。真实Global入口→Edge目标的8MiB和64MiB TURN并发／完整回读通过；64MiB bulk双向各128MiB以上，549查询max55.4ms，视频及同业务保留，原共享1MiB/s检查通过。16资源样本最终观察进程0，原两份TURN凭据撤销确认落盘；Native整体关闭确认缺失仍待查证。

Desk前端261通过1跳过；当前新候选的600秒10%长测、卡顿、真实输入／144FPS、Edge浏览器入口、WSS、角色替换及完整矩阵继续未完成，不转移旧候选通过结论。证据见docs/video-network-handoff.md头部，未部署推送。


### 2026-12-01: standalone checkout contract tests

Contract tests always validate the Desk protocol snapshot and additionally check sibling repositories when their checkouts exist. This fixes the missing sibling protocol files in Actions run 46645674406 while retaining group-workspace synchronization checks. Both contract files passed locally (27 tests); standalone checkout and full frontend suite validation recorded in the release audit.

Release preparation also recognizes the final shared-input latency call when reapplying the video-pipeline adapter. The workflow prepares sources twice; the later quality adapter changes that call after its first application. Verified the full adapter chain twice against an isolated pinned-source archive, retaining generated runtime behavior and strict unknown-source checks.

The native compiler then exposed a second cross-adapter reapplication defect: the IDR adapter inserted a duplicate EncoderApi::request_idr after the AOM adapter added intervening methods. It now recognizes the existing method and rejects duplicates. A fresh pinned source passed the full preparation sequence twice with exactly one of each IDR/non-reference/reference-metadata trait method.

A subsequent compiler error traced to reinserting the warmup guard after the shared-input adapter rewrote its encoder calls. The pipeline adapter now recognizes that guard independently of those calls. Verified the entire clean pinned-source preparation twice with byte-for-byte equality across every generated file (zero changed files); exactly one warmup guard and one IDR trait method remain.

macOS ARM64 twice measured about 4.3 Mbps in the runner-default Python calibration, while a lightweight Python 3.13 diagnostic measured 5.00/5.01/4.88 Mbps with the unchanged fixture. Pin Python 3.13 on macOS, as already done for Windows; retain the exact 4.5?5.5 Mbps assertions. This is a workflow-only build configuration change. Reuse the nine successful exact-runtime-source archives from run 46651668292 via the existing reviewed source_ref/reuse_run_id path and rebuild macOS ARM64. Runtime source remains d72b366d103f6c2c0a594941fbf7c36c353c8172; release metadata records the separate build configuration SHA.

Pinning Python alone did not resolve post-compilation calibration (4.09 Mbps). Move the unchanged complete macOS build-tool Python suite before native compilation and cache restoration so its wall-clock calibration is measured independently of compilation load; native compilation remains gated by the same 24 tests and unchanged throughput assertions. This also exposes fixture failures before expensive builds.


## 2026-12-02: branded Desk defaults and bounded startup selection

Fixed shared SDK selection to distinguish the deployment brand from the Desk business path; keep explicit legacy/WSS choices. Lane startup delegates fresh TURN/WSS selection to the outer selector instead of masking its original connectivity failure with an unapproved inner mixed probe. Current SDK build and complete suite passed: 299 passing, 1 existing skipped. Other business viewers retain their defaults.

Actual Gateway/Native/Host verification: four default role routes each exceeded the user-requested 300 seconds with bilateral 500MiB/small-file rounds, three independent role peers and actual expiry2000 media; zero decode/data errors. Default RTC-unavailable startup selected WSS with real video; authorized TURN interactive UDP blackhole recovered to WSS in 3225.976ms and made no new interactive RTC for ten seconds. Five minutes of 10% loss passed its historical business/media gates; bounded output samples still observed ~1078ms gaps. These are local controlled-network results, not WAN or all-platform acceptance.

IMPORTANT: whole-group frequent same-session STUN/TURN/WSS switching is unsupported, not accepted. The live new-mode viewer has no switchTransport and repeated role replacement is rejected. Do not count legacy switching or one-way interactive recovery as that feature. See Gateway/Desk docs/default-carrier-lanes-validation-20261202.md for exact evidence, the interrupted locked-desktop attempt and DPAPI fixture limitation. No new release/deployment.

## 2026-12-02: switchable carrier handover accepted

Added immediate media-generation publication, decoded-picture promotion fences, scoped one-use recovery ticket preparation, and subscription-generation cleanup fences. The server waits at most 500ms for actual old exclusive/SDK ownership release and immediately interrupts on revocation. Engine library tests: 214 passed, 10 existing conditional ignored; actual host DLL proxy regression passed.

Actual Windows x64 new-protocol acceptance: four routes each exceeded 1800 seconds while switching STUN/TURN/WSS during bilateral exact-byte large/small files; 6310 switches, 122.0703125 GiB large-file traffic and 12500 small round trips, unchanged business sessions, zero decode/chunk errors, max decoded-frame gap 827ms (unchanged 1000ms gate), zero owned survivors. This is controlled local real-desktop evidence using isolated DPAPI lab-capacity Native, not a new release or all-platform/WAN acceptance. Standard WinCred error 8 is not fixed. Gateway/Desk docs/switchable-carrier-validation-20261202.md records failed attempts, exact scope, hashes and numeric evidence.

## 2026-12-05: shared implementation and neutral branding configuration

Shared source now lives in the independent `YooDesk/common` repository, pinned at `frontend/` as the `common` Git submodule. Product names and icons come from `frontend/product.json`; consumers no longer maintain separate default JSON/SVG, browser implementations or protocol snapshots. Identical backend leaves and the plugin ABI are referenced from shared source while static versus plugin host composition and authoritative authentication remain distinct.

Shared browser tests, lint, pinned-checkout regressions and protocol/document checks passed. See the monorepo's `docs/verification/business-parity-20261205.md` for per-suite evidence and known limits; this is not an all-platform release or deployment claim. Public consumers cannot use a private shared Action without an approved visibility or narrowly scoped authentication solution. Existing user credentials and local caches are preserved.
