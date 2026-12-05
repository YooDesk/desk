# P3 当前验收记录

P3 尚未完成；P4–P6 仍须按[开发计划](video-network-plan.md)继续实施。

最新Native阶段实现按角色实际路径计量、共享限额与有界I/O、准备候选发布／退役令牌保护；库118项与严格Clippy通过，真实本机NativeRTC候选对验证直连入口，逻辑中继角色不借其免计量。该用例非产品多连接、浏览器、TURN或弱网证明；信令与实际HTTP／媒体调用尚未接入，没有新的600秒通过结论。完整原144FPS、双向64MiB／输入、撤权、资源及P1–P6门槛仍未完成。

拥塞隔离现仅完成未启用的协议校验和Native角色令牌所有权／租约守卫：40共享向量、七仓资产／六SDK同步，Native106项、SDK18项及Gateway定向race／vet通过。尚未创建多个实际PeerConnection或接入每载体计量，未重跑旧长测、未产生新的弱网通过结论。原runtime062156双向丢包／五秒超时失败保留，完整原门槛继续有效。

最新runtime062156仍失败：原600秒／10%目标仅到两次观测，第二次查询请求阶段5000.8ms超时，Hostfence5也5041ms超时。代理新增103个100ms桶直接记录了重传时刻989字节正向随机丢包、部分发送完成及反向65／77字节随机丢包；SCTP确认冻结并连续退避。时间／长度关联未识别加密SCTP包，不称已证明某个反向包就是SACK。资源汇总因暖机后样本不足失败，最终进程数0只证明观察到的清理。证据见udp-proxy-recovery-strict-loss10-600s-summary.json与-correlation.json；[拥塞隔离约束](video-control-congestion-isolation.md)为待实现方案，完整原门槛保留，未部署或推送。

最新runtime061028严格600秒／10%复查仍失败：44次观测末次236.88秒，44次业务查询全200／同业务，最大3433.8ms。Fence35主机／Native同毫秒写出，主机5025ms超时，浏览器5877ms后才收到。新增64条SCTP尾部在开头2048条额度耗尽后实际输出，记录单个1160字节在途块、SACK不前进及400→800→1600→3200ms退避；同期128个100ms UDP时间桶覆盖故障前后约20秒，重置等待窗口内发送返回错误／取消／短写均0、最长66微秒。排除本样本中发送调用本身阻塞数秒，不证明代理转发或接收端实际到达。下一步补UDP代理的实际随机丢弃／转发证据，不提高期限。资源汇总0／最终无残留，仅为夹具清理证明。脱敏证据与边界见recent-recovery-timed-strict-loss10-600s-summary.json及交接最新节；无部署或推送。

2026-11-30最新严格丢包复查runtime054549：原600秒／10%seed7823／policy1目标失败，84次观测末次449.59秒；84次业务查询全200／同业务，最大4500.4ms。Host fence65和Native读写同UTC毫秒，浏览器5784ms后收到，晚于Host5037ms超时退出；接收后解码重置和ACK入队无可见等待。迟到ACK修复分支实际触发3次、无账本拒绝，但媒体回退1次，不能算完整验收通过。SCTP诊断于故障前约60秒触及4096上限，缺少终端重传证据；后续须保留固定预算内的近期记录并核对UDP发送。资源汇总0／最终无进程残留，仅证明夹具采样清理。脱敏证据见sctp-retry-control-stage-strict-loss10-600s-summary.json，详细限制见交接最新节。无部署或推送。

2026-11-30新增默认AV1/v2物理组合通过样本：runtime033821624176Z，源143.984／解码142.226FPS（原floor142），0%／5%各50次真实F4，双向64MiB完整回读且每档全部50次输入与双向传输重叠；像素颜色检查、原业务／媒体、预算和清理通过。候选ce3fe诊断DLL，参考策略0，STUN同机、每方向1MiB/s／512KiB队列，非公网或可见呈现证明。初始观察器因Edge标题后缀失败；后接补充元数据观察覆盖全部输入阶段，无与输入样本重叠的异常采样，之后有短暂最小化／中心归属改变，不能宣称全程窗口归属。原始归属门槛及像素检查保留。5%输入draw P95约1826ms／max2595ms，长尾未通过体验验收；031642的真实Host ack-sdk退出仍未定因／修复。完整报告与限制见sdk-ack-rejection-owned-physical-input-files-summary.json及交接最新记录。
历史试验、失败与夹具修正见[设计记录](video-media-lane-design.md)。下方早期记录采用
同机 Windows、2560×1440/144 Hz、真实授权和桌面 H.264 硬件编解码；帧率是
浏览器解码输出，不是可见呈现或跨公网验证。

## 已实现的修正

1. Desk 对每个新 epoch 的启动链使用可靠媒体，直到收到该代次的实际解码
   ACK。迟到的旧 ACK 不能解除新代次保护，之后普通帧仍有 200 ms 寿命。
2. Native SCTP 改为完整消息 FIFO；持续无序视频不能越过已经排队的有序
   控制，消息内分片及 reset 边界保持。只扩大媒体窗口而保留旧优先级的试验
   没有通过，不能作为独立有效优化。
3. Native 仅为已授权媒体通道提供 1 MiB 软在途上限，主可靠/能力通道保留
   64 KiB。保留 SDK QoS、Desk 动态额度、共享 SID 桶和实际选路的直连豁免。
4. Native 在同一次发送处理里排空新生成的 TURN 数据，不再依赖下一次应用
   发送或重传定时器才刷新队列。
5. Gateway 仅为 TURN UDP 接收套接字请求 256 KiB 缓冲。配额、鉴权、端口
   范围、发送缓冲和系统默认设置不变；分配失败仍关闭套接字并回收原资源。

## 已取得的证据

原始桌面报告位于相邻 Gateway 的 `scripts/desk_acceptance/` 运行目录。
每个目录的 `media-builds.json` 保存实际二进制、页面、运行器及夹具摘要。

| 场景 | 实测及范围 | 报告目录后缀 |
| --- | --- | --- |
| 无夹具 STUN，30 秒 | 144.025 FPS，通过 | `20261128T162707530975Z` |
| 每向约 50 ms UDP 延迟，30 秒 | 143.990 FPS，无测量期缺口，通过 | `20261128T153121650753Z` |
| 5 Mbps UDP 载荷/128 KiB 队列 | 32.627 FPS，179 个丢尾包、11 次缺口，控制查询最大 408.3 ms；恢复验证 4.008 秒，通过正确性检查 | `20261128T153715556235Z` |
| 实际 4.806% 随机丢包 | 38.356 FPS，控制查询最大 206.6 ms；仍有普通帧恢复开销 | `20261128T153850863495Z` |
| STUN→WSS→STUN | 同一业务会话，每次切路后连续三个目标帧率区间达标 | `20261128T161851359851Z` |
| 关闭真实普通媒体通道 | 仅视频回退一次，同一业务会话与 Native peer/ICE 端点；恢复帧率连续三个区间达标 | `20261128T161953758413Z` |

恢复验证从解除限制开始计时，要求连续三个完整区间达到至少 142 FPS，
不把积压帧的一次突发当作恢复。限速配置按每方向 UDP 载荷计算，不计 IP/UDP
头，不能直接与不同层次的 TCP 字节限速作数值对照。

扩大媒体窗口有取舍：同一队列预算下，64 KiB 原版限速时约 29.389 FPS，
无丢尾/媒体缺口，查询最大 120.6 ms，恢复验证 5.011 秒；新组合恢复较快、
吞吐略高，但限速阶段控制长尾和缺口更多。不能宣称所有弱网指标都改善。

## TURN 的失败与修正

较大窗口的原 TURN 30 秒仅 130.220 FPS、4 次缺口，不能用有 UDP 夹具的
通过结果代替。无夹具 STUN 144.025 FPS 与原 64 KiB TURN 144.029 FPS 的
对照把问题缩小到较大窗口的中继路径。

Native 的 TURN 队列刷新顺序确有延迟发送问题，修正后单独复验仍只有
136.103 FPS、2 次缺口，故继续检查 Gateway。独立的真实授权 TURN 数据包
校准在约 40 Mbps、64 包突发下，原配置上传只收到 8161/8333、下载
7903/8333；双方测试端使用 1 MiB 缓冲，源包编号和内容均校验。仅修正
TURN 接收缓冲后，两向都完整收到 8333/8333。校准是 opaque UDP 传输证据，
不是业务桌面或 SaaS 授权验收。

两项修正组合后，真实签名授权 TURN 30 秒达到 **143.479 FPS**，源
144.009 FPS，无测量期媒体缺口或解码错误，报告
`runtime-20261128T165347497728Z`。但 60 秒稳定性复验
`runtime-20261128T165548261439Z` 仍未通过：源 144.008 FPS、解码
137.283 FPS、4 次测量期缺口。传输正确性和较短测试通过不足以证明长期
吞吐稳定；目前继续采集实际发送突发，不能把 TURN 稳定性标为完成。

进一步诊断：Native 核心一次排出的 TURN 数据最高 **111 包/120703 字节**，
报告日志来自 `runtime-20261128T170132687824Z`。扩展校准到 128 包突发、
服务端仍为 256 KiB、客户端接收缓冲为 64 KiB 时，上传收到 8333/8333，
下载仅 6183/8333，未发现内容损坏。小接收缓冲仍有突发丢包风险，不能单靠
扩大服务端接收缓冲宣布完成；下一步应处理发送节奏，并保留当前失败门槛。
诊断只记录包数/字节数，不记录协议负载或凭据。对应日志为
`turn-udp-burst-128-small-client.log`。

### 发送节奏候选的否决记录

本轮没有将以下候选作为正式优化保留，源码补丁、探针和二进制归档在
`artifacts/media-p3/pacing-rejected/`。门槛未因失败而降低。

| 候选 | 结果 | 运行目录后缀 |
| --- | --- | --- |
| TURN 每 16 包仅让出执行机会 | 60 秒 144.027 FPS、无缺口；120 秒 138.580 FPS、7 次缺口，未证明稳定 | `171519515269Z` / `171807143768Z` |
| 仅大于 48 KiB 的单轮批次定时分组 | 120 秒 140.647 FPS、4 次缺口，未通过 | `172914852405Z` |
| 定时分组计数跨发送轮次保留 | 120 秒 140.044 FPS、5 次缺口，未通过 | `173524997451Z` |

Native 计时探针还确认，在这台 Windows 上，普通 1 ms 请求的实际中位数
约 15.6 ms；临时进程计时请求下，100 µs 请求的中位数约 1.47 ms。该辅助
请求虽改善定时精度，却没有证明桌面长期吞吐改善，随候选一并撤回。不能用
请求时长代替实际间隔，也不能把一次 60 秒通过作为长期稳定的充分证据。
下一步继续核对真实中继速率桶/分片分布、发送间隔以及 200 ms 生命周期与
重传时序；授权撤销等其他 P3 验收仍保留。

## 控制基线与验证边界

仅停止源动画仍实测有约 22.5 FPS 视频，因此那一轮不构成无视频基线。
正式基线真实删除自己的业务会话，在客户端阻止自动创建替代会话，再通过
同一 Native peer/ICE 端点查询真实 Backend capabilities；视频帧数不再增长。
20 次均为授权的协议 v2 响应，P95 531.3 ms、最大 1363.4 ms。视频阶段查询
session，两种载荷不同，不能由少量样本推导延迟改善倍数。无视频也存在长尾，
仍需继续区分重传、调度与业务处理；这些不是目标应用已处理键鼠的时间。

## 测试与剩余工作

- Desk 启动保护：109 项主机测试通过；Native：107 项通过、1 项既有手工
  吞吐忽略，严格 Clippy 通过；SCTP 库：189 项通过、1 项既有测试忽略；
  webrtc 库：48 项通过；当前 Native/Edge 四组字节兼容探针通过。
- Gateway 真实 TURN 容量校准两向通过。`go test ./...`、`go vet ./...`
  通过；本地使用只读 Go overlay 虚拟排除两个已被 Git 忽略的诊断 main，
  原文件未修改。它们令裸命令产生 main 重复定义；没有排除生产包。
- 普通帧过期后的参考恢复、低带宽控制长尾、实际中继共享限额、完整业务
  错误绑定仍需继续验收；本轮协议禁用撤销已验证，其他撤销场景未一并算通过。P4 参考帧恢复、P5 多观众隔离、P6 编码
  协商未因上述检查通过而完成。没有部署或修改已安装服务。

## 参考完整性与可靠重组修正

新一轮诊断排除了小分片猜测：实际中继每方向配置 8388608 B/s，统计中
22023 个分片至少 2048 字节，仅 1 个小于 64 字节，报告
`runtime-20261128T174237565627Z`。SCTP 的单包丢失/无后续写入对照也确认，
在相同 200 ms RTO 下，200 ms 生命周期不容许超时重传恢复，400 ms 可以。
这仅证明时序约束，没有偷偷改变 v1 的 200 ms 参数或现有重传算法。

试验性 Desk 按 H.264 Annex B/AVCC 头分类：参考 VCL、IDR、配置和未知/歧义
输入使用已有可靠 class 1/3；只有明确非参考 VCL 可用 class 0。AVCC 长度
与 Annex B 起始码重叠时保守保护。Connector 不解析这些业务/编码字段，
C ABI 与线格式不变。当编码流全为参考帧时，它会全部使用可靠媒体；本轮
没有伪造非参考/LTR 能力，仍不能据此完成 P4 或宣称可任意丢帧。

仅保护参考帧的 120 秒测试仍失败：133.611 FPS、4 次缺口，且缺口全部为
可靠 class 1。进一步观察 `runtime-20261128T180015622336Z` 证实，接收端
约 304 ms 清空的可靠参考消息原有 16384/35204 字节；剩余 18820 字节
全部在触发缺口后的约 0.9–219.8 ms 到达。不能把恢复中的可靠消息按普通
可过期消息的等待时间放弃。

因此，六份 SDK 为可靠消息/可靠 epoch 起点保留 800 ms 无进展等待；普通
消息等待不变。重复片不延长时限，内存/消息/区间上限、关闭和鉴权不变。
新增迟到参考帧完成测试，同时保留普通消息超时、畸形片、重复和预算失败
测试。Gateway 的嵌入适配器及真实可执行文件已重建。

组合测试 `runtime-20261128T180638059197Z` 在 120 秒中 **零媒体缺口、
零代次重建、零回退/解码错误**，但解码仅 **136.557 FPS**、源 144.000 FPS，
仍未达到帧率门槛。修正了错误重组放弃不等于消除了载体停顿，后续继续定位
重传/反馈停顿，不放宽至少 142 FPS 的健康门槛。

真实权限撤销 `runtime-20261128T174333411281Z` 通过：隔离 manager 禁用
Desk 协议返回 200，现有媒体清理、视频停止，原访问上下文后续读取返回
403；finally 恢复测试设置返回 200。本轮没有把旧邀请重新登录算为通过。没有修改
已安装服务，也不把读取带密码的 settings 响应写入报告。

### 参考帧全可靠候选未保留

上述分类候选与 800 ms 重组等待的组合，在 5 Mbps 对照中为 30.354 FPS、
恢复验证 3.008 秒、控制查询最大 1430.1 ms，报告
`runtime-20261128T181400076186Z`；约 4.826% 丢包中为 37.282 FPS、控制
最大 887.4 ms，报告 `runtime-20261128T181514010093Z`。这些单轮数字不能
证明统计回退，但没有证明默认全参考可靠策略满足吞吐/控制体验要求。

因此，参考分类/全参考可靠的源码和 DLL 已归档到忽略的
`artifacts/media-p3/reference-protection-candidate/`，生产 Desk 恢复已提交的
关键帧/启动链保护策略。没有用“所有视频可靠”代替可过期媒体与参考恢复目标。
800 ms 可靠重组修正及其独立迟到完成测试保留，六份 SDK 已同步；它不是
普通消息生命周期的修改，也不构成健康 144 FPS 已通过的结论。

下一步仍须解决有限生命周期、重传、参考恢复之间的配合，考虑明确协商的
恢复配置/真实非参考帧或 LTR 元数据；v1 历史约束不能静默修改。实验中的
H.264 分类和歧义处理可供该工作复用，P4 尚未完成。

### 正式启动保护策略复验

恢复正式 Desk 启动链保护、保留可靠消息 800 ms 重组等待后，报告
`runtime-20261128T182328584334Z` 的 120 秒 TURN 测试未通过：源
143.9997 FPS、解码 140.0476 FPS，测量期 5 次缺口，全部为普通
`flags=0` 消息。每条总长 35205 字节，缺口时分别收到
32768、8192、20480、32768、8192 字节，无进展约 314–329 ms。
无载体回退、解码错误或分片错误。这是正式策略的独立复验，不包含已撤回的
参考分类候选；可靠重组修复不能据此宣称解决普通媒体过期后的参考恢复。

四个 SDK 镜像的接收修复已分别本地提交：WebService `4305cf6`、SSH
`514d609`、RDP `06f1c18`、VNC `b57c789`；各自重组专项 9 项通过、零跳过。
本轮未推送、部署或修改已安装服务。P3 保持未完成。

### 桥接等待诊断

`runtime-20261128T182814837202Z` 仅开启数值诊断，记录限速付款、媒体
`send` 入队以及首片后的可靠公告等待累计峰值，未改变通道、分片、计时或
调度策略。峰值分别为 66、4422、3606 微秒，不能解释约 300 ms 的重组停顿。
120 秒测量期源 143.9930 FPS、解码 143.8606 FPS，零测量期缺口，门槛通过；
但预热期间仍发生一次普通消息缺口（35204 字节仅到 12288，无进展 329.5 ms）。
该轮与上一轮正式实现相同，仅多诊断，因此不是优化收益证明，也不能覆盖
上一轮 5 次缺口的失败。后续重点应是已入队 SCTP/UDP 的丢失和过期时序，
不能通过反复选取通过轮次宣布长期稳定。

新增 SCTP 实际端点正向对照：一个 4128 字节媒体分片丢失一个真实数据报，
继续发送后续分片，普通/即时 ACK 模式均能在 200 ms 前通过快速重传完整恢复。
完整库 191 项通过、1 项既有忽略。与整条消息丢失且无后续写入的 TTL/RTO
对照结合，只能区分快速反馈可用与必须等待超时的情形；还不能证明真实 TURN
缺口的具体丢包数量或时序。下一步需针对整窗/突发丢失建立相同分片尺寸的
确定性对照，并将实际传输诊断与缺口时间对应，不凭猜测修改全局 RTO。

整窗丢失对照现已完成：同一 RTO=200 ms，32 条 4128 字节消息先填满
拥塞窗口，丢弃实际在途数据报，50 ms 时再提交后续消息。首次超时前没有
新的发送或快速重传；201 ms 时，TTL=200 的原消息不能恢复，TTL=400 的
原消息能完整恢复。完整 SCTP 库 192 项通过、1 项既有忽略。这证明“有后续
应用写入”不足以保证快速反馈，但不能据此断言真实 TURN 五次缺口都为整窗
丢失。400 ms 只为下一步显式协商配置的实验依据，尚未改生产参数或证明
积压、控制延迟和参考链恢复达标。

### 显式恢复配置已接入，性能验收待执行

新增可选 `recovery400` 配置，契约与共享正反向量见
`protocol/media-recovery400.md` 和 `protocol/media-recovery400-vectors.json`。
主 DCEP 精确请求 `+media1.recovery400`，配套能力/媒体通道使用独立后缀，
hello TTL 与 normal 生命周期固定400 ms，接收普通消息无进展等待至少600 ms。
SDK `connectRTC` 通过 `mediaRecoveryProfile` 显式选择；默认仍为 legacy200。
历史v1资产和原200 ms校验不变，未改全局RTO、Backend布局或编码策略。

Native和六份浏览器SDK已同步；各自不同的RTC诊断/重连实现保持原有逻辑，
仅适配恢复配置。共享向量覆盖配置互换、未知配置、版本、预算、重复/转义重复
字段和数字语义；通道测试覆盖错误生命周期、跨配置通道、迟到普通消息完成与
有界无进展失败。Gateway嵌入适配器已重建，build检查和Go可执行文件构建通过。

Native完整110项通过、1项既有手工吞吐忽略，all-targets严格Clippy通过；
前端Gateway110、Desk75、WebService205、SSH/RDP/VNC各23项通过、零跳过，
前三者启用真实Rust WebSocket续传夹具。初轮Gateway因产物未重建失败已修正，
未将该轮或未启用夹具的跳过算为最终通过。

`artifacts/media-p3/recovery400-capability-probe.json` 的真实Edge/Native五组
探针通过，新增配置使用生产Peer/Bridge及浏览器MediaPeer校验通道与opaque
字节；Access为合成且拒绝业务请求，不是签名业务授权、桌面FPS或弱网体验证据。
下一步需将配置接入隔离签名桌面验收，比较健康长测、5Mbps、丢包、控制长尾
与积压；新配置尚未据此获准默认启用，P3及P4–P6仍未完成。

### recovery400 的签名桌面 TURN 长测未通过

Gateway入口现可显式接受 `media_profile=recovery400`。设备收藏入口、Global
和Edge页面规范化仅保留单个已知配置值；未知值与重复参数不转发，设备身份
处理不变。Viewer将该选择传入RTC协商，验收器检查实际Peer、hello、cap/data
protocol、normal生命周期和接收等待，不能只凭URL声称启用了新配置。

首轮 `runtime-20261128T184443845132Z` 在连接前因自有探针的防火墙提示遮挡
而停止，没有FPS测量。截图及精确PID/路径/启动时间核对后，仅结束该提示宿主，
未允许网络或修改防火墙规则。之后三轮 `184609620835Z`、`184853507718Z`、
`185020060375Z` 被实际配置检查拦下：入口规范化丢弃参数，仍为legacy200；
没有将它们计入新配置性能结果。已修正三条入口过滤路径并增加回归。

有效报告 `runtime-20261128T185446006223Z` 确认实际recovery400通道、TTL400、
wait600，120秒源143.9966 FPS、解码133.8108 FPS、7次普通媒体缺口，未通过。
缺口时无进展约610–630 ms、排队11–12条消息；部分消息缺失中间区间。
单轮不能断言统计回退或证明具体丢包原因，但已否定“留出首次超时恢复时间
就能满足当前健康长测”的充分性，不继续凭增加TTL/接收等待追求通过。
该配置保留为显式实验选项，默认200 ms不变，不宣布P3稳定或弱网体验改善。

Gateway完整auth/edgefront/viewerlaunch包测试及相关前端110项（真实续传夹具、
零跳过）通过；嵌入适配器检查与实际Go构建通过。后续先取得载体实际重传/
丢弃和反馈时序证据，处理突发/拥塞与参考链恢复，再做限速和丢包体验对照。

### 默认配置的实际 SCTP 恢复时序

新增可选 `SCTP_RECOVERY_DIAGNOSTICS`：只在真实快速重传批次、T3
超时及消息放弃时记录数值，进程最多4096条，不输出关联/流身份或负载。
包括UTC、当前RTO、拥塞窗口、在途字节、未确认chunk数/最早创建年龄、待发
chunk数、SACK/快速重传/T3累计计数。媒体缺口观察同步增加UTC，不改恢复决策。

默认legacy200的 `runtime-20261128T190047188671Z` 再次未通过120秒TURN：
源143.9932 FPS、解码140.7564 FPS、3次普通媒体缺口。78条恢复日志未达到上限，
包括57个快速重传批次事件、20个放弃事件、1个T3事件；批次/事件数不是丢包数
或放弃消息数。三次缺口前约225、178、327 ms均出现放弃事件，彼时累计T3为0；
当次附近最早在途消息年龄约299、228、208 ms，待发chunk数为0。唯一记录的T3
发生于第三次缺口之后，不能用“整窗丢失后等T3”作为本轮缺口的唯一解释。

因诊断有意不记录消息身份，时间相关不等于逐条消息因果证明；年龄也不是网络
RTT。下一步需核对快速恢复过程中的反馈/重传和后续丢失，而不是再次盲增TTL。
本轮严格Clippy与release构建通过，完整SCTP192项通过/1既有忽略；开启诊断的
两项单包/整窗真实端点对照均通过。没有修改生产RTO、期限或拥塞恢复决策。

### 实际 H.264 填充带宽已确认

继续观察发现多轮普通消息总长几乎固定为35204/35205字节，当前硬件路径使用
CBR。新增 `YOODESK_H264_NAL_DIAGNOSTICS` 仅在Desk业务端统计每类NAL字节，
不记录画面或改变数据、参考类别和传输策略；支持Annex B/AVCC，歧义及畸形
输入记unknown，不猜测类型。Connector仍不解析编码内容。

真实签名TURN报告 `runtime-20261128T190920484950Z` 的最后一次累计采样：
3488个编码piece、121601777字节，其中NAL type12填充为89608630字节
（约73.7%），type1为31908853字节，unknownFrames=0。该累计统计包含预热及
后置画面检查，不能误称全部来自15秒正式测量窗口，也不能据此外推所有内容。
这证实了此工作负载中大量带宽没有承载图像切片，为减少突发/丢失提供了明确
方向；尚未关闭填充、改编码器RC或删除任何NAL，不能声称带宽收益已经交付。

短测源143.9797 FPS、解码143.9249 FPS、门槛通过，不覆盖长期稳定性。新增
NAL统计测试覆盖填充/切片区分、两种封装、畸形和歧义；完整主机110项通过。
DLL构建通过（既有编译/链接警告保留），avcodec.lib SHA256与固定CI元数据一致。
下一步核对实际编码器的填充开关及重配置路径，或验证标准填充NAL去除的语义，
必须保留VCL/参数集原始字节、真实解码和画面检查、ACK/字节窗口一致性，再做
120秒健康及同条件限速/丢包对照，不用统计工具存在代替优化完成。

### H.264 NVENC 受限 VBR 候选与实际对照

`scripts/patch_hwcodec.py` 在固定 hwcodec 适配树中，仅将 FFmpeg `h264_nvenc`
的CBR请求改为VBR；平均目标和 `rc_max_rate` 均取现有SDK目标，重配置时两者
同步更新。不设额外固定码率，不改SDK QoS、分辨率、帧率、C ABI、媒体协议或
参考类别；其他编码器及HEVC不随此改动切换RC。没有在传输层解析/删除NAL。
原DLL保存在忽略工件 `desk-before-filler-vbr.dll`，用于同夹具的实际对照。

固定依赖重新构建引擎和DLL通过。候选短测 `runtime-20261128T191554958823Z`
143.9848 FPS、填充NAL字节为0；120秒TURN `runtime-20261128T191713255810Z`
源143.9989 FPS、解码144.0241 FPS，零测量期缺口/回退/解码及分片错误，像素
检查通过。浏览器码率采样中位7.152 Mbps；最后累计18718个piece无未知封装，
NAL12为0。这一轮证明该工作负载的实际效果，不代表多硬件或长期统计稳定。

增加可选的静态细线/文字/色块RGB裁剪对照（FPS测量后执行），旧版
`runtime-20261128T192210514990Z` 与候选 `runtime-20261128T192101091040Z`
的参考像素逐字节相同。PSNR分别29.5373/29.5059 dB，差-0.03135 dB；MSE
72.3359/72.8600。该指标覆盖RGB转换和压缩，仅是这个静态图案，不能声称所有
内容同画质或VCL逐字节相同。原始裁剪只含自有图案，保存在忽略的运行目录。

| 相同夹具场景 | 旧CBR DLL | 受限VBR候选 | 边界 |
| --- | --- | --- | --- |
| 5Mbps限速阶段平均解码FPS | 34.5434 | 65.3290 | 两轮配置均5Mbps/128KiB，实际两向合计约4.637/5.004Mbps |
| 解除限速后连续3秒恢复门槛 | 4.008秒 | 4.0069秒 | 未证明恢复时间改善 |
| 限速阶段控制查询最大耗时 | 317.9ms | 277.7ms | 单轮12次查询，不能推导统计延迟收益 |
| 随机丢包实际比例 | 4.9409% | 4.9715% | 相同5%/seed1，包序列/数量随编码变化 |
| 随机丢包平均解码FPS | 29.6807 | 52.6134 | 仅初轮观察，仍有参考链恢复停顿 |
| 丢包阶段控制查询最大耗时 | 245.1ms | 390.2ms | 此项没有改善，控制长尾继续验收 |

限速报告旧/新分别为 `runtime-20261128T192551807296Z` /
`runtime-20261128T192338759486Z`，随机丢包报告为
`runtime-20261128T193119480231Z` / `runtime-20261128T192916173460Z`。
两者中断800ms后均恢复，保持同一媒体通道、无回退/解码/分片错误，业务控制
查询成功。候选单独中断检查 `runtime-20261128T192739512155Z` 不包含随机
阶段，不能误计为随机丢包验收。测试的passed仍只证明对应门槛，丢包阶段没有
因此变成144FPS或低控制延迟已通过。候选收益保留，P3完整控制/共享限额/绑定
撤销等仍未完成，P4–P6继续按计划；本轮未部署、发布或推送。

### 填充修正后的延迟与撤销/绑定补验

`runtime-20261128T193549052535Z` 使用相同已校准UDP夹具、双向各50ms交付
延迟，30秒源144.0123 FPS、解码144.0076 FPS，零测量期缺口，保留媒体载体、
无回退/解码/分片错误。它是同机受控交付延迟，不是实际跨公网RTT证明。

协议撤销补验 `runtime-20261128T194307699123Z` 通过：禁用前额外签发一份
尚未使用的邀请，禁用停止原媒体/拒绝旧上下文，finally恢复设置返回200。
全新浏览器上下文和新RTC接入中，旧未使用邀请登录返回401/unauthenticated；
重新签发的邀请在同一新上下文登录200，真实Desk capabilities读取200。
没有把已消费邀请、旧Cookie或入口整体不可用误算成撤销通过。首轮
`runtime-20261128T193832875585Z` 在SDK未安装前发出请求，收到非JSON的
tunnel unavailable而失败；已改为显式等待生产attachViewer，并记录HTTP状态/
类型，不将该轮当作产品拒绝证据。邀请token只在内存/请求体，不写入报告。

新增 `DESK_ACCEPTANCE_MEDIA_INVALID_BIND=nonce|peer|flow|replay` 对实际已绑定的
媒体Peer发送合法线格式、但指定绑定错误的控制消息。四轮均通过：

| 模式 | 运行目录后缀 | Native实际拒绝原因 |
| --- | --- | --- |
| nonce | `194541711651Z` | media flow binding mismatch |
| peer | `194640314022Z` | media peer binding mismatch |
| flow | `194738889828Z` | media flow unavailable |
| replay | `194837567705Z` | media bind replay |

各目录前缀均为 `runtime-20261128T`。四轮均仅回退一次到可靠视频、同一业务
session及UDP代理ICE端点不变，恢复后三个连续秒达到目标FPS，控制查询200且
匹配原会话，无解码/分片错误。没有记录nonce/peer身份或控制负载。
这覆盖真实绑定拒绝及已授权连接故障隔离，不覆盖所有跨SID/代次/租期、资源
权限组合；共享中继限额及完整业务绑定矩阵仍待补齐。控制查询仍不代表真实
键鼠到目标应用处理的耗时，输入体验需要单独验证。P3及P4–P6保持未完成。

### 真实按键到应用/返回解码的初轮观察

新增可选输入探针，不替代输入实现：真实浏览器canvas的F4 keydown经现有
Desk输入通道注入自有实体Chrome窗口，目标页面只监听该固定测试键，要求
两端事件均为trusted；目标处理后在持续动画中改变中央512×512标记。每次
发键前确认自有窗口占有实体前台及桌面采样点；Viewer只取得逻辑canvas焦点，
不向其他应用发键。finally恢复丢包配置、释放键并移除自有监听。

每阶段10次，分别0%与配置5%/seed17。应用处理耗时用同机UTC毫秒差；返回
耗时用Viewer单调时钟观察解码canvas像素变化，包含轮询/读回开销，不是实际
屏幕呈现时间。读取像素安排在正式FPS测量后。passed仅表示真实输入交付与
返回标记可观察，不表示已满足低时延体验门槛。

| 版本/运行后缀 | 实际丢包 | 应用处理 中位/最大(ms) | 返回解码观察 中位/最大(ms) |
| --- | --- | --- | --- |
| VBR `195529707969Z` | 0% | 6.5 / 18 | 59.45 / 75.9 |
| VBR `195529707969Z` | 5.2867% | 5 / 210 | 139.4 / 2031.4 |
| 旧CBR `195727801023Z` | 0% | 5 / 14 | 64.95 / 97 |
| 旧CBR `195727801023Z` | 5.1707% | 41.5 / 724 | 238.1 / 1363.8 |
| VBR复验 `195932039388Z` | 0% | 3 / 10 | 59 / 88.6 |
| VBR复验 `195932039388Z` | 5.2873% | 45.5 / 732 | 443.95 / 1174.4 |

目录前缀均为 `runtime-20261128T`。首轮报告中位数误用偶数样本的上中位数，
以上按保留的原始10条样本重算为两中间值平均，原报告不改写；后两轮已修正。
仅10条样本的经验P95等于最大值，不能据此推导总体分位或统计改善。

复验增加每次输入UTC及媒体缺口差值：最慢一次应用处理732 ms、返回观察
1174.4 ms，期间出现普通媒体缺口（304.2 ms无进展，收到7030/11126字节）。
丢包阶段共6次缺口，保留媒体通道、零回退/解码/分片错误，同一业务会话。
时间相关不能精确归因到某个编码帧。三轮波动说明不能用平均FPS改善替代输入
体验通过：上行可靠输入长尾和下行参考链恢复都仍需处理。

源码核对表明目前SDK `OPTION_REFRESH` 通过退出并重建编码器产生新起点，
而非原编码器直接请求IDR；固定FFmpeg NVENC具有 `forced-idr`、`nonref_p`
选项声明，但尚未接入/实测这些新能力，不能据此宣称P4完成或硬件具备LTR。
下一步在实际编码/解码验证下适配准确IDR及依赖恢复，同时继续定位输入方向
长尾；共享限额、完整授权矩阵、P4–P6仍在原目标范围。

### 直接 IDR：实际编码与新解码器验证

新增可复现 `scripts/patch_nvenc_idr.py`，由hwcodec和引擎准备脚本调用。
仅FFmpeg VRAM持有的H.264 NVENC实例支持直接请求：初始化校验 `forced-idr=1`，
下一次输入设置I图类型，只有 `avcodec_send_frame` 接受输入后才消费请求；
send失败/EAGAIN保留请求，后续每个复用池slot重置图类型，不能残留强制I。
Rust包装使用创建时私有类型标记派发FFI，不依赖调用方可修改的public ctx。
其他驱动/格式返回不支持，实际错误传播；软件编码器回归覆盖默认不支持。

Bridge沿用既有缓存/在途额度清理、waiting_key和refresh_at旧帧隔离，但通过
新的进程内 `OPTION_REQUEST_IDR` 通知编码线程。支持时保留编码器/采集/QoS
状态；不支持时转交原有 `OPTION_REFRESH` 路径。上游硬刷新仍优先并维持原
重建语义，未把分辨率/设备等其他刷新需求改成仅IDR。插件及yd_engine外部
C ABI、线格式、TTL、码率策略不变；hwcodec内部增加请求函数，不宣称LTR。

实际报告 `runtime-20261128T201936571796Z` 中，三次请求各产生新type-5 IDR
（NAL字节增量45095/43865/44207），媒体epoch每次恰好+1，Decoder generation
重置后的输出计数增长，后一秒无多余关键起点，像素/错误检查通过。观察到的
请求到新解码输出为30/28/25 ms。可选有界诊断共3次encoder-created、15次
IDR-input-accepted，首次accepted后无encoder-created；包含启动和后续弱网
请求，不将15次全算成显式三次。早期 `runtime-20261128T201452029867Z` 只验证
了接口原型；随后完成独立内部信号隔离，不用该原型结果替代最终版本。

相同夹具的直接IDR前VBR DLL对照 `runtime-20261128T202146629587Z` 三次
重建为201/190/200 ms，IDR NAL字节19053/18561/18973。直接路径明显缩短
这三次观察，但NAL数据约44 KB而非19 KB；它不是总恢复流量（未计参数集、
封装、重传等），也不是同一逐帧内容/同画质的完整对照，不宣称所有弱网都改善。

最终版本120秒TURN `runtime-20261128T202402561382Z` 源144.0032 FPS、解码
144.0132 FPS，零测量期媒体缺口/回退/解码/分片错误；后置三次直接IDR也通过，
请求到新解码观察31/31/25 ms，type-5增量45155/45062/46175字节。

同轮较早的真实输入探针 `201936571796Z` 在5.2746%丢包下，10次应用处理
中位45/最大389 ms，返回解码观察中位322.8/最大704.9 ms；仍6次普通媒体
缺口，无回退/解码/分片错误。仅一轮小样本，未解决输入长尾或任意参考帧丢失。

强制软件编码、30 FPS配置的兼容复验 `runtime-20261128T203350723122Z`
29.9412 FPS通过，三次走原重建路径产生真实type-5并启动新解码器（观察
186/167/218 ms），没有伪称软件支持直接IDR。前一轮 `203010149071Z` 三次
功能检查通过，但29.9283 FPS被 `ceil(30*0.985)=30` 的零容差误判，失败报告
保留。夹具现使用 `max(target*0.985,target-2)`：30门槛29.55，144仍严格142，
3项回归覆盖计数窗口边界、拒绝低于142及全部目标的容差边界；未放宽144门槛。

固定SDK引擎/DLL重建通过，视频专项26项、主机110项通过（既有编译警告保留）。
P3共享限额/完整权限矩阵/控制长尾仍未完成；P4依赖元数据、非参考/LTR能力、
恢复字节与停顿完整比较，P5及P6均继续保留。没有部署、推送或修改已安装服务。

### 非参考帧选项未产生输出；驱动能力与实现分开验证

H.264数值诊断扩展为VCL的nal_ref_idc字节桶，以及含参考/仅含非参考VCL的
piece数；SEI等非VCL不能被误计为可丢弃图片。IDR的参考标志为0视为未知输入，
封装歧义仍不分类。这些统计不改变帧类别、载体或编码数据，也不验证完整slice
语法。新增回归覆盖混合VCL、非VCL及无效IDR，主机111项通过。

新增默认关闭的实验 `DESK_ENGINE_NVENC_NONREF_P=1`，只为FFmpeg h264_nvenc
设置现有nonref_p选项；设置失败明确返回初始化错误，H.264 NVENC调用方不再
忽略rate-control配置错误。没有将此实验列为已交付的丢帧优化。

同一二进制的实际签名桌面结果（统计为累计，包含预热/后置检查）：

| 运行后缀 | 配置请求 | 解码FPS | 参考/非参考piece | 未知封装 |
| --- | --- | --- | --- | --- |
| `204846640613Z` | 默认40Mbps，nonref关闭 | 144.0634 | 2904 / 0 | 0 |
| `204944993421Z` | 默认40Mbps，nonref开启 | 143.9356 | 2904 / 0 | 0 |
| `205437791986Z` | 请求2Mbps，nonref开启 | 143.9726 | 2893 / 0 | 0 |

前缀均为 `runtime-20261128T`。第三轮SDK实际报告目标2640kbps，不能误称
精确2Mbps输出或网络限速。三轮均通过健康/实际IDR检查，Cpp accepted事件
确认仍使用支持直接IDR的FFmpeg NVENC，而非据零计数猜测它已退到其他编码器。
所以选项设置不报错也不足以证明可丢弃帧生效，尚未进行非参考丢帧解码验证。

新增独立只读NVENC能力查询工具，仅从System32加载编码API，打开/关闭自有
D3D11查询会话，不编码图片。最初“只有一张NVIDIA适配器”的假设因枚举到2个
适配器而被拒绝；现根据主输出HMONITOR找到唯一所属适配器，不任意挑第一个。
`artifacts/media-p3/nvenc-capabilities.json` 实际查询全部status=0：最多4时域层、
分层P/Temporal SVC支持、最多8个LTR帧、帧内刷新/单slice帧内刷新和参考图片
失效均声明支持。它只是H.264驱动能力，未证明当前编码配置或浏览器可用LTR。

源头缺口继续核对：固定FFmpeg 7.1.1只公开自动nonref_p，现有输出处理还未
列出NV_ENC_PIC_TYPE_NONREF_P分支；尚未在实际流中遇到该输出类型，不据此
宣称它导致了上述零计数。下一步需要接入明确的原生NVENC逐帧参考控制或时域
配置，并用真实输出/独立解码丢帧验证，再定义版本化依赖元数据；不重解释v1
的普通帧语义，也不靠全视频可靠或增加等待时间代替参考恢复。P3–P6未完成。

### 原生逐帧参考实验：真实非参考P与解码跳帧对照

新增可复现 `scripts/patch_nvenc_reference.py`，默认不启用、不改变FFmpeg优先
策略。显式 `DESK_ENGINE_NVENC_REFERENCE_MODE=native|manual` 才探测/选择原生NVENC：
前者为原生基线，后者enablePTD=0、首帧IDR、随后交替提交参考/非参考P，单参考
DPB。实际传入NV_ENC_PIC_PARAMS（上游原有代码创建timestamp但未传给EncodeFrame）。
未向SDK12.1已标为reserved3的旧frameNumSyntax槽写值；不依据过时说明填保留位。
实验使用SDK目标的VBR平均/峰值，重配置时同步更新，禁用填充；校验单缓冲，
不把当前输入时间误当重排/延迟输出时间。没有启用LTR或更改v1媒体语义。

两轮早期 `211946876088Z` / `212541370125Z` 虽有约144FPS画面，却被真实原生
输出标记检查拒绝，不能算原生生效。排查发现SDK有FFmpeg优先后的同适配器
去重、上层FFmpeg-only过滤；实验模式改为真正探测/选择原生H.264，而非只改
最后的优先级，并在互操作查询前初始化CUDA。默认过滤/策略保持原样。

真正生效后，初轮原生/手工模式 `213200544301Z` / `213300671009Z` 都仅约
8FPS；后者已输出134个非参考/133个参考piece，但不作为性能通过。ULL及
zeroReorderDelay单独候选 `213713468377Z` / `213813933681Z` 仍失败；ACK中位
约1091ms、约12帧在途、解码保留13帧，不能靠加窗解决。补齐H.264 VUI的
bitstreamRestrictionFlag、明确I/P零重排声明后，`214236234714Z` 原生基线
144.0304FPS通过；`214333555043Z` 手工参考144.0876FPS、2350个piece恰好
1175参考/1175非参考、未知0。以上均为短测，保留全部失败结果，未放宽142门槛。

新增独立真实WebCodecs对照探针，正式FPS结束后才激活：生产解码器照常解码/
确认全部帧；第二解码器从新IDR开始，仅跳过明确nal_ref_idc=0、slice_type为P
且无配置/SEI/未知NAL的画面。按相同timestamp比较保留画面的完整本机格式解码
平面哈希，检查格式/尺寸/长度一致。像素及哈希不输出/落盘，最多2个比较目标、
4个有界异步复制，每帧最多64MiB；不中断的一代解码器至少20次比较/10次丢弃，
任何解码错误/重置/重配置或差异都失败。分类3项回归覆盖参考/I/B/配置/混合/
畸形和Annex B/AVCC歧义。它不是靠修改产品ACK或重组器伪造成功。

早期同步RGB块采样 `214825170174Z` 虽无差异，但共出现16次编码器创建，未
满足连续链证据，未作为最终证明。异步完整平面对照 `215413853163Z` 在单一
不中断解码代次跳过40个非参考P、21个对应参考画面完全一致，无错误，8秒
正式测帧143.8494FPS。最终峰值重配置适配后复验：默认路径
`runtime-20261128T220227246541Z` 144.0805FPS；实验路径
`runtime-20261128T220322281096Z` 144.0278FPS，跳过36个非参考P、比较21个
参考画面，完整平面零差异/零错误，复制任务已排空。

引擎/DLL重建、主机111项及视频专项26项通过。该结果仅验证这台Windows机器
上实验编码流及单代次跳帧基础，不是完整内容画质、长期POC/编号回绕、丢包/
多观众或LTR恢复证明。当前默认仍FFmpeg+直接IDR，原生实验尚未接入直接IDR
接口，刷新仍用既有重建；未提升默认或声称弱网收益已交付。

下一步定义并实现版本化依赖元数据与有界丢弃回执，保护参考链且允许已证明的
非参考画面跳过；SDK额度释放须区别真实解码与丢弃，Connector保持编码不透明。
v1不能被默默重解释为“所有普通画面可安全跳过”。LTR逐帧标记/选择、失效反馈、
共享限额/完整权限/输入长尾、多观众与编码协商均继续留在P3–P6范围。

### 依赖v2契约与丢弃额度基础（尚未运行时启用）

新增 `protocol/media-lane-v2.md`、控制/丢弃JSON Schema及41组共享正反向量，
七仓协议文件同步、六SDK新增独立v2边界模块。v1资产/语义不改，运行时尚不
请求/声明media2，不能把这些单元测试说成三端协商互通或弱网收益。

候选采用YMW2 Backend头36字节、YDM2分片头40字节，独立DCEP/WS名称。
每WS正u64消息ID连续且不复用；required指向同代最近必需消息，可丢弃消息不
推进该链。新起点epoch递增、required=0；其他依赖必须是已验证的前驱，错误
不能推进状态。具备已交付前驱的后续完整消息可跳过链条证明不必需的缺失画面，
不能跳过缺失必需前驱。Connector只验证通用字段，不读取编码/业务payload。

回执使用同一已认证WS上的 `media_drop/v=2`，只给epoch及最多16个排序唯一
u64字符串ID，不接受客户端PTS或参考标志。必须先由有界、流实例/epoch所有
的Host账本验证已fetched且被源头确认可丢弃，再释放SDK额度；未来/引用帧/
未知/跨代回执不能影响新额度。旧代/已处理重复的无操作不是新图片接纳。
启动阶段仍保护到首次真实解码；发送丢弃回执必须先于后续保留画面的解码ACK。

新增SDK内部Window丢弃单帧/原子批量操作：拒绝bootstrap、未fetched、未知/
重复/乱序及超16成员，任一成员错误不部分释放；仅移除目标字节/帧，不构造
Ack、不变更启动状态、延迟基线或解码保留数，并中止不再连续的容量测量。
有空间后最多唤醒一次已阻塞SDK。接口尚无网络入口，只有未来的认证帧账本
可以调用，不能把原始客户端PTS直接接入。

41向量由Rust与六份JS边界代码共同验证，覆盖v1 magic拒绝、64位精度、
依赖自环/未来/空前驱、保留位、字节溢出/范围、创建时间、重复/转义重复字段、
回执排序/数量与类型；状态回归覆盖必需链和失败原子性。六前端共471项通过、
零跳过（真实Rust续传夹具启用），Native严格all-targets Clippy通过。
仍须完成cap控制编解码/协商、Sender桥接、接收状态机、Host帧账本与认证回执
接线、实际额度/API互通，再做真实丢包/限速/故障/撤销验证。P3–P6未完成。

最终检查：窗口专项14项通过（含原子批次），主机113项、Native完整112项
通过/1项既有手工吞吐忽略，严格Clippy及引擎/DLL重建通过。新公共边界类型
文档补齐，编译警告保留。追加检查曾因漏传SDK/libclang环境失败，补齐后重新
执行通过；不把未成功链接的检查算通过。当前未暴露原始PTS丢弃入口。


### Dependency v2 receiver implementation (2026-11-29)

The unadvertised `media-receiver-v2.js` candidate is synchronized across Gateway,
Desk, Webservice, SSH, RDP and VNC. It requires an authenticated flow whose sender
has already validated contiguous message IDs and the required-picture chain.
It retains v1 memory/range/message budgets and leaves v1 source unchanged.

A completed later picture may bypass missing disposable IDs only when its required
parent has been delivered. Known conflicting required descriptors fail closed.
Drop callbacks run synchronously, in batches of at most 16 sorted decimal IDs,
before later picture delivery. Retired IDs cannot allocate memory again. Sparse
skips above 64 IDs request recovery instead of amplifying receipts. Announced final
disposable pictures can expire without requesting a new epoch. Reliable missing
parents/start retain the 800 ms recovery allowance. Callback failure/reentry closes
and releases memory; callback close prevents subsequent decoder delivery.

Verification: each of six SDK copies passed 23 focused tests (12 new receiver-v2,
9 unchanged receiver-v1, 2 wire-v2), zero skipped. Coverage includes missing parents,
all-lost and partial disposable pictures, contradiction rejection, receipt ordering,
batching, exact u64 IDs, sparse IDs, callback failure/close/reentry and startup wait.
This is unit evidence only: runtime negotiation, authenticated host discard ledger,
receipt transport and end-to-end network-loss verification are still pending.
No v2 product entry point or installed service was enabled by this change.


### Host discard ledger candidate (2026-11-29)

`src/http/media_discard_v2.rs` now provides a bounded, non-cloneable per-WS ledger.
Only host-classified, actually fetched pictures can be registered, with source-order
validation and strictly increasing host PTS. Receipts resolve IDs to host PTS; they
cannot nominate PTS. Entire batches are rejected before the SDK call if a member is
required, absent, settled, out of epoch, duplicated or noncanonical. Each active
epoch requires a successful genuine decoded ACK before discards. SDK failure keeps
the full ledger intact; successful discards cannot be replayed. Decoded ACKs retire
only an exact known fetched PTS and its prefix after the SDK operation succeeds.

The production SDK window is included directly in host tests: discarding IDs 2 and
4 releases their 600 bytes, and the subsequent decoded ACK for ID 3 counts exactly
one frame / 300 bytes. A mixed disposable/reference batch changes no SDK credits.
Full Desk host suite: 134 passed, zero skipped. Full frontend suites: Gateway124,
Desk89, Webservice219, SSH37, RDP37, VNC37 (543 total), zero skipped.
Host test log: `artifacts/media-p3/v2-ledger-host-tests.log` (ignored local artifact).

This is a candidate primitive, not completed authentication integration. No live
WS owns this ledger yet. Runtime wiring must create it inside the authenticated
stream lifecycle and serialize receipt/decoded controls. The existing v1 SDK ACK
returns success even for ignored PTS; v2 needs a strict accepted-ACK operation before
using SDK success to open an epoch. Cached/replayed pictures must not fabricate
fetch ownership. The sender must retain bootstrap pictures reliably until the real
epoch decode ACK. SDK bridge, source classifier, negotiation and network-loss tests
remain required before advertising v2. No installed service or E:/YooDesk was changed.


### Strict SDK control bridge (in progress, 2026-11-29)

The internal engine bridge now distinguishes v2 accepted ACKs from ignored PTS,
while retaining v1's historical ignore-success behavior. A separate bounded discard
operation releases SDK window ownership without updating decode feedback or metrics.
The host wrapper and authenticated worker RPC carry both operations; existing
connection/generation checks apply, and malformed discard lists are rejected before
SDK dispatch. Session wrappers recheck endpoint liveness under the media lock.
These are internal SDK symbols. Existing plugin ABI signatures remain unchanged;
no HTTP controls were added.

The actual bridge regression verifies bootstrap refusal, atomic unfetched-batch
refusal, replay/stale ACK refusal and unchanged metrics/feedback on discard. Full
SDK tests: 47 passed, one pre-existing manual test ignored, Cargo exit 0. Log:
`artifacts/media-p3/v2-strict-engine-full-tests.log`. SDK static-library rebuild succeeded. The host feature build linked successfully;
malformed-batch dispatch and worker-generation rejection tests each passed. The
first dedicated worker test invocation lacked VCPKG_ROOT and failed at link time
(avcodec.lib); its log is retained as v2-strict-worker-generation-tests.log. The
corrected run passed in v2-strict-worker-generation-final-tests.log. The strict bridge resolves the
API gap noted above, but runtime v2 capability advertisement is still disabled.

DLL release rebuild also passed (v2-strict-dll-build.log); existing build warnings
remain. Product v2 negotiation, stream-ledger ownership and real network receipts
are not enabled. No live FPS measurement was performed for this bridge-only change.


### V2 capability codec and browser channel manager (2026-11-29)

V2 capability control codecs now exist in both Rust and JavaScript. They enforce
exact fields, duplicate/escaped-duplicate rejection, nonzero peer/nonce, fixed
200 ms profile, u64 decimal IDs and valid required-parent semantics. A new shared
`protocol/media-control-v2-vectors.json` contains 56 valid/invalid cases, including
v1 rejection and exact IDs above JavaScript's safe integer range. Seven copies of
the vectors and Rust source are byte-identical; historical v1 assets are unchanged.

The separate unadvertised `media-peer-v2.js` binds only v2 capability/critical/normal
channels, validates all envelope identity/dependency fields against fragments, and
passes drop receipts to a required synchronous stream-enqueue callback before
later picture delivery. Callback failure closes the affected flow without handing
the retained picture to the decoder. V1 channels and 400 ms substitution are rejected.
A strict full-WS v2 boundary decoder preserves complete opaque payloads.

Verification: frontend full suites Gateway129, Desk94, Webservice224, SSH42, RDP42,
VNC42 (573 total), zero skipped. Rust no-default-features library suites on the
explicit Windows target: Desk135, Connector85, zero skipped. Both languages passed
the same 56 control vectors. Browser channel tests use synthetic channels; these
are not real WebRTC/network-loss evidence. Product entry points do not import the
new peer yet. Native v2 channel provisioning, host stream envelope/classifier/ledger
wiring, reliable receipt forwarding, fallback and real loss acceptance remain pending.


### Native v2 Backend reader (2026-11-29)

Connector now has an explicit `read_binary_v2_prefaced` reader for a WS whose
upgrade has selected v2. It shares the original peer/global memory permits, keeps
payload opaque, and validates WS/envelope/required-chain metadata before body
allocation. Source-order state commits only after the full body arrives. Reliable
class-4 frames do not consume media IDs. Cancellation or truncated input restores
both memory permits without advancing the chain. There is no magic-byte fallback
or reinterpretation of a v1 frame. A cloned validator stages atomic acceptance.

Six Backend-reader tests passed (three v1, three v2), including exact byte
preservation, shared budgets, v1 rejection, invalid source IDs and cancellation
followed by a valid retry. This reader is not yet selected by the authenticated
upgrade/bridge path. Flow provisioning, v2 fragment/announcement forwarding and
host/browser stream wiring remain pending; no runtime capability was enabled.

Connector library strict Clippy also passed on the explicit Windows target with
no default features and `-D warnings`. The first Clippy invocation could not locate
the cargo-clippy subcommand; adding the installed toolchain bin to PATH resolved it.


### Native v2 negotiation and forwarding (2026-11-29)

Connector now recognizes the explicit main-channel `+media2` request. V2 peers use
v2 capability/critical/normal protocols, reliable unordered critical delivery and
unordered TTL200 normal delivery with the existing bounded channel send buffers.
V2 hello and bind use the strict v2 codec; peer ID, nonce, flow, carrier and full
Access identity remain checked by the existing stream lifecycle. V1 and recovery400
continue through their original codecs. A v2 bind cannot be decoded as v1.

The authenticated HTTP upgrade path requires the WS media version to match the
registered peer. Mixed v1/v2 offers are rejected, and a Backend selecting a different
media version is refused. The bridge sends v2 ready, retains Backend-owned message
IDs and required parents, and forwards v2 fragments and frame announcements. Opaque
class-4/control data remains on the original reliable stream. Reverse-direction
receipts still traverse the existing metered reliable byte bridge; Connector does
not parse RustDesk, codec data or client discard claims. Fragment and reliable bytes
retain the original shared SID buckets and lease/cancellation scope.

Nineteen media tests passed, including real Native channel protocol/reliability
configuration, cancellation/reaping, forged resource refusal and carrier replacement.
All-target strict Clippy passed on the explicit Windows target. Full Connector
regression is recorded in `artifacts/media-p3/v2-native-bridge-full-tests.log`.
No browser product entry point requests v2 by default and Desk does not yet serve
v2 media WS. Host source classification/envelope/ledger/control wiring and end-to-end
WebRTC/loss/fallback acceptance remain required. No runtime 144 FPS claim is made
for this new path from unit/channel-property tests.

Full Connector regression completed: 118 passed, zero failures, one pre-existing
manual throughput test ignored; Cargo exit 0.


### Host source classification (2026-11-29)

The host-only `media_source_v2.rs` classifier conservatively recognizes bounded,
unambiguously framed H.264 non-reference P slices (slice_type 0/5, nal_ref_idc 0).
It handles Annex B and four-byte AVCC lengths; framing ambiguity, parameter sets,
SEI, unsupported slice types, malformed prefixes and parse-budget excess remain
required. AUD/filler without a P slice is never proof. Metadata with invalid
reference bits is retained. Parsing is capped at 32 MiB, 4096 NALs and 64 RBSP
prefix bytes per slice. Four focused tests passed; the classifier is not called
from product stream selection yet.

Source inspection found that SDK poll can return cached/replayed keyframes even
when that PTS no longer owns pending window credit. The original `fetched(pts)`
marker intentionally does nothing for an absent PTS. Before enabling v2, the host
must distinguish actual fetched ownership from cached replay rather than infer it
from poll success. Strict ACK/discard refusal is a final guard, not a replacement
for accurate ledger admission. Frame classification alone does not authorize any
credit release. Host WS negotiation/envelopes and authenticated ledger/receipt
wiring remain pending, followed by real 144 FPS/loss/recovery acceptance.

Full Desk no-default-features host library suite passed: 139 tests, zero skipped
(v2-source-host-tests.log). These are synthetic classifier/host tests, not new
real encoded-plane or network-loss evidence.


### SDK ownership snapshot and guarded admission (2026-11-29)

An internal SDK ownership query now distinguishes a fetched pending PTS from
unfetched, cached/settled or absent PTS without mutating window credits, metrics or
feedback. A missing/closed SDK connection remains an error, rather than false
success. The host and authenticated worker wrappers carry the boolean result with
the original connection/generation and endpoint checks. No HTTP or client PTS API
was added. The existing SDK bridge regression covers live, unfetched, absent,
ACKed, discarded and removed-connection ownership results.

The ledger's runtime admission helper queries ownership before registering a
picture. False or failed queries do not consume a source ID or epoch. Direct
unchecked registration is now private to the ledger implementation. A snapshot
is not a reservation: final strict ACK/discard still revalidates atomically under
the SDK cache lock, and authenticated stream ownership/lifecycle must still be
wired before enabling v2. Host full no-default-features library suite: 140 passed,
zero skipped (`v2-owned-host-tests.log`); SDK focused bridge test passed
(`v2-owned-bridge-tests.log`). SDK rebuild/host feature-link validation follows.

SDK static-library rebuild, host feature link, dedicated worker-replacement test
and release DLL rebuild all passed. Logs: v2-owned-engine-build.log,
v2-owned-worker-tests.log and v2-owned-dll-build.log. Existing build warnings
remain. No new real FPS or loss measurement was run; v2 stream admission is still
not enabled at product entry points.

## 2026-11-29 resumed v2 integration and actual-loss evidence

Product entry points now explicitly select `media_profile=dependency2`; the host
requires `YOODESK_MEDIA_V2=1` and `desk-engine`. v1 remains the default. The stream
ledger sweeps only SDK-expired mappings on a new keyframe, preserving owned old
ACKs without marking the new epoch decoded. All v2 blocking operations retain the
exclusive subscription lease through actual completion, including cancellation
of the WS waiter. Final SDK-feature host library suite: 152 passed, zero failed,
7 ignored; DLL rebuild passed (`v2-loss-cancel-host-tests.log`,
`v2-loss-host-build.log`).

Actual authorized browser/Native/Host smoke passed on STUN, relay/relay TURN, and
resumable WSS-to-STUN switching. Refresh, invalid-receipt rejection and reliable
video fallback preserved the business session. On the resumable path, the same
reliable video WS survived carrier switches and produced new decoder output after
refresh. Runtime evidence is listed in `video-network-handoff.md`.

The final actual-loss run is
`gateway/scripts/desk_acceptance/runtime-20261128T234838072921Z`:

| Evidence | Observed result |
| --- | --- |
| Encoder | Actual native NVENC production callback, manual reference experiment, requested 30 FPS, zero decoder reorder delay |
| Carrier | Actual STUN selected pair prflx/host, real opaque UDP proxy |
| Impairment | Configured 10% random datagram loss, seed 7823; observed 10000.8315 ms |
| Network | 250 datagrams dropped, zero queue-overflow drops |
| Dependency recovery | Epoch remained 4; decoder output count 20 to 152; zero decoder/fragment errors or loss-stage fallbacks |
| Discard path | Browser generated 6 receipt messages; authenticated host ledger and strict SDK discard settled exactly 6 pictures |
| Forgery and business continuity | Subsequent unfetched-ID receipt rejected, reliable video fallback retained the business session, authenticated session query returned 200 |

`media-smoke.json` contains the result; `media-smoke-builds.json` pins binaries,
product adapter, runner and UDP fixture sources. Optional bounded
`media_v2_summary` proves successful SDK settlements, not merely browser receipt
generation; rejected calls do not increase its counters. No screen pixels or
credentials are saved by this smoke runner.

This is the first actual network-loss/receipt/SDK-settlement evidence for the
explicit manual-NVENC experiment. It is not an FPS or pixel-quality comparison,
default-encoder acceptance, input-latency result, LTR result or public-network
test. The actual-FPS fixture still rejects the desktop center owned by
`Shell_SystemDialog`; that ownership requirement was not weakened. P3 shared SID
file/video contention and the full permission/revocation matrix, P4 pixel/traffic
comparison and LTR, P5 multi-viewer isolation and P6 codec acceptance remain open.

## 2026-11-29 shared-SID file/video contention and fragment coalescing

The Windows TURN probe now runs simultaneous 8 MiB upload/download inside the
same authenticated Desk business session, with both signed directions fixed at
1048576 B/s. Two different synthetic file contents are used; the second upload is
also downloaded and SHA256-verified after the concurrent phase. All synthetic
files remain in the isolated runtime directory and are cleaned through the
production API. Session-control GETs and actual v2 decoder output continue.

Fresh media original-WS bytes and the newly-created file download are counted
together, excluding pre-window media and 40-byte fragment metadata. The finite
window includes the existing 200ms bucket burst and 150ms observation margin,
plus 4096 bytes. Missing timestamp prefixes conservatively undercount; bounded
prefix reassembly handles tiny/out-of-order fragments. This is positive evidence
for this workload, not a proof of every quota path or network environment.

The baseline runtime-20261129T000248244352Z passed this concurrency check but its
last cumulative diagnostic contained 51866 under-64-byte media fragments. The
sender now coalesces credit within the same FIFO/direction bucket: at most 1KiB,
scaled down to about 10ms of credit rounded up to a whole byte at low rates, and
clamped to the remaining fragment and bucket capacity. It never pads payload or
grants extra credit; direct/unlimited bypass and reservation cancellation/refunds
remain covered. Final Native full suite: 123 passed, zero failed, one existing
manual probe ignored; strict all-target Clippy and release build passed.

| Final runtime | Concurrent file download + fresh media | Concurrent interval | Business GETs / observed max | Decoder outputs | Last cumulative under64 |
| --- | --- | --- | --- | --- | --- |
| runtime-20261129T000953281978Z | 8388608 + 685979 bytes | 8605.4ms | 70 / 57.4ms | 147 to 285 | 3 |
| runtime-20261129T001217325785Z | 8388608 + 578663 bytes | 8534.2ms | 70 / 32.4ms | 142 to 269 | 1 |

Both final runs used actual relay/relay candidates, retained the same signed SID,
business session and active media flow, verified both file contents and cleaned
all files. The observed totals remained below their stated rate/burst/margin
envelopes. Subsequent invalid receipt rejection and reliable-video fallback also
preserved the business session. No decoder/fragment errors occurred. The workload
includes an extra file verification compared with the baseline; these finite
observations do not establish statistically significant input-latency gains.

Earlier failures remain recorded: runtime-20261128T235631738328Z failed during
the initial file probe with insufficient error detail; runtime-20261128T235844155321Z
fell back during refresh before file work began. That refresh timing issue still
requires controlled reproduction; the positive runs do not explain it. Full
permission/revocation coverage, true input latency, default 144FPS/pixel-quality
acceptance and the remaining P4-P6 requirements remain open.

## 2026-11-29 controlled late-decoder-ACK recovery

The real-browser fixture held a genuine decoder ACK from epoch 4, requested one
refresh, waited for actual decoder output in epoch 5, and then released that ACK
on the original authenticated WS. Before the fix,
runtime-20261129T001930528379Z fell back with `lastRejection=ack-ledger`.

After successful SDK refresh, the host now retains at most 64 retired source PTS
proofs, also populated by the existing SDK ownership sweep. An exact member can
be consumed once as a late ACK without calling the SDK, altering decoded epoch
or producing ACK/latency/QoS samples. Unknown/cross-stream/settled/replayed ACKs
still fail, and new epochs still need genuine strict SDK ACKs. Discard receipt
validation is unchanged. Successful refresh and ledger retirement share the same
bounded blocking operation, stream lock and subscription lease.

Final SDK-feature host suite: 155 passed, zero failed, 7 ignored; DLL rebuild
passed. Real SDK Window.clear/ack regressions cover old ACKs before/after the new
key and after the new genuine ACK, bounded history and replay, SDK statistics and
bootstrap protection. A supplemental ownership-sweep atomicity assertion has its
own focused test log.

| Runtime | Selected carrier | Epoch | Late-ACK result |
| --- | --- | --- | --- |
| runtime-20261129T002538269003Z | STUN | 4 to 5 | Decoder output 18 to 35, media retained, zero fallback; SDK ACK count 34, retired ACK count 1 |
| runtime-20261129T002708284628Z | TURN relay/relay, 1 MiB/s each way | Exactly 4 to 5 | Decoder output 21 to 37, no new gap/fallback, same business session; SDK ACK count 36, retired ACK count 1 |

Both retain the existing subsequent forged discard rejection/reliable-video
fallback check. This fixes the controlled race; historical failures without
enough diagnostics remain unclassified. Full permission/revocation coverage,
real input latency, default 144FPS/pixel-quality acceptance and P4-P6 remain open.

Revocation evidence (2026-11-29): isolated TURN relay/relay at 1 MiB/s each
direction passed local protocol disable (runtime-20261129T003723738826Z) and
remote-access disable (runtime-20261129T003848171229Z). A pending 16 MiB upload
had 262144 staged bytes; revocation closed old video channels, stopped decoding,
rejected upload/file requests (409/403), and cleaned SDK staging before shutdown.
Restore did not revive old credentials or invitations (401); fresh login and
capabilities returned 200. Those runs do not check fresh decoder output.

runtime-20261129T004531131913Z additionally proves real fresh-context video
output after remote-access restore (2 decoded frames, zero decode/chunk errors),
while old authorization remains 401 and old video remains closed. The route
Peer/capability channel can remain open under its independent transport grant;
the original failed whole-Peer-close assertion is retained in
runtime-20261129T003430973970Z and is not evidence of authorization resurrection.
These two local toggles do not complete the permission/revocation matrix.

Protocol-disable restoration also passed with fresh real decoder output in
runtime-20261129T004901725044Z: 2 fresh decoded frames, zero decode/chunk errors,
old authorization 401 both after restore and after fresh login, old invitation
401, upload/file 409/403, staging cleaned. Old decoder output drained from 23
to 24 then stopped; the check permits already submitted decoder work to drain.
The tightened probe requires HTTP 401/403 rather than accepting Peer closure as
proof of authorization denial. Runner exited zero.

Logout passed in runtime-20261129T005059021623Z using the production request
wrapper, without UI-side proactive disconnection. At 262144 staged upload bytes,
logout closed old video/WS, stopped decoder output at 24, interrupted upload
(observed 502), rejected subsequent file access with 401, and cleaned staging.
Old authorization remained 401 after fresh login; old video stayed closed.
Independent unused invitation remained valid (200), fresh capabilities were 200,
and a fresh video context decoded 4 frames without decode/chunk errors. Runner
exited zero; two shared-IO helper regressions passed. This proves basic logout
cleanup, not uninterrupted operation of a second already-authenticated viewer.
The interrupted-upload 502 is recorded, not claimed as ideal user-facing error
semantics. Password change, lease expiry and the full isolation matrix remain.

Two-browser logout isolation passed in runtime-20261129T005248215935Z. An
independently authenticated second video viewer was established before logout.
After the first viewer's upload was interrupted (409), its video stopped at 43,
file access returned 401, and staging was cleaned, the second viewer advanced
from a new post-cleanup baseline of 53 to 54 decoded frames, retained media with
zero fallback/decode/chunk errors, and returned capabilities 200. The original
viewer remained unauthorized after fresh login; fresh video decoded 3 frames.
Actual TURN relay/relay at 1 MiB/s each way; runner exited zero and probe hash
matches final source. This supersedes the earlier missing basic second-viewer
isolation evidence, but does not measure zero-stall behavior or multi-viewer QoS.

Password rotation passed in runtime-20261129T005459306790Z (TURN, 1 MiB/s each
way). With 262144 staged bytes in a pending upload, rotation closed old video,
stopped decoder output at 23, interrupted upload (409), rejected file access
(401), and cleaned staging. While rotated, the old password returned 401 and
the new password 200. After restoring the original fixture password, old access
and old unused invitation remained 401; fresh invitation/capabilities were 200,
fresh video decoded 1 frame without decode/chunk errors, and old video stayed
closed. Runner exited zero; syntax and two shared-IO helper checks passed.
Credentials stay out of reports; only the isolated runtime key was changed and
restored. Lease expiry and full cross-session/malicious-binding coverage remain.

Invitation-bound access expiry passed in runtime-20261129T005707633725Z. The
initial invitation lasts 20 seconds; ordinary client renewal remains enabled,
with no client disconnection, clock change or explicit revocation. A 64 MiB
upload had 262144 staged bytes while still pending, with 16863 ms lease left.
Under actual TURN relay/relay at 1 MiB/s each way, video channels/WS closed
at an observed +59 ms relative to invitation expiry (browser polling, not a
precise server latency measurement). Decoder output reached 305 then stopped;
upload returned 409, file access and old authorization returned 403, staging
was cleaned. An independent still-valid invitation remained usable, new login
and capabilities were 200, fresh video decoded 2 frames without errors, and old
video stayed closed. Runner exited zero; syntax and two helper checks passed.
This proves invitation-bound absolute expiry, not idle TTL, long-term-password
TTL or Native route-grant expiry. Full cross-session/malicious-binding coverage
and the remaining performance/quality/P4-P6 goals remain open.

Multi-viewer isolation is now contradicted by a real controlled test:
runtime-20261129T010008613861Z, actual STUN, default encoder, requested 30 FPS.
Two normal independently authorized viewers each decoded about 16.767 FPS;
delaying only the second viewer's genuine decoder ACKs by 1000 ms reduced both
to 11.484 FPS over 12 seconds. Fast-viewer throughput ratio was 0.68494, below
the diagnostic 0.85 gate. No decode/chunk errors or fallback occurred during
that phase. ACKs were delayed 138 times, with 128 released and 10 pending.
This is decoder-only evidence, not visible quality or normal 144FPS acceptance.

The bridge shares a video service per display and reports each connection's
delay into global VIDEO_QOS; upstream adjust_fps takes the minimum user FPS.
Shared frame waiting and encoder resources also need attribution. Replacing
minimum with maximum alone would not provide safe dependency-aware isolation.
P5 remains unimplemented/unaccepted; earlier logout isolation is authorization
evidence and cannot prove QoS isolation.

Repeated runs remain failures: runtime-20261129T010152179056Z measured fast
throughput ratio 0.72323 and failed in recovery; its delay-off fixture could
reorder ACKs, so recovery is not a product conclusion. The revised deadline
fixture in runtime-20261129T010319175200Z measured ratio 0.82340 and still failed
with host ack-ledger; that recovery remains unclassified. Final FIFO drain has
two passing hook regressions (no overtaking or duplicate release), but the real
run runtime-20261129T010459827865Z failed before the normal baseline, on second
viewer admission, with host ack-sdk (26 required admissions, 25 SDK ACKs).
No slow ACKs had been applied then. Shared-chain admission/ACK correctness must
be investigated before claiming recovery or P5 isolation. All runners exited;
no deployment or production changes were made.

SDK external-refresh ACK protection was subsequently implemented with a new
internal versioned `yd_engine_video_ack_v2` symbol: 0 means genuine decode,
1 consumes one reset-retired fetched proof, negative rejects. The SDK retains
at most 64 exact proofs under its cache lock; retired ACKs do not update QoS,
decode metrics or new-window credits. Host WS membership remains mandatory,
and the typed outcome cannot bootstrap a decoded epoch. Legacy ACK/strict
semantics remain unchanged; the worker RPC carries a strict boolean outcome.
SDK build, DLL build, 157 host tests (7 ignored), 152 no-SDK host tests, 15 window
tests and one real SDK bridge ACK/discard regression passed. An additional
ledger epoch assertion passed its focused test after the full run.

runtime-20261129T011111688421Z completed multi-viewer admission, slow ACK,
FIFO recovery and exit without ACK rejection/fallback/decode/chunk errors,
retaining both business sessions. It still FAILED isolation: fast throughput
15.960 to 10.822 FPS (ratio 0.67804); recovery 14.233 FPS. Both host summaries
had zero retired ACKs, so this run does not directly exercise the new SDK branch
or prove every historical ACK failure fixed. The atomic SDK regression is the
direct evidence for that branch. Shared QoS isolation still needs implementation.

TURN relay/relay at 1 MiB/s late-ACK regression also passed with the new DLL in
runtime-20261129T011240440909Z: epoch 4 to 5, one old ACK consumed, decoded 23
to 38, zero gap/fallback/errors, same business session; host retiredAcks=1 and
lastRejection=null. Subsequent forged discard still caused expected reliable
fallback while retaining business. This checks existing host retirement, not
controlled external SDK reset. All runners exited; no deployment or push.

Scope update from the user: independent video/encoding is explicitly unwanted;
when a slow viewer appears, all viewers should gradually reduce quality/FPS
together and recover together. This supersedes the original P5 isolation gate.
The 0.85 fast-viewer ratio remains a historical diagnostic, not a current failure
criterion. ACK rejection, decoder errors and broken recovery still require fixes.
The briefly tested Windows independent-encoding prototype
(runtime-20261129T012130575382Z) has been removed, including its environment
switch, scoped SDK adapter and two-instance limit. Historical artifacts remain;
they are not the current implementation. Shared-video external-reset ACK
protection is retained. No prototype deployment or push occurred.

Shared adaptation passed its revised basic TURN diagnostic in
runtime-20261129T012641549885Z, using the restored shared DLL, actual relay/relay,
1 MiB/s each way, default encoder, requested 30 FPS. With one viewer's genuine
decoder ACKs delayed 1000 ms, both viewers went from 16.821 to 12.078 decoded
FPS together. During 12-second recovery both averaged 15.973 FPS; the latter
half reached 16.929 FPS (1.00645 times baseline). All 60 business GETs returned
200 with matching sessions; phase maxima were 2.3/13.2/5.1 ms. Both retained V2
and business identity with zero fallback/decode/chunk errors. Remaining viewer
continued after the slow viewer exited. Subsequent forged discard rejection and
reliable fallback retained business. Runner exited zero.

Native metrics show shared FPS target 30 to 15 to 10 and back to 30; encoder
target declined 4734/4249/2640/1320/660 kbps, then rose to 759/872 kbps. This
short recovery proves the start of bitrate recovery, not full restoration.
Targets are not measured delivery bandwidth or visible quality. Full bitrate
recovery, actual input tail latency, file concurrency, switching/resource gates,
default 144FPS/pixel quality and remaining P4/P6 work remain open. Business GET
success alone is not input/file acceptance. No deployment or push.

Extended shared recovery: runtime-20261129T012948153379Z passed basic checks
over a 60-second recovery, but native target tail reached only 4003 kbps versus
4734 kbps baseline. It is retained as incomplete bitrate restoration evidence.
The 90-second run runtime-20261129T013211271936Z (actual TURN relay/relay,
1 MiB/s each way, default encoder, requested 30 FPS) passed: both normal viewers
decoded 16.800 FPS, both slowed to 9.400 FPS, and both averaged 16.954 FPS in
recovery, with the latter half at 16.988 FPS. All 214 business GETs returned 200
with matching sessions, maximum observed 33.4 ms; no video fallback or decoder/
chunk errors. Remaining viewer continued after the slow viewer exited; subsequent
invalid-receipt reliable fallback retained business. Runner exited zero.

Native targets first returned to 4734 kbps baseline 82564 ms after recovery
started; the last two seconds' minimum target across both viewers was also
4734 kbps. The original SDK three-second adjustment interval and conditional
150 kbps growth cap remain unchanged. Roughly 83 seconds is a target-bitrate
recovery observation, not decoder recovery or presentation latency. New
shared-recovery-targets.json correlates exact UTC phase bounds with both native
viewers, records first restoration separately from tail restoration, and hashes
source inputs/tool. Two summary regressions and two ACK FIFO hook tests passed.
This proves the bounded same-machine slow-ACK scenario, not visible quality,
default 144FPS, real input tails, full file/switch/resource coverage or P4/P6.
All runners exited; no deployment or push.

Common recovery scheduling now covers client refresh and host broadcast lag in
both stream versions. Previously only client refresh used the 250 ms coalescing
window; host lag bypassed it and could repeatedly refresh the shared chain.
One pending retry is retained, startup V2 refresh counts toward the window, and
video forwarding is fenced while recovery is pending. ACK/control handling and
existing SDK/ledger/lease atomicity remain intact. No OS branches or new runtime
switches were added; C ABI is unchanged. Host suite: 159 passed, 7 ignored;
release DLL build passed. Two deterministic scheduler regressions passed.

runtime-20261129T014051423531Z is retained as a failed fixture assertion: four
requests need not yield two delivered epochs, because pending recovery may
fence an intermediate key. Decoder output continued without errors/fallback.
The corrected bound is one to two delivered epochs with continuing decode;
scheduler unit regressions directly check dispatch counts. Final real TURN
relay/relay, 1 MiB/s, default-encoder run runtime-20261129T014240490241Z passed:
burst epoch 4 to 5, decoded 22 to 34; genuine late ACK epoch 5 to 6, decoded 37
to 52, retiredAcks=1, lastRejection=null. No gap/fallback/decode/chunk errors;
subsequent forged-discard reliable fallback retained business, query 200. Runner
exited zero. This is V2 real control/recovery evidence, not injected host queue
overload, V1 end-to-end, four-platform execution, 144FPS or visible quality.

The same smoke runner now accepts `--media-wire-version 1|2`; version 1 omits
media_profile from the product URL and tests its real default. Version 2 retains
the existing explicit dependency2 selection. Negotiation, decoder startup,
refresh/burst, invalid control rejection, reliable fallback and business checks
are shared; V2-only probes reject V1 selection. Manifest records the wire version.
No product defaults, platform branches or transport schemas changed.

Default V1 TURN relay/relay at 1 MiB/s passed in
runtime-20261129T014512142586Z with host V2 disabled: actual v1 WS/channels,
normal TTL 200 ms, three refreshes, burst epoch 4 to 5 and decoded 17 to 29,
zero errors/gaps/unexpected fallback. Unsupported media_drop was rejected;
reliable video resumed to 31 decoded, same business and query 200.
V2 resume passed through the same runner in runtime-20261129T014618918539Z:
burst decoded 16 to 27, then invalid-receipt reliable fallback and WSS to STUN
switches retained the video WS/business and produced new decode (28/29/33).
Both runners exited zero; Python/Node syntax checks passed. This fills basic
V1 end-to-end recovery evidence, not real queue overload or remaining full
performance, quality, input, resource and codec acceptance.

The prior desktop obstruction is now cleared. The unchanged ownership gate
passed (fixture foreground/visible, center ownedByFixture=true, Chrome widget,
not an RDP session) in runtime-20261129T014936946699Z. No external window was
closed or gate weakened. Current common-recovery DLL, default encoder, explicit
dependency2, real STUN with calibrated UDP fixture: 30 seconds normal animated
source 143.999 FPS, decoder 144.033 FPS, above the 142 FPS floor, zero errors.
This is normal-path decoder throughput, not physical presentation or loss FPS.

Two solid-color checks matched the source canvas, actual desktop sample and
received canvas (about one RGB level error). Static text-lines-colors-v1 crop,
2160x1040: MSE 72.8064, MAE 2.6066, PSNR 29.5091 dB, exact=false. It is neither
lossless correctness nor all-content/perceptual-quality acceptance.

Real trusted viewer F4 to native fixture event to observed decoded marker passed
10 samples per phase, with ownership checked before each key. At zero loss,
application median/P95/max were 5/12/12 ms; decoded-marker 52.9/66.9/66.9 ms.
At configured 5% UDP loss (seed17), 49/1058 datagrams were actually dropped
(4.6314%): application 13.5/109/109 ms; marker 72.35/305.6/305.6 ms. Both retained
media/business with zero gaps/fallback/decode/chunk errors. Ten samples make P95
equal the maximum; this proves delivery/marker correctness, not improved or
stable input-tail statistics. The 305.6 ms tail remains to investigate.
Runner exited zero; default encoder was used without native NVENC experiment.
Source/binary hashes and synthetic fixture images remain in the ignored runtime.
No concurrent builds/tests during measurement; no deployment or push.

The common input path now omits a redundant access-session GET before each
normal input batch. It keeps CSRF/access-instance validation on the POST, one
same-request-ID retry only after explicit pre-execution CSRF rejection, and no
replay for network/unknown outcomes or permission/instance rejection. Other
writes retain preflight; ordering/cancellation/queue bounds remain. Seven new
request regressions passed; full Desk frontend suite: 104 passed, 1 skipped.
No platform branches, runtime switches, Rust/C ABI changes or unreliable input.

Paired current-DLL measurements (same binaries/runner/probe hashes, only deskApp
changed) used 50 trusted keys per phase, default encoder, dependency2, STUN,
30 seconds normal 144FPS and the same quality fixture. Baseline
runtime-20261129T015610178090Z decoded 144.011 FPS; optimized
runtime-20261129T015814971142Z decoded 144.008 FPS. At configured 5% UDP loss,
application median/P95/max changed 27/217/297 to 2/68/229 ms; decoded-marker
94.6/357.6/510 to 67.7/442.4/605.9 ms. Actual loss was 5.2632% versus 5.2349%.
At zero loss application P95 changed 20 to 4 ms; marker P95 87.5 to 84.6 ms,
but marker maximum 110 to 117.2 ms. Both retained media/business without errors.
Access-session GET counts fell 115 to 15 (zero loss) and 123 to 23 (loss);
input POST counts stayed 100/99 respectively. GET totals include background
non-input writes; POST counts are batches, not key counts.

This single pair supports less input HTTP overhead and faster application
delivery; it does NOT show overall tail improvement. Loss-phase marker P95/max
were worse and need downstream capture/transport/decode attribution. Comparison
JSON and the exact old-page snapshot remain in ignored artifacts. Both runners
exited zero; no concurrent measurement-time builds/tests, deployment or push.

Input attribution now separates first matching frame draw submission from later
test observation. The first instrumented run (runtime-20261129T020606151510Z)
still read the product canvas and observed software-path drawing costs. The
fixture now measures input before any main-canvas pixel/quality readback and
samples the same VideoFrame on a private 1x1 canvas. This is a fixture correction,
not a product rendering optimization; old/new timing is not a causal performance
comparison. No physical presentation claim is made.

runtime-20261129T020931245498Z passed at normal 143.999 decoded FPS. At 5% loss,
matching draw P95/max were 655.8/1503.2 ms, while decoder-output P95 was 12.9 ms,
main draw P95 0.4 ms and private sample P95 4 ms. The largest event spent only
6.2 ms in decode and 0.2 ms drawing; the tail remains real, before decode.

New bounded input_frame_timing observer reuses the current V2 wire codec and
product protobuf reader, correlating existing host-created time to receiver
dependency delivery. It stores at most 64 timestamp records, no video or logged
PTS, and changes no forwarding/ACK behavior. V1 keeps generic draw timing when
host metadata is unavailable. Source/codec hashes are included in the manifest.
runtime-20261129T021347396778Z passed at normal 143.993 FPS, default encoder,
dependency2, STUN, 50 keys/phase, actual 5.0737% loss. At configured 5% loss:
application P95 118 ms; matching draw P95 763 ms; application-to-host-envelope
P95 346 ms; envelope-to-dependency-delivery P95 466 ms; delivery-to-draw P95
14.3 ms. The longest 954.6 ms event had application 118 ms, pre-envelope 367 ms,
envelope-to-delivery 466 ms, and post-delivery 2.9 ms. These are paired event
components, not a sum of unrelated percentiles.

Pre-envelope includes capture/encoding/upstream backpressure; post-envelope
includes bridge/transport/reassembly/dependency waiting, not pure network RTT.
No timing parse errors, fallback or decode/chunk errors; one media gap recovered.
The historical Assembly-named fields refer to dependency delivery; current code
renames them Delivery without algorithm changes (syntax checked, no additional
identical hardware run). This narrows investigation to shared upstream pressure
and recovery waiting; required frames currently wait at least 800 ms. Startup key
protection, reliable input and shared QoS must remain. All three runners exited;
no product changes, special platform paths, deployment or push in this step.

Steady recovery candidate now distinguishes genuine decoded output from startup:
current-epoch actual rendering enables the existing waitMs deadline (default
300 ms); startup/reset/key protection remains at least 800 ms. New epochs clear
readiness; stale epochs and the gap-release timer cannot mark decoding complete.
Required frames request recovery, never discard credit. Six SDK copies use the
same policy, no OS branch/runtime switch or wire change. Five regressions per
copy; full browser suites total 630 passed, 3 skipped. Adapter rebuild and
viewerlaunch/edgefront Go checks passed; viewerui has no tests. Candidate binary
is v2-steady-deadline-gateway.exe, separate from the retained baseline.

Current runner hashes the actual served adapter; working-tree adapter source
hash is no longer implied to represent an overridden prebuilt binary. Baseline
runtime-20261129T022439897875Z passed, 143.986 normal FPS and loss-phase matching
draw P95/max 741/1328.6 ms. Candidate runtime-20261129T022656030187Z failed the
unchanged ownership gate BEFORE connecting (Shell_SystemDialog, not owned).
No input or candidate performance result was obtained. User was asked once to
clear the reappearing dialog; do not dismiss external UI or weaken the gate.

Candidate TURN smoke runtime-20261129T022919802567Z passed without desktop input:
steadyRecoveryReady=true after genuine decode, refresh burst decoded 19 to 34,
late-ACK recovery decoded 36 to 54, retiredAcks=2, lastRejection=null, no errors/
unexpected fallback; forged-discard reliable fallback retained business/query200.
This proves callback wiring/basic compatibility, NOT faster lossy recovery.
Same-condition performance comparison is still required before accepting the
candidate as an improvement. All runners exited; no deployment or push.

Default/general encoder loss smoke is now separate from the historical strict
manual non-reference discard proof. Default loss recovery permits zero
disposable frames/receipts; if manual is explicitly selected its original output,
nonzero classification/receipt and SDK-settlement requirements remain. This
does not advance or weaken the archived encoder-specific experiment.

runtime-20261129T023239552068Z passed on candidate Gateway/current DLL/default
encoder/V2, actual STUN prflx/host. Configured 10% random UDP loss for 10001.4 ms,
268 datagrams actually dropped, no queue drops. Decode advanced 36 to 193 DURING
loss, epoch stayed 5, no gap/fallback/decode/chunk errors, same business/query200.
Host required195/disposable0, decodedAcks193/discarded0, lastRejection=null.
It proves general lossy-path operation, not selective discard or shorter-wait
performance improvement. Subsequent forged receipt caused expected reliable
fallback retaining business. Runner exited zero.

Real V2 invalid nonce/peer/flow/replay binding probes also passed, respectively:
runtime-20261129T023533918266Z, runtime-20261129T023644451554Z,
runtime-20261129T023719944162Z, runtime-20261129T023755252359Z. Each retained
business/query200, fell back exactly once to reliable video and decoded further
(31/29/28/27), without decode/chunk errors. Current path remained STUN with
unchanged observed browser/Native UDP proxy endpoint tuples. Binding contents
were not logged. These single-flow refusals do not complete cross-session,
Origin, lease or carrier-identity coverage. Script syntax passed; only acceptance
tooling changed. All runners exited, no deployment/push; desktop-blocked input
performance comparison remains outstanding.

Cross-session checks passed in runtime-20261129T024215842988Z using two browser
contexts/invitations/business sessions: each own GET200, foreign GET404, own
empty input400 (not CSRF), foreign empty input404. No actual keys were sent.
Shared slowdown/recovery and exit retained media/business without decode errors.

Common WS authorization had read only the first Sec-WebSocket-Protocol field.
It now checks all fields before selecting/consuming a ticket, rejecting duplicate,
empty, oversized or invalid-valued candidates without cookie fallback. Events/
stream and wire versions share the parser; no OS path, schema or C ABI change.
Two new regressions passed; full host 161 passed, 7 ignored, DLL build passed.

First runtime-20261129T025012365063Z failed a wrong fixture assumption that
remote cookie-only WS must open; valid ticket WS did open. Cookie-only availability
is now observed rather than assumed. Real old-DLL baseline
runtime-20261129T025231131939Z opened an ordinary valid ticket but rejected the
same valid-ticket form in the second HTTP field. Fixed
runtime-20261129T025401833403Z passed; manifest comparison found only desk DLL
hash changed. Both viewers could open ordinary/later-field tickets with fixed
business protocol, while consumed/replayed, wrong-channel, bad and later-field
bad/replayed tickets closed without opening or timeout. Foreign resources/empty
input/ticket minting returned404 with valid own calibration. Shared video and
business recovered, no decode errors, query200, runner exit0. Ticket values stay
in browser memory; negotiated-protocol reports are sanitized.

This proves multi-field parsing interoperability and refusals, not a demonstrated
remote privilege leak: remote cookie-only WS was unavailable, so valid-cookie
fallback exploitation was not exercised. Final protocol-output sanitization only
changed reporting (syntax checked). All runners exited; no deployment/push.
Origin/full permissions, blocked physical-input comparison and remaining recovery/
codec requirements remain open.

Origin normalization now requires exactly one HTTP Origin value for both Desk
WS endpoints. Duplicate (including equal), missing or malformed headers cannot
pass the existing exact-origin check. One new regression covers these forms;
full host162 passed, 7 ignored, DLL build passed. No ABI/platform path changes.

Remote raw-Origin probes runtime-20261129T030031212726Z and
runtime-20261129T030153211450Z failed an incorrect fixture assumption: verified
Connector middleware intentionally maps raw authorization/CSRF/Origin to its
trusted context. That is not a demonstrated privilege leak or failed Desk fix.
These probes were removed, their artifacts retained, mapping unchanged.

New isolated direct-LAN HTTPS probe uses the runtime CA with TLS verification,
an in-memory fixture password/Cookie and read-only session, no keys or desktop
gate bypass. Old-DLL baseline runtime-20261129T031008578241Z accepted duplicate
Origin (101) and consumed its ticket; fixed runtime-20261129T031207340375Z
rejected wrong/duplicate/missing Origin403 before ticket consumption, and each
same ticket then opened normally101. Only desk DLL hash changed. Correct Cookie
WS remained101; bad tickets in first/later protocol fields returned401 despite
valid Cookie. The read-only session was deleted204 and the HTTPS agent closed.
All mutated requests stayed at the runtime Native endpoint; the invalid domain
was only a header value. No credentials/tickets or unexpected protocols logged.
Subsequent two-viewer isolation/shared slowdown/recovery passed, query200;
runner exited0. This proves direct Origin handling, not full remote-origin or
cross-site exploit coverage. Syntax checked; all runners exited, no deployment/
push. Desktop-blocked long-tail comparison and remaining scope stay open.

## 恢复后的 AV1 弱网稳定性验收（2026-11-29）

本轮 DLL SHA256 为 b757b97fec11465dad5ce79979dd83016634a25d04b7be40523c9bea679e5577。
以下均为同机 headless 真实授权、采集、AV1 编解码和业务连续性检查，30 FPS
请求、双向各 1048576 B/s 预算；不证明可见呈现、144 FPS 或物理输入延迟。
运行详情、准备失败和未完成矩阵见 [交接记录](video-network-handoff.md) 末尾。

| 场景 | runtime 后缀 | 结果 |
| --- | --- | --- |
| TURN 双观众慢 ACK、恢复、退出重入 | 20261129T082813333162Z | 整轮通过；双方恢复后半段为自身基线的 1.02491 倍，原 85% 门槛不变；14 次直接关键帧、0 次硬刷新 |
| UDP 黑洞中双向文件并发 | 20261129T083000196125Z | 整轮通过；约 3401.8ms 自动回 WSS；两个 8 MiB 文件校验正确，65 次查询成功，业务与可靠视频保留 |
| 10% 随机丢包短轮 | 20261129T083115994775Z | 整轮通过；约 10.5 秒丢弃 212 个数据报；解码 30→195→242，66 次查询成功，无回退 |
| 10% 随机丢包持续两分钟 | 20261129T083342757469Z | 整轮通过；约 120.15 秒丢弃 2039 个数据报；解码 28→1793→1844，118 次查询成功，无回退 |
| 50% 随机丢包与自动可靠回退 | 20261129T083642854131Z | 整轮通过；约 3233.2ms 因 ack-stalled 回 WSS，仅一次回退；解码 30→129→175，77 次查询成功 |
| TURN 双观众重复验收 | 20261129T083753978264Z | 整轮通过；双方恢复后半段为自身基线的 0.994765 倍；退出重入正常，15 次直接关键帧、0 次硬刷新 |

以上成功轮均 runner exit 0、同业务、无解码/分片错误。50% 丢包轮后半段使用
WSS，不能声称 UDP 始终保持性能。两分钟结果不是长期稳定性或内存/线程回收证明。
新夹具仅扩展 resume 随机丢包的观察时长、记录有界采样并相应延长运行超时；
未改产品协议或 DLL。JS/Python 语法、四项参数拒绝和两分钟真实运行均已验证。

### 文件传输中缩减解码能力

runtime-20261129T084726960826Z 在双向各1MiB/s的TURN稳态预算下通过整轮，
runner exit0。先真实AV1出画，在两个8MiB文件任务都进行中时注入两次异步错误，
一次能力缩减后约1287ms恢复H264；恢复时上传和下载仍pending，原业务及媒体保留。
两个文件最终校验正确，76次业务查询成功，最大33.7ms。计量9688234字节，
低于原预算上界10163645；后续刷新及可靠回退仍H264、同业务，错误仍恰好为
注入的2次、分片错误0。此轮覆盖缩减能力与文件并发，不证明任意驱动故障。

十分钟首轮runtime-20261129T084038405896Z未通过：邀请固定300秒而观察请求
600秒，约五分钟后业务状态改变。保留失败，不以其部分出画/资源数据充作成功。
夹具现为长轮显式签发“观察秒数+180秒余量”的邀请，运行中不续期或更换业务；
原20秒到期撤销测试保持原样。

修正后runtime-20261129T084848929124Z整轮通过、runner exit0：实际10%丢包观察
602465.4ms，丢弃8209个数据报，解码31→8822→8867，128次业务查询成功，
最大3042.8ms，同业务、无解码/分片错误。约547419.8ms因ack-stalled自动回WSS，
仅一次回退；该结果证明长轮业务连续与回退，不是十分钟UDP始终正常。
独立资源采样43次，runner结束后观察过的子进程残留0；预热后私有内存范围
988262400–1046167552字节，未以此判定业务级无泄漏。完整汇总及后续容量/重入
场景见交接末尾。

容量与五次重入runtime-20261129T090853797988Z整轮通过、runner exit0：max_sessions=2，
第三个只读业务返回429/capacity_exceeded，原两位观众GET仍200；恢复后半段为
各自基线1.012324倍。五次新邀请/新业务均真实出画且无解码错误，原观众每轮
继续出画，证明会话槽位可重复复用。新增夹具的Response.ok属性调用错误及
首图/排队启动关键帧与显式刷新的时序混合均已修正，失败轮保留在交接记录；
原85%恢复门槛、单次显式刷新epoch加1及权限检查均未放宽。
完整业务级内存/线程回收、切屏和物理输入矩阵仍未完成。

## AV1 色彩修复与真实输入测量（2026-11-29）

新DLL SHA256 ddf8d27bb8c3a7441c2b21a20b35a5077e1d7ea8b5d35bc86334604b94aa69d7。
旧版本AV1在第7次合成绿色标记上超时：可信按键已到应用，但期望RGB[32,224,32]、
解码[17,194,26]。现AOM显式信令8位SDR输入的BT601有限范围及sRGB色彩属性，
浏览器按序列头配置WebCodecs；27种合成色块最大误差31→3，±20阈值不变。
原生3项回归、完整前端150通过/1跳过、主机174通过/8 ignored、SDK/DLL构建通过。

桌面归属实际通过、源动画约144FPS；正常及真实5%UDP丢包各50次F4样本：

| 格式/页面 | 正常解码FPS | 正常到应用/到解码标记P95(ms) | 5%丢包到应用/到解码标记P95(ms) | 5%到解码标记最大值(ms) | 整轮 |
| --- | --- | --- | --- | --- | --- |
| 正式AV1偏好 | 62.141 | 3 / 71.4 | 15 / 235.6 | 1340.3 | 未达144FPS目标，失败 |
| H264偏好对照 | 144.101 | 3 / 53.9 | 71 / 673.5 | 1064.3 | 通过 |

runtime分别为20261129T093350695756Z、20261129T093557192329Z；除deskApp中真实
能力探测的偏好顺序外，其余所有记录摘要一致，未删减AV1/HEVC能力或修改产品默认。
两轮输入阶段均原业务、媒体保留，零解码/分片错误、零gap/回退。该单轮比较不是
等画质或统计显著性能结论；F4浏览器事件→原生注入→应用事件→解码标记的观察也
不是USB物理按键起点或屏幕实际呈现延迟。弱网长尾及正式AV1的144FPS均未解决。

新DLL正式资产默认V1兼容runtime-20261129T093918488804Z通过；正式AV1资产的
黑洞/文件runtime-20261129T094035907173Z也整轮通过，约3408.2ms自动回WSS，
两个8MiB文件校验正确、66次查询成功、原业务和可靠视频保留。两轮runner exit0，
不把旧DLL的十分钟/多观众结论自动移用于新版本。完整记录和失败轮见交接文档末尾。
