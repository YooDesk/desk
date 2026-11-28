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

## 指标

设置 `YOODESK_VIDEO_METRICS=1` 后，原生桥接每秒输出一条
`Desk video metrics: { ... }`：

- `atMs`、`conn`：本机时间及会话内数字编号，不包含凭据或画面。
- `fpsTarget`、`encoderTargetKbps`：SDK 的目标，不是已实现的吞吐。
- `inflightFrames`、`inflightBytes`、`blocked`：未获解码确认的画面和额度阻塞。
- `ackedFrames`、`ackedBytes`：累计确认；累积 ACK 可以一次释放多帧。
- `sourceAckP50Ms/P95Ms/MaxMs`：最近至多 256 次源帧到解码 ACK 的耗时。
- `ackGapP95Ms/MaxMs`：最近至多 256 个确认间隔；返回路径也会影响此值。
- `stalledMs`：有画面在途但长时间没有 ACK 进展，供 SDK 超时处理。

浏览器的 `window.__yoodeskDesk.decodeOutputGaps` 记录最近至多 256 个解码
输出间隔的 P95、最大值，以及距上次输出的时间。静止画面或用户主动退出
不能按这个时间直接判为卡顿；只在持续变化的真实桌面夹具中判断连续性。
解码输出与 `drawImage` 都不能证明物理屏幕已经呈现。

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

该回环测试不是桌面验收；真实桌面结果另行归档，并与动态窗口改动前的
相同场景逐阶段比较。随机丢包验收须使用控制真实网络包的环境或实际 UDP
媒体载体，当前工具不能替代这一项。
