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

WebService 全前端 200 项中 187 通过、13 失败：旧剪贴板/文件/心跳夹具与当前
Desk 协议/统计辅助函数不匹配。已从两个仓库的已提交 HEAD 提取源码和夹具，
独立快照复现完全相同的 13 个失败名；证据为
`artifacts/media-p3/baseline-ui-136b1c08/comparison.json`。不能将该全套标为通过，
夹具对齐仍待补齐。实际完整业务链路与弱网验收继续，P3–P6 均未完成。
