# SCTP 批处理与重复验收记录（2026-12-01）

## 当前真实恢复与长测入口

固定文件名不再变动。Gateway c1a6490a与Native ccfc6e57的真实同服务两轮恢复已分别在4779.164／4775.656ms通过，十秒未重试失败Peer、同业务与Native清理通过；六SDK当前全量1373通过／6原跳过、六构建通过。SDK在fence后按最后真正解码计算剩余500..3000ms预算，既有期限不延期；初始key/gap仍3000ms。固定500ms前轮在约39秒10%场景退媒体的失败保留，不能只凭恢复通过宣布优化完成。最新候选哈希、正在运行的600秒测试进程、规则备份和全部剩余范围以[最新交接](weak-network-agent-handoff-20261201.md)顶部为准。

## 最新：既有共享QoS的慢观众退出回归

只读核查确认当前video_bridge把真正解码ACK/连续无ACK超时送入原SDK QoS，丢弃回执不生成解码/QoS样本；没有据此改造另一套调节算法。新增一项使用实际SDK私有控制器实例的回归：两观众健康时144目标保持；慢观众持续425ms延迟使共享码率和FPS下降；快观众继续25ms回复不能掩盖仍在的慢观众；慢观众退出后共享FPS目标恢复144。不主张独立编码/快慢帧率隔离，不把它当实际渲染、码率完全恢复、双观众资源回收或P5完成。

首次测试漏等原SDK码率调整冷却期而失败；只修正测试时序，与现有单观众回归一致，生产SDK算法没有修改。修正后1项通过、91项过滤，约6.2秒；没有把它称作完整SDK回归。SDK构建存在原有上游/PDB警告，未宣称其全消失。日志 shared-qos-departure-test-20261201.log 与 shared-qos-departure-cooldown-test-20261201.log 均保留，artifacts/shared-qos-departure-20261201-summary.json 绑定Desk接线/反馈/SDK源码、锁与测试EXE哈希。

固定恢复入口现额外启用既有的1Hz VIDEO_METRICS/VIDEO_QOS_DIAGNOSTICS，并在启动manifest记录请求，用于后续对齐解码停顿与目标FPS/码率、在途字节/额度阻塞；没有新增生产日志点。默认只校验四个固定产物的模式再次通过，所有运行产物哈希不变。本轮没有运行网络/采集服务，真实启动的用户选择仍未答复，不把自动goal续作视作该问题的明确答复。

## 最新固定入口与静态检查

RTC两处format宏括号告警已通过等价语法修正解决，RTC严格lib Clippy通过；实际Connector依赖图在Windows x64/静态CRT/release lib严格Clippy通过。现有证书/指纹8项回归通过，不代表重跑或替代前述整套RTC/SCTP回归；SCTP包含tests的旧58项告警仍不在这次通过范围。

固定路径Native现为 `c4821b5973a29c33118b7c8126e5fd5c9c24bdfa8473b915baf706dffeb5b277`。旧9a32已先保存为 `artifacts/weak-network-lab/archive/connector-http-9a32ed72.bin`，默认Native不变；新 `artifacts/connector-lint-clean-manifest-20261201.json` 绑定源码和产物，Windows x64/系统DLL导入检查通过，launched/runtimeAccepted均false。

`scripts/start_weak_network_recovery.ps1` 默认只校验6b604352 Gateway、c4821b59 Native、6e073 Host、54f443 Desk DLL，不探测网络或启动实验服务。显式 `-Run` 才会使用这四个固定产物创建一套服务并顺序执行两轮恢复probe；相同固定路径服务已运行时拒绝替代启动，用例失败不自动重跑。脚本隔离并恢复原实验环境开关，沿用原期限/授权/角色/Native清理门槛。默认校验已实跑通过，-Run尚未执行。该恢复probe允许既有可靠视频回退，不替代严格独立媒体、文件、CPU/FPS或输入门槛。

已发出一次异步选择，请用户决定是否允许固定服务首次启动可能的防火墙提示，或者继续离线。没有把未答复当作允许，也未修改防火墙规则。

## 最新：复用服务时隔离输出与日志窗口

旧重复入口把轮次开始后新增的runtime文件全部搬走，无法区分探针输出和后台新建的服务journal/state，已改为每轮创建 `smoke-runs/case-XX`，通过 `DESK_ACCEPTANCE_MEDIA_SMOKE_EVIDENCE_DIR` 让探针直接写入。不再搬动任何服务文件。证书、访问密钥、LAN访问检查仍读原runtime；共享文件/取消/撤权scratch、源归属日志、进度和最终报告写当前case。默认单轮继续写原runtime。输出目录必须是真实存在且位于runtime内部的目录，根目录/外部路径/文件被拒绝。

Host摘要改为按Global/Edge角色读取，并以本轮浏览器探针启动时的字节偏移建立窗口，只纳入之后新增的完整日志行；忽略开始前未完成的旧行及当前仍未完成的尾行，日志截断/替换报错。它保证不读取窗口前的旧证据，不是按business ID匹配日志；若旧会话在窗口后才异步结束仍需在真实复用时验证归属，不能据此声称业务级日志关联已全部完成。

五项复用回归（包含模拟服务在第一轮中新建journal，第二轮仍留在原位）和四项实际文件/日志窗口回归通过；media_smoke/revocation探针语法检查通过，未启动真实服务。运行和服务复用仍须真实验收，撤权类用例仍禁止重复模式。

健康链路CPU前置模型对照也已完成：release构建、零延迟/无pacing/批量64，每进程相同1GiB工作量，先做一对预热并排除，再交替八对。GetProcessTimes测得用户CPU中位数均0.828125s，总CPU 0.859375→0.875000s（+1.818%，约一个Windows计时粒度），墙钟中位数0.972906→0.973045s。证据 `artifacts/sctp-recovery-cpu-20261201-summary.json` 绑定release模拟EXE及所有逐轮指标。没有预声明可接受退化阈值，不将该结果判定为CPU或144FPS验收通过，更不能代替Native/Host实际资源测量。

只读前置检查：屏幕中心不再是系统对话框，当前网络仍Public、防火墙监听通知开启；固定新Native入口没有现存应用规则，Gateway原Public入站Block仍在。因此本轮没有启动实验网络程序或更改规则。固定9a32及其manifest的全部源码/锁哈希复核一致。

## 最新：保留DATA批处理，单独提取恢复确认

当前源码在SCTP提供 `poll_recovery_ack`，只提取缺口、重复和最后缺口闭合的SACK；SctpHandler每个入站数据报后调用。DATA、普通健康ACK及仅I位的请求仍走原批量发送，不新增wire或OS分支。关联测试核对该接口不清DATA队列、不推进发送TSN、不改cwnd/T3；实际handler的丢首包批次保留三份报告并在T3前触发快重传。原健康批处理测试继续通过。

同批量64/64MiB的独立开关对照：0%确认数两边都是963；5%两种子207.248/203.275秒→146.033/145.579秒（完整字节校验），T3 783/777→602/615。10%seed17完整474.146秒，seed7823仍在480秒超时，仅收63,373,312字节；失败保留。当前证据 `artifacts/sctp-recovery-gap-only-20261201-summary.json`；更早将仅I位也立即提取的试验导致健康确认数增加，已收紧条件，其原始失败/对照保留在sctp-recovery-ack-20261201-summary.json。均为零延迟无pacing的单向模型，不能称真实Desk吞吐/流畅/CPU/FPS已验收。

验证：SCTP215通过、1原忽略、doc1通过；直接编译实际RTC源码283通过，其中handler12通过。原生产manifest的上游旧example webrtc dev依赖需要未缓存dtls0.13，独立离线命令无法执行；用 `connector/scripts/prepare_rtc_handler_tests.py` 生成ignored夹具，仅去掉源代码未使用的该开发依赖，原源码不复制、不改生产manifest/根锁，实际使用夹具锁明确绑定在产物manifest。SCTP严格lib Clippy通过；RTC严格lib Clippy两处旧格式告警失败，未掩盖。

已把当前源码静态CRT/Windows x64构建到同一固定路径 `artifacts/weak-network-lab/bin/connector-http.exe`，SHA256 `9a32ed7283b04b8f7c70c8a37f3cf495544fa1af4380fbb47b641b341f046ee1`。原d58先按哈希归档为 `archive/connector-http-d58f8667.bin`；默认Native未动。新 `artifacts/connector-recovery-ack-manifest-20261201.json` 记录8个系统DLL直接导入、源码及root/夹具锁，launched/runtimeAccepted均false。真实新组合验收、CPU/144FPS和完整弱网范围仍未完成，没有启动网络服务或更改防火墙。

本轮没有启动浏览器、Gateway、Native 或 Host，没有修改防火墙。固定路径 Native d58f8667 及其记录的生产源码哈希复核一致，尚未真实运行验收。

## 服务复用入口

Gateway `scripts/desk_acceptance/start.py --media-smoke --media-smoke-runs 2` 现在可在一次建站/授权后顺序重复同一 smoke，共支持 1..5 轮。Gateway、Native、Host 使用同一组进程；浏览器仍按用例独立运行。默认 1 轮行为不变，重复功能尚未用真实服务验收。

探针直接把本轮输出写入 `runtime-*/smoke-runs/case-XX/`，不搬动服务文件。`smoke-runs/index.json` 记录进程 PID、各轮结果和case文件列表。服务日志是整套实验的累计日志；Host断言仅读取本轮窗口，进程级诊断预算仍由所有轮次共享，不能把后轮缺少诊断误称为无故障。任一用例异常、超时或服务退出即停止，不自动重启；由原启动器 finally 清理实验进程。撤权等改变授权状态的用例禁止使用重复模式。

五项无网络回归覆盖同 PID/独立证据、失败留证且不重试、轮中服务退出、初始服务已退出，以及非法模式在构建/网络探测前拒绝。`--prepare-only` 搭配重复参数已核对 6b604352 Gateway、d58f8667 Native、6e073 Host、54f443 Desk DLL，不启动程序。运行时依然须遵守现有防火墙规则，不通过改名绕过阻止。

## 模型和生产代码的确认合并

`connector/vendor/rtc/src/peer_connection/handler/sctp.rs` 明确将一个驱动批次的入站 DATA 合成一次发送刷新及 SACK；现有 `a_burst_of_reads_produces_one_flush_not_one_per_packet` 测试固定了这一行为。`vendor/webrtc/src/peer_connection/driver.rs` 的 `MAX_UDP_RECV_BURST=64`。本轮没有修改上述生产逻辑，也没有改变 RTO/拥塞控制。

已有 `rtc-sctp/examples/sctp_e2e.rs` 是零延迟、无带宽限制、单向可靠有序流的内存模型，原版本一次吃完整批入站再发确认。新增可选方向 `both|data|ack` 和入站批量 `0|1..1024`，0 保留原行为；限制批量时，只对新发出数据报随机丢弃一次，未消费的旧数据报不会再次过损。它不是完整 RTC/DTLS/TURN 驱动，也不是双向 Desk 文件/视频/输入验收。

固定 64MiB、16KiB 消息、seed17/7823，原 480 秒虚拟期限保持：

| 入站批量 | 5% 双向数据报丢失，秒 | 10% 双向数据报丢失 |
| --- | --- | --- |
| 0，无限批 | 207.248 / 203.275 | 两组超时 |
| 64 | 207.248 / 203.275 | 两组超时 |
| 1 | 124.275 / 116.153 | seed17 完整395.981秒；seed7823超时，仅收66,371,584/67,108,864字节 |

成功样本均逐字节核对，超时没有补计为完整。批量1的5%样本 SACK 接收数约50,000，批量64约12,700；发送刷新同时包含 DATA 和 SACK，因此不能把差异完全归因于单一确认策略，也不能跳过CPU/健康链路144FPS的门槛直接改产品。

另在原无限批模型分离丢包方向：5%仅数据方向为94.349/88.526秒，仅确认方向为12.800/6.294秒，双向207.248/203.275秒；10%仅数据334.545/321.657秒，仅确认93.400/56.892秒，而双向超时。随机数流仅由实际过损方向消费，不能把这些数值当严格可加的因果分解。

证据：`artifacts/sctp-loss-direction-20261201-summary.json`、`artifacts/sctp-read-batch-20261201-summary.json`，各含源码/模拟EXE哈希和逐轮UTF-8日志；原对照保留。新增CLI默认无限批的结果逐项复现旧快速恢复候选，未通过改变默认条件抹去旧失败。

下一步验证在保留健康链路批处理的前提下，仅及时发出恢复确认是否能改善缺口报告/T3等待；先覆盖真实 SctpHandler 的入站批处理，再比较CPU/帧率与完整弱网文件、媒体连续性和清理。完整 P1–P6 和七类缺口继续有效。
