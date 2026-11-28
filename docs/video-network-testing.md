# 弱网测试与指标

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

设置 `YOODESK_VIDEO_METRICS=1` 后，原生桥接每秒输出一条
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

浏览器的 `window.__yoodeskDesk.decodeOutputGaps` 记录最近至多 256 个解码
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

`YOODESK_MEDIA_SECONDS` 可选 5–120 秒，默认 30；短测不能代替 30 秒基线。
`resume` 在初始帧率测量后执行 STUN→WSS→STUN，验证业务会话身份不变。
媒体失败回退后，本页保持可靠视频，这是当前明确策略。

设置 `YOODESK_MEDIA_UDP_DROP=1` 时，STUN 测试通过固定两端的加密 UDP
代理运行，双向候选改写避免旁路；健康测量之后全丢包 800 ms，再验证恢复。
进一步设置 `YOODESK_MEDIA_UDP_RANDOM=5` 可运行固定种子 1 的 5% UDP
随机丢包阶段，同时通过生产 SDK 发送桌面查询。报告包含实际转发/丢弃计数。
全丢包期间预先排入解码器的帧仍可能输出，网络中断以代理计数为准。
延迟可用 `YOODESK_UDP_DELAY_MS` 指定（0–500 ms）；这些都是同机测试，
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

设置 `YOODESK_MEDIA_UDP_RATE_BPS=5000000`，会在健康测量后对每方向的
UDP 载荷施加 5 Mbps 上限（不计 IP/UDP 头），使用明确的 128 KiB 等待队列，
满队列丢尾并计数。持续 12 个采样周期后恢复容量，最多观察 30 秒；恢复
成功要求连续三个完整区间达到目标帧率的 98.5%，同时保留会话、媒体通道
且无解码/分片错误。报告给出各方向吞吐、控制查询和队列统计。

校准脚本现覆盖六组：0/50 ms 与 0/5% 丢包的四组合，加上有/无 50 ms
延迟的饱和 5 Mbps。限速组要求实际交付为配置的 ±5%，收到的包精确等于
输入减去显式丢弃，且内容正确。`deliveryLate*` 相对实际串行发送时刻统计，
不把预期的限速排队当作计时器迟到；端到端排队仍由独立收包时间测量。

`YOODESK_MEDIA_CONTROL_BASELINE=1` 在视频阶段结束后真实删除该测试的
业务会话，仅在客户端阻止自动创建替代会话，然后通过同一生产 SDK/Native
连接查询真实 Backend 的 capabilities。它核对 Native peer/ICE 端点不变、
视频帧数不再增长、20 次响应均为已授权的协议 v2。只停止源动画不能替代
这个基线：实测静态画面仍可能产生视频输出。视频阶段读取 session、无视频
阶段读取 capabilities，两种载荷不同，不能据少量样本直接宣称延迟改善倍数。

`YOODESK_MEDIA_FAULT=1` 在健康测量后关闭真实普通媒体 DataChannel，验证
只重开视频到可靠载体、仅回退一次、同一业务会话和 Native peer/ICE 端点、
继续解码且控制查询有效。它不模拟真实键鼠操作，也不重放输入或文件写入。

### 编码填充与静态画质对照

`YOODESK_H264_NAL_DIAGNOSTICS=1` 在Desk业务端按秒输出累计NAL类型字节、
piece数及未知封装数，支持Annex B/AVCC；歧义不分类，不改数据或参考策略。
累计值可能包含预热、弱网和后置画面检查，不当成正式FPS窗口的带宽统计。

`YOODESK_MEDIA_QUALITY=1` 为Gateway的 `media_fps.mjs` 增加测帧结束后的
固定文字/细线/色块图案。需要Pillow和已校准2560×1440实体桌面，先确认自有
窗口占有桌面，再只保存中心2160×1040裁剪及浏览器解码裁剪。Python报告RGB
MSE/MAE/PSNR，不能当作感知质量或所有运动内容的质量。该模式不自动将PSNR
阈值计入passed；应核对旧/新参考像素相同，再明确比较实际差异与适用范围。
Canvas读回仅发生在FPS测量后，避免将软件栅格化影响混入吞吐结果。

新运行的 `media-builds.json` 包含质量探针JS/Python的SHA256。使用旧DLL作
对照时通过 `--desk-library` 指定保存的原文件，其他组件、源图案和夹具保持
同条件，不修改已安装服务或把不同网络配置的历史数字直接作为配对基线。

### 撤销与绑定反向验收

`YOODESK_MEDIA_REVOKE=1` 在已签名的真实桌面链路中禁用/恢复隔离服务的Desk
协议，验证现有媒体停止、旧上下文拒绝或关闭，并在新浏览器上下文、SDK实际
就绪后检查禁用前未使用邀请不能重新登录，而恢复后新签发邀请可以登录并读取
真实capabilities。设置在finally恢复，不读取或输出管理设置中的密码。

`YOODESK_MEDIA_INVALID_BIND=nonce|peer|flow|replay` 使用显式STUN及UDP端点
观察，向真实已授权媒体能力通道发送指定绑定错误（保留合法字段和数值范围）。
预期是拒绝媒体能力，可靠业务连接继续；同一session及ICE端点、仅一次视频
回退、恢复目标帧率和控制查询成功均为门槛。它不授权匿名资源，不替代跨账号/
SID/代次/租期的完整矩阵，也不记录绑定凭据。

### 真实输入观察

`YOODESK_MEDIA_INPUT_PROBE=1` 使用显式STUN、校准UDP代理，在FPS测量后增加
0%和5%丢包两个阶段，各10次F4。每次都验证自有动画窗口为实体前台/桌面
采样点的所有者，再通过生产Viewer canvas发键；目标应用必须收到trusted
事件并改变唯一颜色标记，随后观察真实WebCodecs解码canvas。不得改成在目标
页直接合成键事件或仅把HTTP200当成功。

报告分别给出应用处理UTC差、返回解码观察单调时间差和原始样本；新版本含
每条UTC、媒体缺口增量及阶段末媒体/错误状态。偶数样本中位数取两中间值平均。
同机UTC不是网络RTT，canvas读回/轮询不是显示器呈现时间，样本P95不当总体
分位。此模式只验证交付并量化时延，不自动把低时延体验计为通过。探针SHA256
记录在media-builds.json；结束恢复丢包和自有事件监听，不操作其他应用。

### 直接IDR与帧率计数门槛

`YOODESK_MEDIA_IDR_PROBE=1`（配合 `YOODESK_H264_NAL_DIAGNOSTICS=1`）在正常
FPS测量后连续请求三次refresh_video，检查每次恰好一个新epoch、重置Decoder
后的真实输出、type-5 NAL增量、后一秒无重复关键起点及无媒体缺口/回退。
`YOODESK_IDR_DIAGNOSTICS=1` 额外输出encoder-created/input-accepted固定事件，
每进程最多512条，无会话/流身份；accepted仅表示编码器接受输入，实际IDR
仍必须由NAL和新解码器证据证明。它不验证LTR，也不把观察时间当物理呈现时间。

FPS为计数窗口中的实数，门槛为 `max(target*0.985,target-2)`；默认144仍要求
至少142。低目标不再使用ceil把相对容差抹成零，例如30允许至少29.55。
报告明确给出minimumDecodedFps，门槛实现SHA256写入media-builds.json，独立
3项回归检查144边界、8秒窗口少一帧和全部合法目标的两项容差约束。

### 非参考帧与NVENC能力查询

`YOODESK_NVENC_NONREF_P=1` 是默认关闭的编码实验，必须配合真实NAL诊断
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

`YOODESK_NVENC_REFERENCE_MODE=native|manual` 是显式实验，不改变默认驱动。
native为原生VBR基线；manual交替提交参考与非参考P。实际输出标记必须来自
生产编码回调且匹配目标帧率；仍经其他路径编码的画面不能冒充实验生效。
配合 `YOODESK_H264_NAL_DIAGNOSTICS=1` 记录实际参考VCL分布，未知输入不推断。

`YOODESK_MEDIA_NONREF_DECODE=1` 在FPS测量后启动第二真实WebCodecs解码器，
由既有刷新操作取得新IDR。产品解码与ACK保持完整，只有第二解码器跳过保守
识别的非参考P。完整原生解码平面异步复制/哈希后按timestamp比较，像素/哈希
只驻留有界内存，不写报告；要求单一不中断解码代次。它验证编码依赖基础，
不把局部客户端跳帧当成已实现的网络丢弃、SDK丢弃回执或LTR恢复。

### v2边界与额度单元测试

`frontend/tests/media-wire-v2.test.mjs` 和 Rust `media_wire_v2` 使用同一41组
`protocol/media-lane-v2-vectors.json`，只验证候选二进制/回执边界和Sender链，
不创建媒体能力或跳过实际网络画面。v1测试保留。六SDK同步新模块但未在产品
入口导入/启用，新增schema不能当作已协商支持。

引擎 `video_window` 专项检查内部discard_fetched/discard_batch_fetched：必须
已有真实解码启动、Host已取走目标；错误批次不得部分扣除；重复/未知不再
发额度；后续真实ACK计数不含已丢弃字节。上层认证/可丢弃性账本验证仍必需，
这些底层窗口测试不证明恶意网络回执已经被安全处理。
