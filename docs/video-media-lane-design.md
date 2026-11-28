# P3 独立媒体载体：设计起点

状态：P3 实现中。已新增候选协议、边界编解码、接收端重组、Native 会话注册
与授权升级路径中的媒体桥，并通过真实 Native/Edge 合成字节互通。浏览器
业务 SDK 与 Desk 发送端已接线，尚未完成真实业务桌面的签名授权、FPS 与弱网
验收。新通道仅在显式标记请求时启用，不能作为完成交付。
前置 P1/P2 的结果见[开发计划](video-network-plan.md)。本阶段完成仍需版本化
协议、正反向量、双方实现、真实浏览器/原生互通及丢包验收。

## 已核对的代码事实

- 浏览器 `frontend/packages/transport/rtc.js` 只建立可靠有序 DataChannel。
- Connector 的 `src/rtc.rs::ChannelStream::with_label` 强制要求 ordered、
  无重传次数/生存期限制。这个字节载体上运行 yamux、HTTP、WebSocket 和文件。
- `connector/src/control_session.rs` 的 DataChannel 分支目前只接受一个载体。
  直接多开一个通道或把原通道改成 unordered 会破坏现有连接，不能作为实现。
- Desk 当前视频、音频、光标由业务 WebSocket 转发；Connector 只允许设备访问、
  授权和通用转发，不应解析 RustDesk 的业务 protobuf 或编码器状态。

## 必须保留的边界

1. 现有可靠载体和 yamux 不变，文件/HTTP/输入不能因视频允许丢弃而失去完整性。
2. 额外媒体通道必须先得到明确的端能力确认；旧端不能因新端探测而断开原连接。
3. 绑定必须继承已验证的 Viewer/设备/目标/资源路径/连接代次、业务认证与租期；
   新通道不能凭一个客户端提供的 session ID 直接转发。撤销和失联清理全部媒体任务。
4. 编码和参考帧语义留在 Desk；Connector 只接通用的有界消息、可靠性类别和授权流。
5. TURN/WSS 的现有每 Viewer 共享限速预算必须继续覆盖媒体，不能开第二个独立
   桶绕过预算，也不能把既有只限中继的策略偷偷应用到直连。
6. 切路/重连必须丢弃旧媒体代次的帧并请求可解码的新起点；不重放输入或文件写入。

## 下一步需要验证的方案

优先验证保留现有 WebCodecs 解码链路、另开媒体消息载体的方案，同时评估标准
RTP Track 是否能在本机保持已验证的 144 FPS。不能用未经实测的浏览器支持声明
替代吞吐与恢复测试，也不能为了选定方案牺牲当前 144 FPS 基线。

独立 DataChannel 方案的待验证要点：

- 能力协商必须在尝试额外通道之前完成。候选办法是新浏览器用可兼容的主通道
  protocol 标记请求能力，由新 Native 在已认证连接上主动声明。必须先验证
  vendor RTC 的本地/远端通道回调行为及旧端兼容，不能先写成既定协议。
- Backend 明确协商通用媒体 WebSocket 后才允许把二进制消息移到媒体载体；
  业务认证仍由 Backend 执行，不能把任意终端/文件 WebSocket 自动变成可丢消息。
- 大关键帧必须得到保护。完全不重传的整帧消息在随机丢包时可能反复无法完成；
  应实测独立的可靠关键消息与有期限普通消息等方案，避免自行发明未经验证的 ARQ。
- 分片/重组需要明确版本、消息编号、绑定随机数与代次、总长度、分片数、有限
  内存和停顿期限。持续收到的大关键帧不能仅因固定总时长到期被当成丢失。
- 控制响应、视频完整消息、丢弃通知和恢复请求的排序必须明确定义。重组中的
  不完整帧或过时帧不应交给解码器。

## 验收与退出条件

先提交协议与正反向量，再实现 native/browser；相关 SDK 副本及嵌入资源一起同步。
必须覆盖错误绑定、跨会话/代次重放、未认证通道、长度/分片越界、关闭、撤销、
有界背压及不支持新能力的旧端。错误不能被吞掉或伪装成协商成功。

真实 Chromium 与 Native 验证正常 144 FPS、校准带宽/延迟、实际 UDP 随机丢包及
突发丢包、控制回声 RTT、STUN/TURN/WSS 及切换恢复。TCP 字节夹具不具备 UDP
丢包能力；可使用隔离的 UDP 转发夹具和候选映射验证，不修改系统全局网络设置。
控制回声 RTT 不等同于目标应用已处理键鼠，若测量后者须另有真实输入证据。

P3 完成前仍保持现有可靠传输作为已验证模式。P4 的参考帧恢复、P5 的观众隔离和
P6 的编码协商仍是独立待实现项目，不因新增媒体通道而自动标记完成。

## 已实现与当前验收（2026-11-28）

- 新增 `protocol/media-lane-v1.md`、控制 schema 和共享正反向量，Rust/JS
  编解码共同验证。保留 u64 消息编号、拒绝重复字段和越界，历史协议未修改。
- `media-receiver.js` 按 epoch/消息编号重组；每流最多 64 条消息、每消息
  256 个区间，Peer 共享 64 MiB。只有新增载荷延长停顿期限，完全丢失的末帧
  由可靠 frame 公告发现；公告只保留元数据，首次载荷到达才分配整帧。
- 保护仍有进展的大 reset，内存不足时先完成首图消息，再报告后续缺口。
  正式接入时必须等应用完成首图绘制再刷新，不能交付后立即重置异步解码器。
- 完整媒体 WS 独立校验 FIN、opcode、mask、规范长度、总预算和 envelope，
  不能与原可靠 WS parser 的半帧状态混合。Native 读取器先校验固定头和
  envelope，再申请 Peer/全局各 64 MiB 预算，消息释放或取消后归还许可。
- `scripts/media_capability_probe.mjs` 与 Connector example 使用真实 Edge
  和 Native SCTP：旧 Native/新浏览器、新 Native/旧浏览器、新/新三组通过。
  新/新传输两个完整 WS/envelope 消息，opaque payload 分别为 32771、40003
  字节，含非对齐分片。报告：`artifacts/media-p3/capability-probe.json`。
- 当前媒体 JS 专项 12 项、Native 媒体专项 4 项通过。这些证据仅覆盖字节
  互通与本地边界，不覆盖签名授权、业务桌面、UDP 丢包或 144 FPS。
- 完整回归：Connector `cargo test --locked` 103 项通过，既有手工吞吐
  测试 1 项忽略；`cargo clippy --locked --all-targets -- -D warnings` 通过。
  前端 62 项全部通过（`YOODESK_RESUME_FIXTURE` 指向真实 Native fixture），
  新增 JS 的 ESLint 通过。前端日志为 `artifacts/media-p3/frontend-tests.tap`。

## 接下来的实施顺序

1. Peer 注册表及授权 HTTP 升级路径已接线；继续验证真实 grant bind、HTTP
   授权、Backend 101/subprotocol 和撤销/切路的完整链路。
2. 原生媒体桥已接入既有 SID 方向桶及独立通道；继续实测中继共享预算、
   真实 RTT 下的有界吞吐、直连豁免和错误清理。
3. 浏览器媒体 Socket、Desk envelope/epoch、流级回退和 SDK 副本已接线；
   继续在真实业务与可见解码输出中验收恢复及兼容，不以合成字节代替桌面。
4. 真授权 Native/Chromium、多路径、撤销和校准弱网/UDP 丢包验收，再完成
   P4 参考帧恢复、P5 多观众隔离、P6 编码协商。

## Native 生产路径接入进展

`media_session.rs` 注册表绑定已认证 Access、原 SID 速率状态实例、根代次和
本地实际接受的 carrier。`control_session.rs` 仅响应主通道显式 `+media1`
标记，Native 主动建立能力通道；旧端不触发额外通道。载体变化、媒体失败或
根任务结束使媒体失效，主可靠会话继续沿用既有生命周期和动态租约边界。

`tunnel.rs` 仍先执行原 grant/资源授权与签名 Backend context；仅在 Backend
101 确认 media subprotocol 后创建媒体流，拒绝扩展。每流随机 nonce 必须在
能力通道确认一次，重放或错误绑定关闭媒体能力。正在创建的通道也计入四流
名额，取消创建后由同一 Peer 任务清理，无分离的后台任务。

`media_bridge.rs` 对原始 Backend WS 字节逐片申请既有 SID 方向桶额度，成功
提交后结算，失败余量退款；非视频 envelope 与 WS 控制帧仍走可靠流。没有
第二个桶，也未改变 Native 实际候选对决定的直连豁免。虚拟时钟测试确认
可靠媒体控制与既有 HTTP/WS 转发竞争同一方向预算。

真实 Edge 探针新增第四组：运行生产 `with_peer`、流绑定和 `media_bridge`
实现，两个视频消息走媒体，另一个非视频消息走可靠主流，均完整收到。
报告为 `artifacts/media-p3/capability-production-probe.json`。此组明确使用
合成 Access 并拒绝业务请求；不证明完整签名授权、业务 Backend、TURN/WSS、
撤销或桌面 FPS。原生产 control_session/HTTP 升级路径尚需真实业务集成验收。

全套并发测试曾暴露新增取消夹具依赖首轮 poll 调度的断言问题：Peer driver
尚持创建锁时，名额已预留而通道未创建。已改为等待实际通道记录，再取消并
验证关闭；不能把一次 pending 当成通道已经存在。

## 浏览器与 Desk 发送端接入进展

- `MediaPeer` 校验 Native DCEP 的协议、可靠性和一次性绑定，复用有界接收器。
  `RemoteMediaSocket` 保留成熟 WS parser 处理可靠流，媒体完整消息单独校验；
  实际 WS driver 的半帧测试确认两条独立顺序不会串包。
- SDK 主通道发送兼容 `+media1` 能力请求；只有收到 Native hello 才报告
  `WebSocket.mediaAvailable`。选路与 viewer 包装保留动态 getter，不能把初始
  WSS 的 false 快照冻结。未支持能力的端沿用原可靠 Socket。
- Desk 只在媒体 subprotocol 被选择时封装视频/音频/光标；关键帧开启新 epoch，
  可靠 `video_reset` 带目标 `media_epoch`。迟到的旧通知不能清空已交付或仍在
  重组的新起点。publication 时间取 WS 发送时刻，不是采集或编码时刻。
- 丢帧事件不伪造解码确认。首图尚未绘制时，缺口最多延后 800 ms；应用绘制
  后调用 `mediaDecoded()`，再请求参考链恢复；新 epoch 进展抑制旧缺口通知。
- 媒体失败只用新票据重开同业务会话的视频流，随后本页保留可靠模式；不删除
  会话或重放输入/文件。媒体流断开后保留 5 秒无流回收宽限，不延长原授权。
- SDK 与新增协议资产已同步 Gateway、WebService、SSH、RDP、VNC。Gateway
  已有队列上限、诊断、退出清理和 TURN 时间预算保持；旧非 resume SDK 采用
  对应适配，没有用整份新 RTC 文件覆盖其 API。Gateway 嵌入适配器已重新构建。

当前证据：Desk 主机库 109 项通过；Native 全套 107 项通过、1 项既有手工吞吐
忽略；主机 `dynamic_plugins` 的 VNC/RDP 代理夹具 1 项通过（非新 Desk DLL
的桌面验收）；Gateway 前端 106 项通过；SSH、
RDP、VNC 新媒体专项各 19 项通过；Desk 前端 71 项全部通过。真实 Edge 四组探针中第四组使用生产
`MediaPeer` 与 Native 媒体桥，视频、可靠 binary 和可靠 text 均完整收到，报告
为 `artifacts/media-p3/browser-peer-production-probe.json`。它仍使用合成 Access，
不证明实际 HTTP 授权升级、业务 Desk、144 FPS 或 UDP 丢包。

WebService 旧夹具的 13 个失败已完成协议对齐：剪贴板和文件采用实际二进制
流上传/下载，取消测试仍验证不得提交；新增成功上传提交后达到 100% 的正向
测试。全前端现在 **201 项通过，零失败、零跳过**；报告为
`artifacts/media-p3/webservice-aligned-tests.tap`。原基线复现证据
`artifacts/media-p3/baseline-ui-136b1c08/comparison.json` 保留。

## 真实授权桌面与 UDP 校准（2026-11-28）

新增 Gateway `scripts/desk_acceptance/start.py --media-fps`，使用隔离的
Global/Edge、Connector、WebService、Desk DLL 和实际登录/邀请授权；测试
自行清理启动的进程，不修改已安装服务。`media-builds.json` 记录实际二进制、
页面、嵌入 SDK 和运行器的 SHA256；运行目录包含临时授权材料，不提交。

- STUN：`runtime-20261128T135129291886Z/media-fps.json` 实测通过，
  2560×1440 桌面，目标 144 FPS，30 秒测量，源动画 **144.002 FPS**、
  解码输出 **143.801 FPS**。媒体通道保持启用，没有媒体缺口、可靠回退、
  解码或分片错误，两个实际桌面颜色检查通过。
- 此前约 37 FPS 的失败记录保留。旧 P2 DLL 在同一环境也约 37 FPS；
  独立 DXGI 探针确认实体显示电源关闭且没有新采集帧。用户开启显示器后
  DXGI 恢复出帧并通过上述测量。配置为 144 Hz 不能证明显示器实际工作。
- 第一轮 TURN `runtime-20261128T135434449218Z` 未通过：源动画仅
  51.243 FPS，解码 96.115 FPS；实际路径为 TURN、无媒体缺口/回退/解码错误，
  但不能据此宣称 144 FPS 通过。加入逐秒源帧数记录后的复测
  `runtime-20261128T135653733831Z/media-fps.json` 通过：30 秒源动画
  **143.974 FPS**、解码 **143.553 FPS**，TURN 路径保持，无媒体缺口、
  回退、解码或分片错误；逐秒源窗口均记录为可见且具有焦点。
- Edge 接受 CDP 的 `packetLoss:100` 配置，但 4096 字节仍完整交付；两份
  失败校准报告保留，不能当作实际丢包测试。
- 新 `scripts/udp_ice_proxy.mjs` 只接受固定两端的 UDP 来源，不解密协议，
  双向 ICE 候选均改写到代理以避免旁路。原生端/Edge 实际 UDP 校准通过：
  丢弃 100% 持续 800 ms，实际丢弃 8 个数据报、业务数据接收为 0，独立
  HTTP 控制检查仍成功；恢复后同一连接 4096 字节逐字节正确交付，总耗时
  1416 ms。证据为 `artifacts/media-p3/udp-proxy-loss-calibration.json`。
  这是可靠 SCTP 合成字节校准，尚不证明生产媒体过期策略或桌面弱网体验。
- 已进一步接入生产页面与实际授权桌面：
  `runtime-20261128T135926721715Z/media-fps.json` 通过。代理健康阶段
  30 秒源动画 **143.997 FPS**、解码 **144.027 FPS**；随后双向全丢包
  800 ms，实际丢弃 **74 个 UDP 包**，解码帧数保持 5640。独立的授权
  HTTP 检查成功。恢复后媒体 epoch 从 1 变为 2，出现一次 `stalled`
  缺口并刷新参考链，媒体通道保留、可靠回退为 0、解码/分片错误均为 0，
  后续采样为 143.459 FPS。两个实际桌面颜色检查通过。
  这是整个 UDP 载体的短暂中断，不能据此证明输入在全断网时可交付，也
  尚不替代随机丢包、带宽/延迟配置以及独立控制流队头阻塞的验收。
- Resume 切路验收 `runtime-20261128T140311256846Z/media-fps.json` 通过：
  初始 8 秒解码 **143.525 FPS**，源 **143.924 FPS**；随后实际执行
  STUN→WSS→STUN，三段保持同一桌面 `business_session_id`，视频继续输出，
  无解码/分片错误。切离原媒体载体时只回退视频一次；按当前策略返回 STUN
  后本页仍保持可靠视频，未重新启用媒体。首次运行
  `runtime-20261128T140126864047Z` 在 UI 统计更新前读取旧路径而断言失败，
  已改为等待目标路径的实际诊断更新；没有放宽目标路径或会话身份断言。
- 5% 随机 UDP 丢包基线 `runtime-20261128T140605339958Z/media-fps.json`：
  种子 1，实际 12514 包中丢弃 609 包（**4.867%**）。健康 8 秒解码
  **144.158 FPS**，随机阶段约 10.891 秒解码 **33.423 FPS**，新增 12 次
  媒体缺口、14 次 epoch；无可靠回退和解码/分片错误。同一生产 SDK 连接
  上的 10 次桌面查询全部返回 200 且会话身份匹配，耗时 0.8–453.7 ms；
  恢复后采样 **144.187 FPS**。该报告通过的是传输正确性与最终恢复检查，
  **弱网流畅度尚未达标**，不能用 `passed:true` 代表弱网优化完成。
  当前失帧会重建参考链，频繁重建的成本与丢包率必须继续改进。
  第一次随机测试在开始阶段因解码器已排队的一帧继续输出而断言失败，
  记录保留于 `runtime-20261128T140429958099Z`；已改为验证全丢包期间
  UDP 转发计数不增加，避免将已经接收的解码任务当成网络旁路。

上述均为同机实际链路；解码输出不是可见屏幕呈现，也不是跨公网打洞证据。
撤销、错误绑定、旧端兼容及生产 UDP 随机丢包/带宽/延迟组合验收继续，
P3–P6 均未完成。
