# 弱网远程：交接与续作记录（2026-11-30）

> 2026-12-01用户要求交接。请先读整理后的 [最新接手文档](weak-network-agent-handoff-20261201.md)，本文件以下保留详细历史。当前固定组合尚未真实运行验收，goal为blocked，未部署/推送/改防火墙。

## 2026-12-01 续作：固定测试程序路径，停止反复启动

### 当前阻塞审计：等待固定服务首次启动选择

最后只读复核：6b604352 Gateway、c4821b59 Native、6e073 Host、54f443 DLL四个哈希全部一致，实验网络/SDK测试进程均无残留；当前网络仍Public，防火墙及NotifyOnListen开启。之前关于“仅启动一套固定服务、首次弹框由用户处理”或“继续离线”的异步选择仍无明确答复，未运行-Run，未改防火墙。自动goal续作消息不当作该选择的人工答复。

同一真实验收阻塞从发出选择的回合，经过共享QoS独立回归回合，到本次复核连续三轮存在。前两轮可独立完成的静态检查、构建、共享QoS回归已完成；当前候选下一步需要真实运行证据来定位剩余吞吐/媒体问题，不继续以新增离线小测试替代。上一轮归类为有进展，本轮为阻塞条件复核，不伪称有正在运行的等待进程。

仍未证明：新固定组合真实恢复与两轮服务复用/清理；原480秒双向64MiB完整回读和至少10个真实输入重叠样本；144目标/142floor、0%和5%各50输入/像素/视频连续；600秒10%等弱网矩阵；Edge入口/角色替换/撤权租期/多屏资源；原P4等画质/LTR及P6 HEVC/平台worker完整矩阵。没有缩小P1–P6/七类范围，也没有整体通过结论。

用户明确同意固定启动后，先使用 scripts/start_weak_network_recovery.ps1 -Run，只创建一套服务、复用两轮；附着原进程/资源采样，保留失败且不自动重跑、不操作外部系统弹框。该第一步仍只是可靠退路恢复probe，不取代上述严格媒体/文件/FPS等门槛。

最新独立进展：审查确认真实decoded ACK及连续无ACK超时已接入原SDK QoS，丢弃不产生伪造反馈；未修改生产算法。新增SDK共享控制器私有实例回归，证明慢观众令共享码率/FPS下降、快观众回复不掩盖它、慢观众退出后剩余FPS目标恢复144。首次测试漏等既有码率冷却期而失败，仅修正测试时序后1 pass/91 filtered（非全套），两份日志保留。该测试不启动采集/网络，不证明实际FPS、码率完全恢复或双观众资源回收。artifacts/shared-qos-departure-20261201-summary.json 绑定实际SDK/Desk源码/锁/测试EXE；生产SDK、ABI、DLL/EXE均未动，构建原有上游/PDB警告不在本轮修复范围。

固定 scripts/start_weak_network_recovery.ps1 现在显式请求既有1Hz VIDEO_METRICS与VIDEO_QOS_DIAGNOSTICS，启动manifest也记录这两标志，方便真实停顿时判定SDK目标FPS/码率与额度/在途积压。没有新增生产日志点或算法。只校验模式通过，6b604352/c4821b59/6e073/54f443四产物均复核未变；没有运行-Run。真实启动选择仍待用户明确答复，不重复提问、不把自动goal继续消息当选择答复。

最新固定候选：artifacts/weak-network-lab/bin/connector-http.exe SHA256=c4821b5973a29c33118b7c8126e5fd5c9c24bdfa8473b915baf706dffeb5b277，尚未启动。此轮仅等价修正RTC证书/DTLS两处format宏括号，RTC严格lib Clippy现通过，实际Connector Windows x64/静态CRT/release lib严格Clippy通过，现有证书/指纹8项通过；未重计旧283/215全套回归，SCTP tests旧58告警不在通过范围。构建和8个系统DLL直接导入检查通过，默认b79f253d保留；旧9a32先保存为 artifacts/weak-network-lab/archive/connector-http-9a32ed72.bin。新 connector-lint-clean-manifest-20261201.json 绑定两处额外源码/产物，launched/runtimeAccepted=false。旧9a32 manifest的历史固定路径现已被更新，复核请取archive。

准备好 scripts/start_weak_network_recovery.ps1：默认只校验四个固定产物（已执行通过），显式-Run才用6b604352 Gateway+c4821b59 Native+6e073 Host+54f443 DLL创建一套服务并顺序重复两轮恢复probe；拒绝相同路径服务已运行时替代启动，失败不自动重跑。会隔离并恢复调用者实验环境开关，期限/权限/清理要求不变。该probe仅证明有授权的可靠退路恢复，不替代严格无fallback/视频/文件/真实输入/FPS门槛。

已异步向用户询问一次是否允许只启动该固定服务集合、首次若有防火墙弹框由用户处理，或者暂不启动继续离线。问题因已观测到Public/NotifyOnListen开启、新Native路径无应用规则及用户“不反复新程序/弹框”约束而提出；没有要求修改安全规则。尚未收到答复，不能把沉默当作允许；本轮没有运行-Run或修改防火墙。下一步若用户同意，执行上述固定入口并附着资源/进程采样，完成两轮真实恢复及清理后再继续原完整弱网矩阵；如未同意，继续独立可做的开发，仍保留全P1–P6/七类范围。

最新验收入口修正：不再把runtime轮中新增文件搬走（可能搬动后台服务journal/state），现在每轮直接写 smoke-runs/case-XX，服务root只读取证书/密钥/累计日志。默认单轮路径不变，重复撤权仍禁止。Host摘要按Global/Edge角色读取，并只纳入浏览器探针启动后新增的完整日志行，旧窗口/半行不计，截断/替换拒绝；它不等同business ID关联，窗口后异步旧会话结束的归属仍待真实复用检查。五项复用+四项文件/日志回归、探针语法检查通过；尚未现场复用运行。源码 smoke_evidence.mjs 已加入运行manifest哈希范围。

新增健康链路CPU前置模型：release SCTP例子、0%/批量64/相同1GiB工作量，一对预热排除+八对交替。用户CPU中位数两边0.828125秒，总CPU0.859375→0.875000秒（+1.818%），墙钟0.972906→0.973045秒。没有预声明退化容差，也不是Native/Host测量，不能宣称CPU/144FPS验收通过。证据 artifacts/sctp-recovery-cpu-20261201-summary.json。固定9a32及原manifest所有源码/锁哈希复核一致，本轮不改生产SCTP/RTC。

当前桌面中心已无Shell_SystemDialog，所有实验网络进程为0；但网络仍Public，防火墙监听通知启用，固定新Native路径无现存应用规则，Gateway旧Public入站Block仍在。本轮没有启动实验网络程序、修改防火墙或部署推送。后续仍需在满足用户“不反复拉起新程序/弹框”约束下完成固定组合真实验收；不能把离线CPU或入口测试代替完整P1–P6/七类门槛。

最新候选已更新：固定路径 artifacts/weak-network-lab/bin/connector-http.exe SHA256=9a32ed7283b04b8f7c70c8a37f3cf495544fa1af4380fbb47b641b341f046ee1，尚未运行。上一d58f8667已核对归档到 artifacts/weak-network-lab/archive/connector-http-d58f8667.bin，原d58 manifest的历史路径现在已被新候选覆盖，复核旧产物请用该archive；默认b79f253d/旧fe95未动。9a32静态CRT/Windows x64构建与系统DLL导入检查通过，新 connector-recovery-ack-manifest-20261201.json 绑定源码/root锁/测试夹具锁，launched/runtimeAccepted=false。不要把旧真实结果移给新候选。

本轮真正修改生产SCTP+RTC handler：入站后仅提取缺口/重复/最后缺口闭合SACK，DATA/普通健康确认/I位单独请求保留原批处理。实际handler原反例0份/应1份先失败，现同批三份缺口报告在T3前触发快重传，健康批处理旧测试保持。SCTP215通过/1原忽略、doc1通过；实际RTC源码283通过（handler12），严格SCTP lib Clippy通过。RTC严格lib Clippy两处旧format!格式告警未过，不能称全部静态检查通过。离线RTC测试夹具仅去掉源码未使用的旧example webrtc dev依赖，生产manifest/root锁未改；可复现脚本 connector/scripts/prepare_rtc_handler_tests.py，依赖/锁范围详见批处理记录。

批量64/64MiB模型当前对照：0%确认数保持963；5%207.248/203.275s→146.033/145.579s、字节完整；10%seed17完整474.146s，seed7823仍480秒超时，仅收63,373,312/67,108,864。新 sctp-recovery-gap-only-20261201-summary.json；早期I位也提取导致健康确认数上升的中间试验保留但已收紧。该模型不代表真实CPU/144FPS、视频、输入、双向文件或无fallback验收。下一步应在固定新组合上完成实际恢复probe/原64MiB与媒体连续性，并验证开销；完整P1–P6/七类缺口不变。本轮仍无网络监听、防火墙/安装服务修改或部署推送。

最新进展详见 [SCTP批处理与服务复用记录](weak-network-batching-20261201.md)。启动器新增 --media-smoke-runs 1..5，复用Gateway/Native/Host并逐轮归档，任一失败/服务退出即停止、不重启；撤权状态修改用例禁止复用。5项无网络回归通过，prepare-only复核6b604352+d58f8667组合；真实复用尚未运行。默认单轮不变，浏览器仍按用例隔离，服务日志/进程诊断预算跨轮共享，索引明确记录限制。

重要新证据：生产SctpHandler刻意把驱动一批入站DATA合并成一次SACK，webrtc驱动MAX_UDP_RECV_BURST=64。扩展内存模型后，无限批/64批的64MiB、5%双向数据报丢失为207.248/203.275秒，而每包处理后发送为124.275/116.153秒；10%逐包仅seed17完整395.981秒，seed7823仍480秒超时（仅收66,371,584/67,108,864）。确认数量显著增加且DATA/SACK时序一起变化，不能直接把差异全部归因于SACK或跳过CPU/144FPS门槛改产品。原失败和默认无限批对照全部保留，模型不替代真实Desk。证据 artifacts/sctp-read-batch-20261201-summary.json 与方向分离 sctp-loss-direction-20261201-summary.json；下一步先在真实SctpHandler的无socket测试中验证保留健康批处理、及时发恢复确认的方案。本轮未改生产SCTP/RTC源码或候选EXE，固定d58f8667和manifest源码哈希复核一致；无网络监听/防火墙修改。

最新发送侧进展：按RFC9260 §7.2.4修正快速恢复三处规则：退出点冻结于进入时最高未确认TSN（旧103/应107）；仅给SACK实际缺口范围增加miss，不再把尾部未报告DATA视为丢失；实际快重传最早未确认DATA时重启当前RTO的T3，但较晚重传不推迟T3。四回归覆盖上述正反向行为，完整SCTP213通过/1原忽略、doc1通过、严格lib Clippy通过，tests严格Clippy旧失败仍保留。官方RFC摘录、三个修复前失败及after日志位于artifacts/rfc9260-fast-retransmit-20261201.txt、sctp-fast-*-20261201.log。

已完成隔离Native集成构建，固定实验路径 artifacts/weak-network-lab/bin/connector-http.exe，SHA256=d58f866730353f40b170c945be7f7cb2feb7fbce9c2a2c4a73af93621903e141。显式Windows x64+静态CRT，8个直接导入均系统DLL，无动态CRT。尚未启动/真实验收；manifest connector-sctp-corrections-manifest-20261201.json 的launched/runtimeAccepted均false，绑定源码/Cargo.lock及旧默认/实验哈希。默认b79f253d、旧fe95未替换；不启动服务、改防火墙或通过改名绕过阻止规则。

吞吐仍未解决：本轮全部修复后的零延迟64MiB模型5%seed17/7823为207.248/203.275秒，10%仍两组480秒超时，仅收33,554,432/30,605,312字节。对照 artifacts/sctp-fast-rules-comparison-20261201.json；仅退出点修复的中间实验也保留。不能把规则修正、构建或203秒模型当真实Desk吞吐/FPS/输入验收。下一步仍需定位T3主导吞吐和严格媒体停顿，并在允许的固定入口上验收新Native+6b604352 Gateway组合；完整七类/P1–P6范围均保持。

最新接收侧源码修复（仍无新网络程序启动）：重复DATA现在记录重复TSN并立即SACK，避免无I位重传再次等待延迟ACK；Gap ACK使用TSN环绕距离，超65535偏移留队待后续累计推进；SACK报告按路径MTU/16位chunk长度有界且最低缺口优先；累计接收推进、有序/无序分片连续性改为环绕加法。六新增回归均有修复前失败反例，含128 MTU生成4028字节SACK、回绕零偏移、整数溢出。完整SCTP209通过/1原忽略、doc1通过、严格lib Clippy通过；tests严格Clippy的上一轮58项失败仍未处理。详情Connector PROGRESS，before/after日志保留。

六组64MiB内存丢包对照与RTT候选全部指标相同：5%203.424/206.311s，10%仍两组480秒超时。确认本轮修复没有在该模型中解决吞吐问题；不能将这些边界正确性结果当真实Desk验收或声称媒体停顿已修复。artifacts/sctp-receive-comparison-20261201.json 绑定源码/模拟EXE/default Native哈希。旧媒体实验Native fe95和默认b79f253d均未替换，不含本轮源码修复；仍需后续集成候选和真实验收。已采有界恢复样本169条，其中133条RTO200ms、零rwnd和空pending均0，不能据此将所有T3归因于接收窗口或无数据；原始日志和摘要 sctp-duplicate-sack-recovery-trace-20261201* 保留。无防火墙/安装服务变更、部署或推送。

最新源码进展：Connector vendored rtc-sctp 的Gap ACK分支漏了累计确认已有的min_tsn2measure_rtt门槛，已补齐，防止同一发送批次被重复计入RTT。修复前两反例100→112ms、112→132ms；新增三回归含序号回绕/新批次/重传排除，完整SCTP203通过、1原忽略，doc1通过，严格lib Clippy通过。tests Clippy仍有58项告警失败，不能称全部静态检查通过。最初回归误用禁用RTT更新的测试夹具，已修正并保留最初失败。尚未构建新Native候选；旧fe95媒体实验EXE和默认b79f253d均未替换。

此修复不改善当前零延迟丢包模型：5%两种子199.553/201.451s变为203.424/206.311s；10%两组仍480秒超时。它是RTT估计纠正，不是吞吐修复，也不是最新Desk真实验收。完整新证据 artifacts/sctp-gap-rtt-comparison-20261201.json 绑定源码/模拟EXE哈希；原模型结果仍保留，下一步应继续细分T3等待、尾部丢失、低窗口恢复等原因，不擅自降低RTO或放宽480秒期限。本轮仍无浏览器/网络监听程序启动、无防火墙修改/部署/推送。

后续本轮进展（无网络实验进程）：修复 shared_io_probe 在并发上传/下载结束后提前停止控制监测的缺口；监测现持续到最终 parallel.bin 完整回读，最终回读必须有解码推进、无新增fallback，控制故障不能通过。原并发窗口/预算统计保留，新增 fullTransfer 明确 scope=concurrent-transfer-through-final-readback。新增实际执行浏览器工作负载函数的内存端点回归：正常完成、最终回读控制503、最终回读解码冻结，连同已有相关回归共8项通过。此项是验收完整性修复，不能称为传输性能修复。

为定位吞吐，在已有 rtc-sctp/examples/sctp_e2e.rs 增加握手后双向seed随机数据报丢失、逐字节核对及480秒虚拟期限。该程序没有socket、浏览器、DTLS/TURN、pacing；零延迟且仅单向可靠有序流。64MiB/16KiB消息，seed17/7823：0%均虚拟0ns（理想化模型，非真实性能）；5%分别199.553s/201.451s、762次T3超时、均字节完整；10%两组均触及480秒，分别仅收37,912,576/35,782,656字节。说明单独SCTP模型可复现严重丢包吞吐退化；与真实最终回读约201秒接近，但不足以证明相同根因。未修改生产拥塞控制/RTO或Native工作区默认EXE。构建通过，证据 artifacts/sctp-memory-loss-20261201-summary.json 绑定模拟程序与源码哈希，六份UTF-8日志保留失败。下一步应在此无socket模型核查T3频率、SACK丢失与窗口恢复，再决定有标准依据的修复，不盲目调低RTO。

用户明确指出此前系统遮挡是防火墙弹框，要求不要反复拉起新程序。本轮未启动网络实验程序，未更改防火墙规则。只读检查发现当前 decoded-recovery Gateway 和 media-progress Native 的候选路径均存在启用的 Public 入站 Block 规则；不能通过更换路径绕过这些规则，也不能把固定路径视为已经获得网络许可。

start.py 默认 Gateway 构建从每次 runtime 时间戳目录改到 scripts/desk_acceptance/bin/gateway.exe；显式 --gateway 仍使用指定路径。新增 --prepare-only，在任何网络地址探测、runtime 创建和实验进程启动之前校验四个二进制路径并打印 SHA256；未指定 Gateway 时仍会执行构建。已用四个交接候选显式路径执行 prepare-only，哈希均与交接一致。这项改动只减少默认程序路径变动，不代表实现了跨实验进程复用，不代表能消除所有系统提示。真实解码恢复 probe 仍未验收。

## 续作状态（用户已恢复开发和验收）

2026-11-30 用户恢复任务，后文“暂停／尚未运行切断”是原交接时状态。

### 当前：SDK出画恢复修复已构建，真实验收再次被系统对话框阻挡

最新候选gateway-carrier-decoded-recovery.exe SHA256=6b6043523e98d8e72293ae1aa794e09b35e72d5dfe4fc8eac0a6050b02aa23b9。六SDK为提供decoder-fence的V2客户端加入3000ms跨重置解码推进预算：新fence/key和未出画通知不续期，实际renderer通知才清除；到期通过既有流错误处理走可靠退路，暂停在同一失败媒体Peer上自动重开，保留信令和其他活跃流。没有改RTO、五秒业务期限、授权或历史wire。另补前次漏同步到WebService／SSH／RDP／VNC的MediaPeerV2.whenAvailable接口。5场景在六SDK共30项回归并入完整前端；1349通过／6原跳过、六构建通过。

新真实恢复probe显式只切断media角色UDP，要求总五秒内可靠退路新增超过5帧、原业务200、不新建业务、其他角色不受强制丢包、十秒不重试失败媒体，随后Native清理。它不替代严格独立媒体／零fallback、文件／FPS／输入验收。role-only故障夹具4测试与probe防假通过2测试通过；说明七仓protocol/desk-media-decoded-progress.md。runtime-20261130T155146078761Z在源归属检查被Shell_SystemDialog挡住，未进入该新probe；进程最终0。只读复核遮挡仍在，已再次异步询问用户处理，等待回复。当前没有运行中的验收，不能宣称新修复运行通过；未部署／推送／更改安装服务。Native仍fe95…实验版，默认connector-http.exe仍b79f253d…。

此前120秒定位runtime-20261130T152323235107Z虽probe通过，110查询200／max2841ms，但实际输出间隔最大12245.3ms、样本无推进最长下界11541.5ms。receiver已暂停并提高minimumEpoch而没有新画面可交付；SCTP数值记录也保留，未据此盲改RTO。摘要artifacts/carrier-media-stall-diagnostic-120s-20261130-summary.json，原151MB报告保留。旧05dae9结果不能转移到6b604352新候选。

文件进度复现runtime-20261130T151009653678Z已触发同一480秒上限，runner25160／sampler12616均退出，最终进程0。两份上传、首份64MiB回读完成，并发1694查询／max33ms；卡在最后回读62,588,203/67,108,864字节，视频保持且错误0，最终全量验证／业务级清理未完成。摘要artifacts/carrier-resume-files64-progress-timeout-summary-20261130.json及原shared-io-progress.jsonl保留；没有延长期限或减小文件。

600秒runtime-20261130T143642068016Z已结束：原连续性probe passed=true，119查询全200同业务、max3499.3ms，decoded49→6834→6840，实际9670包丢弃，605归属样本全true；Native清理active1→0、cleanupConfirmed2，约14.3ms，最终进程0。但后续审计119样本发现8个无解码推进间隔／6个停顿窗口，其中两段观测下界约10秒；不能称视频流畅或整体弱网通过。证据artifacts/carrier-resume-approved-600s-20261130T143641900Z-summary.json及-video-stall-audit.json；新增summarize_video_progress.py与2项回归，防止后续增长掩盖停顿。

文件用例保留两次失败：runtime-20261130T144820697654Z因旧8MiB TURN分支与新64MiB分支都执行，重复mkdir导致EEXIST，64MiB工作负载未开始；已用同目录条件直接复现并修正选择分支，保留签名预算及角色丢包要求。runtime-20261130T145129458112Z真正执行64MiB／5%后触发原480秒Node超时，未写最终报告；本地两份64MiB文件哈希匹配合成输入，但浏览器完整回读未验证，不能通过。失败摘要artifacts/carrier-resume-approved-files64-timeout-20261130-summary.json，文件作为失败证据保留，未宣称业务级文件／Native清理通过；隔离进程树最终0。

为定位未完成阶段，shared_io_probe新增严格白名单进度计数（不保存路径、transfer ID、正文或像素），超时也保留；另新增只读media_receiver_snapshot和既有decodeOutputGaps采样，后续丢包用例可区分不完整帧、重置等待与解码停顿。新增观测／CUT／角色检查10项测试通过，Gateway／Native／Host／Desk DLL不变。

恢复起点：用户再次明确“继续”后，只读元数据确认Shell_SystemDialog不再覆盖中心，05dae924…候选哈希复核一致，随后执行600秒用例runtime-20261130T143642068016Z。其runner14052／sampler14020均已退出，最终结果与视频停顿限制见本节上方；不要把该历史启动记录当作仍存活的测试。

预检发现CUT后文件探针原要求已关闭的interactive UDP也实际丢包，已补精确bootstrap角色→fixturePeer映射及role_loss_evidence检查：WSS在文件前后均保持时验证bulk/media双向实际丢包；interactive仍UDP时仍验证全部三角色，拒绝角色／Peer替换和媒体单向无丢包。8项映射／UDP测试及6项CUT／角色丢包测试通过。64MiB／5%真实用例尚未运行，不预记通过。为保持正在运行case的来源，旧三份runner／UDP夹具源码保存artifacts/carrier-resume-running-preimages-20261130T143641900Z/；该case已加载旧版本，新的文件探针仅用于下一case。

### 已解除的历史桌面阻塞（整体仍未完成）

同一桌面遮挡在连续三个目标回合中均由只读元数据确认：屏幕中心属于Shell_SystemDialog；最新检查无Python验收进程。用户处理系统对话框的异步问题仍未收到回复。可独立推进的SDK同步、协议向量、弱网配置继承和本轮P4离线对照已完成相应开发／检查；下一步需要真实桌面证据，不继续堆叠离线小测试替代业务验收。已调用update_goal并确认返回blocked，未标记complete或paused。没有操作外部窗口、部署、推送或修改安装服务。

解除遮挡后从最新05dae9 Gateway候选继续：先完整600秒／10%丢包及Native清理，再执行交互CUT后的双向64MiB／5%文件及完整回读，随后原144FPS、0／5%各50真实输入和至少10个完整文件重叠样本。仍保留七大类及原P1–P6全部未完成范围。不得把前一e8ef64候选通过结果转移到05dae9，也不得放宽五秒、142floor、文件大小、输入样本数或源归属要求。

### 后续目标回合：弱网夹具继承与独立P4诊断

再次只读检查屏幕中心仍为Shell_SystemDialog，Python验收进程为空；未运行新的桌面验收或操作外部窗口，用户处理对话框的异步问题仍待回复。

- 修复desk/scripts/browser_udp_fixture.mjs和browser_turn_udp_fixture.mjs：动态创建／替换的Peer继承当前丢包比例与seed、强制断流、速率／队列及延迟；关闭后拒绝新建并允许重复close。之前只向已有代理应用设置，新角色会逃逸弱网配置。新增实际UDP回归验证新连接的forcedDropped增长、forwarded0及弱网解除后恢复默认；8项测试通过，日志artifacts/udp-replacement-profile-tests-20261130.log。该单元回归不算真实角色替换业务验收。
- 新增scripts/av1_common_quality.py及2项汇总校验回归，准备独立合成YUV的P4共同客观画质点对照：预声明6个参数点、weighted420 PSNR容差0.05dB、实际线程／分辨率／32测量帧／逐平面样本数必须一致才输出成本比。不改变生产质量参数，不宣称主观等画质或真实FPS。原q2基线高于共享q2的失败仍保留。该新诊断尚未有运行结果；首次构建缺libclang，已用已记录静态CRT／VCPKG／LIBCLANG环境重新构建，原错误日志保留。
- 上述诊断已完成：离线构建最终退出0，6次合成诊断全部退出0、实际线程全16，objectiveMatches=0。默认q1.95／1.975／2输出字节和SSE完全相同，PSNR37.561364dB；默认q1.90为37.000658，共享q2目标37.402375，均未命中0.05dB。所有成本比为null，不扩大容差或插值认定等画质通过。详见docs/av1-common-quality-20261130.md、artifacts/av1-common-quality-20261130/summary.json。P4同画质成本验收仍未完成。

以下为前一回合证据，当前桌面仍受系统对话框遮挡。

- 最新候选05dae9启动runtime-20261130T134819528876Z停在合成源归属检查：Shell_SystemDialog遮挡，未进入业务／丢包；清理末样本0进程。已向用户异步询问处理系统对话框，等待回复后再运行依赖桌面的用例，继续独立SDK开发。不能记为最新候选长测通过。
- 前一e8ef64候选runtime-20261130T133649417412Z完成600013.2ms／10% seed7823，118次查询全部200同业务、最大3247ms；decoded49→7185→7191、13543包实际丢弃，交互turn→websocket，独立媒体保留，完整smoke通过。资源汇总artifacts/carrier-resume-transparent-turn-600s-resource-summary.json：最终0进程。旧观察器600条全部centerOwned，但未覆盖测试末段，仅作为已采样时间内的归属证据。
- 六SDK源码接线已补齐：Desk／Gateway之外，WebService新增三角色能力／协商适配；SSH／RDP／VNC补可选角色接线及内部resume底座，保留原协商path集合，不增加旧单PC candidate_path接口。完整前端：Gateway236通过／1跳过、Desk268／1、WebService323／1、SSH/RDP/VNC各146／1，六份构建通过。各自MIGRATION记录来源，日志在desk/artifacts/*-role-resume-browser-tests.log；各产品入口真实互通和协议完整交付仍待验收。
- 七仓新增独立候选protocol/carrier-lanes-resume-v1.md与9项SDK准入正反向向量（两份资产各7个副本SHA256相同），六SDK共54项向量检查通过。README均链接新候选，不修改历史v1 Schema／布局。各仓指引提及的docs/agent/START_HERE、RULES和scripts/check_docs.py不在本工作区，未声称执行缺失检查器；契约／向量检查不替代真实互通。

- 首次切断 runtime-20261130T131652132728Z 虽报 passed，但 decoded52→52、仅17.9ms，证据无效。原因是本地 Playwright 对 async waitForFunction predicate 将 Promise 当作真值；已改为显式 await 采样轮询和最终帧数断言，五秒期限不变。原报告保留，不作通过证据。
- 修正后 runtime-20261130T131903065325Z 真正通过：交互切换 WSS，同业务查询200（12ms量级），decoded58→64，总317.5ms，独立媒体保持／fallback0／解码及分片错误0；后续完整 smoke 通过。资源末样本 runnerAlive=false、processCount=0。报告为该 runtime/media-smoke.json，日志 artifacts/carrier-resume-interactive-cut-corrected-20261130.log。
- carrier_resume_cut.test.mjs 新增3项回归，覆盖精确选中交互PC、不切bulk/media、目标缺失／歧义、控制已恢复但视频未推进不能通过，全部通过。
- 已逐处同步恢复接线到 Desk frontend 的 carrier-lane-session／preferred／preferred-control／rtc／resume-session，并新增 carrier-lane-resume 模块及6项测试。未整体覆盖其他差异。Desk完整浏览器268项：267通过、1原跳过；npm run build通过。证据 artifacts/desk-carrier-resume-full-browser-tests.log、desk-carrier-resume-browser-build.log。其他SDK及协议交付仍未完成，SDK单测不能替代运行互通。
- 三角色TURN恢复长测仍未通过／未完成：runtime-20261130T132114207377Z 被原探针路径守卫拒绝，未进入丢包；首次补夹具后的 runtime-20261130T132351521196Z 在carrier-transport-startup失败（TypeError，未进入丢包）。不得记为600秒弱网结果。正继续定位，原日志保留。
- relay ICE候选改写方案已撤回：真实连接触发unexpected selected ICE path，不放宽路径校验。替代为browser_turn_udp_fixture.mjs透明转发同机原TURN UDP监听端口，保留TURN凭据／消息／原候选，原host候选夹具行为保持。新透明夹具runtime-20261130T133534953445Z通过10秒10%丢包预检，实际350包丢弃／8查询200／独立媒体保留。夹具及切断／归属证据共11测试通过。
- 新候选gateway-carrier-resume-probe-errors.exe（e8ef6433b71f76691c8cdbbf6dbfe6296d9f5ec5a1aabb43116aa01dc42dc6a5）修复初始TURN失败被未获角色批准的mixed尝试掩盖；其600秒测试runtime-20261130T133649417412Z运行中，未有结果。后续源码又补基础能力／TURN权限前置守卫，另建gateway-carrier-resume-approved.exe（05dae924f2c7902ae4e92aaf44003ce719e7d860ff172d5ccb72e216dbf7b8ac），不可移用前候选结果。
- 最新前端源码：Gateway237项236通过／1原跳过，Desk269项268通过／1原跳过。Gateway曾因嵌入产物未更新出现一次build-check失败，重建后全套通过，原失败日志保留。Desk待重建后再次进行当前候选真实业务验收。
- 归属观察器原600条上限会短于600秒丢包加启动时间，已扩至3600；新增持续归属汇总，拒绝中途遮挡、长缺样和提前退出。该修正不追溯到已启动的旧观察器。本轮新用例还准备CUT后64MiB文件／5%丢包及Native清理，均尚未运行，不能预记通过。


## 当前结论与停止状态

用户优先级：**保证视频、输入、文件业务，而不是限速生效**。完整目标仍是“继续修改验收弱网环境下的 desk 远程的验收”，未完成，不能据局部通过关闭目标。

用户要求交接后停止。最终只读核对：无 Python 验收进程，无本轮 connector-carrier／gateway-carrier／reference-policy-v1-host 实验进程；最近 runner80292、sampler5412 均退出0，资源末样本 runnerAlive=false／processCount=0。没有部署、推送、提交、修改安装服务或 E:/YooDesk。默认 connector/target/release/connector-http.exe 仍为 b79f253d3a092968c94c40acc549e1c0cf4b78fa4fa852e791a5b33dc37288f6。

本入口优先于长期交接文档中残留的“当前／待核对／运行中”历史文字。详细历史见 video-network-handoff.md；原 P1–P6 范围见 video-network-plan.md。不要重做已完成的调查，也不要把旧候选结果转移到新二进制。

## 已验证的关键证据

1. 三角色实验连接把 interactive、bulk、media 分到独立 PC，仍使用同一授权和共享预算；默认产品模式未开启实验路径。
2. 原固定 STUN／600秒／10% seed7823／AV1 v2／policy1／strict-discard 有多次失败。最近几轮控制查询或媒体重置超过五秒，不能称已解决可靠传输长尾。
3. 已加重传立即 SACK 与发送窗口受阻立即 SACK，但真实长测仍失败。确定性 endpoint 测试也证明：503ms 起始 RTO、连续丢失 flight 后，可靠数据最终完整到达却超过五秒。测试通过是复现边界，不是业务通过。
4. runtime-20261130T115649079704Z：约305秒查询5009.8ms失败，视频4621→4661。Native 收到 DATA5367→5390、生成 SACK4956→4976，而收到 SACK 保持1361；延迟 ACK 超时计数未增长。代理在重传相关时刻捕获一次597B正向转发后反向小包丢弃、后两次597B正向随机丢弃。仅时间／长度关联，未解密确认包内容，也未直接映射 SCTP association 到角色。
5. **既有 resume 业务路径** runtime-20261130T120730831411Z 通过600054.8ms／10%检查，131查询全部200同业务、max2879.8ms。约39秒观测 ACK-stalled 后切 WSS，decoded52→11752→11820，错误0。它证明这一轮回退保业务，不证明全程 UDP 稳定，也不是三角色恢复验收。摘要 artifacts/resume-business-loss10-600s-summary.json。
6. **新的三角色＋交互续传基础业务** runtime-20261130T130730960032Z 通过：实际声明 carrier-lanes.resume.v1，三个 relay/relay PC，interactive.path=turn；WSS第1代逻辑流接入交互 RTC第2代。全窗口合成源两次归属检查均 true；startup decoded4→20，刷新 burst39→52；故意破坏媒体后的可靠退路 decoded53／fallback1，最终查询200同业务。**未切断交互 RTC、未跑新模式长测、无并发文件或物理输入结论。** 原报告在 gateway/scripts/desk_acceptance/runtime-20261130T130730960032Z/media-smoke.json，日志 artifacts/carrier-resume-owned-source-runtime.log。
7. 当前144FPS检查仍失败：runtime-20261130T130126030929Z，目标144／floor142，source142.8797、decoded130.1962；30个测量期归属样本中3个失去中心归属；不能挑后段约144样本称通过。后续像素／输入／文件门槛未到。摘要 artifacts/carrier-media-source-physical-summary.json。

## 新恢复接线：代码与边界

- Native：connector/src/control_session_lanes.rs、control_session_lane_peer.rs。仅 lab-capacity、原角色运行开关及 YOODESK_LAB_CARRIER_RESUME=1，且原 session_open 的 allow_wss=true，才声明附加恢复能力。
- WSS bootstrap 先建立原 SID／协商代次的 ResumeRegistry 逻辑会话。交互角色的精确 raccess.resume.v1 label／protocol 才可接入；bulk／media 不接受这个入口。不重新执行 HTTP 操作，复用字节偏移确认、保留与去重。使用 ChannelStream::new_resume（初次误用 new，已修正）。
- 原 WSS/data-pipe 拥有逻辑业务生命周期；交互 Peer 关闭只结束其载体 bridge。仍须实际验证撤销、清理和恢复后的文件／输入行为。
- Gateway：internal/devicefront/session.go 与新 session_lane_recovery.go。独立 laneResume 状态仅来自已绑定 Native 的 base＋resume 能力与原 allowWSS；允许 WSS ready／三角色 offer 交错。没有开启旧单PC slot.resume，没有给新 candidate_path 授权。整包与 race 通过。
- Gateway 浏览器：frontend/packages/transport/carrier-lane-resume.js、carrier-lane-session.js、rtc.js、resume-session.js、preferred.js、preferred-control.js。复用 connectResumableSession；WSS bootstrap 后必须真正进入请求的初始 RTC；允许该能力的 interactive 使用 acceptCarrier；返回原 leaseVersion，保留后台 probe 错误。状态的 lanes.interactive.path 可显示后续 websocket，不能只看外层初始 path。
- **只有 Gateway SDK 接入了这轮恢复代码**。Desk 及其他 SDK／协议文档的完整同步尚未完成，不能整文件覆盖已有差异。
- 固定 STUN 授权明确 allow_wss=false（remote_controller.go），因此新恢复能力不出现是正确行为。不要放宽它或将回退结果冒充固定 STUN 通过；恢复入口当前用获批 TURN/WSS 独立测试。

## 首帧停顿调查：避免绕回错误方向

恢复开启125240与关闭125449都曾只解码1帧。Native有界 media_bridge_source 最后为 read-header，已发送8片，未在预算或 DataChannel send 等待；Host required1／disposable0／decodedAck1／pending0。旧124110曾有pending1，不能混为同一个确定原因。

小压力窗 motion.ps1 的 paint／visible 计数不证明它进入采集画面。后来全窗口动态源恢复持续出帧。当前只读检查 inputDesktop 可用且与测试线程相同，remoteSession=false，未证明锁屏原因。对照见 artifacts/carrier-resume-media-progress-comparison.json。仍不能断言已排除一切采集／编码缺陷。

已新增 scripts/desk_acceptance/owned_smoke_source.mjs：合成20Hz全窗口源、只操作自己的夹具窗口、归属检查及 observe_motion.py 只读遥测，不保存桌面像素／标题／身份。DESK_ACCEPTANCE_MEDIA_SMOKE_OWNED_SOURCE=1 与 --media-smoke-motion 小压力窗互斥；已实际通过上述基础业务。它不替代 FPS 或真实输入门槛。观察器允许独立 smoke fixture 标题前缀。

## 停止前最后写的代码：尚未运行

**scripts/desk_acceptance/carrier_resume_cut.mjs** 已写好，并接入 media_smoke.mjs／start.py：

- DESK_ACCEPTANCE_MEDIA_CARRIER_RESUME_CUT=1 要求恢复模式和 owned source。
- 通过固定 bootstrap label 找到交互 PC，只关闭这一条；不关闭 bulk／media。
- 五秒总界限内检查原业务查询200、interactive.path=websocket、视频新增超过5帧且仍为独立媒体／fallback0，decode／chunk错误0。
- 只执行了 node --check 和 Python py_compile，**没有运行该新 probe，也没有其行为测试结果**。不要写成“恢复切断通过”。
- 下一 Agent 应先检查这个 probe 的计时、清理与只关闭交互 PC 的可靠性，再执行真实 case；如有失败，保留原错误与报告，不增大五秒期限。

## 当前二进制与测试

artifacts/media-p3/ 下当前可运行组合（本轮未改 Host／Desk DLL）：

| 文件 | SHA256 |
|---|---|
| gateway-carrier-resume-stream.exe | 18e482149f91377b4eae731b00ee716de0bc6adb6c0d4ae782b563e3ae09574c |
| connector-carrier-media-progress-lab.exe | fe95dda9f975d4211b7c6c7a9b06950396ce6e6922e78f36f3e7587735849ce8 |
| reference-policy-v1-host.exe | 6e073bd0f681522830c425e227aff78517a0bd7349d61f6bbc2de701af948ef4 |
| host-retired-proof-desk.dll | 54f44358ffadd42c1e09145015a271b70ba2c053cca81cc77f96f6039ace6a4f |

最近相关结果：Native库128通过／Clippy通过；Gateway前端236项中235通过、1原跳过；devicefront整包和race通过；SCTP完整最近199通过／1原跳过、doc1通过，之后增加了确定性尾损复现并定向通过。resume_stream 已添加“应用收到操作后 ACK 与回复丢失，换载体重放不重复交付、原回复恢复”异步回归并通过。不要把这些库测试当成完整业务验收。

日志：carrier-resume-media-progress-tests.log／-clippy.log、carrier-resume-browser-tests-final.log、carrier-resume-devicefront-tests.log／-race.log、resume-lost-reply-once-tests.log、carrier-control-tail-loss-reproducer.log。

## 下一步命令（本轮没有执行切断版本）

在 E:/YooDeskGroup/gateway 的 PowerShell 中，基础通过的命令如下；添加 CUT 开关才是下一步未运行的恢复切断 case：

```powershell
$env:YOODESK_LAB_CARRIER_LANES='1'
$env:YOODESK_LAB_CARRIER_RESUME='1'
$env:YOODESK_LAB_FILE_CREDENTIALS='1'
$env:YOODESK_MEDIA_V2='1'
$env:DESK_ACCEPTANCE_MEDIA_CARRIER_LANES='1'
$env:DESK_ACCEPTANCE_MEDIA_CARRIER_RESUME='1'
$env:DESK_ACCEPTANCE_MEDIA_SMOKE_OWNED_SOURCE='1'
$env:YOODESK_MEDIA_V2_DIAGNOSTICS='1'
$env:YOODESK_MEDIA_BRIDGE_DIAGNOSTICS='1'
# 下一步；未运行过：
$env:DESK_ACCEPTANCE_MEDIA_CARRIER_RESUME_CUT='1'
python scripts/desk_acceptance/start.py --gateway ../desk/artifacts/media-p3/gateway-carrier-resume-stream.exe --connector ../desk/artifacts/media-p3/connector-carrier-media-progress-lab.exe --web-service ../desk/artifacts/media-p3/reference-policy-v1-host.exe --desk-library ../desk/artifacts/media-p3/host-retired-proof-desk.dll --media-smoke --media-wire-version 2 --media-path turn --fps 20 --bitrate-bps 4000000 --video-reference-policy-v1 1 *> ../desk/artifacts/carrier-resume-interactive-cut-runtime.log
```

运行期间及时附着 sample_process_tree.ps1；不要用缺失的进程句柄或过短采样推断资源验收。不要并发跑互相抢占桌面的实验。物理 FPS 还需显式 DESK_ACCEPTANCE_MEDIA_PROFILE=dependency2；--media-wire-version 2 不会替代这项环境选择，已保留一次漏配置的测量前失败。

## 还差多少：至少七大类，没有可审核的完成百分比

1. **交互恢复**：上述切断 probe 未运行；真实 ACK-stalled 恢复、在途操作去重、媒体独立保持、恢复／撤销／清理均待当前组合实测。
2. **长期弱网**：当前角色恢复组合无600秒／10%稳定结论；原固定STUN strict失败保留，五秒控制／重置期限不改；还需延迟、短停顿及5Mbps骤降／恢复等原门槛。
3. **并行业务**：当前组合真实输入＋视频＋双向64MiB／5%丢包／完整回读；旧文件通过不能移给新候选。既有UDP pacing是每PC，不是一条共享物理链路总pacing。
4. **144FPS与画面**：当前142floor未达，归属中断；像素、输入延迟和与文件重叠门槛未完成，不能降阈值或操作外来遮挡窗口收尾。
5. **路径与生命周期**：Edge浏览器入口（不是已经验证的Global入口→Edge目标）、STUN/TURN/WSS、活跃角色替换、即时撤权／到期／续租／跨路径清理完整矩阵；新模式尚未补全证明。
6. **同步和协议交付**：Desk及其余SDK、版本能力与契约文档、兼容／负向矩阵，当前仅Gateway接了新恢复路径。
7. **原P4–P6和资源**：参考依赖完整恢复、LTR及同画质恢复成本、共享观众切屏／资源上限、HEVC实际出画、平台／编码组合、业务内存线程回收等。用户已取消“独立视频编码／快慢观众帧率隔离”，不要重新当成待办；原共享编码／QoS保持。

普通 disconnect 的 SQL close_confirmed_at 为空不代表清理失败：该列用于 site-revision／硬过期关闭任务，须结合 close_request_id。原两轮TURN日记证据解释已纠正；不要修改数据库来“补通过”。Native session_closed ACK表示授权撤销，异步driver实际清理有独立lab计数，不改变ACK语义。

## 工作约束

E:/YooDeskGroup 是多个独立仓库，已有大量未提交／未跟踪改动。不要 reset／clean／整文件覆盖／提交推送／部署；E:/YooDesk只读。不启动索引：相关仓库原无.codegraph；若新状态出现该目录按用户CodeGraph规则优先使用。当前禁止自行开子Agent。源码改动用apply_patch；先读本地最新AGENTS约束。PowerShell常规文件UTF-8，测试重定向日志可能UTF-16 BOM，解析时检测。不得输出凭据、SDP、candidate地址或真实桌面内容。

Rust PATH：C:/Users/coder/.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin，cargo --locked --offline。Go PATH：C:/Users/coder/go/pkg/mod/golang.org/toolchain@v0.0.1-go1.26.10.windows-amd64/bin；race用CGO_ENABLED=1及CC=C:/Strawberry/c/bin/gcc.exe。Native候选用静态CRT、显式Windows target和独立-o，保留默认EXE哈希。
