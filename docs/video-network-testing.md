# 弱网测试与指标

角色计量新增验证：混合直连／中继共用方向信用、不重复切路赠额、短写退款、FIFO唤醒、关闭拒绝预留、角色替代取消、字节／EOF及慢写取消后内存归还。真实本机NativeRTC候选对验证直连计量入口和外来Peer／同Peer代次重用拒绝，两端明确关闭；不代表完整角色协商、实际TURN或弱网通过。最终Native库118项／严格Clippy0，日志carrier-meter-bounded-final-*；旧13项桶回归保留，不用这些结果替代原端到端门槛。

代理udp_recovery_trace.mjs在原诊断开关存在时记录固定数值历史：最多16个trace生命周期，每个128个非空100ms桶，每桶每方向最多8个精确数据报长度计数，超额长度显式计入overflow。记录收到、各种丢弃、发送调用和真实UDP回调成功／失败，保留原forwarded计数含义及原错误事件行为，不读内容／地址或消耗随机数。start.py指纹包含模块，严格丢包开始／结束快照保留历史。10项JS回归和语法检查通过；真实1225字节100%随机丢弃与0%正常转发及反向字节校验均验证。该观测不是网络投递或逐个SCTP包身份的证明，resource样本不足仍按原门槛失败。

最新Native诊断用固定预算保留近期状态：SCTP最多2048开头事件＋32个关联各64条Drop尾部，总4096事件行；尾部标记retainedTail，原事件时间与淘汰数保留，可能和开头行重复。UDP最多32个driver各128个非空100ms完成时间桶，独立4096行上限；汇总请求／接受字节、尝试数据报数、调用／错误／取消／短写次数及最长耗时，不含地址／身份／内容。进程强杀可能失去内存尾部；UDP返回成功不证明到达。初版每调用128条被恢复突发覆盖，失败证据保留；最终时间桶版已在runtime061028覆盖故障窗口。详细Schema、限额和验证见Connector vendor PATCHES.md。下方原先4096条开头诊断说明为历史。

严格UDP丢包夹具的业务查询采用fixed_loss_control.mjs，保留同一5秒AbortSignal和HTTP200／同业务／耗时门槛；失败时记录固定request/body阶段、deadline/request/body失败分类及数值耗时，不记录异常正文、URL、身份或载荷。4项回归覆盖成功／错误状态与身份、请求和正文超时、其他失败；start.py指纹包含该helper。它仅改善失败归因，不放宽验收。

Native可选SCTP诊断新增t3-retry封包后retryChunks/retryPackets；只证明生成、不证明UDP发送或送达，和原事件共享4096条进程上限。runtime054549实际触及上限，故障前最后约60秒无此诊断，不能推断终端重传状态。SCTP193项／1既有忽略及1doc-test、开启诊断的连续丢失端点用例通过；完整弱网验收仍失败，见交接。

测试工具为 `scripts/video_network_fixture.py`。它只转发不解析的 TCP 字节，
支持下行限速和双向分别施加单向延迟；不具备 UDP 随机丢包、QUIC 重传或
真实跨网打洞的模拟能力。非法/未知配置会拒绝，不把中断 TCP 字节当作丢包。

示例（先启动隔离 Host，公开 origin 使用夹具入口端口，证书覆盖该主机）：

```powershell
python scripts/video_network_fixture.py --upstream-host 127.0.0.1 --upstream-port 31443 --listen-port 32443 --phases ci/video-network/bandwidth.json --report artifacts/network-fixture.json
```

时间线从第一条成功接受的连接开始，`mbps:0` 表示不限速；带宽场景为正常
22 秒、5 Mbps 23 秒、恢复 40 秒。延迟场景使用 `latency.json`，两方向各增加
50 ms 的应用字节交付延迟。它不改变 TCP 协议 ACK 的物理 RTT。默认每方向
队列为 1 MiB，加两块 4 KiB 活动缓冲；同时连接上限为 16，不无限吸收积压。
这些预算是测试网络的缓冲容量，不是生产窗口调优。

当前 `pacingVersion=2` 使用绝对时间和有界 16 KiB 迟醒补偿，不把每块数据的
调度迟醒持续累加成额外限速。Windows 上旧版 `Event.wait` 对 4 KiB 数据的
6.55 ms 等待可能接近 15.6 ms：旧夹具配置 5 Mbps 时，饱和实测约 2.10 Mbps。
旧结果保留为调试证据；不得与修正版结果直接比较或当作准确的 5 Mbps 验收。
比较工具会拒绝不同 `pacingVersion`，两种生产实现须使用同一校准夹具重跑。

```powershell
python scripts/video_network_calibrate.py --output artifacts/network-calibration.json
```

校准用 1 MiB 已知字节验证完整性和饱和吞吐，要求实际速率在 4.5–5.5 Mbps
之间。该容差覆盖单个有界突发和调度误差，不能用于掩盖两倍的限速偏差。

## 指标

设置 `DESK_VIDEO_METRICS=1` 后，原生桥接每秒输出一条
`Desk video metrics: { ... }`：

- `atMs`、`conn`：本机时间及会话内数字编号，不包含凭据或画面。
- `fpsTarget`、`encoderTargetKbps`：SDK 的目标，不是已实现的吞吐。
- `inflightFrames`、`inflightBytes`、`blocked`：未获解码确认的画面和额度阻塞。
- `ackedFrames`、`ackedBytes`：累计确认；累积 ACK 可以一次释放多帧。
- `sourceAckP50Ms/P95Ms/MaxMs`：最近至多 256 次编码后 SDK 投递到解码 ACK 的耗时。
- `ackGapP95Ms/MaxMs`：最近至多 256 个确认间隔；返回路径也会影响此值。
- `stalledMs`：有画面在途但长时间没有 ACK 进展，供 SDK 超时处理。

P2 另提供 `windowBudgetBytes`（64 KiB–4 MiB 的普通字节软预算）、
`windowPacingBudgetBytes`（加两张普通帧的有界交接余量）、`windowFrameLimit`
和 `decoderReserveFrames`。首次输出前保留 18 帧/32 MiB 的启动硬界；稳态
按 ACK 耗时与配置 FPS 计算帧上限，最多 64 帧，总字节硬上限仍为 32 MiB。
解码器保守保留深度及单张大关键帧可能超过软预算，不能把 4 MiB 误称为
所有情况下的硬上限。等待上游额度时不丢弃已经编码的正常参考帧。

浏览器的 `window[document.documentElement.dataset.productId + '-desk-diagnostics'].decodeOutputGaps` 记录最近至多 256 个解码
输出间隔的 P95、最大值，以及距上次输出的时间。静止画面或用户主动退出
不能按这个时间直接判为卡顿；只在持续变化的真实桌面夹具中判断连续性。
解码输出与 `drawImage` 都不能证明物理屏幕已经呈现。
起点为 RustDesk `ConnInner::send` 投递已编码消息时的 `Instant::now()`，
不含此前的采集和编码工作；这些 ACK 指标不能被称为完整的采集到显示延迟。

## 验收方法

每轮记录源码及 DLL 摘要、显示器模式、编码器、源动画帧率、解码帧率、
解码/分片错误、重配置次数、指标时间线和网络夹具报告。先跑 30 秒正常链路，
再独立跑限速和延迟场景，保留同一会话并统计恢复到目标帧率所需时间。
不得对包含主动降帧阶段的整段均值套用正常链路 144 FPS 门槛。

工具自身的真实字节/限速/延迟/队列回归：

```powershell
python -m unittest discover -s ci -p test_video_network_fixture.py -v
```

原始报告包含 `nativeVideoMetrics`、各浏览器样本的 `utcMs` 和网络夹具
`startedAtMs` 时，可执行版本化的汇总工具：

```powershell
python scripts/video_network_report.py artifacts/round/report.json --output artifacts/round/summary.json
```

汇总中的在途峰值是每秒采样点的最大值，不是逐帧高水位；ACK P95 峰值是
各时间点滚动窗口 P95 的最大值，不是整阶段的全局 P95。恢复时间要求连续
三个完整的一秒区间均达到至少 142 FPS，不将积压帧的一次突发输出算作恢复。

同场景对照可执行：

```powershell
python scripts/video_network_compare.py artifacts/baseline/report.json artifacts/candidate/report.json --output artifacts/comparison.json
```

它拒绝不同的分辨率、初始编码目标、编码格式、网络时间线、队列预算或限速
夹具版本。正常吞吐要求至少 142 FPS 且不比基线低超过 2 FPS；弱网阶段也不
低于基线超过 2 FPS，恢复不慢超过 2 秒；输出间隔上限为基线的 1.25 倍加
10 ms。限速场景至少有一项积压指标改善 20%。还要求同一原生连接、零解码
错误、零非预期解码重配置。它是固定的单轮回归门槛，不是统计显著性结论。

该回环测试不是桌面验收；真实桌面结果另行归档，并与动态窗口改动前的
相同场景逐阶段比较。随机丢包验收须使用控制真实网络包的环境或实际 UDP
媒体载体，当前工具不能替代这一项。

## P3：实际 UDP 媒体与授权桌面

从 Gateway 仓库运行 `scripts/desk_acceptance/start.py --media-fps`，指定
当前 Gateway、Connector、WebService 和 Desk DLL 的路径。`--media-path`
支持 `stun`、`turn`、`resume`；默认目标 144 FPS、40 Mbps。保持实体显示器
开启并唤醒，运行期间避免更改前台桌面。30 秒测量前预热 12 秒，颜色读回
放在帧率测量之后，避免 canvas 读回改变源动画的栅格化性能。

测试只操作自己启动的临时进程和具名动画窗口，使用实际登录和邀请授权。
`media-fps.json` 是结果，`media-builds.json` 记录实际二进制及测试源码摘要。
运行目录还含临时授权材料，不能整目录提交。进程退出码与 `passed` 都应检查。

`DESK_ACCEPTANCE_MEDIA_SECONDS` 可选 5–120 秒，默认 30；短测不能代替 30 秒基线。
`resume` 在初始帧率测量后执行 STUN→WSS→STUN，验证业务会话身份不变。
媒体失败回退后，本页保持可靠视频，这是当前明确策略。

设置 `DESK_ACCEPTANCE_MEDIA_UDP_DROP=1` 时，STUN 测试通过固定两端的加密 UDP
代理运行，双向候选改写避免旁路；健康测量之后全丢包 800 ms，再验证恢复。
进一步设置 `DESK_ACCEPTANCE_MEDIA_UDP_RANDOM=5` 可运行固定种子 1 的 5% UDP
随机丢包阶段，同时通过生产 SDK 发送桌面查询。报告包含实际转发/丢弃计数。
全丢包期间预先排入解码器的帧仍可能输出，网络中断以代理计数为准。
延迟可用 `DESK_ACCEPTANCE_UDP_DELAY_MS` 指定（0–500 ms）；这些都是同机测试，
不能声称是跨公网测试。

可先从 Desk 仓库独立校准原生 SCTP 字节恢复：

```powershell
node scripts/webrtc_packet_loss_probe.mjs ../connector/target/debug/examples/media_capability_probe.exe artifacts/media-p3/udp-proxy-loss-calibration.json
node --test scripts/udp_ice_proxy.test.mjs
```

不要依赖当前 Edge 的 CDP `packetLoss` 配置作为实际丢包证据：校准已发现
设置成功但 DataChannel 仍完整交付。保留失败报告，使用上述实际 UDP 代理。

使用 UDP 桌面结果前，还要运行高吞吐校准，不能只验证四字节 SCTP 回声：

```powershell
node scripts/udp_ice_proxy_calibrate.mjs artifacts/media-p3/udp-capacity-calibration.json
```

该校准在 40 Mbps 下逐包验证 0/50 ms 与 0/5% 丢包的四个组合，接收端保留
Windows 默认的 64 KiB socket 缓冲；要求所有输入包被代理计数，接收数量
精确等于输入减去显式丢弃数，不能有未计数的内核丢包或队列溢出。

Windows 测试进程通过 `udp_clock.mjs` 加载本地 N-API 计时辅助模块，临时
请求 1 ms 计时精度，并在 Node 环境退出时释放请求；不改变保存的系统设置。
首次运行使用 Visual Studio 2022 x64 编译 `windows_udp_clock.cc` 到忽略的
`artifacts/media-p3/udp_clock.node`，或预先执行 `scripts/build_udp_clock.cmd`。
源码/构建文件较新时会重新编译。UDP 代理使用有限 1 MiB 收发 socket 缓冲、
每向 512 KiB 用户态延迟队列，每批最多交付 16 个数据报，防止定时器迟到
导致人工突发。具体延迟以校准报告的实际分位数为准，不以配置值代替。

设置 `DESK_ACCEPTANCE_MEDIA_UDP_RATE_BPS=5000000`，会在健康测量后对每方向的
UDP 载荷施加 5 Mbps 上限（不计 IP/UDP 头），使用明确的 128 KiB 等待队列，
满队列丢尾并计数。持续 12 个采样周期后恢复容量，最多观察 30 秒；恢复
成功要求连续三个完整区间达到目标帧率的 98.5%，同时保留会话、媒体通道
且无解码/分片错误。报告给出各方向吞吐、控制查询和队列统计。

校准脚本现覆盖六组：0/50 ms 与 0/5% 丢包的四组合，加上有/无 50 ms
延迟的饱和 5 Mbps。限速组要求实际交付为配置的 ±5%，收到的包精确等于
输入减去显式丢弃，且内容正确。`deliveryLate*` 相对实际串行发送时刻统计，
不把预期的限速排队当作计时器迟到；端到端排队仍由独立收包时间测量。

`DESK_ACCEPTANCE_MEDIA_CONTROL_BASELINE=1` 在视频阶段结束后真实删除该测试的
业务会话，仅在客户端阻止自动创建替代会话，然后通过同一生产 SDK/Native
连接查询真实 Backend 的 capabilities。它核对 Native peer/ICE 端点不变、
视频帧数不再增长、20 次响应均为已授权的协议 v2。只停止源动画不能替代
这个基线：实测静态画面仍可能产生视频输出。视频阶段读取 session、无视频
阶段读取 capabilities，两种载荷不同，不能据少量样本直接宣称延迟改善倍数。

`DESK_ACCEPTANCE_MEDIA_FAULT=1` 在健康测量后关闭真实普通媒体 DataChannel，验证
只重开视频到可靠载体、仅回退一次、同一业务会话和 Native peer/ICE 端点、
继续解码且控制查询有效。它不模拟真实键鼠操作，也不重放输入或文件写入。

### 编码填充与静态画质对照

`YOODESK_H264_NAL_DIAGNOSTICS=1` 在Desk业务端按秒输出累计NAL类型字节、
piece数及未知封装数，支持Annex B/AVCC；歧义不分类，不改数据或参考策略。
累计值可能包含预热、弱网和后置画面检查，不当成正式FPS窗口的带宽统计。

`DESK_ACCEPTANCE_MEDIA_QUALITY=1` 为Gateway的 `media_fps.mjs` 增加测帧结束后的
固定文字/细线/色块图案。需要Pillow和已校准2560×1440实体桌面，先确认自有
窗口占有桌面，再只保存中心2160×1040裁剪及浏览器解码裁剪。Python报告RGB
MSE/MAE/PSNR，不能当作感知质量或所有运动内容的质量。该模式不自动将PSNR
阈值计入passed；应核对旧/新参考像素相同，再明确比较实际差异与适用范围。
Canvas读回仅发生在FPS测量后，避免将软件栅格化影响混入吞吐结果。

新运行的 `media-builds.json` 包含质量探针JS/Python的SHA256。使用旧DLL作
对照时通过 `--desk-library` 指定保存的原文件，其他组件、源图案和夹具保持
同条件，不修改已安装服务或把不同网络配置的历史数字直接作为配对基线。

### 撤销与绑定反向验收

`DESK_ACCEPTANCE_MEDIA_REVOKE=1` 在已签名的真实桌面链路中禁用/恢复隔离服务的Desk
协议，验证现有媒体停止、旧上下文拒绝或关闭，并在新浏览器上下文、SDK实际
就绪后检查禁用前未使用邀请不能重新登录，而恢复后新签发邀请可以登录并读取
真实capabilities。设置在finally恢复，不读取或输出管理设置中的密码。

`DESK_ACCEPTANCE_MEDIA_INVALID_BIND=nonce|peer|flow|replay` 使用显式STUN及UDP端点
观察，向真实已授权媒体能力通道发送指定绑定错误（保留合法字段和数值范围）。
预期是拒绝媒体能力，可靠业务连接继续；同一session及ICE端点、仅一次视频
回退、恢复目标帧率和控制查询成功均为门槛。它不授权匿名资源，不替代跨账号/
SID/代次/租期的完整矩阵，也不记录绑定凭据。

### v2刷新与迟到ACK的重置栅栏

可选合同见[重置栅栏v1](../frontend/protocol/desk-media-reset-fence-v1.md)。只有新SDK声明
`WebSocket.mediaResetFence=1`且Desk页面显式提供`raccess.media-reset-fence.v1`时
启用；WS仍选择`raccess.media-ws.v2`。旧Host忽略可选offer，旧SDK或旧页面不提供。
Host等待唯一的可靠确认期间不发送新视频；客户端必须先阻止旧epoch重新交付并
同步失效旧Decoder。正确确认后才刷新SDK并清账本，不生成解码/QoS样本。

`reset-fence-*-tests.log`记录插件/六SDK回归，`reset-fence-validation-snapshot`
绑定源码及合同。独立候选使用`artifacts/media-p3/reset-fence-{desk.dll,gateway.exe}`，
不要与旧命名候选或安装目录混淆。设置`YOODESK_MEDIA_V2_DIAGNOSTICS=1`时，
Host摘要应包含实际完成的`completedResetFences`、精确ACK拒绝关系及退休淘汰数。
浏览器FPS夹具的`mediaAckDiagnostics`同时记录成功排入可靠流的`resetFenceAcks`。

真实验收须保留原144FPS、0/5%各50输入及双向64MiB/min10重叠门槛。桌面归属
失败时不能跳过检查。独立`--media-smoke --media-smoke-motion`只证明协议及业务
连续性；即使另开64MiB/5%文件scope通过，也不能替代物理输入或FPS。兼容性须
分别测新SDK/旧Host、旧SDK/新Host，确认未协商时没有隐式启用栅栏。

`DESK_ACCEPTANCE_MEDIA_SMOKE_PENDING_FENCE_REVOKE=1`专门验证确认被挂起时的撤权，要求
`--media-smoke --media-path stun`、wire v2及`DESK_ACCEPTANCE_MEDIA_SMOKE_REVOKE=1`。
`DESK_ACCEPTANCE_MEDIA_REVOKE_KIND`可选protocol/remote/logout/password。夹具只拦下当前
已协商流实际生成的一条确认，不保存或重放其内容；其他ACK/输入/文件发送不改。
触发撤权前须证明流仍打开、上传仍pending且确认挂起不足500ms。报告中的
`revocation.pendingResetFence`记录挂起到关闭的时间，该值和原撤权到关闭时间
都必须小于4500ms，防止将5000ms栅栏超时误计为即时撤权。仍检查在途上传拒绝、
后续文件拒绝、暂存清理，以及logout时独立观众不受影响。

该模式现支持`DESK_ACCEPTANCE_MEDIA_REVOKE_KIND=expiry`，可用STUN或TURN；当前同机验收
用限速TURN确保64MiB上传在租期末仍pending。夹具在真实到期前约2000ms请求刷新，
不改时钟/租期。实际确认必须在到期前1500–2500ms被挂起；浏览器实际关闭事件
必须位于到期后0–999ms，且原4500ms关闭/上传拒绝/清理门槛仍保留。该更严格的
窗口用于排除“5000ms栅栏超时恰好也在原到期容差内”的假阳性；非法、提前或
超时证据必须失败。STUN挂起到期尚须真实在途证据，不能用TURN结果代替。

该模式仍拒绝先切回可靠流的组合，不代表恢复后的权限矩阵通过。测试夹具回归为
`node --test scripts/desk_acceptance/pending_reset_fence.test.mjs`（Gateway目录）。

### 真实输入观察

`DESK_ACCEPTANCE_MEDIA_INPUT_PROBE=1` 使用显式STUN、校准UDP代理，在FPS测量后增加
0%和5%丢包两个阶段，各50次F4。每次都验证自有动画窗口为实体前台/桌面
采样点的所有者，再通过生产Viewer canvas发键；目标应用必须收到trusted
事件并改变唯一颜色标记，随后观察真实WebCodecs解码canvas。不得改成在目标
页直接合成键事件或仅把HTTP200当成功。

报告分别给出应用处理UTC差、返回解码观察单调时间差和原始样本；新版本含
每条UTC、媒体缺口增量及阶段末媒体/错误状态。偶数样本中位数取两中间值平均。
同机UTC不是网络RTT，canvas读回/轮询不是显示器呈现时间，样本P95不当总体
分位。此模式只验证交付并量化时延，不自动把低时延体验计为通过。探针SHA256
记录在media-builds.json；结束恢复丢包和自有事件监听，不操作其他应用。

额外设置 `DESK_ACCEPTANCE_MEDIA_INPUT_FILES=1` 时，使用同一业务双向64MiB合成文件，
UDP每方向1MiB/s、512KiB队列；两个丢包阶段仍各50次F4，每阶段至少10个完整
输入样本须落在上传/下载均pending的真实并发窗口内。FPS先于文件负载测量，
不当作负载下144FPS证明；交付正确性通过也不等于低时延体验自动通过。

### 直接IDR与帧率计数门槛

`DESK_ACCEPTANCE_MEDIA_IDR_PROBE=1`（配合 `YOODESK_H264_NAL_DIAGNOSTICS=1`）在正常
FPS测量后连续请求三次refresh_video，检查每次恰好一个新epoch、重置Decoder
后的真实输出、type-5 NAL增量、后一秒无重复关键起点及无媒体缺口/回退。
`DESK_ENGINE_IDR_DIAGNOSTICS=1` 额外输出encoder-created/input-accepted固定事件，
每进程最多512条，无会话/流身份；accepted仅表示编码器接受输入，实际IDR
仍必须由NAL和新解码器证据证明。它不验证LTR，也不把观察时间当物理呈现时间。

FPS为计数窗口中的实数，门槛为 `max(target*0.985,target-2)`；默认144仍要求
至少142。低目标不再使用ceil把相对容差抹成零，例如30允许至少29.55。
报告明确给出minimumDecodedFps，门槛实现SHA256写入media-builds.json，独立
3项回归检查144边界、8秒窗口少一帧和全部合法目标的两项容差约束。

### 非参考帧与NVENC能力查询

`DESK_ENGINE_NVENC_NONREF_P=1` 是默认关闭的编码实验，必须配合真实NAL诊断
检查输出，不能将av_opt_set成功当硬件能力。`vclRefBytes[0]`只计非参考VCL，
`nonReferencePieces`只计无其他参考VCL的piece；均不是完整slice语法/可丢帧
证明。新manifest记录请求的FPS/码率和两个实验布尔值，不输出完整环境变量。

Windows x64先准备固定hwcodec树，再运行
`cmd /d /c scripts\build_nvenc_capabilities.cmd` 和
`artifacts\media-p3\nvenc-capabilities.exe`。工具只查询主输出所属NVIDIA适配器
的H.264驱动能力；输出每个cap的status/value，查询失败不能冒充value=0的
不支持。适配器选择不唯一则拒绝，不记录名称/LUID/会话凭据。结果不是编码、
解码、画质或LTR恢复实测，不作为P4完成标志。

### 原生参考与独立丢帧解码实验

`DESK_ENGINE_NVENC_REFERENCE_MODE=native|manual` 是显式实验，不改变默认驱动。
native为原生VBR基线；manual交替提交参考与非参考P。实际输出标记必须来自
生产编码回调且匹配目标帧率；仍经其他路径编码的画面不能冒充实验生效。
配合 `YOODESK_H264_NAL_DIAGNOSTICS=1` 记录实际参考VCL分布，未知输入不推断。

`DESK_ACCEPTANCE_MEDIA_NONREF_DECODE=1` 在FPS测量后启动第二真实WebCodecs解码器，
由既有刷新操作取得新IDR。产品解码与ACK保持完整，只有第二解码器跳过保守
识别的非参考P。完整原生解码平面异步复制/哈希后按timestamp比较，像素/哈希
只驻留有界内存，不写报告；要求单一不中断解码代次。它验证编码依赖基础，
不把局部客户端跳帧当成已实现的网络丢弃、SDK丢弃回执或LTR恢复。

### v2边界与额度单元测试

`frontend/tests/media-wire-v2.test.mjs` 和 Rust `media_wire_v2` 使用同一41组
`protocol/media-lane-v2-vectors.json`，只验证候选二进制/回执边界和Sender链，
不创建媒体能力或跳过实际网络画面。v1测试保留。六SDK现在可通过显式
`media_profile=dependency2` 接入 v2；默认仍为 v1。新增schema不能当作运行验收。

v2 主机须启用 `desk-engine` 并设置 `YOODESK_MEDIA_V2=1`。真实验收脚本使用
`DESK_ACCEPTANCE_MEDIA_PROFILE=dependency2`，核对 v2 capability/critical/normal 通道，
不能在同一 Peer 上回退解释 v1 字节。回执与解码 ACK 经同一可靠 WS 按序入队；
`media-socket-v2.test.mjs` 验证该顺序和队列溢出时禁止继续交付。

### 无帧率结论的真实 v2 冒烟

`python scripts/desk_acceptance/start.py --media-smoke --media-path stun|turn|resume`
（在 Gateway 目录执行，`--media-path` 从三者选择一个）创建隔离授权环境，
须设置 `YOODESK_MEDIA_V2=1` 并显式指定本轮 `--gateway`、`--web-service`、
`--connector` 和 `--desk-library` 二进制。脚本固定选择 `dependency2`，验证
实际 ICE 候选类型、v2 WS/通道、真实解码输出、三次刷新、非法回执拒绝及
保留业务会话的可靠视频回退。resume 还验证 WSS→STUN 切换保留同一可靠视频
WS 和业务会话，并在切换后刷新取得新的真实解码输出。

`media-smoke.json` 不包含屏幕像素、邀请或凭据；`media-smoke-builds.json`
固定参与运行的二进制/脚本摘要。这个入口不验证 FPS、输入时延、画质或可见
屏幕呈现；`--media-fps` 的桌面所属门槛保留，不能用 smoke 结果替代它。

设置 `DESK_ACCEPTANCE_MEDIA_SMOKE_LOSS=1`、`DESK_ENGINE_NVENC_REFERENCE_MODE=manual`、
`YOODESK_MEDIA_V2_DIAGNOSTICS=1` 后，STUN smoke 另验证真实 UDP 随机丢包。
代理在 10 秒阶段配置 10% 丢包（seed 7823），保留实际阶段时长、计数、时钟
摘要和配置；浏览器必须自行生成回执，主机实际成功 SDK 结算必须与伪造回执
前生成的帧数完全相符，后续仍有真实解码，且非法回执回退保留业务会话。
原生 NVENC 生产回调须证明 manual 实验实际生效，不能只凭环境变量。

Host 的 `media_v2_summary` 默认关闭，最多每进程 128 条，仅计登记类别、
成功解码 ACK 和成功丢弃结算，不含身份、PTS/消息 ID 或画面。失败操作不计
成功。原生 manual 编码器仍为显式实验，不能将此证据推广成默认编码器性能、
逐像素画质或物理显示正确性。

### 同 SID 的 TURN 文件/视频并发

设置 `DESK_ACCEPTANCE_MEDIA_SMOKE_FILES=1`，选择 `--media-smoke --media-path turn`，
配合 `--relay-bytes-per-second 1048576 --fps 30` 与本轮二进制路径。该模式与
丢包 probe 分开运行，只修改隔离 Gateway 的签名双向预算。它从实际 grant
提取数值及同 SID 检查结果，不记录 grant 或 SID，要求实际 relay/relay 候选。

`shared_io_probe.mjs` 使用生产文件 request 包装，在本轮 runtime/shared-io
内生成两份不同内容的 8 MiB 文件。并行上传/下载期间核对 SHA256、会话 GET、
视频解码进度与业务/流保留，再回读第二份上传；结束取消未完 job 并清理文件。
计量合计下载字节与窗口中新生成的媒体原始 WS 字节，留原 burst 与观测容差，
保守排除旧媒体、分片元数据和缺失时间戳头。它覆盖当前 Windows 同机 TURN
正向并发工况，不替代完整权限撤销矩阵、所有计费路径或真实输入长尾验收。

`--relay-bytes-per-second` 接受 0..1250000000（0 为无速率上限），shared IO
probe 本身要求正值预算。Native 媒体预留现在合并细碎信用，最多等待至约 10 ms
信用（向上取整到一字节）或 1 KiB，并按片长/桶容量截断；它不另建桶、不填充
尾片、不改变实际字节结算。直连豁免、切换有界突发和普通控制/文件预留保留。

### 刷新后迟到解码 ACK

设置 `DESK_ACCEPTANCE_MEDIA_SMOKE_LATE_ACK=1` 与 `YOODESK_MEDIA_V2_DIAGNOSTICS=1`，
运行 STUN 或 TURN smoke。`late_ack_probe.mjs` 暂存一个旧 epoch 的真实解码
ACK，待一次 refresh 后的新 epoch 已实际解码，再经原 WS 释放旧 ACK。要求
只推进一个 epoch、无新增 gap/回退、业务会话不变，Host 记录 retiredAcks。
ACK 文本/PTS 不写报告，主机不能把它计为 SDK 解码成功或新 epoch 启动成功。

只有主机证明被 SDK refresh 或所有权扫描退役的登记 PTS，才可一次性忽略；
未知、跨流、已结算或已消费记录的重放仍拒绝。最多保留 64 项，丢弃回执规则
保持原严格验证。完整 SDK Window 与 StreamV2 回归另验证新 key 前/后及新 ACK
之后的时序、失败查询原子性和历史记录上限。

引擎 `video_window` 专项检查内部discard_fetched/discard_batch_fetched：必须
已有真实解码启动、Host已取走目标；错误批次不得部分扣除；重复/未知不再
发额度；后续真实ACK计数不含已丢弃字节。上层认证/可丢弃性账本验证仍必需，
这些底层窗口测试不证明恶意网络回执已经被安全处理。

### 真实权限撤销与恢复

设置 `DESK_ACCEPTANCE_MEDIA_SMOKE_REVOKE=1`、`DESK_ACCEPTANCE_MEDIA_REVOKE_KIND=protocol|remote`，
以 TURN、30 FPS、`--relay-bytes-per-second 1048576` 运行独立 smoke；关闭其他 probe。
夹具在 SDK 已实际写入暂存且上传未完成时关闭本地开关，验证旧视频关闭、
解码停止、上传取消、文件请求拒绝和暂存清理，再恢复设置。旧 HTTP 授权必须
返回 401/403，旧未使用邀请必须失效；新上下文重新登录并实际解码视频后，
旧上下文仍无权访问。Host 业务授权与 Native 路由授权分离，不要求路由 Peer
或 capability 通道一并关闭，但旧视频通道必须关闭，不能因新登录而复活。
结果见 handoff 的真实权限撤销章节；这不替代登出、密码变更或租约过期矩阵。

`DESK_ACCEPTANCE_MEDIA_REVOKE_KIND=logout` 经生产 request 包装调用退出接口，不先执行
UI 主动断开。复用视频/上传停止、暂存清理、旧授权拒绝和新上下文实际出画检查。
该模式不恢复本地开关，并要求退出前独立未使用邀请仍可登录；退出只撤销当前
访问会话，不应撤销全部邀请。在途上传的具体错误码单独记录，后续文件请求
必须被拒绝且不能以超时冒充拒绝；独立已登录会话持续性仍需另测。

logout probe 现额外在退出前用独立邀请建立第二浏览器真实视频；第一个浏览器
退出且暂存清理完成后，再取第二浏览器解码基线并等待新增输出，要求 media
保持、无新增回退、无解码/分片错误且 capabilities=200。此检查证明基础隔离，
不测量第二观众的输出间隔或 QoS 公平性。最新证据见 handoff 双浏览器章节。

`DESK_ACCEPTANCE_MEDIA_REVOKE_KIND=password` 仅读取本轮 runtime 的生成密码，提交随机
新密码并在 finally 用管理接口恢复原值，不输出密码。要求在途视频/文件撤销，
新密码生效期间旧密码 401、新密码 200，恢复后旧授权和旧邀请仍被拒绝，独立
新邀请登录后实际视频解码。此模式改变隔离实例的密码，不操作已安装服务。

`DESK_ACCEPTANCE_MEDIA_REVOKE_KIND=expiry` 将初始邀请有效期设为 20 秒，使用 64 MiB
在途上传，保留正常续期行为但不主动断开、不改系统时钟、不调用撤销接口。
邀请期限限制访问 absolute deadline；要求至少尚余 1 秒时已取得上传进度，
并观测服务端到期关闭视频、拒绝文件、清空暂存，独立有效邀请和新视频仍可用。
关闭时间相对邀请期限的偏移只是浏览器轮询观测，不能当作精确服务端延迟。
此模式不覆盖空闲 TTL、长期密码 TTL 或 Native 路由 grant 自然到期。

### 两观众共享视频慢 ACK 诊断

`DESK_ACCEPTANCE_MEDIA_SMOKE_MULTI=1` 独立运行 smoke，关闭其他 probe。第二个独立
浏览器先正常解码，随后将真实 `video_received` 延迟 1000 ms 原样发送，最多
64 个在途定时项；不伪造 ACK、不修改视频、不丢弃参考帧。记录双正常 6 秒、
慢 ACK 12 秒、恢复 12 秒、慢观众退出后剩余观众 2 秒的解码计数与错误/回退。
用户已明确维持共享视频：慢观众出现时大家一起逐步降低码率/帧率，恢复后回升，
不做独立编码。吞吐比值仅作记录，取消“快观众至少保持85%”的旧隔离门槛；
慢阶段两边仍须有解码进展，会话应保持，各阶段无解码/分片错误或非预期回退。
这些基础诊断不是正常144 FPS、可见质量、输入延迟或完整 P5 验收。
每秒同时查询两边业务会话，要求200及会话一致；恢复后半段解码吞吐至少回到
各自基线85%，这是本诊断的恢复门槛，不是要求弱网期间快观众保持原帧率。
设置 `DESK_VIDEO_METRICS=1` 可另观察 SDK 共享目标码率/帧率；目标码率
不是实测带宽，也不是可见画质。当前 runner 尚未对目标码率完全恢复设门槛。

用 `DESK_ACCEPTANCE_MEDIA_MULTI_RECOVERY_MS` 可将恢复观察窗口配置为12000..120000 ms，
默认12000；各阶段记录UTC起止时间，便于与同机 SDK metrics 精确分段。
运行结束后执行 `python scripts/desk_acceptance/summarize_shared_recovery.py <runtime>`
（Gateway目录）。它生成 `shared-recovery-targets.json`：要求每阶段与恢复末2秒
均有两观众原生日志，排除阶段外旧样本，分别记录首次达到基线的时间与末段
是否仍至少达到基线。报告附输入和工具SHA256，不输出连接身份；一次达到
基线后又降低不能冒充末段恢复。它仍然只比较 SDK 目标，不证明画面质量。

### 通用恢复请求合并

普通 smoke 现额外连续发送四条真实 refresh，要求后续继续解码、业务不变，
至少推进一个、至多两个投递epoch；待执行刷新可能隔离前一次key，不能把
SDK刷新次数和可见epoch一一对应。`media_recovery::Recovery` 的确定性时间
回归直接核对调度次数和250 ms边界，覆盖客户端错误与主机lag混合请求。
V1/可靠视频和V2复用此调度器；主机lag立即隔离旧接收队列，视频在待执行
恢复期间暂停转发，控制及ACK继续处理。真实广播过载和V1端到端需另测。

普通 `--media-smoke` 现在支持 `--media-wire-version 1|2`（工具默认2，保持原调用
兼容）。选择1时省略产品URL的 `media_profile`，验证真实默认V1配置；选择2时
显式请求已有 dependency2 配置。两者共用初次解码、三次刷新、刷新突发、非法
控制拒绝、可靠回退及业务会话检查，只按协议版本核对通道名称和hello版本。
V2专用回执、迟到ACK等probe不接受V1选择。构建manifest记录所测wire版本。
后续V1 TURN真实结果见handoff，补足此前V1端到端基础恢复证据；真实广播
过载注入仍未完成。工具选择不改变产品默认值或新增平台业务分支。

### 输入预取往返对照

输入时序观察器现按真实protobuf格式解析H264/HEVC/AV1的单图片PTS，重复记录
必须属于同一图片；不支持或歧义格式、不同图片PTS会记录观察错误而不伪造关联。
可用 `node --test scripts/desk_acceptance/input_frame_timing.test.mjs` 在Gateway仓库
运行四项解析正反回归。HEVC解析通过不是浏览器HEVC出画证据。
FPS快照记录实际codec；输入测量失败仍保存已完成样本、当前等待阶段、可信源事件
状态及自有标记的单点RGB，不自动保存失败画布图像。

AV1现解析序列头的CICP色彩字段，将已知字段传给WebCodecs并随色彩配置变化
重建解码器；AOM的8位SDR RGB输入使用libyuv BT601有限范围转换，发送端显式
信令BT709原色/sRGB传递函数/BT601矩阵/有限范围。原±20标记容差保持不变。
显式原生合成导出额外包含27种饱和AV1色块，native_video_codec_probe.mjs用
私有1×1画布逐帧校验；这与真实桌面输入测量分开，不把合成解码当物理呈现。

真实input probe现每阶段50个按键，并记录输入POST与访问会话GET计数。GET
包含后台其他写操作预取，不等同于输入专属读；POST可批量承载多个输入事件。
对照须使用同一二进制、runner和input probe，manifest除deskApp之外摘要一致；
基线页面只能撤掉输入预取优化，不能拿整个历史产品版本替代。正常输入直接
POST仍带CSRF与实例绑定，只有明确未执行的CSRF拒绝可同请求ID重试一次。
必须分别报告到应用、到解码标记两段结果，不能因前者改善就声称画面长尾改善。

输入测量现在位于主画布像素/静态画质检查之前，使用独立1×1画布读取当前
VideoFrame，不反复getImageData产品画布。旧数据包含主画布读回/软件绘制条件，
与新数据不能直接当作产品优化对照。marker在发键前armed，分别记录首次匹配
帧的drawImage返回时间、Playwright观察时间及私有采样成本，均不是物理呈现。
解码耗时包含浏览器提交到输出回调的排队/调度，不是纯硬件时间。

V2还用已有host-created元数据关联应用事件→封装、封装→接收器按依赖交付、
交付→绘制三段；V1缺少该元数据时不推算它。前两段分别含上游窗口反压和
传输/重组/依赖等待，不能当纯编码或网络RTT。PTS只用于内存内64项有界关联，
不写报告；不同阶段P95不能相加。工具/codec摘要记录在原manifest。

### 稳态恢复等待候选

V2只有当前epoch实际解码绘制后才进入较短稳态等待；包重组完成、旧epoch通知
和gap释放定时器均不算成功解码。首图及新key保持800 ms启动保护，后续断链
沿用waitMs（产品默认300 ms）。required帧只触发恢复，不产生丢弃回执或SDK额度。
对照使用保留的旧Gateway与候选 `v2-steady-deadline-gateway.exe`，同一DLL/页面/
夹具，不能并发测量。media-fps.json的servedAdapter是实际响应摘要；manifest的
adapter摘要只是工作区输入。当前候选性能因桌面对话框遮挡尚未取得有效结果，
不能把普通TURN协议smoke通过等同于丢包长尾改善。

### 默认编码器UDP丢包与绑定拒绝

`DESK_ACCEPTANCE_MEDIA_SMOKE_LOSS=1` 现在可直接选择默认编码器，仍要求STUN及
`YOODESK_MEDIA_V2_DIAGNOSTICS=1`。10秒10%随机UDP丢包必须实际丢弃数据报、
loss期间仍有解码进展、无非预期回退/解码错误且业务保留；生成回执总数必须
与SDK成功结算相符。默认编码器未产生disposable时允许0回执，报告不得宣称
选择性丢弃已验证。原manual专用严格证明门槛仍保留，但不是本轮开发方向。

独立设置 `DESK_ACCEPTANCE_MEDIA_INVALID_BIND=nonce|peer|flow|replay` 可在同一smoke
执行真实绑定拒绝，复用既有字段、合法格式和已有STUN UDP夹具。要求可靠
视频恢复、同一业务和查询200、路径仍STUN、观测代理端点组合不变。不持久化
绑定内容，不将这些单流拒绝等同于完整跨会话权限或载体身份矩阵。

### 持续随机丢包观察

持续随机丢包可独立使用 `--media-smoke --media-path resume`，设置
`DESK_ACCEPTANCE_MEDIA_SMOKE_LOSS=1`、`YOODESK_MEDIA_V2_DIAGNOSTICS=1`，以及
`DESK_ACCEPTANCE_MEDIA_SMOKE_LOSS_DURATION_MS=120000` 进行两分钟观察。
时长默认 10000ms，允许 10000–600000ms；非 resume 随机丢包模式拒绝扩展时长。
`DESK_ACCEPTANCE_MEDIA_SMOKE_LOSS_PERCENT` 仍允许 1–50，默认 10，随机种子仍为 7823。
夹具按时长降低采样频率，将丢包阶段观察控制在约 120 次，恢复阶段仍保留
原有 12 次查询和健康检查；报告保存配置/实际时长、采样间隔、实际丢包数量、
出画进展和业务查询。启动器将对应超时增加扩展的观察时长。
该模式允许既有自动 WSS 回退，但要求同业务、最多一次载体退役/视频回退、
丢包期间和恢复后均有出画进展且无解码/分片错误；固定 STUN 模式仍使用原十秒严格检查。
两分钟或十分钟通过都不能代替长期稳定性、资源回收或物理输入延迟证明。

### 编码失败时的文件并发

独立选择 `--media-smoke --media-path turn`，同时设置
`DESK_ACCEPTANCE_MEDIA_SMOKE_FILES=1` 和 `DESK_ACCEPTANCE_MEDIA_SMOKE_CODEC_FAILURE=files`。
先使用真实 AV1 解码，合成文件上传/下载均进行中且下载已有进展后，才启用
既有异步解码故障注入器并请求新关键帧。要求默认及软件尝试恰好两次错误、
一次能力缩减，恢复到 H.264 真实出画时两项文件任务仍未结束，原业务和媒体
保留。最终校验两个 8 MiB 文件、原稳态共享预算、业务查询和错误计数；报告
包含 codecRecovery 的格式、恢复耗时、文件进度及并发状态，不含文件内容。
普通模式仍要求零解码错误，故障模式只允许注入的两次；不清零错误计数。

### 隔离进程树资源采样

`gateway/scripts/desk_acceptance/sample_process_tree.ps1` 接受 `-RunnerProcessId`
（本轮 Python start.py PID）和 `-OutputPath`（新 JSONL 文件），每 15 秒只读
采样其进程树的私有内存、工作集、线程和句柄。它不保存命令行、路径、窗口标题、
凭据或桌面内容；以 PID 和创建时间匹配已观察的进程，避免 PID 复用误计。
采样器应在独立进程启动，不能作为受观察 runner 的子进程等待 runner 退出。
最长默认 900 秒，`-MaxSeconds` 可设 30–3600 秒，间隔可设 5–60 秒。
采样器结束后使用 `python scripts/desk_acceptance/summarize_process_tree.py`
`<observations.jsonl> --output <summary.json>` 汇总，要求足够预热样本、runner
已退出且观察过的子进程已消失；尚存子进程或 runner 尚活跃均不会通过清理检查。
增长数据仅供分析，不自动判定泄漏；整个夹具退出不能证明每个业务退出后的
资源回收，间隔采样也不能覆盖两次采样之间创建并退出的进程。

双观众模式另可设置 `DESK_ACCEPTANCE_MEDIA_SMOKE_CAPACITY=1`，必须配合
`DESK_ACCEPTANCE_MEDIA_SMOKE_MULTI=1`、`--media-smoke --desk-max-sessions 2`。
两位观众真实出画后，以现有授权提交第三个只读业务创建请求，要求精确返回
429/capacity_exceeded，且原两业务查询仍为 200；后续原有退出、重入和共享恢复
检查仍执行。若意外创建成功，夹具会尝试关闭该额外业务后保留验收失败。
该检查只证明业务会话数上限及退出后的额度复用，不等于媒体队列/内存上限证明。
可配合 `DESK_ACCEPTANCE_MEDIA_SMOKE_REENTRY_CYCLES=5` 重复退出/新邀请入场；允许1–5次，
默认1次，超过1次要求MULTI及max_sessions=2。每轮都必须使用不同的新业务、
真实解码至少3帧，原观众在该轮中继续出画；报告reentries仅保存脱敏状态。
错误次数和错误模式在创建运行环境前拒绝，不能靠提高会话上限掩盖槽位未释放。

### 跨会话资源与票据边界

现有MULTI probe在慢ACK阶段前先双向校验资源：自己GET200，对方GET及输入
空批次应403/404，自己的空批次400且不能是CSRF错误。空批次不发送任何键鼠。
对方events/stream票据申请必须拒绝；自己的有效事件票据与分布在第二HTTP
字段中的有效票据都应打开，回选固定业务协议，不回显票据。重放、错通道、
坏票据和第二字段中的坏/已消费票据应快速关闭而非超时。Cookie-only WS只作
观察，不能假设远程载体与LAN Cookie行为相同；本轮远程Cookie-only未打开。
记录只含状态、布尔和错误码，票据仅在浏览器内存流转，异常回选也脱敏。

MULTI probe现先执行 `lan_origin_probe.mjs`：在本轮Native HTTPS直连入口用本轮
CA验证TLS，登录临时本地Cookie会话并建立只读业务，再检查错误/重复/缺失
Origin403及拒绝后同票据仍可使用；合法Cookie可打开，坏票据（包括后续协议
字段）不得回退Cookie。finally删除临时业务并销毁Agent，不发送键鼠。凭据、
Cookie和票据不写报告或URL。
不要在已验证Connector上下文中伪造原始Origin后断言必须被Desk拒绝：该入口
按既有规则将头映射为可信上下文。直连Origin与远程来源授权是不同检查点；
既不绕过前者，也不为夹具移除后者。

### UDP限速文件与真实随机丢包组合

这是独立v2/STUN后台业务验收，Host请求30FPS，仅检查实际解码进展、原业务/媒体连续性、双向合成文件完整性、控制查询和预算，不测物理输入或可见FPS。不得替代原64MiB/0及5%各50物理输入、默认AV1/144FPS验收，也不能声称同机ICE代表公网打洞。

在Gateway目录使用已有隔离fixture运行。例如当前未接受的计量候选：

```powershell
$env:YOODESK_MEDIA_V2='1'
$env:DESK_ACCEPTANCE_MEDIA_PROFILE='dependency2'
$env:YOODESK_LAB_FILE_CREDENTIALS='1'
$env:DESK_ACCEPTANCE_MEDIA_SMOKE_FILES='1'
$env:DESK_ACCEPTANCE_MEDIA_SMOKE_UDP_FILES_DELAY_MS='0'
$env:DESK_ACCEPTANCE_MEDIA_SMOKE_UDP_FILES_LOSS_PERCENT='5'
$env:DESK_ACCEPTANCE_MEDIA_SMOKE_UDP_FILES_LOSS_SEED='17'
$env:DESK_ACCEPTANCE_MEDIA_SMOKE_UDP_FILES_MIB='64'
python scripts/desk_acceptance/start.py --gateway ../desk/artifacts/media-p3/v2-upload-sliding-timing-gateway.exe --connector ../desk/artifacts/media-p3/connector-lab-capacity-20261129.exe --web-service ../webservice/target/x86_64-pc-windows-msvc/release/web-service.exe --desk-library ../desk/target/x86_64-pc-windows-msvc/release/yoodesk_desk.dll --media-smoke --media-smoke-motion --media-path stun --fps 30 --relay-bytes-per-second 1048576 --desk-max-sessions 2
```

其他专用模式环境变量应清空或设默认0，尤其RECEIPT_ACK_DELAY_MS、RECEIPT_CANCEL、INPUT_FILES、SMOKE_LOSS、REVOKE、MULTI和CARRIER_LOSS；不得组合不相容的探测。UDP_FILES_DELAY_MS为空禁用此模式，0/50分别代表零延迟或双向各50ms。每方向固定8388608bit/s、524288字节队列。LOSS_PERCENT仅0/5，实际丢弃发生在不透明UDP数据包，不伪造回执或修改SCTP参数。非默认seed仅允许5%模式，范围1..2147483647。MIB仅8/64，默认8；64模式执行上限480秒、开始时签发600秒邀请，8模式仍180秒/300秒邀请。到期测试保持原20秒，不续期或替换授权。

两项文件须远端读回逐字节一致；保留至少64KiB新媒体、原业务/媒体、每次控制查询5秒上限及原预算断言。报告必须有实际profile、双向randomDropped增加的证据；queueDropped须单列，不把队列溢出称为配置随机丢包。UDP fixture限速不冒充已签名中继桶。失败或超时不能因部分文件完成而算通过。

报告为runtime目录中的media-smoke.json，manifest为media-smoke-builds.json。uploadReceipts包含实际probeLimit与PING计量；uploadWindow只含聚合数值，分别记录信用等待、槽位等待、write操作等待和finish等待，不含请求身份、header或载荷。旧mux没有该计量时为null。源码/二进制摘要必须与实际测试版本绑定，manifest中的browserAdapter仅是工作区输入，不能冒充实际嵌入版本。

### 真实挂起上传回执跨UDP黑洞

独立v2/resume/FILES，设置CARRIER_LOSS=blackhole、CARRIER_RECEIPT=1；UDP_FILES_DELAY_MS须为空、UDP_FILES_MIB恢复8、UDP_FILES_LOSS_PERCENT恢复0、LOSS_SEED恢复17，其余专用模式关闭。上述名称均带YOODESK_MEDIA_SMOKE_前缀。使用同一隔离start命令，但路径改为--media-path resume。模式默认关闭，错误组合在创建fixture前拒绝。

代理给该轮真实UDP双向各50ms延迟；双向文件仍进行中时等待真实Yamux PING处于pending，再切断UDP。没有人工扣留或伪造ACK。报告sharedIO.carrierRecovery记录切断前后mux/业务/视频、路径尝试枚举、原回执未完成数量和代理数值证据；nonce不写报告。成功必须看到切断后仍有原回执、最后一次WSS前观测仍挂起，以及双向实际forcedDropped增加；同时保留15秒自动恢复门槛、180秒总期限和原文件/业务/视频校验。覆盖未命中应明确失败，不能算跨回执切路已验证。

### 旧端重订阅兼容边界

resume随机丢包的恢复门槛以丢包结束时的decoded为基准，撤掉丢包后须在原20秒期限内新增至少6帧，报告resumeLoss.recoveryMs；丢包前累计帧数不能代替恢复进展。原业务、控制查询5秒、错误/回退及载体切换断言保持不变。短时通过不证明十分钟UDP持续，也不代表物理FPS/输入或资源回收。

DESK_ACCEPTANCE_MEDIA_SMOKE_REOPEN_COMPAT=server/client仅配合独立v2/resume smoke；FILES、REVOKE、CARRIER_LOSS等其他探测关闭。此模式使用真实双向50ms UDP延迟，验证能力晚到时可靠视频继续。server组合使用新Gateway SDK与旧ddf8 DLL；client组合使用无abort的fe18 SDK与声明能力的新DLL。必须观测媒体已可用，但缺少相应升级能力时零升级、原业务/原视频保持、仅一次业务创建、实际可靠解码前进与原业务控制200。

这是兼容性负向范围，明确不证明独立媒体、FPS、物理输入或文件传输。普通smoke的独立媒体/刷新/解码检查未放宽，成功报告分别写legacyReopen和独立scope。错误组合在创建fixture前拒绝，180秒期限保持。
