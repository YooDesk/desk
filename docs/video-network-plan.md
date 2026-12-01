# 视频弱网开发计划

当前最新（2026-11-30）：业务连续性仍未通过。三角色候选112545在约393秒控制查询超时，视频仍解码；立即SACK候选113422在约123秒媒体停滞回退，控制查询仍成功。两种失败分别保留，不能把拆分连接或单项测试通过当作流畅验收。当前113936以原600秒／10%条件补接收窗口数值诊断，结果待定；五秒业务期限不变。TURN三角色Global入口→Edge目标的8／64MiB业务通过属于此前候选。普通Native关闭已有独立driver清理观测；SQL close_confirmed_at属于site／expiry任务，不能据其空值判普通关闭失败。Edge浏览器入口／WSS／角色替换／稳定弱网／物理144FPS与输入及完整P1–P6仍未完成。以下“当前／最新”为历史快照，具体候选和证据以交接头部为准。

当前实验进展（2026-11-30，以交接头部证据为准）：Global三PC已实际接通；旧592c候选完成一次原600秒10%检查和一次双向64MiB／5%文件检查，但仍有卡顿及前轮超时反例。新09eab候选修正媒体载荷的实际选路，库125项与严格Clippy通过；144FPS／输入在测量前被Shell_SystemDialog遮挡拦下，Edge TURN因现有每端两个分配槽位与三角色不匹配尚未启动成功。旧候选通过不自动移给新候选；完整P1–P6和所有原门槛保持未完成。以下“最新”段落均为历史快照，不表示当前仍未接通三PC，也不构成稳定修复声明。

最新实现：Native按角色路径计量、共享信用／内存的有界拷贝和准备候选原子发布已加入，118项库测试与严格Clippy通过，含真实本机RTC直连资格及替代拒绝用例。仍未接通多Peer信令、HTTP／媒体调用路径或产品多连接，原弱网失败尚未修复；本轮未重跑不变的600秒测试。下一步完成这些运行接入，再执行原全部验收，不提高五秒期限或另改完成范围。

最新实现进展：新增未启用的carrier-lanes.v1三角色绑定契约、40共享向量、七仓协议与六SDK校验，以及Native授权／代次／租约作用域守卫。Native106项与严格Clippy、六SDK18项、Gateway定向race／vet及协议锁检查通过。实际多连接信令、Peer任务生命周期及各载体选路计量尚未接通，不能称拥塞隔离已运行或弱网已修复；本轮未重复原长测。下一步接通这些运行边界，再继续原全部验收门槛。详见[拥塞隔离约束](video-control-congestion-isolation.md)。

最新进展：runtime062156/session68610已结束，原10%场景第二次业务查询在5000.8ms请求阶段超时，Host同期媒体重置也5041ms超时；本轮未通过。新增代理观测实际捕获重传时刻的正向随机丢弃、部分转发完成及反向小数据报随机丢弃，支持双向丢包引起SCTP退避和共享拥塞阻塞的解释。资源汇总因暖机后样本不足失败，原门槛保留；末次进程数0。后续修改方向和授权／计量／文件输入完整边界见[拥塞隔离约束](video-control-congestion-isolation.md)，尚未实现新能力或连接。原600秒、五秒控制／重置期限及完整P1–P6保持，未部署／推送。以下为历史快照。

最新执行结果：session23792/runtime061028已结束，44次观测末次236.88秒，原600秒／10%目标仍失败。44次查询全200／同业务，最大3.43秒；重置消息主机写出5877ms后浏览器才收到，主机已于5025ms超时。新增有界尾部实际保留了故障附近证据：SCTP确认冻结、单个1160字节在途块反复T3退避；对应时段UDP发送调用均返回成功，最大66微秒，但不证明包已送达。下一步定位测试UDP代理的实际丢弃／转发与浏览器接收。进程已清理、证据已归档，五秒期限与原验收目标保留；以下旧运行状态为历史。

最新复查结果：session92188/runtime054549 已结束，runner1/sampler0，84次观测、末次449.59秒，未达到600秒。84次业务查询均200／同业务，最大4.50秒；Host fence65写出5037ms后超时，Native同毫秒已读写，浏览器5784ms后才收到。迟到ACK修复分支实际触发3次、无账本拒绝，分支运行覆盖已有证据，但整轮仍失败。SCTP诊断4096条上限在故障前约60秒触及，下一步补固定预算内的近期尾部记录及实际UDP发送证据。资源汇总通过、末次进程数0；完整任务未完成。

当前执行状态：继续原任务。Host修复候选54f44358…保留插件209／无SDK192项与构建通过记录。Native增加T3封包批次数值诊断，SCTP193项／1既有忽略及1doc-test、Native库99项／严格Clippy／构建通过；查询失败阶段观测4项回归通过。最新两轮失败证据均保留，测试进程已结束，没有正在运行的长测。全部原门槛和五秒期限保留；可靠传输长尾及完整P1–P6仍未完成。

最新状态（2026-11-30）：默认AV1/v2物理组合033821通过原始门槛：源143.984／解码142.226FPS（floor142），0%／5%各50次真实输入全部与双向传输重叠，双向64MiB完整回读、像素颜色、媒体连续性、预算和清理通过。使用独立ce3fe诊断DLL及显式测试窗口唤醒，参考策略0。初始元数据观察器标题匹配失败，后接观察覆盖输入阶段；其余时段有短暂最小化，不能称全程窗口归属。5%输入draw P95约1826ms／max2595ms，长尾未解决。031642已捕获Host ack-sdk退出，SDK具体原因尚未捕获；新通过样本不是修复证明，旧失败全部保留。SDK87／插件205及有界诊断构建通过，未放宽ACK／窗口／期限。完整P1–P6、稳定性、等画质成本、真实worker／平台、HEVC、LTR、多屏和资源门槛仍未完成。默认参考策略关闭，不部署或推送。

当前状态：继续验收弱网环境下的远程优化。重置栅栏候选已通过真实64MiB/全程5%丢包协议文件验收：两项完整回读、原业务/独立媒体/预算与清理通过，35次栅栏、513条旧窗口ACK、0证明淘汰/ACK拒绝；控制max3.73秒，长尾未解决。已有插件197项、无SDK182项、六浏览器1020项通过/3项原有跳过，以及三类新旧组合、四类确认挂起时即时撤权证据。

最新补齐限速TURN确认挂起跨租期到期：实际到期前1977ms挂起，到期后13ms收到关闭事件，在途上传409、文件403及清理通过。新组合120秒/10%丢包的同业务/控制验收也通过，但约41.6–44.7秒因ack-stalled退WSS，采样中最长约3.09秒未见解码计数增加，不能称UDP持续稳定或长尾已解决。本轮只改验收夹具，未重跑或重计旧产品单测。

原144FPS、真实输入0/5%各50及双向64MiB/min10重叠再次复查仍被Shell_SystemDialog在连接前拦下，未绕过或用协议scope替代。完整计划未完成，最新证据见 [开发交接](video-network-handoff.md) 文末。

最新1KiB媒体发送片试验未接受：同条件120秒/10%对照中，原a1d3保持STUN且控制max1.65秒，候选约59.5–63.8秒退WSS且max3.34秒。已按试验前快照逐字节恢复Native源码和a1d3工作区二进制，候选/证据单独保留。这不是限速收紧：原共享中继预算、直连豁免、可靠性和超时始终未改。传输库96项通过、候选构建/严格Clippy通过，但完整Native命令仍有4项既有Windows凭据Error(8)失败，不能声称全套回归通过。

## 目标与边界

最新长测反例：040020配置10分钟／10%严格丢弃，但约43秒观察即失败；Host在丢包约37.73秒因五秒reset-fence超时退出，8次控制均成功／max4063ms，正常阶段已出现stalled gap1。不是SDK ACK拒绝，也未进入故障注入。新增有界Host／浏览器栅栏阶段诊断（五秒期限未改），插件206／无SDK189／浏览器4项通过、adcc独立DLL构建成功。后续040858在丢包前启动失败，仅1帧，失败后中心元数据显示Windows.UI.Core.CoreWindow；新栅栏配对诊断尚未真实验收。桌面恢复问题待处理，所有runner终态。资源统计因样本过短拒绝汇总，仅原始末样本确认进程0残留；不降低统计门槛。原始物理／文件通过样本与全部失败保留，完整目标未完成。

配置策略1的完整64MiB／全程5%诊断034800本轮通过：两项完整回读、业务／媒体、预算和清理通过；321控制max2.208秒，25571实际随机丢包／0队列丢包，693条真实丢弃结算。Host最后仅在既有伪造回执后按预期discard退出，无SDK拒绝；旧031642 ack-sdk仍未定因。最终累计stalled gap1缺少注入前快照，不能判定其发生阶段或声称无停顿。已为后续夹具补存注入前状态，原门槛不变；该轮不是物理FPS／输入／长期稳定性验收。证据sdk-ack-rejection-files64-loss5-summary.json，所有runner终态。

SDK ACK分类诊断最终已构建为独立ce3fe DLL（SDK87/4ignored、插件205/10ignored通过）；原始物理复查032802整轮失败：源前约14秒只有1FPS，后段约144，整段源72.567／解码78.715，不能裁掉慢段验收。此轮双向64MiB完整回读、0%／5%各50输入及全部重叠、像素颜色检查通过，媒体保留且没有SDK拒绝；不代表上一轮031642已捕获的ack-sdk退出已修复。候选只增加诊断，默认参考策略未变。5%输入draw P95约2399ms／max2779ms，长尾仍未解决。详见交接顶部当前记录及sdk-ack-rejection-physical-input-files-summary.json；所有runner终态，完整目标未完成。

2026-11-30成本诊断补充：新增实际AOM创建线程数记录，5组1440p合成编码／解码检查通过。16线程共享候选q2／q2.5比默认q2多约9.89%字节，综合420 PSNR低0.159dB，未达预先设定0.05dB客观匹配范围；q2.25实际8线程，拒绝成本比较。前后默认输出一致，编码耗时漂移13.4%，不能宣称性能收益。仅扩展ignored诊断，未改产品／DLL或默认开关；等画质／吞吐验收仍未完成。报告av1-reference-matched-quality-summary.json，细节见参考策略合同和交接最新记录。

健康链路保持配置的 144 FPS 上限；带宽不足时优先降低码率，必要时降帧，
网络恢复后升帧。减少画面积压、丢包停顿与恢复流量，所有结论绑定实际源码、
二进制摘要和测试条件。沿用 RustDesk 的编码和 QoS，不并行发明另一套码率算法。
当前基线为 Desk `0d1dd15`，适配和实测见 [QoS 记录](video-qos-adaptation.md)。

用户明确要求统一实现：不为 Linux、Windows、macOS、Android 或特殊实验环境
分别新增弱网处理流程。协议、ACK、流控、共享 QoS 和参考链恢复策略使用同一套
核心逻辑；已有平台采集/编码差异由现有 SDK 能力接口承接，不新增系统判断或
专用环境开关来绕过核心流程。停止继续扩展原生 NVENC 实验专项，后续先核对
统一编码器能力与恢复接口。既有实验结果只作为证据，不能当作通用产品能力。

不得将解码输出当作屏幕实际呈现，将 TCP 延迟当作随机 UDP 丢包，或将同机
ICE 当作跨公网打洞。协议扩展先定义版本、能力协商、正反测试向量，再同时
修改 Connector、Gateway、Desk 和浏览器；历史协议资产保持原样。

## 实施顺序

| 阶段 | 实现及交付 | RustDesk 源码 | 验收条件 | 当前状态 |
| --- | --- | --- | --- | --- |
| P1 | 版本化弱网测试工具；ACK 耗时、在途字节、窗口阻塞、帧间隔和恢复时间统计 | 不改 | 144 FPS 基线、5 Mbps 骤降/恢复、延迟和短暂停顿可复现；误称随机丢包的配置必须拒绝 | 已完成校准后的本机 TCP 基线 |
| P2 | 根据 SDK 编码目标码率和基础 ACK 耗时计算动态字节窗口，保留解码启动额度和大关键帧通路 | 不改核心算法 | 有界、低带宽缩窗、无启动死锁；144 FPS 不退化；限速后的积压和恢复与基线比较 | 已通过本机三场景对照，见最终结果 |
| P3 | 为视频定义独立、可过期的媒体载体，输入和文件继续可靠传输；处理分片、乱序、代次、鉴权、限速与切路 | 主要改自有协议/传输层，填充浪费需适配 hwcodec | 正反向量、真实浏览器/原生端互通；丢包不堵住控制；TURN/WSS 与撤销行为保留 | 验收中：默认编码器V2同机STUN保持约144解码FPS；像素夹具及真实输入送达已验证。输入省掉预取往返后，单组50样本对照的5%丢包到应用P95为217→68 ms，但到解码标记P95为357.6→442.4 ms，整体长尾未解决。V1/V2恢复、共享限额及多项撤销已有证据；完整矩阵、弱网对照与稳定性仍待完成，见[当前验收](video-media-acceptance.md) |
| P4 | 帧依赖元数据与恢复；先准确请求 IDR，再为支持的编码器加入长期参考帧/参考帧失效能力 | 按编码器能力做最小适配补丁 | 真编码/解码丢帧测试，无花屏；比较 IDR/LTR 恢复字节和停顿，不能伪造硬件能力 | 统一共享参考调度、SDK/worker 元数据和 Host 账本已接通；显式启用的 AV1 候选已有真实选择性丢帧结算、120秒/10%和64MiB/5%通过样本，重置后迟到回执有失败复现及修复回归。默认策略仍关闭；间歇媒体通道关闭和长尾未解决，不能认定长期稳定。LTR、等画质成本、完整恢复及平台矩阵仍未完成；不扩展 NVENC 专项或按 OS 新建弱网策略 |
| P5 | 多观众共享视频与 QoS，慢观众出现时大家逐步降码率/帧率，恢复后回升；不做独立编码 | 复用共享视频服务和 QoS | 两个真实观众，一快一慢；共享降级后仍可用并能恢复，退出、切屏、资源上限和权限覆盖 | 用户于2026-11-29明确取消独立视频与快慢观众帧率隔离；共享恢复、两会话容量拒绝及五次退出重入已通过真实验收；切屏、完整资源上限及业务级内存/线程回收仍未完成 |
| P6 | 浏览器协商 AV1/HEVC 与 H.264，按浏览器和硬件能力选择并保留明确的兼容策略 | 先接现有接口，缺口再补 | 各编码实际输出、浏览器解码与重连测试；同画质带宽比较，不以支持声明代替运行 | 已恢复开发与弱网稳定性验收：H264/AV1 真实出画、共享切换和持续失败能力缩减已验证；AV1 直接关键帧的新 DLL 已通过双观众及文件黑洞组合业务验收。HEVC 出画、同画质带宽及完整稳定性仍未完成；详见交接文档末尾 |

新CPU监测候选a999…已通过固定STUN实际10秒/10%丢包：原业务/独立媒体保持，丢包中控制约616ms、撤损新增6帧约307ms。resume恢复断言已收紧至丢包结束后新增6帧；2分钟/10%也通过业务及控制连续性，但约10～14秒即因ack-stalled退WSS（10个STUN/118个WSS样本），不代表UDP持续稳定。须继续调查真实ACK停滞，原144FPS/物理输入和完整矩阵仍未完成。

ACK诊断已增加夹具数值观测，未改产品失速期限。后续独立60秒和120秒/10%均未重现退路：保持STUN/原业务/独立媒体，最终发送确认位置一致；控制max约1.85/3.34秒。既有10～14秒退WSS记录仍保留，原因尚未证实，不以两轮未重现称长期稳定或已修复。须继续较长观测捕获关闭时的ACK区间；物理/144FPS和其余矩阵仍未完成。

带ACK观测的新候选十分钟/10%长测完成：实际603.6秒、131控制全成功/max3.04秒、同业务/无解码错误，runner/sampler/summary均0，122资源样本最终无残留。但约72.5～77.9秒因ack-stalled退WSS。后续审计发现原夹具只识别整条记录，而Native会拆分/合并记录；原2800字节/3.35秒精确诊断可能漏计ACK，撤回为未可靠测定，原始报告保留。产品流式解析及ack-stalled/业务退路记录不受此夹具缺口影响。已修正观测为流式header解析、跳过载荷，新增仅数值RTC统计，待真实复测。尚未区分SCTP重传与对端处理，不代表UDP长期稳定；完整矩阵仍未完成。

流式观测复测首轮在丢包阶段失败且旧异常脱敏不足以定位，已保留失败并补失败诊断（不放宽5秒控制期限）。随后120秒/10%通过业务连续性，约54秒ack-stalled退WSS；新观测parseFailures0，2359字节未确认、约3.27秒ACK不前进，可靠DataChannel接收计数冻结时RTC总收包仍有增加。支持可靠通道交付停滞，尚须Native侧区分SCTP重传与处理排队，不能宣称根因已修复或长期UDP稳定。

Native新数值诊断候选与浏览器联合复测120秒/10%业务通过，约38.5秒退WSS：Native received_data_end=written_ack=179540而浏览器ACK仅177262，Native写等待0；同期SCTP SACK冻结、T3退避400/800/1600ms、pending378。已定位到ACK写入RTC后的可靠通道交付/拥塞重传阶段，尚非具体重传缺陷证明；不盲调RTO或延长失速期限。传输库96项及all-targets严格Clippy通过，完整测试仍有4项既有安全存储error8失败，已保留记录。

新增SCTP实际数据报连续丢失回归通过：生产退避启用时201/602/1403/3004ms重试，第4次送达后原消息与排队控制完整且仅交付一次；完整193 pass/1既有ignored，另1doc-test通过。仅测试变更，没有生产RTO调整。上轮默认AV1媒体925条全为必需，可靠媒体与控制共用SCTP窗口；独立通道不能消除整窗丢失等待。尚不证明实际浏览器连续丢失链或排除运行时发送问题，须继续P4能力/共享恢复与跨层验证。

P4默认AV1合成诊断新增实测：40帧都有参考刷新位，第8帧跳过后无图；第24帧请求实际关键帧后16帧出图并与完整流亮度一致。LAST_REF_USED查询返回错误，不能虚构前驱。仅ignored诊断，没有改生产标志/可靠分类，尚未提供安全disposable或LTR能力；不能靠将现有必需帧改标可丢弃来规避SCTP积压。

P4已做出默认不调用的显式AV1单参考链候选：首帧前配置，单帧不刷新参考，拒绝输入保留请求/关键帧优先。flags-only hint实际仍刷新参考的失败已保留，最终显式配置第8帧refreshMask0，跳过后连续Y/U/V三平面与完整解码逐字节一致；SDK65 pass/4 ignored、独立诊断及补丁幂等回归通过。尚未生产调度、未对外声明可丢弃/LTR、未替换a999 DLL；长序列、浏览器、元数据出口和同画质/码率/吞吐代价仍待验证，不能称P4完成。

P4候选又完成600帧未定时合成序列/198次零参考刷新帧省略：原生Y/U/V完全一致，Edge WebCodecs完整600/省略402帧的保留像素也一致。额外省略实际更新参考的index9时，仍能出401帧但像素不一致，负向夹具正确拒绝。初次浏览器强制I420导出选项不支持的失败记录保留，最终使用实际输出格式比较，没有仅凭出图计数通过。仍未启用生产/替换DLL，非实际FPS或长时间稳定性，元数据出口/共享调度、分辨率/浏览器矩阵与码率画质代价继续未完成。

显式参考候选8组短序列代价测量完成：720p默认/候选线程建议16/8，不能作纯模式对照；1440p建议均16时输出字节约+8%/+10%，Y PSNR分别+0.19/-0.45dB，耗时没有一致改善。相同quality ratio不是等画质，单轮未定时测量不证明真实FPS或省带宽。保留生产默认，不启用候选；具体报告/来源摘要与后续元数据、共享调度及条件一致验证要求见交接。所有runner终态，goal active。

P4内部PTS元数据候选已实现并通过SDK66项及最终600帧/198条可省略元数据对照，默认40帧全部unknown。libaom未置DROPPABLE位，因此规范化数据来自已接受的显式参考控制状态+实际输出key/PTS，不是该位直接映射；未知/异常输出保持可靠。全链补丁重应用冲突已修复并验证字节不变。仍无C ABI/worker/Host账本出口或生产调度，前轮额外字节/质量代价与原完整矩阵未解决，不称P4完成。

P4私有共享消息旁路已接入上游发布路径，按精确消息身份+PTS绑定内部元数据，弱引用有界、失效/淘汰返回unknown，不改protobuf/wire/C ABI。实际AOM共享封装与侧表回归使SDK达到71 pass/4 ignored，重应用不改源码字节或mtime。bridge仍重写PTS，逐连接映射/刷新代次清理、版本化出口和生产调度尚未实现，不能直接将源PTS作为媒体依赖ID；既有码率代价与完整验收继续未解决。

P4逐观众PTS映射已接入内部帧队列：可省略帧不推进必需前驱，未知/不匹配/旧源使链失效，刷新/切换/队列拒绝统一清理，待新key重建；有参考元数据时缓存旧key重放增加栅栏，默认保持原路径。两个实际AOM共享消息到独立观众队列的合成集成及5项映射检查通过，SDK77 pass/4 ignored。旧Frame/ABI/wire不变，仍需版本化C出口、worker/Host账本与调度，未启用或替换DLL，原成本和完整矩阵未解决。

SDK新增可选poll_v3 C出口（合同/header先定义），帧/依赖原子读取、未知保持可靠，旧Frame与poll/v2不变。SDK81 pass/4 ignored、C/C++布局编译、静态库v2/v3符号、插件174 pass/8 ignored及宿主dynamic_plugins1通过。独立新ee8b…DLL的真实AV1/v2基础互通通过，当前target亦为新构建，旧a999保留；旧worker路径仍用v2，尚未消费v3元数据。未默认启用候选或宣称物理144FPS/完整弱网通过，后续worker协商/Host账本与原成本、完整矩阵仍待完成。

Worker私有capabilities扩展已实现按代次声明poll_v3，旧hello/ready与公共能力不变；声明前/旧worker走v2，坏v3回复不重试且只失效匹配代次。严格7字段/≤8MiB/flags及前驱校验、媒体名额和owner隔离通过，插件181 pass/9 ignored，新协商及5项旧代理回归各独立进程通过。新e26…DLL本地SDK v3正常互通与固定STUN10%真实丢包通过，仍不是物理144FPS或真实跨进程worker验收。VideoPacket携带参考但Host账本未消费，生产候选未启用；成本、真实worker平台矩阵及原验收仍未完成。

最新Host已消费精确消息身份绑定的SDK参考，区分源前驱与bootstrap保守wire链，未知/refresh清资格、错链不推进、真实key ACK后才可丢；193 pass/9 ignored、无SDK178 pass，模拟SDK Window释放不伪造解码ACK检查通过。生产参考候选仍未启用，真实默认10%丢包出画/控制/恢复通过。

默认AV1健康144目标门槛已首次两次通过：新9c DLL解码143.073/143.170FPS（原floor142），源约144，两个30秒测量均自有窗口归属通过、独立STUN媒体无gap/fallback/decode/chunk错误。旧08bb同场景源144/解码64.034失败保留、日志CPU采样None/建议1，新组合有效采样/建议8；不是严格单因素或可见呈现证明。旧遮挡不再是当前必需等待项，可继续原物理键鼠/文件重叠0/5%各50等门槛；弱网帧率、生产参考调度、真实worker/平台矩阵等仍未完成，goal active。

每阶段先完成、验证并记录证据，再进入下一阶段。发现能力缺口时继续调查和
实施必要适配，不把“已有上游实现”“测试工具存在”或设计文档当作完成。
未执行的场景明确保留为未验证，不能因容易通过而降低验收门槛。

## P1/P2 的实施约束

- ACK 仍逐帧释放额度，SDK QoS 仍每秒消费一个新样本。
- 基础 ACK 耗时从编码后的 SDK 投递算起，包含桥接、传输、解码和确认回程，
  不含此前的采集/编码，也并非纯网络 RTT；指标采用准确名称。
- 字节窗口随当前编码码率和近期基础 ACK 耗时变化，排队余量单独有界。
- 第一次解码输出前允许 H.264 必需的缓冲；不能靠无限加窗口维持帧率。
- 已进入编码参考链的帧不能任意丢弃；暂停上游额度，确需放弃时显式恢复参考链。
- 不持有桥接锁调用 SDK QoS，不改变 C ABI，不修改已安装服务。

## 验证记录

### P1：本机 TCP 基线

工具和指标使用方法见[弱网测试](video-network-testing.md)。新增有界原生指标、
浏览器输出间隔、TCP 网络夹具和报告汇总，未改 RustDesk 核心或 C ABI。
18 项原生视频测试、106 项插件测试通过；前端 50 项通过、零跳过（启用真实
Rust 回环续传夹具）；Python CI 检查 17 项及新增报告汇总 3 项通过。命令
均退出 0。实际 DLL 摘要为
`b832c5cef8e2fef5a966c826b968d77185fb767310943daa5db172280126e8e0`。

同机 Windows 2560×1440、144 Hz，真实采集和硬件编码，无头 Edge 解码：

以下为夹具 v1 的初轮历史记录，不是最终准确的 5 Mbps 验收：

| 场景 | 结果 | 原始报告目录（`artifacts/hardware-pipeline/` 下） |
| --- | --- | --- |
| 正常链路 30 秒，含 40 ms 浏览器暂停 | 解码 144.002 FPS，ACK 滚动 P95 峰值 17 ms | `lan-ci-local-network-p1-1795858865` |
| 原夹具配置 5 Mbps 后恢复（有效吞吐后校准为约 2.10 Mbps） | 限速阶段约 9.25 FPS；SDK 最低目标 8 FPS / 2763 kbps；连续三秒恢复门槛用时 6.893 秒，末段 143.999 FPS | `lan-ci-local-network-p1-1795858922` |
| 双向分别增加 50 ms 交付延迟后恢复 | ACK 滚动 P95 峰值 129 ms；SDK 帧率目标保持 144；末段 143.989 FPS | `lan-ci-local-network-p1-1795859016` |

三轮均无解码或分片错误，`networkPassed=true`。含主动弱网阶段的整段帧率
不作为正常链路门槛。原始 `report.json`、`service.log` 和 `summary.json`
保留时间线与摘要。该基线不覆盖随机 UDP 丢包、真实跨网路径、可见屏幕呈现、
其他硬件或其他平台；对应后续阶段不能据此标记完成。

后续校准发现 Windows 粗定时令原限速夹具的实际容量偏低：1 MiB 饱和传输
耗时 3.986 秒，约 2.104 Mbps，不能将其声称为准确的 5 Mbps 场景。夹具 v2
改为绝对时间补偿并新增饱和校准门槛；旧报告不改写，P1 和 P2 将用同一 v2
夹具重新对照，比较工具拒绝混用。正常链路无夹具的 144 FPS 记录仍然有效。

夹具 v2 的 1 MiB 校准耗时 1.683 秒、实际 4.983 Mbps，完整性通过，记录为
`artifacts/hardware-pipeline/network-calibration-v2.json`。复用未修改的 P1 DLL
重跑：5 Mbps 基线为 `lan-ci-local-network-p1-v2-1795861910`，延迟基线为
`lan-ci-local-network-p1-v2-1795862431`；两轮均无解码错误、`networkPassed=true`。

### P2：动态窗口实施注意事项

将窗口与 SDK 当前编码**目标**码率及基础 ACK 耗时关联，不把目标码率误称为
测得的交付带宽。SDK 的码率反馈阈值和冷却保持原样，避免双重调节。
保留首次解码的多帧启动预算，并根据首次确认时的保守在途深度保留解码器
必要额度；仅按字节缩窗可能令有重排的 H.264 解码器等待新输入而死锁。
大关键帧允许单帧超出软预算，仍受硬上限保护。先用有界回归证明这些边界，
再用上述同场景比较实际延迟和恢复，不能只凭单元测试宣称弱网体验改善。

首轮 P2 对照未完成验收：正常链路 143.938 FPS；限速时在途采样峰值
646356 → 379179 字节、ACK 滚动 P95 峰值 2842 → 1643 ms，但恢复略慢。
纯延迟阶段解码约 105.74 FPS，低于 P1 的 136.33 FPS：旧的低耗时最小值
令窗口等十秒后才容纳新路径的在途量。证据为
`lan-ci-local-network-p2-1795859619` 和 `lan-ci-local-network-p2-1795859738`。
即使它们各自的恢复门槛通过，也不能据此宣称 P2 通过。

后续修正：允许已发出的旧 SDK 获取额度所对应的帧越过软预算，不立即刷新
参考链；仅在跨至少 100 ms 的稳定 ACK 样本证明当前交付速率足够时，提前
重取窗口耗时基线，不能把 ACK 突发或真正带宽不足当作更快的路径。
新增正反回归并重跑实际对照；`scripts/video_network_compare.py` 检查正常
吞吐、弱网阶段吞吐、输出间隔、恢复时间，以及限速场景的积压改善。

容量探测版虽恢复了延迟场景吞吐，切换时输出间隔仍达 93 ms，未通过对照。
增加两张普通帧的有界交接余量后，该项通过；大关键帧不能放大这一余量。
校准夹具后再次发现：连续满窗时旧最小值过期会反向扩窗，在途峰值反而为
840661 字节、ACK P95 峰值为 1330 ms，该轮也未通过。最终将基础耗时与近期
样本分开：持续积压不自动抬高基线，更慢路径须由容量证明或无积压样本确认。
相关失败报告及源码快照均保留在忽略的 `artifacts/hardware-pipeline/`，未改写。

### P2 最终结果（同机 Windows / 校准夹具 v2）

最终 DLL：`258cfcc32975058d61d0f3421689047def9d6ec5b6b824ef845ddb7f20395b65`。
三个最终场景使用同一 DLL，源码摘要核对一致；26 项视频测试、106 项插件
测试通过，前端 50 项通过且未改动，Python 工具回归 24 项通过。

| 场景/指标 | P1 基线 | P2 最终 | 结论 |
| --- | --- | --- | --- |
| 正常链路 30 秒解码 FPS | 144.002 | 143.983 | 保持约 144 FPS |
| 5 Mbps 阶段解码 FPS | 34.356 | 33.714 | 同等水平，未超过预定退化容差 |
| 5 Mbps 阶段 ACK 滚动 P95 峰值 | 1014 ms | 506 ms | 约减半，不是完整采集到呈现延迟 |
| 5 Mbps 阶段在途字节采样峰值 | 632890 | 316445 | 约减半，非逐帧高水位 |
| 限速结束后满足连续三秒恢复门槛 | 6.950 秒 | 3.880 秒 | 恢复更快 |
| 增加双向各 50 ms 延迟时解码 FPS | 143.685 | 143.997 | 保持吞吐 |
| 上述延迟场景 ACK 滚动 P95 峰值 | 113 ms | 129 ms | 此项略高，不能声称所有延迟都改善 |

最终原始报告目录为 `lan-ci-local-network-p2-floor-1795862918`（限速）、
`lan-ci-local-network-p2-floor-1795863068`（延迟）、
`lan-ci-local-network-p2-floor-1795863193`（正常），均位于
`artifacts/hardware-pipeline/`；对照结果为 `p2-floor-*-comparison.json`。
全部对照门槛通过，同一原生连接、零解码/分片错误、零非预期解码重配置。
门槛保留正常与弱网阶段帧率、输出间隔、恢复时间和积压改善，不以单轮结果
声称统计显著性。纯延迟和高画质场景仍有取舍，SDK 目标 FPS 不等于真实 FPS。

这些结果不覆盖 UDP 丢包、跨物理网络、其他硬件、其他平台或可见屏幕呈现。
P3–P6 仍须逐项实现和验收，当前不标记整体目标完成。

### 恢复开发时的切换优先级（2026-11-29）

用户明确：切换期间以保证业务为主，不必过分在意限速。允许恢复和链路交接短时超出软限速，优先保证视频连续、输入响应和文件传输；持续占用仍受预算约束，权限、会话隔离及硬资源上限保持有效。验收先看业务中断和恢复耗时，再看稳态限速。


### 2026-11-29 上传流控验收补充（非阶段完成）

为解决同可靠mux的大文件挤压控制，六份SDK增加了真实Yamux接收确认；固定64KiB停等在真实100ms RTT下使8MiB并行上传10.16→32.36秒，未接受。Gateway单独试验64KiB标记、256KiB共享上限、最多4个回执的滑动窗口，其他五份暂保持固定版，待策略确定后同步。两轮高RTT候选上传13.15/12.87秒，原无确认两轮10.16/9.20秒，差距仍在；低RTT同规格上传9.59→9.76秒，上行平均排队149→84ms、控制最大669→336ms、队列丢包642→0。不能只因低RTT改善而认定策略通过。

即时取消与同mux继续传输已通过真实Native验收；当前Gateway进一步试验384KiB共享上限、最多6个回执，尚未实测接受。64MiB物理输入/5%丢包重测被Shell_SystemDialog遮挡，未产生性能数据，不以8MiB后台测试替代。AV1约63FPS等原失败门槛、完整资源/切屏/编码器矩阵仍保留。运行ID及后续进展见交接文档末尾。本补充已修复先前追加段落的中文编码损坏。

后续384KiB真实高RTT结果反向：上传15.15秒、控制最大1.08秒，已撤回并恢复256KiB产品源码及adapter。现以独立诊断二进制只关闭额外PING探测作对照，真实回执/窗口/期限均不变，产品默认仍6探测；尚未归因或接受。证据继续追加于交接末尾。

该诊断上传仍12.67秒，未恢复吞吐，暂不支持主要归因额外探测。当前Gateway新候选保留256KiB硬上限，改32KiB标记、最多8回执，回归已通过，真实100ms RTT正在测；未同步其他SDK或接受策略。所有版本保留以供回滚和对照。

32KiB标记实测上传16.75秒、控制最大1.58秒，也未接受；当前恢复256KiB窗口/64KiB标记/最多4回执，并加入不含身份或载荷的信用等待、槽位等待、发送操作及收尾聚合耗时，以证据定位瓶颈。该计量候选正在真实高RTT验收；完整目标仍未完成。

计量版高RTT上传12.91秒、控制最大407ms；两次上传合计信用等待12.62秒、底层write等待7.57秒、槽位等待0，尚不能认定瓶颈已修复。现补充实际5%随机UDP丢包下8MiB文件/控制/媒体连续性测试，保留全部完整性/连续性/预算门槛及原期限，要求双向真实丢包证据；明确不替代被遮挡的64MiB物理输入验收。

首轮8MiB/5%/seed17已通过真实双向文件逐字节校验、业务/媒体连续性与预算，双向实际随机丢包1581/1462，控制最大1.22秒、无回执超时及队列丢包。现补seed7823和64MiB业务覆盖；后者单独采用480秒执行/600秒授权，原8MiB期限保持180秒，全部验收门槛保留。新增业务测试不替代原64MiB物理输入/FPS及其他矩阵，也不解决已有高RTT吞吐代价。

seed7823的8MiB/5%也通过；随后64MiB文件阶段全程5%/seed17通过两项远端读回、原业务/媒体连续性与预算，326控制最大2.42秒，2048回执全部完成、无超时或残留、无队列丢包。仍有交互长尾，不代表144FPS/物理输入通过。当前继续同一候选UDP黑洞自动WSS恢复及服务端撤权；高RTT吞吐代价尚未接受，其他SDK同步及完整矩阵仍待完成。

随后黑洞切路实际失败：双向文件都pending时15秒内未自动恢复WSS，最终原业务不再保留、1次上传回执超时，暂存1个合成文件。优先定位该业务中断，不能以64MiB/5%成功替代切路门槛。只增加脱敏切路状态诊断后同版重测，尚未归因或修复；撤权验收仍待继续。

同版普通黑洞两次重测均约3.40秒恢复，原业务/视频及文件通过，但没有挂起回执真正跨切路，不能称已修复原间歇性失败。新增真实100ms RTT下“PING仍pending时切断UDP”的覆盖，要求实际双向丢弃、原回执跨恢复窗口及原业务/文件门槛；当前正在运行，未改产品二进制或放宽期限。

该覆盖在文件阶段前暴露初始能力晚到问题：两轮100ms RTT都已可靠解码，但没有启用媒体通道；脱敏状态证实path=stun且mediaAvailable=true，Desk只在最初订阅时检查能力。已实现同业务视频升级候选，使用已有心跳与恢复控制器，等待旧视频关闭、失败回到可靠流，保留事件/输入/文件；6项回归与Desk全套182 pass/1 skip通过，真实候选正在验收。此前黑洞间歇性失败仍单独保留，不以这个修复替代。

首个升级候选已命中真实挂起PING跨黑洞，约3.02秒恢复、文件阶段原业务/视频及两项文件通过，但初始升级保留业务的指标未成立，未接受整个实现。现新增可选RemoteSocket.abort()仅取消旧视频所属yamux流，保留普通关闭及其他业务流；旧SDK跳过升级。真实门槛加强为升级完成、原业务保留且只创建一次业务，Gateway183 pass/1 skip、Desk187 pass/1 skip后正在实测新候选。原间歇性切路失败、吞吐取舍及物理/完整矩阵继续保留。

强门槛确认初始升级创建了第二业务；根因为Host侧Desk插件在可靠首流断开后立即关闭无流业务，只有媒体流原有5秒重订阅宽限。现让V2启用时的可靠首流也采用同样5秒宽限，V2关闭时旧路径不变，显式关闭/到期/撤权仍即时生效。业务会话12项及含SDK全库174 pass/8 ignored通过，新DLL b582…已构建并开始真实强门槛验收，尚未接受；原ddf8…已保留独立基线，Native/Host EXE和安装目录未改。

新DLL组合已通过本机真实100ms RTT强门槛：媒体升级1次、业务仅创建1次且保留原业务，随后2个真实挂起回执跨UDP黑洞约2.96秒恢复WSS，两项文件/原业务/可靠视频通过，全部256回执完成无超时残留。当前继续协议撤权与到期负向验收，确认有限无流宽限不推迟权限收回；尚不将单次通过扩大为原间歇性黑洞失败全部修复或整体验收完成。

同b582组合协议撤权通过；真实限速TURN到期验证显示视频在期限后18ms关闭、在途上传131ms后409拒绝、后续文件403、暂存清理。此前STUN到期轮因上传已完成未覆盖在途拒绝，保留失败，不放宽门槛。新增<4500ms权限关闭计时与上传结束时间，排除5秒重订阅宽限误用于权限。

现显式协商v2能力desk.video.stream.reopen，旧Host/旧SDK/无效声明保持可靠视频；兼容决策和14向量同步七仓，既有Schema未修改，Socket取消接口同步六SDK。当前六仓908 pass/3 skip，Rust含SDK174 pass/8 ignored及无SDK166 pass。最新能力DLL08bb…/app ef0a…已通过真实同业务升级及挂起回执黑洞，约3.40秒恢复、两项文件通过；当前继续该组合带计时撤权。上传窗口仍Gateway试验，整体物理/完整矩阵、高RTT取舍和原间歇性失败仍未最终接受，未部署/推送。

最新能力组合协议撤权也已通过：从操作到视频关闭165.83ms，在途上传409、后续文件403、旧授权401、暂存清理，未继承5秒宽限。当前再核对最新组合真实限速TURN租期到期，之后仍需旧端/默认模式兼容、重复稳定性与原完整验收矩阵。

最新TURN到期组合也通过：deadline后95ms关闭视频、104ms拒绝在途上传，文件403和暂存清理。真实混合版本兼容已验证新客户端配旧ddf8服务端：晚到RTC虽已可用，因缺少服务端声明而保留原可靠视频，升级0、业务创建1、解码及控制继续；当前测试旧SDK配新服务端。独立兼容scope不替代正向媒体/物理/FPS/文件门槛。桌面中心仍被Shell_SystemDialog遮挡，未读像素或操作外来窗口。

旧fe18 SDK配新08bb服务端也已实测通过：服务端声明为真但SDK无abort，零升级，原业务/视频和可靠解码、控制保持。现对最新完整组合连续执行三轮独立普通黑洞冷启动，原15秒恢复及文件/业务门槛不变，遇失败即停止并保留证据；原间歇问题仍未以重复结果或因果证据最终收尾。

普通黑洞三轮完成JSON均通过，恢复约3.92/3.39/3.38秒，两项文件、原业务/可靠视频、全部256回执及暂存清理逐轮核对，未再现原中断，但不扩展为绝无再现证明。现运行同进程5次新业务重入及每次10秒稳定窗口，保留共享适应/容量/幸存者业务门槛并同步只读进程资源采样；须等业务与完整采样/清理双重通过后判断。

五次同进程重入、共享慢ACK降级/恢复、第三业务429及幸存者业务通过；30个严格资源样本最终0残留，runner/sampler/summary均0。首窗后半段缺测已显式记录，不称均匀六窗；Host组私有内存净+1.23MB、Gateway组句柄+13等仍需长观察，不宣称长期无泄漏。当前以最新组合开始10分钟/10%真实UDP丢包resume及资源长测，保留同业务和自动恢复门槛，尚未完成原整体目标。

该十分钟长测已完成：实际602.6秒/10%/seed7823，130控制成功、最大2.63秒，原业务/实际解码连续且退出清理0残留；但约242秒因ack-stalled退WSS，不能称UDP持续十分钟稳定。121资源样本完整，未证明长期无泄漏。随后Gateway尝试合并HTTP块写入并按载体发送上限分块，信用/负载/期限不变，13项针对性与全套186 pass/1 skip通过，真实100ms RTT对照正在进行；其他SDK未同步试验，原吞吐及完整矩阵仍未接受。

同条件对照完成，仅Gateway摘要不同：原滑动上传12.92秒、合并候选12.70秒，上行平均排队几乎不变，未认定收益。已保留候选并撤回源码试验，adapter恢复904eff…、Gateway183 pass/1 skip。现用最新已验证组合eeff…/08bb…/ef0a…再验64MiB/全程5%文件业务，原期限和完整性/连续性门槛不变；高RTT取舍、UDP持久性及完整原矩阵仍未解决。

最新组合64MiB/5%已通过两项读回、原业务/独立媒体/预算及清理，325控制最大3.43秒、2048回执无失败超时。固定STUN/10%补上真实丢包中控制GET与恢复后新增6帧门槛后通过：GET约4.6ms、恢复约261ms、独立媒体不退；未冒充选择性丢帧或LTR证明。当前顺序补remote/logout/password三种带计时撤权，原物理对话框仍为真实可见遮挡，未绕过；编码能力/AV1吞吐、原高RTT及完整矩阵仍待完成。

remote/logout/password最新三类撤权均通过：约132/14/177ms关闭视频、在途上传409、后续访问拒绝及暂存清理；logout独立观众继续正常、改密旧密码拒绝/新密码有效，未继承5秒宽限。当前核对V2关闭时的V1基础互通（独立30FPS/H264兼容scope），不替代AV1/144FPS、物理输入和其他原矩阵。

V2关闭/wire1的最新组合实际H264媒体、刷新、可靠回退和原业务控制也已通过。当前没有live runner；原物理遮挡、AV1与高RTT吞吐、参考帧/HEVC/画质/切屏及全矩阵仍保留未完成，未以已通过的后台子集重新定义整体成功。

切屏审计发现change事件被直接当unexpected，主动选择会继承异常退避；已显式正常重启，保留旧任务取消/清理等待，3项回归与Desk212 pass/1 skip、真实V2基础互通通过。当前真实API/页面仅1显示器且multi_display=false，因此不同屏幕输出/两观众/输入释放/资源与隐私权限的真实切屏仍未验证，不把修复监听或单屏重连当全部通过。新app afb00…，Gateway/DLL仍eeff…/08bb…。

AV1真实链路已查出嵌入式启动遗漏上游CPU监测，缺样本导致线程建议1；真实PDH合成对照约2.3秒就绪后建议8～16，QHD滚动纹理平均编码约25ms降至4.4～5.0ms，但不代表完整144FPS或等画质通过。已补上上游幂等监测和总计最多3秒就绪等待，保留上游线程/QoS策略及失败回退；SDK回归65 pass/3 ignored、插件174 pass/8 ignored。新a999…候选独立保存并完成真实AV1/v2烟测，生产线程建议8、真实CPU采样有效。用户回复处理遮挡后已重测，中心点仍为Shell_SystemDialog，物理验收在连接前失败、未读像素，已告知用户。所有runner终态，原144FPS及其余矩阵仍未完成，整体目标active，未部署/推送。


### Shared reference schedule integrated; production activation remains disabled

The shared capture encoder and static refinement now use the same bounded reference scheduling wrapper. It requests a non-reference hint every third accepted input only after explicit codec configuration; rejected input does not advance cadence. Actual codec output metadata remains the classification authority. The private option is absent/false by default; public HTTP/C ABI/worker configuration does not yet activate it. This is not completion of production scheduling or P4.

Final verification: cadence 3 pass; patch idempotency/anchor tests 3 pass; SDK 83 pass/4 existing ignored; plugin 197 pass/9 existing ignored; SDK static library and plugin release builds succeeded. Logs and source hashes are preserved in artifacts/shared-reference-schedule-final-snapshot/manifest.json. The earlier compile failure was corrected and its evidence preserved.

The final shared-wrapper synthetic sequence has 600 inputs, 200 disposable metadata outputs and 198 omitted frames with actual refresh mask zero. Native retained Y/U/V pixels match full decoding. The identical fixture bytes were browser-tested: 600 full versus 402 retained frames match. Additionally omitting required frame index 9 correctly causes EncodingError (not a claim of 401 successful decoded frames). Fixture SHA256 8328dc40b80121e8401a9e57084319b7cbd04e1d15c065faf317d09866b72e4d. This 128x128 unpaced proof does not establish desktop throughput, quality/cost, network discard, LTR or platform coverage.

New independent DLL artifacts/media-p3/shared-reference-schedule-default-desk.dll SHA256 acbc0f5eb61ac37db54653da38312021eae50a6eab535d424ab2051f94f9af61; target yoodesk_desk.dll matches. Previous dcb DLL remains preserved. Native stays on archived a1d3, with the unsuccessful 1KiB experiment rolled back.

Real default-off STUN/AV1/v2 smoke runtime-20261130T005642148388Z completed successfully. Host admittedRequired58/disposable0, decodedAcks58, completedResetFences4, pendingAtClose0, retiredProofEvictions0, lastRejection=null. Refresh and intentional reliable fallback preserve the business session; decode/chunk errors zero. This is basic interoperability at requested 30FPS with nonactivating protocol motion, not weak-loss stability or physical/FPS acceptance. Sanitized report and preserved component hashes: artifacts/shared-reference-schedule-default-v2-summary.json.

Next: define a unified capability/versioned production configuration path before enabling a real network candidate; no environment backdoor or per-platform weak-network flow. Equal-quality/cost, actual selective AV1 network discard, reliable-carrier ack-stalled/tails, original physical 144FPS plus 0/5% 50-input and bidirectional 64MiB/min10 overlap gates, worker/platform/multiscreen/HEVC/LTR/resource matrix remain incomplete. Latest physical attempt was blocked by center-window ownership before connection; no bypass or external window action. Goal remains active. No push, deployment, installed-service changes or writes to E:/YooDesk.


Shared-policy configuration audit: [video-reference-policy-v1.md](video-reference-policy-v1.md) now defines the implementation contract (not yet implemented): process-owned immutable shared policy, separate versioned C/worker operation, generation-scoped feature negotiation distinct from poll_v3, active-viewer conflict/no silent downgrade, default-off legacy compatibility and required acceptance. Current subscribe starts a shared display service under LIFECYCLE; poll_v3 only exports metadata. Product configuration must follow actual dynamic-plugin/Host initialization, not assume legacy standalone Config is the active path. No production activation or new test-pass claim in this audit; full goal remains active.


### SDK reference-policy v1 setter implemented; worker/Host activation pending

Added yd_engine_video_policy_v1(version,mode,reserved) with fixed-width C arguments and strict version=1/mode=0..1/reserved=0 validation. Driver owns default-off process policy; the setter serializes under the same LIFECYCLE lock as subscribe/unsubscribe. Same-mode requests are idempotent; changing mode with active viewers returns YD_ERR_STATE without mutation. Closing the last viewer preserves policy. Subscribe binds the immutable process setting to the shared display service before on_subscribe starts capture, so encoder rebuilds read the same service option. Existing subscribe/poll signatures and media wire remain unchanged. No operator or worker activation path exists yet.

SDK 85 pass/4 existing ignored; static library release build succeeded and its new exported symbol was verified. C and C++ header compilation passed with warnings as errors. Plugin tests linked to the new static library: 197 pass/9 existing ignored. Host dynamic_plugins: 1 pass using existing VNC/RDP DLLs; this is not a Desk worker policy test. First Host invocation failed solely because required test DLL environment paths were missing; both the failure and corrected final log are preserved. New policy tests cover invalid FFI values and conflict/idempotency state transitions; they do not prove concurrent real capture or worker replacement.

Source/log hashes and static-library hash: artifacts/reference-policy-v1-sdk-snapshot/manifest.json. No new Desk release DLL was generated: target and archived shared-reference-schedule-default-desk.dll remain acbc0f5e..., whereas the SDK static library now includes the setter. Do not assume the preserved DLL contains the new function.

Actual product configuration path confirmed: Host plugins.rs serializes Config, Desk plugin_runtime.rs decodes Config, BusinessHub::with_config copies encoder settings to DeskSessionManager, and spawn_capture calls EngineBackend subscribe. Next implement negotiated generation-scoped worker policy configuration and compatible operator config through this real path; default/absent serialization must preserve old-plugin compatibility. Contract video-reference-policy-v1.md updated. Production schedule remains disabled; no new network/FPS/input/performance result, deployment, push, installed-service change or write to E:/YooDesk. Full P1-P6 objective and original gates remain active/incomplete.


### Private worker reference-policy command and generation negotiation implemented

Added video.reference-policy.v1 as a feature distinct from video.poll.v3, sharing strict existing declaration validation. Parent policy requests require both negotiated features; default mode against an old worker sends no speculative command. Unknown/invalid modes fail. The new video_policy_v1 dispatch requires exactly version/mode/reserved with strict integer values; binary framing remains prohibited. Normal and login-window dispatch use the same native SDK setter, with existing authenticated worker ownership/control quotas/deadlines. Success must be an empty JSON object with no binary payload; malformed success closes only the matching generation. Business rejection does not invalidate a healthy worker; no retry or parent-capture fallback is introduced. Replacement clears policy and poll feature knowledge, and late replies cannot affect a new generation.

Final same-binary plugin regression: 199 pass/10 ignored (reference-policy-v1-worker-final-tests.log). Two otherwise ignored global-proxy tests each ran in separate processes: new policy capability/old-peer/no-speculation/control-quota/malformed-reply/business-error/replacement test 1 pass, and existing poll_v3 generation/compatibility test 1 pass. Logs reference-policy-v1-worker-negotiation-tests.log and reference-policy-v1-worker-poll-compat-tests.log. New ordinary parser/reply tests reject coercion, extra fields, bad versions/reserved and binary/nonnull replies. Host dynamic_plugins 1 pass, limited to existing VNC/RDP scope; not a real Desk worker policy test. Earlier intermediate 199/9 result preceded addition of the isolated test and is not the final source snapshot.

No Host/operator config activation yet. A required next step is generation-bound configure-plus-subscribe: separate successful requests can still target different generations if replacement falls between them. Do not enable mode 1 until that transaction and actual config propagation are implemented/tested. No new release DLL built; preserved acbc DLL still predates both SDK setter and worker changes. Source/test evidence in artifacts/reference-policy-v1-worker-snapshot/manifest.json. SDK code/static library unchanged since prior 85-pass build; not rerun or recounted this turn. Production remains default-off; no new weak-loss/FPS/physical input/performance claim, push/deployment or installed-service writes. Full objective remains active.


### Policy preparation and subscribe now bind to one worker generation

Added a serialized private RPC operation that prepares the policy and subscribes with the same expected worker generation. Replacement during either request or between requests rejects the transaction without retry, parent fallback, or connection registration in the replacement. The same transaction gate serializes explicit setter calls. EngineBackend now exposes a private combined subscription entry; its native branch holds a shared parent policy/subscription lock, including legacy native subscribe, while SDK lifecycle validation continues rejecting changes with active viewers. Legacy callers still use their original worker request path.

Final source plugin regression: 199 pass/10 ignored, reference-policy-v1-subscription-final-tests.log. Extended isolated policy test: 1 pass, reference-policy-v1-subscription-race-tests.log, covering actual EngineBackend successful combined admission plus replacement during policy and during subscribe, and no replacement-side requests/connection registration. Existing isolated poll-v3 compatibility test: 1 pass; Host dynamic_plugins: 1 pass (existing VNC/RDP scope only). Corresponding subscription-poll-compat and subscription-host-dynamic logs preserved. This is mocked Transport/SDK-linked evidence, not actual worker/platform acceptance or proof of real network discard.

Contract updated; source/test snapshot artifacts/reference-policy-v1-subscription-snapshot/manifest.json. No SDK source rebuild needed this turn; no new Desk DLL generated, preserved acbc DLL still predates setter/worker changes. Host/operator configuration remains to implement through both strict Config schemas and BusinessHub/DeskSessionManager, using the combined entry rather than independent setter/subscribe. Default/absent serialization must remain compatible with old plugins; explicit enable on an old worker must reject. Then build an independent candidate and run actual default-off legacy/AV1 plus configured end-to-end reference discard/cost/network/physical gates. Production remains default-off, original P1-P6 objective active, no push/deployment/installed-service changes or E:/YooDesk writes.


### Operator reference configuration wired; three basic smokes pass, strict loss fails

Host/Desk Config accept only integer video_reference_policy_v1=0/1. Missing/0 remains default-off and is omitted on serialization for old-plugin compatibility. Nondefault field is passed only to Desk, preserving old VNC/RDP plugins. BusinessHub copies policy to EncoderSettings; enabled settings use generation-bound policy/subscribe. Non-native Desk builds reject enabled startup. No viewer/environment activation switch. Isolated lab --video-reference-policy-v1 writes actual operator config.

Desk final tests 201 pass/10 ignored; isolated config negotiation 1 pass; Host config 10 pass; enabled Host config with old VNC/RDP dynamic_plugins 1 pass. Release builds succeeded. Archived reference-policy-v1-desk.dll SHA256 cb73127b5757cb6c04ce91d460f4bbf64a26abd5d3f897789da551b171af7037; reference-policy-v1-host.exe SHA256 6e073bd0f681522830c425e227aff78517a0bd7349d61f6bbc2de701af948ef4. Target release files are now these candidates, old acbc/7722 evidence remains historical. Native a1d3/reset-fence Gateway unchanged.

Configured AV1/v2 runtime-20261130T011739129154Z passed, Host disposable18/required42/decodedAcks60/fences4, no rejection/eviction. Default-off H264/wire1 runtime-20261130T011841175659Z and AV1/v2 runtime-20261130T012132491421Z both passed; default AV1 disposable0. These are 30FPS-request/nonactivating protocol smokes, not physical/FPS/cost/quality/worker acceptance.

New fixture --require-reference-discard requires configured AV1/v2 STUN with actual random loss, actual receipts/SDK settlement and unchanged continuity gates; historical NVENC manual requirements remain intact. Three invalid mode combinations reject before provisioning; Python/JS syntax checks pass. Strict 10%/seed7823 attempt runtime-20261130T011949412158Z FAILED: fixed UDP loss replaced dedicated media. Host disposable52/required112/decodedAcks142/discarded4/fences4, no ACK rejection/eviction, pending17. Last decoded179/fallback1/decodeErrors0/chunkErrors0/sameBusiness=true, receipts8. Logical business remains STUN. Actual discard settlement occurred but strict continuity did not pass; closure cause not observed, do not infer ack-stalled.

Sanitized evidence/component hashes: artifacts/reference-policy-v1-config-acceptance-summary.json. Diagnostic-only repro is in progress, adding bounded allowlisted close observations and recording loss phase before failed assertions; no timeout/gate relaxation. Goal active, full P1-P6 and physical/144FPS/input-files, tails/stability, quality/cost, workers/platforms/multiscreen/HEVC/LTR/resources remain incomplete. No push/deployment/installed-service change or E:/YooDesk writes.


### Configured AV1 strict discard diagnostic repro passes; prior unexplained fallback remains

Diagnostic-only rerun session5690 exit0, runtime-20261130T012354910502Z, reference-policy-v1-av1-discard-diagnostic.log. Same cb731 DLL/6e073 Host/a1d3 Native/reset-fence Gateway, policy1, 30FPS request/nonactivating20Hz, STUN/v2, 10% seed7823. Product binaries unchanged from the failed run. New fixture records at most 8 sanitized close events (numeric code/time/epoch, bool clean, allowlisted constant reason/failure) and saves loss-phase observations before continuity assertions; no gates or timeouts changed.

Actual loss10002.13ms, 174 dropped UDP datagrams, queueDropped0. Decoded54 -> 288 during loss -> 294 after removing loss; original dedicated media and business retained, fallback/decode/chunk/gap0 throughout measured loss/recovery. Control GET200/sameBusiness about168.2ms; after removing loss six new decoded frames about187.3ms. Actual AV1 Host admittedDisposable103/required210, decodedAcks294, discardedMessages19, completedResetFences4, pendingAtClose0, ACK rejection/proof eviction0. Browser generated19 messages before deliberate forged receipt, exactly matching SDK accepted discard settlements. This is the first configured default-AOM path real short strict-discard acceptance; it is not FPS, pixel-quality, equal-quality cost, long-term stability or worker/platform acceptance.

The final fallback1 occurs only after the existing deliberate forged receipt check; the loss/recovery snapshots had no closes/fallbacks. Keep that intentional fallback separate from prior runtime-20261130T011949412158Z's unexpected loss-phase failure. No product fix occurred between runs, so prior failure remains unresolved and the passing rerun does not establish stability or closure cause. New close diagnostics did not capture an unexpected closure this time.

Summary/component/report hashes in artifacts/reference-policy-v1-config-acceptance-summary.json, source/test snapshot in artifacts/reference-policy-v1-config-snapshot/manifest.json. All known runner handles terminal. Next investigate reproducible unexpected media closure with these diagnostics, evaluate matched quality/byte/encode cost and longer/physical/input-files gates. Full original P1-P6 remains active; no deployment/push/installed-service changes or E:/YooDesk writes.


### Unexpected configured AV1 fallback traced to discard ledger rejection, before SDK

Same cb731 candidate repeat session75702 exit1/runtime-20261130T012559420435Z: 10%/seed7823 strict loss failed again. Browser media close1006 at8072.3ms, then media_fallback_timeout; sessionCreations2/sameBusinessfalse. Host accepted9 discard messages versus browser13, ACK rejection/proof eviction0. Control during loss GET200 about1554.2ms. This is a stronger continuity failure than the earlier same-business fallback; preserved separately.

Added fixture-only constant-origin tracing around existing mux stream methods (no bytes recorded, no changed transport decisions). session92413 exit0/runtime-20261130T012808712505Z passed strict short loss:168 UDP drops,22 accepted discard settlements,Host disposable112/required229/decodedAcks319,control1.7ms. The intentional forged-receipt close was remote-fin; unexpected closure did not occur in this run. Passing samples do not erase failures.

Source audit found lastRejection covered only decoded ACKs, while discard failure exits the WS silently. Added diagnostic-only lastDiscardRejection=parse/ledger/sdk and tests for malformed, required/mixed/replayed and SDK-rejected receipts. Acceptance conditions unchanged. Plugin201 pass/10 ignored, release build success (reference-policy-v1-discard-rejection-{tests,build}.log). New archived reference-policy-v1-discard-diagnostic-desk.dll SHA256 e951582b2af57a1094ec91eefe9ec2cb4050bb0f8bb7b112424c4009b335a0ce; target DLL now this build, cb731 archive retained. Host6e073/a1d3 Native/Gateway unchanged.

New diagnostic real run session50041 exit1/runtime-20261130T013045835412Z FAILED actual-udp-loss before any intentional forged receipt (invalidReceipt absent). At7831.4ms browser received remote-fin/code1006/remoteClosedtrue/terminatedfalse. Host lastDiscardRejection=ledger, lastRejection=null, discarded7, disposable57/required122,decodedAcks154,pending11,retiredAcks7,proofEvictions0,fences4. Actual loss10003.4ms/198 UDP drops/queue0;controlGET200 sameBusiness34.2ms; fallback1 but this time original business preserved. Browser9 receipts vs SDK7. This proves the Host discard-ledger validation rejected a real browser-generated receipt before invoking SDK and ended the media stream. It does not yet identify the specific invariant or prove that the receipt should have been accepted. Do not change replay/required/ownership checks without that evidence.

Next identify the exact ledger rejection (epoch/bootstrap, missing/settled identity, required class/order), reproduce the specific ordering, and fix the producer/ledger contract with a meaningful regression. Continue original stability/tails and physical/input-files/cost/worker/platform/P1-P6 scope; no long-test or timeout relaxation. All runners terminal. Source/log hashes in artifacts/reference-policy-v1-discard-rejection-snapshot/manifest.json; sanitized observations also added to config-acceptance-summary. No push/deployment/installed-service changes or E:/YooDesk writes.


### Strict 120-second configured AV1 run identifies same-epoch bootstrap rejection

Added diagnostic-only lastDiscardDetail (fixed error categories), lastDiscardEpoch/currentMediaEpoch. Plugin201 pass/10 ignored and release build succeeded; logs reference-policy-v1-discard-detail-{tests,build}.log. New archived reference-policy-v1-discard-detail-desk.dll SHA256 f664c73f6090d23c26529afe398a482ea238312769b5e09d9ae5a41a029be9ee; target DLL now this candidate. e951/cb731 archives retained, Host6e073/Nativea1d3/Gateway unchanged.

Two 10-second strict runs passed: runtime-20261130T013407175729Z (17 accepted discard messages,165 UDP drops) and runtime-20261130T013504318394Z (14 accepted messages). Their not-pending diagnostic is from the existing deliberate forged receipt at the end; it is not the unexpected failure. Summary reference-policy-v1-discard-detail-short-summary.json.

Extended the existing validated 10000..600000ms loss duration to explicitly configured strict STUN discard tests; ordinary unqualified STUN still rejects extended duration. Python/JS syntax checks and 3 out-of-range/unqualified duration rejection checks passed. Only observation length and matching issued grant/runner lifetime change; control/recovery/continuity gates remain unchanged. No relaxed deadlines or fallback-as-success.

Session13308 exit1/runtime-20261130T013619051547Z: strict120000ms/10% seed7823 FAILED actual-udp-loss. Observed120001.8ms/1999 UDP drops; remote-fin/code1006 at41994.8ms browser time, fallback1. Original business retained, sessionCreations1, decode/chunk0; controlGET200/sameBusiness82.7ms. Browser61 generated receipt messages, Host59 accepted, disposable359/required718/decodedAcks1000/pending10/retiredAcks8/proofEvictions0/fences4. Crucially lastDiscardRejection=ledger, lastDiscardDetail=bootstrap, lastDiscardEpoch=currentMediaEpoch=5. No intentional forged receipt was sent (invalidReceipt absent). Thus this failure is NOT an old-epoch mismatch or required-picture/SDK rejection: Host had cleared decoded-epoch qualification while genuine discard receipts were still arriving, then ended the media stream. Do not call subsequent backup-video decoder progress a dedicated-UDP stability pass; logical STUN business identity and video media-lane fallback are distinct.

Code path to investigate: DiscardLedger::decoded_v2 receiving SDK outcome false removes a reset-retired mapping and clears decoded_epoch for the current epoch. SDK ack_v2 returns that outcome only after consuming a one-use retired fetched proof. Existing discard requires current decoded_epoch and the SDK discard primitive only accepts current fetched credits. These sources explain a possible same-epoch reset/late-control ordering, but the exact SDK reset trigger/timing is not yet instrumented or proven. Next reproduce it with the real SDK Window, preserve exact stream-issued disposable identity and one-use reset proof, and ensure any stale settlement never releases new credit or changes decode/QoS metrics. Do not simply delete bootstrap, ownership or replay validation. Keyframe/epoch mismatch was a hypothesis and is ruled out for this captured failure; it is not the implemented fix.

Evidence: artifacts/reference-policy-v1-discard-detail-120s-summary.json and source/log snapshot reference-policy-v1-discard-detail-snapshot/manifest.json. All known runners terminal. Full P1-P6, stability/tails, original physical144FPS/input-files/cost/worker/platform/multiscreen/HEVC/LTR/resources remain active/incomplete. No push/deployment/installed-service changes or E:/YooDesk writes.


### Same-epoch reset/late-discard regression reproduced and fixed; strict120s passes once

A new test using the actual SDK Window reproduces the observed sequence: genuinely decoded epoch, fetched proven-disposable and required pictures, SDK clear, new bootstrap picture, one late reset-retired ACK (Host readiness false), then the original disposable receipt. Before the fix it failed exactly with v2 receipt before decoded epoch start (reference-policy-v1-reset-discard-before-tests.log). No fault model or gate was relaxed.

Host Fetched entries now retain original per-message decoded-epoch qualification. Genuine decoded ACKs qualify that epoch's proven-disposable entries; clearing current readiness does not erase their historical proof. Receipt must still name the current epoch and exact pending, host-classified disposable message; unqualified/required/unknown/replayed entries reject. The SDK bridge uses a new internal atomic settlement primitive, accepting current fetched ownership only after real startup, or bounded one-use reset-retired fetched proofs. Retired-only settlement returns zero bytes/no new SDK fetch notification and leaves current bootstrap, baseline and decode/QoS metrics unchanged. The full batch validates before either current ownership or retired proofs mutate. Original strict discard primitive remains unchanged, and no C signature/layout/wire field changes.

SDK86 pass/4 existing ignored and static build passed; plugin203 pass/10 ignored and release build passed. New SDK test checks invalid mixed batches do not consume any proof/credit, unfetched/unknown/duplicate rejection, proof replay prevention, zero-new-credit and unchanged bootstrap. Host/real-Window regression now passes and confirms new key still fetched and unacknowledged. Source/red-green logs and static-library hashes: artifacts/reference-policy-v1-reset-discard-source-snapshot/manifest.json.

New archived reference-policy-v1-reset-discard-desk.dll SHA256 58ecffa0c6eb30c5510b1ba9ade687d1a2d175686482f1f1d199b0126ee52da5; target DLL now this build. Prior f664/e951/cb731 archives/evidence retained. Host6e073/Nativea1d3/reset-fence Gateway unchanged.

Real session90801 exit0/runtime-20261130T014521253610Z: original strict STUN/v2/policy1/30FPS-request/nonactivating20Hz/120000ms/10% seed7823 PASSED. Observed120002.57ms,2189 dropped UDP datagrams; decoded55 ->2445 during loss ->2451 after removal; before/during/after dedicated media true, same business true, fallbacks0/decodeErrors0/chunkErrors0. Browser146 genuine discard messages match Host146 accepted settlements. Host disposable841/required1878/decodedAcks2321/retiredAcks130/fences18/proofEvictions0/pendingAtClose0. Real resets/late confirmations occurred; this is more than a no-reset smoke. Single controlGET200/sameBusiness1.4ms; removing loss to six more decoded frames193.4ms. These are single observations, not latency distribution/physical/FPS proof. Two stalled media gaps remain, so this is NOT a no-stall/low-latency/stability completion claim.

Final fallback1/lastDiscardDetail=not-pending is only the existing deliberate forged-receipt check after the successful loss/recovery stage (generatedBefore146; forged receipt not accepted). Do not confuse it with the prior unexpected bootstrap failures. Sanitized report/component hashes: artifacts/reference-policy-v1-reset-discard-120s-summary.json. A single real passing120s run does not erase historical failures or prove the whole weak-network matrix. Exact external SDK reset trigger remains outside this repair; this fixes safe settlement of already-issued proofs through such a reset.

All known runners terminal. Next repeat/extend relevant reset and concurrent-file/physical gates, verify default/legacy compatibility for this candidate, then continue matched quality/cost, actual workers/platforms,144FPS/input-files overlap, tails/stability/multiscreen/HEVC/LTR/resources and full P1-P6. No push/deployment/installed-service changes or E:/YooDesk writes; goal remains active.


### New reset-discard candidate: 64MiB/5% files fail late on media channel closure; default wire1 passes

No source changes this turn. Explicit 58ec DLL/6e073 Host/a1d3 Native/reset-fence Gateway, policy1, STUN/v2,30FPS-request/nonactivating motion. Session59046 exit1/runtime-20261130T014955509240Z, reference-policy-v1-reset-discard-files64-loss5.log. Original paced UDP file mode: per-direction1MiB/s/512KiB queue,5% seed17 throughout seed transfer/concurrent transfers/readback,64MiB each direction, original signed relay budget1MiB/s/direct exemption retained. This does not tighten production limits or claim physical144FPS/input overlap.

FAILED at verify-parallel-upload: file concurrency replaced business or media flow. Seed upload81642.4ms; concurrent upload175543.2ms and download148103.2ms; measured concurrent window175655.7ms,322 controls/max2991.6ms,decoded2197->4973. Evidence at end of concurrent phase: uploadCompletedtrue/primaryDownloadVerifiedtrue, sameBusinesstrue/mediaLanetrue/fallback0/decode0/chunk0. During subsequent complete readback of the parallel-upload file, at browser407428.8ms the media channel closed; socket-failure classification media channel closed/code1006, then fallback1. Original business retained/sessionCreations1; final decoded7940/decode0/chunk0. Therefore primary download was byte-exact and parallel upload completed, but parallel-upload full readback did NOT pass; do not claim both file integrity checks or full continuity/budget acceptance.

Host admittedDisposable2750/required5929/decodedAcks7377/discardedMessages744/retiredAcks509/fences43/epoch44. lastRejection=null/lastDiscardRejection=null/lastDiscardDetail=null/proofEvictions0;pendingAtClose18. This failure does not reproduce the earlier bootstrap ledger rejection: the current observed trigger is media-channel closure. Browser750 receipt messages versus744 accepted by stream close; remaining six cannot be assumed accepted. Logical transport still STUN/connected/mediaAvailabletrue. Native log has media carrier replaced without timing, potentially cleanup; not proof of the underlying close cause or carrier retirement. Investigate which media channel/peer event initiated closure, preserving fixed budgets and continuity gates.

Cleanup requests2/failures0; independent recursive count of this run's own shared-io directory gives0 files/0 bytes. Sanitized report, UDP stats and component/report hashes: reference-policy-v1-reset-discard-files64-loss5-summary.json.

After that runner ended, default policy0/v2-disabled/wire1 H264 smoke session6919 exit0/runtime-20261130T015811993323Z passed real decode/refresh/intentional reliable fallback/same-business control. New 58ec DLL and6e073 Host were used; no legacy acceptance inferred from old DLLs. Summary reference-policy-v1-reset-discard-default-wire1-summary.json. This is basic30FPS protocol compatibility, not physical/FPS/quality acceptance.

All runners terminal. Source unchanged, so prior SDK86/plugin203 results are not rerun/recounted. Runtime evidence manifest: artifacts/reference-policy-v1-reset-discard-files64-snapshot/manifest.json. Goal active: longer media-channel persistence and tails, original physical144FPS/0-5%50-input/bidirectional64MiB/min10 overlap, configured quality/cost, actual workers/platforms/multiscreen/HEVC/LTR/resources and full P1-P6 remain incomplete. No push/deployment/installed-service changes or E:/YooDesk writes.


### Bounded RTC channel tracing verified; same configured64MiB/5% run passes, prior close unresolved

Fixture-only new media_channel_trace.mjs wraps the existing RTCPeerConnection/close methods without changing arguments or transport actions. Records at most128 event rows,16 peers/16 selected media channels per peer; only fixed protocol/state/error-detail enums, numeric SCTP cause/buffer/time/index fields. No labels, SDP, URLs, remote identities, message text or payloads. Two Node tests pass: initiating close vs local cascade/order and method forwarding; bounded history and privacy/error-state rejection. JS/Python syntax checks pass. start.py records the new helper hash. No product binaries/source changed this turn; do not recount SDK86/plugin203.

Real trace smoke session70879 exit0/runtime-20261130T020130128275Z passed,14 events/dropped0. Three actual media channel types observed; final deliberate forged-receipt path produces local critical/normal close requests followed by close events while PC/ICE/SCTP/DTLS stay connected. Source/test/smoke snapshot reference-policy-v1-channel-trace-source-snapshot/manifest.json.

Original configured file scenario repeated with identical58ec DLL/6e073 Host/a1d3 Native/reset-fence Gateway, policy1/STUN/v2/30FPS-request/nonactivating20Hz, per-direction1MiB/s/512KiB queue,5% seed17 throughout64MiB transfers/readback. Session4844 exit0/runtime-20261130T020238877616Z PASSED. Both primary download and complete parallel-upload readback are byteExact64MiB. Concurrent window172407.6ms, seed upload85459.8ms, concurrent upload172320.7ms/download145769.3ms,318 controls/max2528ms,decoded2245->4755,original business/independent media preserved. Observed73959478 bytes below original181153570 bound. Cleanup2 requests/0 failures and independent scratch count0 files/0 bytes.

Host disposable2685/required5840/decodedAcks7203/discarded675/retiredAcks620/fences47/epoch48/proofEvictions0. Browser675 genuine receipt messages match accepted settlements before existing forged receipt. Final fallback1/lastDiscardDetail=not-pending is intentional after file checks. Trace14 events/dropped0; no unexpected close or peer failure was captured. It shows local critical/normal close requests before their final close events, all connection states connected, consistent with known forged-receipt cleanup. Do not call that intentional path the cause of the earlier failure.

Previous runtime-20261130T014955509240Z unexpected media-channel closure during parallel-upload verification remains unresolved. Product behavior was not repaired between the failing and passing file runs; this is an additional complete passing sample, not proof that intermittent closure or long tail is fixed. Native's prior coarse IO failure and media-carrier-replaced cleanup text lack the stage/timing needed to establish cause. Next capture the unexpected initiating event and, if needed, add safe stage/IO-kind diagnostics at the Native bridge/Host egress boundaries; do not relax deadlines or repeat until a convenient pass.

Sanitized full file report/channel trace/component hashes reference-policy-v1-channel-trace-files64-loss5-summary.json; runtime snapshot reference-policy-v1-channel-trace-files64-snapshot/manifest.json. All runners terminal. Full original physical144FPS/0-5%50-input/64MiB min10-overlap, stability/tails, quality/cost, workers/platforms/multiscreen/HEVC/LTR/resource/P1-P6 scope remains incomplete; goal active. No deployment/push/installed-service change or E:/YooDesk writes.


### Native bridge exit stage/IO-kind diagnostics built and verified on real media smoke

Added connector/src/media_bridge_diagnostics.rs and small media_bridge/lib wiring. Explicit opt-in YOODESK_MEDIA_BRIDGE_DIAGNOSTICS=1 records fixed stages (direction completions, selected monitor/cancel exit) and fixed result/IO-kind categories, numeric bridge ordinal/elapsed/Unix time. At most32 bridges/four rows each, emitted before flow.close to distinguish prior direction completion from channel cleanup. It never formats error bodies, identities, URLs or payloads. Original select bias, try_join behavior, budgets, packet size/reliability, timeouts and protocol stay unchanged. An outer lease/task cancellation can still drop the future without a selected-exit row; do not infer a missing row's cause.

Added two tests: IO kind survives anyhow context without exposing error text; actual tokio deadline distinguishes from IO timeout/success. Transport library98 pass, all-targets strict Clippy exit0 and release connector-http build exit0. Repeated with existing lab-capacity feature:98 pass/strict Clippy0/build0. Full Native binary suite was not rerun; known four Windows secure-storage Error8 failures remain historical, so do not call the entire Native suite green. No system credential setting changed.

First default-feature diagnostic EXE fb1621a7ef3a9e4f4527c526490a6b9b00557b3ffb9695e3c2852e30b5a8aff9 failed isolated authorization before media: runtime-20261130T021529463474Z/session15343 exit1. Build omitted existing lab-capacity feature, so requested isolated file credentials were not compiled. No media/bridge/FPS result. Failure preserved, no auth bypass. Corrected independent lab candidate connector-media-bridge-exit-lab.exe SHA256153124b4d8705977927140037830d2d3912cedee01a3802e19cec6ab14595ba4; build config/hashes media-bridge-exit-build-config.json. Workspace default connector-http.exe restored/verified as archived a1d3; both diagnostic binaries retained separately.

Browser trace now also records numeric performance.timeOrigin for alignment with Native Unix timestamps; privacy/bounds/order tests2 pass again. start.py pins the new diagnostic flag in smoke and physical manifests; py_compile passes. Product Desk58ec/Host6e073/Gateway unchanged.

Corrected real STUN/AV1/v2/policy1/30FPS-request/nonactivating smoke session50705 exit0/runtime-20261130T021822104641Z PASSED. Diagnostic rows: start; HostToClient classok at2486ms; CriticalEvent selected at2488ms after the existing forged-receipt check. Browser local close requests and close events align to that same terminal sequence while PC/ICE/SCTP/DTLS stay connected. This proves logging executes and gives a known intentional-close reference; it does NOT diagnose the previous unexpected file-readback closure or show a transport repair.

Source/preimage/tests/build/runtime evidence: artifacts/media-bridge-exit-snapshot/manifest.json and media-bridge-exit-lab-smoke-summary.json. Next repeat the original full64MiB/5% file scenario with the explicit lab diagnostic Native and paired browser trace, then use the first direction/IO-kind/channel event to target the actual failure. Keep prior unexpected failure and passing file sample both active evidence, not a repeat-until-pass acceptance. Full original P1-P6/physical144FPS/input-files/quality-cost/worker-platform/stability-tail/multiscreen/HEVC/LTR/resource gates remain incomplete. All runner handles terminal; no deployment/push/installed-service change or E:/YooDesk writes. Goal active.


### Diagnostic full-file failure: upstream direction ends before reverse IO/browser cleanup

Session88494 exit1/runtime-20261130T022114106785Z, media-bridge-exit-files64-loss5.log. Native153124b4/Desk58ec/Host6e073/reset-fence Gateway; same configured policy1/STUN/v2/30FPS-request/nonactivating20Hz/per-direction1MiB/s/512KiB/64MiB/5% seed17. FAILED verify-parallel-upload, before any deliberate forged receipt. Seed upload82098.5ms, concurrent upload168314.1ms/download140291.4ms;concurrent168421.6ms;319 controls/max2545.9ms;decoded2268->5265. Upload completed and primary download verified; media/business held at concurrent phase end. Later parallel-upload readback did not pass. Final sameBusinesstrue/sessionCreations1/decoded7754/decode0/chunk0, but mediafalse/fallback1. Cleanup2/0 and independent scratch0 files/0 bytes.

Native chronology: HostToClient returns Ok at Unix1796005589356 (elapsed281413ms); ClientToHost IO connection-aborted at1796005590267,911ms later; bridge-complete repeats that secondary error at0268. download returns Ok only on upstream boundary EOF or WS close frame. Therefore the reverse connection-aborted is not evidence of the initial cause; upstream video had already ended. Browser critical/normal local close requests while PC/ICE/SCTP/DTLS connected begin about1637ms after that upstream end. Socket1006 at284080.2ms is remote-fin. No channel-close completion events before capture, no event overflow; do not assume SCTP reset handshake completed. This ordering directs diagnosis upstream rather than treating the later channel-close callback as root cause.

Host disposable1941/required4223/decodedAcks5319/discarded372/retiredAcks452/fences34/epoch35/proofEvictions0/pending18;ACK/discard rejection null. Bootstrap repair did not fail here. Browser378 receipts are not all assumed accepted. Logical transport remains STUN. Exact Host termination branch is still unknown: silent frame admission/send/broadcast/control exits and outer lease/task cancellation need diagnostics. Shared send_ws_message has unchanged10-second deadline, distinct from5-second control-query limit; neither is relaxed.

Only P4 plan row updated this turn to acknowledge real configured AV1 discard evidence while retaining LTR/cost/platform/stability requirements. No source behavior change or new test-count claim. Next instrument Host exact normal exit/write/admission outcomes and outside cancellation, then rerun paired diagnostics. Full original physical144FPS/input-files/quality-cost/workers/platforms/multiscreen/HEVC/LTR/resources/P1-P6 scope remains active/incomplete. No push/deployment/installed-service changes or E:/YooDesk writes. All runner handles terminal; default Native remains a1d3.

Sanitized full report/paired trace/UDP stats/component hashes: artifacts/media-bridge-exit-files64-loss5-summary.json. Runtime evidence manifest: artifacts/media-bridge-exit-files64-snapshot/manifest.json. Prior passing full-file sample and unexpected failures all remain evidence; no repeat-until-pass completion claim.
### 2026-11-30 Host termination diagnostics checkpoint (in progress)

Independent compatibility follow-up: current Host diagnostic sources pass --no-default-features --lib release/offline/locked tests187/0failed/0ignored. Cargo exit0 captured directly by Python subprocess (host-stream-exit-no-sdk-test-status.json); initial PowerShell wrapper reported1 despite passing test footer, so that wrapper is not claimed green. Confirmation launcher first failed to resolve cargo.exe before running tests, then explicit toolchain path succeeded; no test failure concealed. Current target/archive diagnostic DLL SHA29489b21 unchanged. Actual Windows service-worker matrix remains unverified: production pipe authenticates SYSTEM, and installed-service/elevation changes are outside this session. No attempt to relax worker identity. Physical readiness remains pending; no new desktop probe run this follow-up.

Final checkpoint: physical lifecycle40884/runtime030526 exit1 before connection on Windows.UI.Core.CoreWindow ownership gate (RGBnull). Own source open/connected at failure; closes only during cleanup. No new FPS/input/file evidence. User readiness question pending; all runners terminal. Preserve physical024557 file/input subprobe success and FPS/late-page failure separately; full scope remains incomplete, no deployment/push.

Newest: awake+animation-health full-file24610 failed startup(decoded2); own animation kept painting. Own-window display wake added; short policy1 smoke97531 failed refresh burst(decoded6). No acceptance/root cause inferred. Ambiguous click-through WindowFromPoint metric removed after standalone probe. Physical lifecycle40884 now live under unchanged original gates; all earlier runners terminal. See handoff and sanitized summaries for exact scope. Goal remains incomplete.

Latest full-file42593 failed continuity evidence (13frames/16539bytes during162s), no media closure; Host receive exit was teardown. Original gates retained. Added temporary pressure-motion display-awake request and bounded own animation frame/paint progress log. Explicit file health probe passed; earlier console probes failed and remain evidence. Display sleep unproven. Same configured paired64MiB/5% run24610 live, no acceptance yet; details and summaries in handoff.

Bounded opt-in Host phase/end/admission/write-outcome diagnostics implemented; plugin204 passed/10 ignored and release DLL29489b21 built. Actual cancellation/completion/panic test subsequently passed (test-only change, no production rebuild). No media persistence repair claimed. Two new-DLL smoke runs failed startup-settling after one decoded frame; teardown receive exit does not diagnose the earlier upstream-first file failure.

Physical run024200 failed the ownership gate on Windows.UI.Core.CoreWindow before connection. After user handled it, recheck024557/session61544 exit1: ownership passed, source144.006FPS/decoded141.91255FPS below142 floor; no full FPS acceptance. Original bidirectional64MiB byte-exact readbacks passed and0%/5% phases each completed50 real inputs, all50 each overlapped both transfers. Same business/media/no fallback/errors; file budget and cleanup passed. Overall failed afterward at pixel verification with page/context/browser closed (cause unknown). 5% draw p95~1676ms/max2695ms remains long-tail evidence. Sanitized report host-stream-exit-physical-input-files-recheck-summary.json; exact scope in handoff. Policy0 smoke33836 passed and actual intentional discard exit logged; full policy1 files64/5% diagnostic42593 live. Added bounded own-fixture browser lifecycle/stage metadata (syntax checked) for next physical run. Preserve earlier failures; P1–P6/quality-cost/workers-platforms/stability-tails/multiscreen/HEVC/LTR/resources remain incomplete; no deployment/push/installed-service change.
