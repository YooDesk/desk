# 弱网远程体验开发交接与持续进展（2026-11-29）

## 2026-11-30：用户要求交接后停止

**新 Agent 先读 [本轮接手入口](weak-network-agent-handoff-20261130.md)。** 完整目标未完成；至少七大类验收仍有缺口，不能给出可靠完成百分比。最近真实角色恢复基础业务runtime130730已通过，但刚写的交互RTC切断probe仅语法检查，尚未运行。当前无验收进程／实验服务在跑，默认Native哈希b79f253d保持；未部署／推送／提交。用户要求暂停，本轮在保存交接后停止。

### 2026-11-30：关闭证据解释纠正与弱网中段取证

采集源排查：只读Win32检查inputDesktopAvailable／sameInputDesktop均true、remoteSession=false，暂不支持不同输入桌面解释。物理动态夹具首轮runtime125902因遗漏YOODESK_MEDIA_PROFILE=dependency2在脚本断言退出，未开始测量；补参数后runtime-20261130T130126030929Z实际完成30个FPS样本，runner45178退出1／sampler91611退出0。全窗口canvas绘制source142.8797FPS，解码130.1962FPS，低于原144目标／142floor；decoded1090→4938，说明可以持续采集出帧。窗口归属遥测同时记录测量期遮挡，不能视为干净物理性能数据，更不能挑后段约144样本算通过。未达到后续像素／输入／文件阶段，未操作遮挡窗口。摘要carrier-media-source-physical-summary.json。小压力窗此前虽有paint计数，未证明进入实际采集，下一步应补其可见采集证据并用拥有画面归属的夹具验证角色恢复；不调低FPS／五秒等业务门槛。

首帧停顿对照取证完成：新增可选media_bridge_source快照（沿用至多32 bridge的诊断开关，每桥结束一条；仅固定阶段／帧计数／片计数／flags，无载荷／身份）。Native128与Clippy通过，候选connector-carrier-media-progress-lab.exe。恢复开启runtime125240（runner24970退出1／sampler47487退出0）与相同候选关闭恢复的runtime125449（runner81289退出1／sampler74321句柄已核对）都在startup-settling超时：decoded1，Host required1／disposable0／decodedAck1／pending0，Native frames3／fragments8／lastFlags3／stage=read-header。后者实际未声明resume能力，仍复现同样症状，因此不能把该停帧直接归因于续传。Native结束时不在预算或DataChannel发送等待中，需继续检查Host／SDK持续采集出帧和motion夹具是否真正进入采集源；paint／visible日志不证明实际被捕获。旧124110的pending1与本轮不同，均保留。比较摘要carrier-resume-media-progress-comparison.json。真实恢复切断、文件输入并行及完整验收仍未完成。

补充句柄核对：sampler79114已退出0；下文该句柄“待核对”为写入前的状态，不再是运行中。

Gateway增加独立laneResume状态：仅已绑定Native session_accept同时声明base＋resume能力且原allowWSS=true时允许角色offer与WSS relay_ready交错并存；不设置旧单PC slot.resume，不授权新candidate_path。缺能力／缺WSS／未知能力／缺base及旧resume门禁回归通过，devicefront全包及race通过。runtime123737已实际建立WSS逻辑session并收到三个answer，但交互确认失败，核对发现Native错误调用ChannelStream::new（要求raccess.data.v2）；已改为new_resume。浏览器也保留background probe底层错误，最终前端236项：235通过、1原跳过。

修正后的runtime-20261130T124110597621Z（runner16335退出1，sampler79114句柄待核对）已确认恢复能力、三个relay/relay PC和interactive.path=turn，Native generation2实际received_data_end=written_ack=42767，证明WSS逻辑流接入交互RTC。但startup-settling失败：仅解码1帧／同business／fallback0／decode及chunk错误0。Host summary decodedAcks1、admittedRequired1／admittedDisposable1、pendingAtClose1，最终因receive结束。不能将握手成功当业务通过，也尚未证明pending媒体消息的丢包／过期原因。摘要carrier-resume-turn-stream-summary.json。下一步定位独立媒体通道在首帧后未结算的消息，之后才做交互载体切断／实际弱网和文件输入并行；原完整P1–P6继续未完成。各早期失败和源码保留，无部署／推送。

独立恢复启动runtime-20261130T123226914252Z失败（runner74424退出1），尚未进入视频／业务测量：已实际收到carrier-lanes.resume.v1和relay_ready，但bulk／media两个offer后信令关闭。核对devicefront/session.go：现有lane offer门禁无条件拒绝slot.relayReady，relay_ready也拒绝已开始offer；新恢复路径合法WSS bootstrap与三角色RTC的并存尚未在该门禁表达。不得绕过allowWSS或把旧slot.resume（旧单PC恢复模式）直接置真。下一步新增仅在实际Native恢复能力＋原allowWSS成立时的独立角色恢复状态，保留原无能力／拒绝WSS／普通单PC门禁，并补交错顺序／重放拒绝测试，再重建复跑。当前无运行测试；未声称新恢复互通通过。

浏览器恢复接线已加入Gateway SDK：实际Native声明carrier-lanes.resume.v1后，交互以原授权WSS bootstrap建立逻辑mux，随后实际RTC连接interactive角色，bulk／media仍独立。rtc只允许该能力＋interactive组合使用acceptCarrier；resume-session可显式选初始STUN／TURN并返回原bind leaseVersion；preferred-control通过原SignalControl请求Relay批准，组状态在interactive选路中附实际path，启动必须真正进入所请求RTC，不能以WSS代替初始RTC成功。9项定向测试通过，Gateway完整235项：234通过／1原跳过，bundle及Gateway／Native隔离候选已构建。仅Gateway SDK接线，其他SDK同步待办。

初次runtime-20261130T122915725704Z固定STUN基础检查通过，但没有resume记录；核对remote_controller.go证明固定STUN的allow_wss=false，因此未声明resume能力是正确授权行为，不是恢复分支已通过。runner79032／sampler89601均0；资源短样本不作完整门槛。保留该结果为原路径基础回归。新增YOODESK_MEDIA_CARRIER_RESUME=1独立v2 TURN/WSS角色夹具，强制观察Native恢复能力及interactive.path=turn，避免旧路径通过被误计。已启动carrier-resume-turn-initial-runtime.log对应实际运行，结果待定。没有放宽STUN的WSS权限、原五秒期限或共享预算；三角色strict失败仍保留。

Native角色续传接入第一段已实现（尚无浏览器接线或运行验收）：仅lab-capacity＋原carrier-lanes运行＋YOODESK_LAB_CARRIER_RESUME=1，且session_open原ice_config.allow_wss=true时，声明附加carrier-lanes.resume.v1。原carrier-lanes.v1默认能力和冻结schema不改。允许经过Gateway批准的无candidate_path relay_ready；交互角色新增精确label／protocol=raccess.resume.v1入口，bulk／media拒绝。角色绑定后复核原Access，从原SID／协商代次ResumeRegistry查找已存在的WSS逻辑会话，不自行创建新业务；实际PC选路决定direct参数，preface后再复核角色，取消退出载体bridge而不销毁WSS拥有的逻辑业务。仍使用原共享预算，不增额度。首次编译因Futures／Tokio I/O适配缺失失败，已补compat；最终Native库128通过、Clippy lib/tests -Dwarnings通过。新分支实际RTC／WSS互通、作用域拒绝、撤销／清理及浏览器选择仍须验证，未构建新运行候选。下一步接浏览器版本化能力选择与WSS bootstrap／交互载体切换，不能仅凭库测试认为业务恢复已完成。

120730既有resume业务长测通过：runner59829退出0／sampler81750退出0，候选5ed134ad...（carrier-lanes关闭）。10% seed7823配置600000ms，实际600054.8ms；131查询全200／同business，max2879.8ms；decoded52→11752→11820，decode／chunk错误0。约39296.3ms的样本已观测ACK-stalled后由STUN恢复至WSS，单次媒体fallback，最终可靠视频；UDP共丢837包，切WSS后不再承载业务，不能声称全程UDP抗丢包通过。所有相邻样本decoded均增长，但最长间隔7885.2ms，不能证明逐帧流畅／物理输入或FPS。无并发文件负载。末资源runnerAlive=false／processCount0，仅清理采样证据。摘要resume-business-loss10-600s-summary.json。当前无运行测试；下一步将已验证的字节续传和业务生命周期接入角色恢复，仍保留全部strict失败与完整P1–P6门槛。

120730长测中已观察到第三代carrier活动：Unix1796040834967的generation3 received_data_end=written_ack=1407652，write_pending_ms=0；generation2最后141498／同ACK，generation1为12。它证明替代载体在承载和确认逻辑流字节，不直接证明HTTP、视频、物理输入或五秒期限通过，最终报告仍待结束。三连接接入仍须同时处理父级逻辑会话所有权、角色替换与原授权／路由计量，不能只取消rtc的lane＋acceptCarrier互斥检查。

resume恢复安全边界新增真实异步stream回归：应用先读到mutate01并写出done，丢弃其字节ACK与回复后切到generation2；旧操作字节重放后紧接新输入next，应用下一次只读到next，回复done从原偏移恢复。该用例无需超时推断“没有重复”，用后续实际输入验证顺序与去重，定向通过（resume-lost-reply-once-tests.log）。测试是通用字节流，不声称覆盖物理输入、文件HTTP或三连接模式接入。当前120730长测仍在运行，源码新增仅测试，不影响候选运行代码。

恢复路径复核：现有resume_stream／ResumableCarrier以字节偏移确认、保留和去重，切载体不重建逻辑yamux，也不重发HTTP操作；carrier-lane-session当前没有使用该层，rtc显式拒绝lane＋acceptCarrier。Native角色worker也随Peer结束销毁角色业务服务，父级slots拒绝活跃角色替换，不能仅移除浏览器互斥校验就宣称安全恢复。需要保留原授权／租约／共享预算／角色作用域与异步清理，并让逻辑业务生命周期独立于载体。

先运行既有resume业务路径以验证可复用性：runtime-20261130T120730831411Z，runner59829／PID24388，原600秒／10%丢包、v2、policy1；关闭实验carrier-lanes开关，允许该路径既有WSS恢复。这是独立业务恢复矩阵，不能替代三角色STUN strict失败，也不构成三角色已接入resume。源码未改，结果待定。

115649已失败，runner51716退出1：58次查询末次5009.8ms超时／loss305284.9ms，decoded4621→4661／fallback0／同business，5次stalled gap、61段窗口。association1故障期间receivedData5367→5390／emittedSacks4956→4976，ackTimeouts保持13，但收到SACK保持1361／RTO至4024／rwnd4718076；不能归因为Native反向DATA与SACK处理整体冻结。fixturePeer1在重传相关UTC145768的597B正向包转发成功，反向65／121B各一包随机丢弃；146775与148792两次597B正向包也各随机丢弃。仅时间／长度关联，未解密识别具体SCTP内容。摘要carrier-reverse-ack-strict-loss10-summary.json。

已增加真实双endpoint确定性复现：初始RTO503ms（仅测试赋值，不改默认），丢弃初始flight及前三次实际重传，第4次恢复完整且不重复，但已超过原五秒期限。carrier-control-tail-loss-reproducer.log通过说明故障边界可重复，不是业务验收通过。立即SACK无法独自保证连续损失后的业务期限；下一步须在此复现上验证恢复机制，不能继续凭随机长测或提高期限收尾。当前没有新长测启动。

115649反向诊断长测仍在运行。新增计数的接收端回归已核对：实际接收DATA计数增加；立即ACK路径立即生成一个SACK，普通路径须到201ms后生成；emittedSacks仅在序列化后增加，统计reset清零，定向通过（carrier-reverse-ack-counter-tests.log）。这是构建后的测试补充，当前运行代码未变；不能把生成SACK冒充UDP发送或浏览器收到。尚未取得该轮最终业务结果。

反向ACK数值诊断候选已构建，runtime-20261130T115649079704Z启动同条件600秒／10%检查，runner51716／PID6484，结果待定。前轮sampler98892退出0，末样本runnerAlive=false／processCount0。无部署／推送。

114855窗口受阻I位运行失败，runner79113退出1：47次查询末次5009.1ms超时／loss261034.1ms，decoded前后3619／fallback1／同business。Host fence33在1796039624693写出，浏览器4694收到、decoder reset接受并ACK send chain完成；Host在9629734以fence-timeout结束（5041ms）。交互通道bufferedAmount在后段2682→4868，说明JS发送链完成不是可靠交付证明。56段窗口保留，摘要carrier-window-sack-strict-loss10-summary.json。随后仅补Native receivedData／emittedSacks／ackTimeouts数值诊断，以区分反向DATA与确认处理；SCTP199通过／1原忽略、doc1通过，没有再改恢复策略。

114855候选长测进行中，后续仅补测试未改运行代码：真实双endpoint重复T3丢包回归从NoDelay扩展到Normal＋NoDelay。初始flight与前三次实际重传均丢弃，第4次放行后不额外推进延迟ACK时钟，原控制和排队控制两条消息均完整且仅交付一次；定向通过（carrier-window-sack-endpoint-tests.log）。这不是随机弱网／桌面流畅通过证据。

窗口受阻I位候选034da977...已启动runtime-20261130T114855957891Z，runner79113／PID12912，原600秒／10%／STUN／v2／policy1／strict条件不变，结果待定。上轮sampler86027退出0。没有部署、推送或提高业务期限。

113936已失败，runner5812退出1：91次查询，末次request 5010.2ms超时／loss478925.3ms。失败前后decoded均7004，media=true为滞后标志，不称视频持续；fallback0、原business保留、6次stalled gap、decode／chunk错误0，93段恢复窗口。association1末恢复Unix1796039292813：RTO7728／rwnd4718028／inflight316／oldest7179／pending14；这段确认等待有充分接收窗口信用。摘要carrier-rwnd-strict-loss10-summary.json。待验证的034da977窗口受阻I位候选不属于此轮，旧失败继续保留。

113936仍在运行时已捕获超过五秒的outstanding：association1在Unix1796038946386 oldest5008／rwnd4717531／pending9，association2在1796038916600 oldest5072／rwnd4697922／pending409。至少这些等待不是接收窗口耗尽；关联编号仍不映射角色。随后源码新增RFC7053窗口受阻I位：新DATA批次因下一个块超出cwnd或rwnd而停止时，最后选中的wire chunk请求立即SACK；未受阻批次／存储原chunk／原窗口限制及RTO不改。初次编译缺Vec类型注解，已修正。最终SCTP199通过、1原忽略／doc1通过，Native127与Clippy通过。该行为不在当前810c候选内，仍须单独实测，不将其视为已修复。

rwnd数值诊断候选810c3693...静态构建完成，runtime-20261130T113936749552Z启动原600秒／10% strict检查，runner5812／PID9560。没有其他恢复策略变更；结果待定。113422轮sampler33412退出0，末样本runnerAlive=false／processCount0，仅证明观察到夹具清理。

113422立即SACK候选运行失败，runner57212退出1：loss约123010ms，专用media退出／fallback1，原business仍在，最后查询200／2.5ms；decoded1807，decode／chunk错误0。媒体通道接收计数停止时interactive仍增长，不是上一轮控制接收冻结。association2的SACK3413长时间停住，后增至3414，末段RTO12800／oldest12436／pending1130；角色尚无直接映射。25段窗口保留，摘要carrier-retry-sack-strict-loss10-summary.json。立即SACK不足以证明修复。下一源码仅追加rwndBytes诊断以区分接收窗口枯竭与丢包，目前4项诊断测试通过；不能凭旧日志断言zero-window原因。

立即SACK候选917babe8...已构建为connector-carrier-retry-sack-lab.exe，Native库127与Clippy通过。runtime-20261130T113422774257Z正在原600秒／10%条件运行，runner57212／PID6680，sampler33412；结果待定。该轮已加载浏览器最近18条可靠计数窗口与Native慢窗口保留。随后仅补充测试：将实际解码的快速／T3重传DATA送入有序接收端，没有I位选择delayed ACK，有I位选择immediate ACK；定向通过。未改变当前候选的运行代码，不宣称已经解决业务尾延迟。

112545运行已终态失败：runner5992退出1、sampler35629退出0。75次控制查询中74成功，第75次request deadline在5004ms失败（loss观测392736.7ms），未达到600秒。失败查询前decoded6079，失败后6175，原business保持／fallback0／decode及chunk错误0，不能归类为视频同步冻结。Interactive fixturePeer1的messagesReceived在Unix1796038371798至1796038376789保持1989，发送计数仍增加，媒体独立接收计数仍增长；控制接收停顿与查询超时对应，但尚未证明具体SCTP关联。79段恢复窗口与1次stalled gap已保留。摘要carrier-final-strict-loss10-windowed-summary.json，原失败不被下一候选覆盖。

后续源码候选增加RFC7053重传I位：快速／T3重传的wire copy请求立即SACK，原始chunk／首次发送／RTO退避／拥塞窗口不改。已核对RFC7053第5.1／6节，旧接收端允许忽略该位。SCTP全套198通过、1原有忽略，doc1通过；新增wire解码测试覆盖两种重传与原chunk未变。诊断日志重新分配为1536普通live＋512慢窗口＋32×64tail，总4096不变，慢窗口要求oldest≥1000ms且每关联每秒最多一次。上述Native改动均不属于当前112545运行的A5F1候选，不转移其结果，实际业务收益待验证。

此前将安装日记的close_confirmed_at为空解释为普通Native会话关闭缺确认，解释不成立。该列用于site revision撤销／硬过期的专门关闭任务，须结合close_request_id判断适用性；不能用于推断普通断开是否完成。没有修改数据库或Gateway关闭ACK语义。此前怀疑缓存关闭回复缺少slot.mu.Unlock也已核对完整源码排除，没有对应Go修复。

实验角色模式新增可选lab数字计数，分别记录driver started／finished／cleanupConfirmed／active；finished只在driver返回后增加，cleanupConfirmed须所有拥有的peer清理成功。session_closed仍表示授权撤销，不能冒充异步driver清理完成。runtime-20261130T111826172404Z的8MiB TURN业务通过，生产logout返回204后约20.8ms观察到finished与cleanupConfirmed从1升至2、active从1降为0，Native仍报告在线。先前111453轮因工具栏隐藏导致Playwright点击超时，未取得关闭证据，不归因为Native清理失败。

最终角色限定源码127项库测试与Clippy通过，静态候选connector-carrier-cleanup-proof-final-lab.exe已构建。runtime-20261130T112545957756Z正在按原600000ms／10% seed7823／STUN／v2／policy1／strict discard条件复测；结果待定。夹具每次业务观测保存有界reset-fence及UDP恢复窗口，慢查询或失败后追加窗口，避免只依赖运行结束时的滚动尾部。运行中已观察association1的RTO到6400ms／oldest到6416ms／pending到400；编号不能直接映射角色，也尚不能归因为具体画面停顿。随后源码又补入最近18条浏览器可靠传输计数窗口（含lane／fixturePeer）；这一追加不在当前已启动运行的模块中，须下一轮验证，相关4项trace测试通过。此改动不改变重传策略、五秒期限或业务门槛。资源采样在运行中途附着，不能宣称覆盖启动阶段。完整P1–P6仍未通过，当前重点继续定位实际业务停顿。

### 2026-11-30：TURN三角色授权准入接通，Edge目标8／64MiB中继业务通过

上一轮为进展（STUN三角色64MiB／5%通过，物理遮挡及TURN两槽位反例）。本轮修复TURN角色需求在协商前未进入授权资源计划的问题，不直接提高节点／账号上限。新增显式版本化请求头X-Raccess-Transport-Features: carrier-lanes.v1，仅允许单个准确值和stun／turn协商；旧请求JSON／control-v2／grant形状保持。普通Cookie／Origin／CSRF／session／policy校验后，模式进入原加密pending、committed receipt和current record，RID重试含该位；pending、已提交及保留的过期pending都不能复用RID换模式。普通续租保留当前模式，原RelayAuthorization拒绝追随更改后的模式；有实际数据库续租／精确重试回归。选中WebSocket版本必须匹配持久模式，Native须在候选提交前确认carrier-lanes.v1。

资源需求来自经当前授权核对的RelayAuthorizationIdentity：旧模式每端2／总4；新模式每端3／总6。健康探测后的选点、初始预留和替代选点都需要完整槽位；节点原配置上限与共享SID字节预算不变。端点实际max_allocations必须等于预留的一半，三槽位端点只能从新模式授权来源安装。部分安装保留两端原撤销范围，两端原ACK齐全后才一次返还完整预留；负确认、取消和重复release不能多退信用。新增节点容量回归：原8槽池扣6后仅余1（含原探针预留），再申请2失败。未改变iceservice分配器的全局总上限，也未新建每角色字节额度。

Native缺能力与错误绑定分开处理：合法原绑定但无feature在发布前返回原有remote_path_unavailable；错误绑定仍是协议错误。新增分类用例首次发现了误映射，修正后最终定向race通过。协议carrier-lanes-turn-admission-v1.md及正反向向量表七仓一致，旧admission文档同步先声明模式的前置要求。SDK只在明确请求时添加header，body仍只有原expected_generation/path。其他SDK及Edge浏览器入口转发仍待同步／验证，默认模式不启用新路径。

验证：完整Go globalapp／auth／control／sessionpolicy通过（123.256／161.706／7.661秒／缓存），随后追加的过期RID、模式续租、能力分类等定向-race最终通过，相关vet通过。Gateway浏览器230项：229通过、1原有跳过；Desk262项：261通过、1跳过。初次Gateway浏览器测试发现bundle陈旧，已重新构建并复查，失败与最终日志都保留。源快照carrier-turn-admission-source-snapshot（25文件＋sha256）与七仓契约保存；没有修改冻结schema。

实际Global浏览器入口→Edge目标，8MiB TURN通过：runtime-20261130T100532634807Z，Gateway实验14bf27cb...／Native09eab...／原Host6e073及Desk54f443，三PC均relay/relay。双向8MiB并发及两次完整回读一致，67查询200同business／max34.9ms、mediaPreserved=true，原共享1MiB/s预算检查8580740B≤8903151B。bulk滚动计数增约16849474／17019352B。清理2请求成功、目录文件0。runner43176／sampler9112退出0；仅5资源样本，暖机后不足，原资源汇总拒绝，保留原始最终runnerAlive=false／processCount0，不降低门槛。

随后构建包含最终模式／错误分类守卫的gateway-carrier-turn-admission-final.exe；新增独立TURN 64MiB负载选项，8MiB原180秒期限不变，明确64MiB使用原大文件级480秒期限／600秒邀请。实际runtime-20261130T102540244250Z通过：同一Edge目标及三条relay/relay角色连接，两次64MiB上传、两个完整回读均一致，bulk实际sent增134736598B／received增137420371B。seed上传64048.4ms，并发上传64086.3／下载66014.3ms；并发观察66014.4ms内549查询200同business／max55.4ms，decoded1364→2683、mediaPreserved=true。shared relay budget原断言通过：68770274B≤69592214B，签名双向均1048576B/s且同SID。没有配置随机丢包、物理输入或FPS声明。

64MiB最终业务查询200同business，2个清理请求成功、owned目录文件0。runner28508退出0／sampler76607退出0／PID25184已不存在；资源16样本／13warm、230461ms，最后观察进程0、cleanupPassed=true，仅资源采样与清理证据。

两轮都只读核对了持久TURN日记：browser／connector两端confirmed=true，完整turn_release_scope与原scope_document精确相等，没有借用节点退休证明。它证明原两份凭据撤销确认，不是凭进程消失推断。两轮对应安装行的Native整体close_confirmed_at仍为空，未把TURN释放证明冒充Native整体关闭确认；该项仍需单独查证。原节点总额度未改，unit确认六槽预留在两端ACK前不退、ACK齐全后仅退一次；没有直接采样运行中池计数归零的声明。

证据artifacts/carrier-turn-admission-edge-files8-summary.json／-files64-summary.json、各原runtime报告／builds／日记、对应资源.jsonl／summary、full-tests／final-race／两SDK日志。当前无在跑测试句柄或实验候选进程，workspace Native仍b79f253d，未部署／推送／改服务或E:/YooDesk。

完整目标继续未完成：当前09eab／最终Gateway尚无原600秒10%复跑结论（旧592c通过不转移）、5次卡顿取证不足、真实144FPS／输入与文件重叠仍被桌面归属阻挡、Edge浏览器入口／WSS／角色替换／即时撤权／Native整体关闭确认／全SDK／平台codec与完整P1–P6矩阵仍待完成。下一步继续这些实际业务与生命周期门槛，不新增限速功能、不提高五秒期限。


### 2026-11-30：三PC双向64MiB／5%文件通过；媒体路径修正后物理及TURN门槛未通过

上一轮为进展（单轮600秒通过，仍有卡顿）。本轮先核对5次stalled gap：首次观测分别在loss约274048／284167／322089／347447／505314ms。Native live恢复日志预算在约193秒已耗尽，浏览器和UDP滚动尾部也未覆盖这些中段窗口，不能凭最后日志归因全部卡顿。Host保留fence42..57；后三个卡顿附近前6秒的对应已保留fence ACK均≤291ms（gap3 fence44=1ms，gap4 fence45/46/47=5/1/1ms，gap5 fence50/51/52=291/104/0ms）。这是邻近时序，不是卡顿因果证明；前两段缺少证据。汇总artifacts/carrier-gap-retained-correlation.json。

文件夹具接入角色：paced UDP文件检查支持显式三个代理，逐代理核对双向实际随机丢包；新记录fileLaneTraffic并要求bulk RTC的两个上传及两个完整读回各至少128MiB数据。旧单代理门槛、完整字节／同business／视频／原共享预算及清理断言保留。这里每PC各有1MiB/s UDP pacing，不等于一条共享1MiB/s物理链路，报告明确排除aggregate physical-link pacing，不能替代原物理输入／文件组合的共享链路门槛。

真实文件运行通过：runtime-20261130T092418409617Z，原Native592c5d0b候选、Global三PC／STUN、AV1/v2、policy1、20FPS配置。seed17的5%随机丢包覆盖三代理双向，队列丢弃均0（各代理随机丢弃1105／22747／1495）。64MiB seed上传76360.6ms；并行64MiB上传151175.9ms／下载126768.5ms，完整回读SHA验证一致；随后parallel上传的64MiB完整回读也一致。并发观察151254.8ms内978查询200同business／max1359.6ms，decoded1555→4427、mediaPreserved=true。原aggregate assertion仍通过：observed72854726B≤bound158973251B。bulk实际dataSent增134770858B／dataReceived增134458974B，验证文件确实走bulk。清理2请求均成功，owned shared-io目录最终文件0。

文件runner84871退出0／sampler84425退出0／PID4072已不存在。资源26样本／23warm、384575ms，runnerExited=true、剩余观察进程0、cleanupPassed=true，仅样本化清理／资源证据。汇总artifacts/carrier-files64-loss5-summary.json及-resources-summary.json，日志／原runtime保留。此轮没有真实物理输入、144FPS或单物理链路总pacing结论。

随后修正实际视频路径：media_session::Peer保存其Lane建立的payload Meter，media_bridge分片从该Peer的实际nominated route预留，不再读取另一载体的旧全局分类来决定视频直连资格。原SID预算／内存／取消和旧模式保留；未增加限额对象或放宽中继限制。真实Native RTC准备测试同时覆盖interactive和media，media注册后的payload在1B/s策略下能在100ms内预留16KiB直连数据；新增逻辑relay媒体测试证明即使旧control标为direct也仍按同预算受限，关闭角色立即拒绝。最终Native库125通过0忽略、Clippy lib/tests -Dwarnings通过。交互／bulk及可靠媒体控制的独立路径计量传播仍未完成，不能称全部混合路径已支持。

新Native静态CRT实验候选connector-carrier-media-route-lab.exe=09eabf84...；以前600秒和64MiB通过均属于旧592c5d0b，不能自动移给新候选。FPS夹具已能请求角色模式并验证三个真实选路，原144→142floor与完整输入／重叠判定不变。实际runtime-20261130T093801196706Z失败于FPS测量前：中心被Shell_SystemDialog覆盖，ownedByFixture=false。三PC、v2与17帧解码可观察，但没有测得FPS、像素或输入成绩；未绕过窗口归属检查。runner54486退出1、sampler66404退出0，原始最后观察进程0；资源汇总因暖机后样本不足失败，未降低门槛。

新增fixture的deviceRole=global|edge显式选择用于跨节点目标，Global入口仍不变。实际Edge目标／TURN runtime-20261130T094046590294Z在启动失败：已收到Native feature与三个answer，但只有两个PC连接，媒体PC停在new／无可用候选，selection deadline到期；未进入8MiB文件阶段。原TURN准备器turn_pair.go每端调用allocations=2，turn_endpoint.go限定≤2，preparePair固定预留4 slots；运行现象与第三PC超出每端分配预算相符，未捕获原始TURN错误码，不宣称已直接观察到quota错误。没有扩大配额或绕过共享资源。需要在版本化能力准入阶段正确预留并核算角色资源，而不是把2直接改大。runner46849退出1，尝试附着采样器时进程已终态，未创建该轮资源记录；不能补造清理采样通过。

artifacts/carrier-media-route-validation.json记录两个失败及新旧候选边界；carrier-media-route-source-snapshot保存6份源码；Native测试及构建日志保留。当前无在跑验收句柄或实验候选进程，默认workspace Native仍b79f253d；未部署、推送、改安装服务或E:/YooDesk。完整P1–P6及真实输入＋双向64MiB／5%、144FPS、TURN/WSS／Edge入口、角色替换／撤权、全SDK／平台codec矩阵继续未完成。下一步优先TURN角色授权资源准入和卡顿事件取证；物理窗口恢复可测后继续原门槛。


### 2026-11-30：三PC诊断候选完成一次原600秒10%丢包检查，稳定修复仍未证明

上一轮为进展（真实三PC联通及原长测失败）。本轮重验现有源与runtime085938：原六查询成功、第七5019.5ms超时，fence9也5011ms超时，末次查询期间decoded452未增长；此失败继续有效。没有以滞后media=true标志声明视频持续。

修改仅为定位与构建：rtc-sctp既有有界恢复日志增加进程内association计数（1..32），live与tail共用同编号，保持32历史槽／2048live／每槽64tail与原恢复策略；不输出授权／地址／流身份。浏览器可靠传输记录增加已知lane枚举和fixturePeer数字，UDP代理统计保留fixturePeer，用于精确关联浏览器角色与代理；Native association编号按首次诊断分配，不得按编号／顺序推断角色。启用原SCTP_RECOVERY_DIAGNOSTICS和MEDIA_BRIDGE_DIAGNOSTICS获取SCTP／UDP／fence证据，未调整RTO或五秒期限。低RTT的延迟ACK与RTO下限是否相互触发误重传仅是待验证方向，未改策略。

候选connector-carrier-recovery-static-lab.exe用一致RUSTFLAGS=-C target-feature=+crt-static及显式Windows target隔离构建（592c5d0b...），不再出现上一实验候选的混合CRT链接警告。PE导入仅9个系统DLL，未见动态CRT导入；不代表完整发布矩阵通过。默认workspace Native b79f253d哈希复核保留。SCTP全套196通过、1原有忽略，doc1通过；既有浏览器传输／UDP恢复诊断5测试通过。源码快照carrier-association-source-snapshot与sha256.json，vendor PATCHES更新，未格式化vendor。

实际原条件单轮通过：runtime-20261130T090821175851Z，runner session22354退出0／sampler4366退出0／runnerPID2248已不存在。Global实验三PC、STUN直连、AV1 av01.0.12M.08／media-ws.v2、policy1、strict reference-discard；10%seed7823配置600000ms，实际600109.6181ms。115次查询均200／同business，最大2376.8ms；loss前decoded52，loss期间末9364，恢复后9371，sameBusiness=true／sessionCreations1／fallback0／decode及chunk错误0。实际丢弃回执625；恢复观察254.03ms。三个RTC创建、三角色与代理fixturePeer1/2/3均已核对。

该轮报告passed=true、complete，最终业务查询200同business；Host完成57次fence，decodedACK9207／discarded625／lastRejection与lastAdmissionRejection null／lateACK修复结算0。Host保留fence尾部的最长ACK间隔1209ms，不能把这个有界尾部最大值当全程最大值。视频仍记录5次stalled gap，因此不称全程流畅、144FPS或物理输入延迟通过。

恢复日志确实分离三关联：association1记录4（tail2），maxRTO400／oldest200／pending0；association2记录1765（tail64），maxRTO3200／oldest4827／pending360；association3记录409（tail64），maxRTO3648／oldest3249／pending7。完整数字行预算未超4096。不得将这些编号直接标成具体角色。新增编号与诊断未改变重传行为，前一轮失败和本轮成功并存，不能将单次通过归因于一个尚未实现的传输修复，也不能宣称稳定性已证明。

资源42样本／39warm、630144ms，runnerExited=true／remainingObservedProcesses0／cleanupPassed=true；这仍只是样本化夹具资源与清理证据。无在跑测试句柄；原控制查询、fence、角色、UDP／SCTP日志和构建manifest保留在runtime；汇总artifacts/carrier-association-strict-loss10-summary.json、-resources-summary.json，原始资源.jsonl与构建／SCTP测试日志保留。未部署、推送或更改安装服务。

下一步继续核对可靠控制尾延迟的可重复性和5次视频卡顿，再完成真实输入＋双向64MiB／5%、144FPS、TURN/WSS／Node/Edge、撤权／角色替换、全SDK同步和完整P1–P6／平台codec资源矩阵。原完整目标未完成；本轮只证明这一次600秒检查的实际结果，不缩小最终范围，不新增限速基础设施。


### 2026-11-30：真实三PC联通通过，原600秒10%丢包仍失败

上一轮为进展（Global能力确认接线）。本轮实际构建隔离候选并运行真实Edge浏览器／Native／Host。Gateway浏览器副本与Desk存在已有取消／清理／导航差异，已按差异接入新组并保留Gateway已有修复，未整文件覆盖。重新生成Gateway内嵌transport.js；Gateway新增5份角色信令／组／绑定／能力测试，前端228项：227通过、0失败、1跳过。Desk最终前端260项：259通过、0失败、1跳过。未同步所有其他SDK。

运行修复：设备码书签与Global页面规范化重定向均须保留显式carrier_lanes=1（只接受Desk单个值1）；底层control.Peer此前仍只接受旧signal.v2，现按已认证版本选择校验新协议；相关测试改为真实协商新协议，避免标记新模式却使用旧WebSocket的虚假覆盖。devicefront原单offer去重门禁拒绝第二角色，现仅在原Native确认feature后启用最多三个角色的独立offer缓存，验证角色代次、重放摘要、answer与双向候选；旧模式门禁保留，仍未支持活跃角色替换。三连接组已修复启动signal超时在就绪后继续关闭全部连接的问题，建立成功后解除启动signal监听，关闭仍由拥有者执行。Go devicefront/carrierlanes测试、devicefront全包race、control能力／附着定向race及相关vet通过；书签和viewer query测试通过。

夹具纠正也保留证据：首次遗漏既有YOODESK_LAB_FILE_CREDENTIALS=1，在Native授权阶段失败；恢复原DPAPI隔离存储后两端上线。曾遗漏Host YOODESK_MEDIA_V2=1，媒体WS409并可靠回退；现为carrier实验加显式前置校验。没有绕过授权或删除系统凭据。其余早期失败均保留在carrier-lanes-first至-tenth-runtime.log及各runtime。诊断只保存选中信令协议、消息类型、角色失败固定标签、数字WS状态和RTC元数据；不保存令牌／SDP／候选地址。

无丢包联通实际通过：runtime-20261130T085755261258Z（eleventh）runner0，三PC与interactive/bulk/media三角色均host/host UDP，专用AV1 av01.0.12M.08、media-ws.v2、reset fencing就绪。首帧及刷新、故意关闭媒体后的可靠回退、同一business查询200通过，业务只创建1次，解码／chunk错误0。bulk此轮只有连接与grant绑定，不是大文件／输入并行证据；20FPS配置不构成144FPS门槛。

原门槛复跑仍失败：runtime-20261130T085938406909Z，原600秒、10%seed7823、STUN、AV1/v2、policy1、严格reference-discard。三角色真实直连（proxy下prflx/host），6次业务查询200／同business，最大543.6ms；第7次在request阶段5019.5ms超时，损失阶段仅观察至38947ms。最后采样33924ms：decoded452、epoch9、media=true、fallback0、sessionCreations1、decode/chunk错误0、实际丢弃回执44。查询等待期间帧数未增长，report.last的media=true是滞后标志，不能声称视频持续。

Host实际也fence-timeout：fence9在Unix1796029245902写出，1796029250913退出（5011ms）；仅8个fence完成，浏览器没有收到fence9，Host lateACK修复结算0。最后Interactive browser计数仍发送，但messagesReceived冻结339；媒体通道在Host等待重置期间无新帧。该证据说明拆分成功仍不足以解决可靠控制传输尾延迟，下一步定位interactive真实SCTP重传／双向丢包与fence9延迟，不能提高五秒期限或重复宣称当前方案已修好。

运行句柄均终态：无丢包及弱网runner均退出；长测session28774退出1、sampler61702退出0，runnerPID32344已不存在。资源6样本／3warm、77126ms、最终runnerAlive=false／processCount0／cleanupPassed=true，仅证明观察到夹具清理，不证明稳定性／泄漏／完整资源门槛。

证据：artifacts/carrier-lanes-live-summary.json（含11轮早期结果、baseline与最新失败）、carrier-lanes-live-source-snapshot（23份实际接线源码）、carrier-lanes-strict-loss10-600s.log、-resources.jsonl／-resources-summary.json；原runtime的media-smoke.json／builds及Host／Native日志保留。Native e65ab58b候选与Gateway carrier-lanes-lifetime为实验产物；Host6e073／Desk54f443沿用原候选。Native编译有混合CRT链接警告，本轮不提供Windows静态CRT发布合规结论。默认workspace Native原b79f253d哈希已复核保留；无部署、推送、安装服务或E:/YooDesk写入。

原完整P1–P6、600秒／五秒、144FPS、真实输入与双向64MiB／5%组合、TURN/WSS／Node/Edge、撤权／重连替换／资源／平台codec矩阵均继续未完成。业务优先：当前下一步是可靠控制延迟定位，不新增限速基础设施。


### 2026-11-30：Global认证信令接通实验能力确认

上一轮为进展（三连接浏览器组及文件业务入口）。本轮接通Global认证信令入口：浏览器显式提供版本化raccess.signal.carrier-lanes.v1、原raccess.signal.v2和原negotiation代次三个有序token；服务器选择新版本后，才允许转交原Native session_accept。Native仅lab-capacity且YOODESK_LAB_CARRIER_LANES=1的实验驱动声明carrier-lanes.v1；默认Native不声明。Gateway必须从实际Native确认中看到该feature，不能自行声明。旧v2方向列表、JSON形状、授权grant与历史schema保持原样；特殊方向只在本地已选版本绑定上放行。

预备会话缓存原Native确认，浏览器认证附着时复核原scope／未退役／未过期并转交。ForwardedBrowser附着允许版本选择标记不同，但所有原身份字段仍须相同；标记不是授权。SignalControl仅显式新版本接受一次确认，错误session／缺feature／重放失败；等待支持取消、期限与容量。preferred-control从实际确认取能力后启动三连接，role offer取消也传入原请求。Viewer显式carrier_lanes=1请求新版本，只允许RTC和dependency2；这不是伪造能力。Global之外Node/Edge新版本入口仍需接通和验证。

验收脚本新增YOODESK_MEDIA_CARRIER_LANES=1实验选项，要求Native lab开关、v2和STUN/TURN；实际运行时必须核对三角色选路和三个RTC创建。getTransportState可返回三角色选路。脚本尚未执行新运行，没有新的真实三连接或弱网结果。

验证：前端npm test 260项，259通过、0失败、1跳过（carrier-capability-frontend-tests.log）；Go control/sessionpolicy/auth完整相关包通过，auth166.184秒（carrier-capability-gateway-tests.log）；定向-race能力确认与附着通过；go vet三个相关包通过。Native真实单角色RTC→签名grant→HTTP后端测试复跑通过。协议admission-v1文档及正反向向量表七仓同步。完整SDK同步、Node/Edge、重连替换、真实浏览器三角色、文件／输入／视频并行和原全部P1–P6及600秒10%丢包门槛仍未完成。未构建或替换运行候选、未部署／推送／改安装服务。


### 2026-11-30：浏览器三连接组与Desk文件入口路由

上一轮为进展（Native实验调度实际HTTP）。本轮新增connectLaneSession并导出，由现有preferred连接选择器在权威prepare提供carrierLanes时调用；三个真实connectRTC调用共享原context/grant/信令，各自使用interactive/bulk/media角色和独立PC。媒体角色握手后等待实际v2 capability hello，不建立业务yamux／不发送grant给Native媒体通道（此前单角色RTC逻辑若直接用于media会停在无服务的业务绑定）。媒体Socket的可靠部分仍走interactive HTTP，媒体帧由独立媒体Peer接收。普通HTTP默认interactive，显式本地raccessLane=bulk走bulk HTTP，请求失败不重发。

Desk browser_static/app.js的实际rawRequest对files.*和二进制uploadId设置本地bulk标记；标记不增加HTTP字段或权限，普通fetch忽略未知init属性。输入等请求仍走interactive。启动失败取消并清理已成功及晚到的连接；整个会话关闭／外部abort关闭三者。MediaPeerV2新增有界能力就绪等待，实际hello／cap open触发，关闭和取消释放等待者，不靠轮询宣称媒体可用。

本轮验证为前端模拟：三角色共享原授权、文件路由／请求体保留、失败及晚到清理、全局abort、无能力拒绝、实际Desk rawRequest标记及媒体hello等待。npm test共258项，257通过、0失败、1跳过；日志artifacts/carrier-group-frontend-tests.log。没有真实三PC浏览器↔Native新运行。原Native单interactive HTTP证据仍有效，不能扩大为三连接业务证据。

产品prepare当前不提供carrierLanes，Gateway也尚未传递对应能力协商；因此viewer默认仍旧连接，不能说三连接已经上线。新组入口要求显式已协商能力，不能用URL参数伪造能力绕过。下一步完成Gateway能力传递及实验环境真实三角色浏览器互通，再验证文件／输入／视频并行；SDK同步、重连替换、TURN/WSS和原全部P1–P6与弱网门槛继续未完成。未部署／推送，无新增限速扩展。


### 2026-11-30：Native角色调度实验入口跑通实际HTTP

上一目标轮为进展（浏览器现有RTC入口接入角色握手）。本轮新增control_session_lanes与lane_peer：每角色最多一个活跃Worker、32条候选邮箱、共享32条回复邮箱；Worker拥有真实Peer，从版本化offer完成answer、ICE路由，实际bootstrap消息驱动activate/bound，再接原raccess.data.v2与签名grant业务绑定。交互／bulk调用原HTTP驱动，media单独注册媒体Peer，媒体角色不提供HTTP。会话撤权／取消传播到角色，Worker收齐业务子任务后显式关闭Peer；控制面续租不等待RTC建连。某角色传输结束不直接结束其他角色，真实Peer关闭失败仍向上报告。已接run_prepared_with_factory，但仅lab-capacity构建且YOODESK_LAB_CARRIER_LANES=1时进入，默认仍旧路径，session_accept不广告新能力。

media_session新增角色所有权入口，校验同一Access/预算对象和固定PC；新模式由媒体Lane决定有效性，不再依赖业务全局carrier代次。旧入口保持原全局carrier判断。tunnel新增角色会话入口，角色取消通过驱动自身退出并收齐HTTP及升级任务；没有新增限速扩展。实际HTTP/媒体路径的角色选路计量仍未接入，现有总配额实现保留，不能声称混合路由已验收。

新增真实Native↔Native实验调度测试：实际SDP/ICE → bootstrap bind/bound消息往返 → 原yamux签名grant bind_result → 实际GET /product/webclient/probe → 动态回环后端 → HTTP200与lane-business-ok正文。角色代次2与原授权代次1独立；显式取消实验驱动、等待任务退出并关闭客户端PC。该测试只有interactive角色，无真实浏览器、文件大流量、视频或丢包。全库124通过、0失败／忽略；Clippy lib/tests严格检查通过。最终日志artifacts/carrier-runtime-library-tests-final.log；此前编译类型推断失败保留在carrier-runtime-library-tests.log。

未完成：三个真实角色同时业务运行、浏览器业务组启动与文件路由、媒体通道互通、角色重连替换（实验调度当前拒绝同角色活跃期间替换）、全SDK协议实现同步、Gateway能力协商、原弱网及完整P1–P6验收。实验入口不可作为产品可用或弱网通过结论。下一步优先接浏览器业务组与Native实际三角色互通，不回到限速扩展。未部署、推送或更新安装服务。


### 2026-11-30：浏览器现有RTC驱动接入角色握手

本轮修改实际connectRTC调用路径：显式carrierLane选项创建角色信令适配器和独立bootstrap channel，在匹配bound之前不创建业务mux／读取grant。业务数据仍走原raccess.data.v2与原HTTP绑定，旧默认路径保留；不能与resume carrier选项混用。关闭时只关闭本角色适配器，不关闭共享信令。bootstrap提前订阅，支持先于业务channel开放收到bound；错角色／旧代次／重复JSON／二进制／断开／取消／超时拒绝。

新增4项测试，其中一项执行现有connectRTC驱动（模拟浏览器PC），验证role SDP路由、错误bound在grant读取前终止、释放Peer及共享订阅。首次模拟channel缺少close方法导致测试失败，补齐模拟API后通过。前端全套npm test：252项，251通过、0失败、1跳过；日志artifacts/carrier-lane-rtc-frontend-tests.log。跳过项不视为验收通过。

未接Native生产多角色调度器，未启用真实业务入口的三连接启动，未完成所有SDK同步；因此仍没有浏览器↔Native角色业务成功、视频／输入／文件并行或弱网改善证据。下一步接Native角色Peer所有权和业务通道分派，以及前端业务路由；用户要求业务优先，不继续扩展限速基础设施。未部署或推送，原全部业务验收仍未完成。


### 用户纠偏：业务连续性优先

用户再次明确「重要是保证业务，而不是限速」。本轮尝试的HTTP/升级桥角色计量扩展已撤回，保留之前信令及RTC验证成果。接下来优先完成真实业务的控制／文件／媒体独立连接接入和弱网组合验证，不能继续用限速基础设施或库测试数量代替业务进展。既有授权与配额约束保留，但不再作为业务接线前新增扩展的理由。原弱网验收未通过，未部署或推送。


### 2026-11-30：角色信令准备接口的真实 RTC 接入验证

上一目标轮仅解释状态，归类为无进展；本轮恢复代码修改。新增两项 scope 测试，验证错误 connection/session/auth generation 在预留前拒绝，失败准备烧掉尝试代次但保留当前媒体和交互角色，取消但仍持有的准备对象继续占用容量，释放后下一代可准备。ICE 底层错误统一为固定错误标签，避免候选内容沿错误链输出。

新增真实 Native↔Native 本机 RTC 测试：原 control-v2 envelope → prepare_offer → 实际 answer peer → attach → answer → candidate 路由 → 实际开放 bootstrap channel → activate → 路径计量。根授权代次为1、连接代次7、角色代次2，验证三者独立；两个 Peer 无论结果如何均显式关闭。本轮全库 `cargo test --locked --offline --features lab-capacity --lib`：123 passed，0 failed，0 ignored。首次测试编译发生借用生命周期错误，改为借用实际 peer 后移入 future，随后专项和全库通过。

此测试没有通过通道收发 bind/bound 的端到端验证，activate 的 bind 来自测试输入；也没有三个同时活动连接、真实浏览器、TURN、弱网或生产调度器证据。生产 control_session、HTTP/media 计量传播和前端三连接启动仍未接入。前轮新增的信令 Rust/JS 实现尚未完成所有协议树/SDK同步，不能广告能力。原600秒10%丢包与全部P1–P6门槛保持未通过；未部署、推送或更新安装服务。


### 2026-11-30: staged per-role route metering, bounded I/O and prepared-peer ownership

Previous goal turn was progress (codec/role-token foundation). This turn adds carrier_meter APIs using the sameAccess viewerRateState/relaybuckets/payload memory; no new signedquota or encoder. Explicitrelay reservations ignore anotherrole's legacydirect exemption, share FIFO/credit, refund partialunusedloans despite unrelatedhandoffs, and do not repeatedlyseedhandoffbursts. Mixedroute mode is one-way for that budget lifetime; legacy never-opted-in behavior remains covered. Fixed a mixed-FIFO wakecase: when a legacypendinghead becomes direct and leaves, the remaining relayhead must be woken. Mode not enabled by any current live call path.

Meters pin a local transport for each role identity; RTC eligibility comes from actual selectedcandidatepair, not wiremetadata, and rechecks before/afteradmission. UnknownRTCroute failsclosed. Role-aware boundedcopy reuses viewer_rate_io::copy_reserved with originalshared memory and actualwritecommits; cancel covers read/write/memory/rate waits. EarlyEOF/shortwrites/refunds retained, blockedwritecancel delivers only committedprefix and returns localmemory. Legacycopyloop now calls the same bounded core; its unlimitedlegacyfastpath preserved.

Added preparedaccept_rtc/accept_relay: route/Access/bind validation precedes atomicpublication; peerpointer cannot be reused across roles OR replacement generations, failed/aliased candidate leaves current role/watermark intact. Sameidentity may reuse its own pinnedmeter. Atmostcurrent+retiringtoken perrole; newreplacement rejects while retiredowner token is alive. Transportalias checks include retiringtokens. This bounds TOKENS, not actualpeerjobs: futurecaller MUST hold tokens through actualclose/join and bound pendingfactorytasks. Guard does not create/close/join peers itself or route business traffic yet.

Finalvalidation: fullNative lab-capacitylibrary118passed/0ignored, all-targetstrictClippyexit0. New real localNative↔NativeRTCpair/noexternalICEservers reached open/nominated hostcandidates; itsdirectmeter grants16384B within100ms under1B/s sharedpolicy while a separate logicalrelay role stayslimited. Foreignpeer substitution/samePeerreuse preservecurrent roles. BothrealfixturePCs explicitlyclosed andtestprocess exited0. This is route-meter API evidence only, NOT browser/product multi-peer signaling, actualTURN/mixedpath traffic or weak-network improvement. FirstfixturecompileE0373 log retained, asyncownership corrected before actual test. No meaningful runtimefailure was erased.

Logs: carrier-meter-bounded-final-library-tests.log / -clippy.log; initial13legacybucket tests, new5routetests, meter/copy/RTCfixtures retained undercarrier-meter-*. Newsource snapshot/summary carrier-meter-source-snapshot / carrier-meter-foundation-summary.json. Sevenprotocol MD status updated identically; schemas/vectors/SDKs unchanged this turn. No plugin/SCTP/Go/fullbinary credential-suite or original600s rerun; current actualdata-plane isolation still absent. No releasebuild/defaultEXE change/deploy/push/installed-service/E:/YooDesk write. FullP1–P6 and original600s10%/5sec,144FPS/64MiB/input/TURN/WSS/permissions/resources remain incomplete.

Next implement versioned role signaling, actual peer/job ownership and meter propagation into HTTP/media/backend forwarding before advertisingcapability. Current control-v2 offer SDP is opaque and candidate usernameFragment exists; a versioned SDP-role/ufrag mapping is a possible additive route but needs explicitcontract/vectors and fullSDK/Native/Gateway validation before implementation. Do not silently add fields to frozen control schema or route candidates ambiguously. Earlier running/status paragraphs are historical snapshots.

### 2026-11-30: staged carrier lane codecs and authoritative role-token lifetime

Previous goal turn was progress: proxy-observed two-way loss/supporting shared-SCTP backlog; all previous handles terminal, no unchanged600s rerun this turn. New UNADVERTISED carrier-lanes.v1 bootstrap contract/schema/40shared vectors (28wire,8channel,4scope), synced byte-identically across sevenprotocol trees; sixSDKs have strict standalone codecs/tests. Binding has exactly protocol/kind/role/generation strings, <=512UTF8bytes, canonicalpositiveu64 generation; nested/unknown/duplicate/escapedduplicate/trailing/comment/oversized rawJSON rejected. Rolesinteractive/bulk/media and exactordered/reliablechannel metadata; wrongexpectedkind/role/generation rejected. Structural schema is intentionally separate from rawduplicate/size checks; vectors record schemaValid separately. Existingcontrol-v2/grant/media/historicalassets untouched, no newcapability/secondPC activated.

Nativecarrier_scope is a compiled but unwired ownership foundation: authoritative observe_lease required, fullAccess tuple+viewerbudgetArc identity checked; locally expectedrole/generation must matchbind, perrolehighwater retained aftercleanup, role replacement cancels only oldsame-role identity; oldDrop cannot remove replacement. Dynamicrevocation/expiry/authorityclose and outerfutureDrop cancel allrole tokens; refreshedlease not staleAccessdeadline is authoritative. Closingthisscope does not close sharedquota. Guard does NOT create peers, enforce pending-handshake limits, perform per-route accounting or close/join actualpeer tasks; those remain required in runtimeintegration. No standalonebackgroundworker.

Validation: Nativefull lab-capacitylibrary106passed, strictalltargetClippyexit0; sixSDKtargeted3each=18passed exercising40sharedvectors each; Gatewaynewcodec tests/race1.921s andtargetedvetpassed; protocol-lockverify0. Sourcehashsynchronization saved carrier-lanes-source-hashes.json (regenerate after finaldoc edits); Native logs carrier-lanes-library-tests.log/carrier-lanes-clippy.log, Gatewayrace carrier-lanes-gateway-race.log, SDK perrepo logs/status underartifacts. No plugin/SCTP/fullbinary credential-suite or realbrowsermulti-peer acceptance claim. Referenced docs/agent START_HERE/RULES and scripts/check_docs.py remain absent in these copies; availableprotocol README/AGENTS were read, missingcheck_docs not treated as passed.

Next wire versioned role signaling/Nativepeer ownership and separate actual-route metering with sharedbuckets BEFORE advertisingcapability; preserve oldpeerfallback and then return tooriginal600s/10%/5sec,144FPS/bidirectional64MiB/input,TURN/WSS/revocation/resource/P1–P6 gates. This turn does not repair runtimeweak-network failures yet. No newreleasebuild/longtest/deployment/push/installed-service/E:/YooDesk writes; no goalcompletion claim. Newpublicmodule files are owncode, no vendorformat/source license changes.

### 2026-11-30: actual proxy drops correlate with repeated recovery; isolation design pending

Latest session68610/runtime062156253990Z terminal runner1/sampler0. Original600s/10%seed7823/STUN/policy1/strict-discard FAILED: firstquery200/samebusiness122.9ms, secondqueryrequest-stage deadline5000.8ms, failureobserved13129.1ms (lastsnapshot8127.4ms). Hostalsofence-timeout: fence5+Nativecontrol5/62bytes read/writtenUTC1796019758264, Hostexit9763305 (+5041ms); no browserfence5 receive retained. Finalbrowsermedia/samebusinesstrue/decoded188/fallback0/decode0/chunk0 is stale delivery-side state, not proof Host remained alive. HostcompletedFences4/decodedACK188/retiredsettlements0/lastRejectionnull. Previousactual3lateACKbranch coverage remains historical, no long-run pass.

Newfixture-only udp_recovery_trace: permax16trace lifetimes/process,128nonempty100msmonotonicbuckets, eachdirectionatmost8exactlength entries plus explicitoverflowcounts. Recordsreceived/rejected/random/forced/queuedrop/sendcall/sendcallbackOk/Err/syncthrow; no bytes/address/identity/error text. Originalforwarded counter remains send-call admission, NOT send completion; error event/rethrow semantics retained. Disabled trace has no history/clocks. Source fingerprints udpProxy/udpRecoveryTrace verified equal runtimebuildmanifest; before-run source snapshot under udp-proxy-recovery-source-snapshot. TenJS regressions passed, including real1225-byte 100%drop→0%forward and reversebyte-exact delivery, bursttimecoverage/sizeoverflow/privacy and priorcontrol5s tests; JS/Python syntax passed. SameNative dafb9e71/Desk54f443/Host6e073/Gateway6ed28 reused, no Rust/SDK rebuild or product transport change.

Proxy103buckets/7404events/noevictions cover9749530–9765784. SCTPSACK747 frozen/inflight888bytes3chunks/cwnd1188, pending0→63; T3prebackoffRTO200/400/800/1600/3200 at9757554/7958/8762/9760375/3583, everyretry3chunks/1packet. Matching989-byte toBrowser datagrams: randomdropat7553 and8762; sendcallbackOkat7957,9760375,9763582–3583. At latterwindows reverse65/77/77-byte datagrams were randomlydropped. NativeUDPsends all accepted without multi-secondcall waits. This is direct evidence of actual two-way proxy loss at recovery times, supporting loss/backoff+sharedcongestion blocking; sizes/times do NOT prove encrypted SCTPpacketidentity or that reverse77bytes is SACK. No exactwirepayload parsing or claim of algorithm defect/fix.

Sanitized fullreport/buildmanifest/Host/Native/SCTP/UDP: udp-proxy-recovery-strict-loss10-600s-summary.json. Derivedwindows/limits: udp-proxy-recovery-correlation.json. Resource summary FAILED insufficient warmup observations, originalthreshold retained; summarizer failure is now archived even with no summaryJSON. Rawfinalrunnerfalse/processCount0 at51967.3ms proves observed cleanup only. Allhandles terminal; workspaceNativeb79f253d preserved. No deployment/push/installed-service or E:/YooDesk writes.

Code review confirms business and allmedia DataChannels use onePeerConnection, and media_session::Peer::matches ties authorization/rate identity/currentcarrier generation together. A simple businesscarrier switch invalidates media, so deleting itscurrent check is not an isolation fix. Concrete pending implementation constraints in docs/video-control-congestion-isolation.md: separate congestion state with versioned negotiation, independentrole ownership/actualroute metering, samelease/revocation/sharedbudget, sharedencoding/QoS, and originalfile/input/resource gates. Document only; no new capability/schema/secondPC implemented or enabled. Next implement versioned isolation contract/vectors and staged runtime, not blindRTO tuning or rerun-until-pass. FullP1–P6 and originalweak-network acceptance remain incomplete; dated running paragraphs below are historical.

### 2026-11-30: retained evidence covers stalled SCTP and completed UDP sends

Latest session23792/runtime061028387391Z terminal runner1/sampler0. Original600s/10%seed7823/STUN/policy1/strict-discard FAILED at44observations/final236880.9ms. All44queries200/samebusiness, max3433.8ms; finaldecoded4441/epoch35/mediafalse/fallback1/decode0/chunk0/gaps3/samebusinesstrue/sessionCreations1. HostlateACKsettlements0 this run; previous actual3 remains valid historical branch coverage, not long-run acceptance. No product latency repair or deadline change.

Fence35 writtenUTC1796019290598; Native genericcontrol35/64bytes/opcode129 read/written sameUTCms. Hostfence-timeout9295623 (+5025ms), browserreceive9296475 (+5877ms,852ms afterHostexit); reset/ACKwithin0.1ms/localbuffers0. SCTPlive budget2048 was exhausted, but actual64retainedtail rows were emitted: UTC9290852–9301753, totalhistory2487/evicted2423. Tail starts254ms after fencewrite, so not complete earliest interval. At9290852/1661/3263/6471 T3 prebackoffRTO400/800/1600/3200, sameSACK11451/oneoutstanding1160bytes/cwnd1188, pending11→22; everyobservedT3 generated1chunk/1packet. ACKprogress and callbackresume at9296472/6475 after the last retry. Browser channel deliveries frozen while timer/stats and small RTC packets progressed; not whole browser suspension. These counters do not identify the outstanding chunk as a particular business/media message.

UDPv2 actual128buckets span9281147–9301862, covering the entire fence/callback window despite postfailurecatchup. Overlappingbuckets contain30sendcalls, error/cancel/short0, allrequestedbytesaccepted,maxsend66us. Bins aligned with repeatedT3 contain successful UDP calls, e.g9291661 exactly1call/1225bytes/66us; no exact SCTP→UDP packet identity is available. Fullretained~20s maximum3558us. This excludes multi-second waits inside observed userspace send calls; does not prove NIC departure, proxy forwarding or browser receipt. Next inspect fixed-peer UDP proxy's actual random-drop/forward outcomes around retry timestamps, retaining fixed time-bucket budgets and no payload/address logging. Do not increase5secdeadline or tune globalRTO without evidence.

Sanitized report/buildmanifest/Host/Native/SCTP/UDP/hashes: artifacts/recent-recovery-timed-strict-loss10-600s-summary.json. Derivedtimealignmentwithlimits: recent-recovery-timed-fence-correlation.json. Executedfixturepreimages retained. Resource summary0,28samples/24warm,runnerExitedtrue/remainingObservedProcesses0/cleanuptrue; only sampledfixturecleanup, not leak/stability/platform proof. Allrunner/sampler/build/test handles terminal; no process to poll. FinalNative dafb9e71/Desk54f443/Host6e073/Gateway6ed28, workspaceNativeb79f253d restored. SCTP196pass/1existingignored+1doc, WebRTCstandalone50pass, integratedNative99/strictClippy/build0. No deployment/push/installed-service or E:/YooDesk writes. FullP1–P6/tails/equalquality-cost/workers-platforms/HEVC/LTR/multiscreen/resources remain incomplete. Older running headings below are historical snapshots.

### 2026-11-30: UDP time buckets replace burst-sensitive per-call history (running)

Session80310/runtime060238877473Z ended runner1/sampler0, original600s target FAILED at10samples/final53768.1ms. Tenqueries200/samebusiness/max4118.5ms; finaldecoded1045/mediafalse/fallback1/decode0/chunk0/gaps2. Hostfence9+Nativecontrol9 began/read/writtenUTC1796018638928; Hostfence-timeout8643964 (+5036ms), browserreceived8644080 (+5152ms,116ms after Hostexit), reset/ACKwithin~0.4ms. HostretiredACKsettlements0/lastRejectionnull/completedFences8. Live409SCTPrecovery rows+actual64retainedDrop rows prove tail emission; T3at8639239/8640855 generated retry packets, RTO800→1600→3200 and SACK2240→2241→2242. NextT3at8644070 generated more packets and deliveryresumed at8644080. No claim of specific packet loss or repair.

Actual128UDPDrop rows were present but span8647469–8649123, all AFTER failed fence/recovery; 5074calls evicted4946. Per-call ring was overwritten by catch-up burst, so it does NOT prove UDPsend status during fence9. Sanitized report/Host/Nativehistories/sourcehashes/resource summary in recent-recovery-strict-loss10-600s-summary.json,resourceSummary0. Originala8b830binary/source snapshot retained. The next837237bucket build passed but had deprecated-atomic warnings, was NOT runtime-tested; replaced deprecated fetch_update with Rust1.99 try_update before final candidate.

UDPv2 now aggregates completions into128nonempty100ms monotonic time buckets/max32driverlifetimes; at most4096UDProws/process, same bounded storage count. Preserves firststart/lastendUTC, maxsendus, summedbytes/datagrams/calls/error/cancellation/shortsend and modemask; separate historyEvents(calls)/historyBuckets/historyEvicted(buckets). Sparse periods need no empty buckets, bursts cannot evict prior time buckets. Tests include500000calls over5000buckets and mixed success/error/short/cancel accounting. No send/retry/pacing/reliability/deadline change.

FinalNative dafb9e7159767958c4b9f4a03a2943d297c1a9b35107a6524aeeba9fcc830ba3 built; Native99library/strictalltargetClippy/release0 with no new warnings, SCTP196pass/1existingignored+1doc, WebRTCstandalone50pass. Source snapshots/statusrecent-recovery-timed-*,originalworkspaceb79f253drestored. Sameoriginal600s/10%7823/policy1/STUN/strictdiscard with54f443Desk/6e073Host/6ed28Gateway now running session23792, recent-recovery-timed-strict-loss10-600s*. Poll this handle; no runtime acceptance claim. All previous handles terminal. Protocol-only originalgate preserved, no externalpixels/input/window operation or deploy/push/installed-service changes. P1–P6/tails remain incomplete.

### 2026-11-30: fixed-budget recent recovery and UDP syscall candidate (running)

Previous goal turn was progress: actual late-ACK branch3 and forward-fence5784ms captured, not acceptance. No live process remained at this turn's initial process audit. Replaced first-only SCTP diagnostics with2048live plus last64records for each max32 admitted association lifetimes, total4096event rows/process and2048resident snapshots. Tail on ownerDrop is marked retainedTail with historyEvents/historyEvicted; original event UTC retained, duplicates of live rows are possible, slots not recycled. Disabled path does not allocate/scan. New UDP send guard retains128outcomes/max32drivers (separate4096event-row budget), start/end UTC/us/bytes/acceptedbytes/datagrams/mode and0Ok/1Err/2cancelled; shortOk retains actual bytes. No address/identity/payload/error text. Actual sockets only; TCP/mDNS/relay queue admission excluded. Abrupt process kill can lose both tails, successful syscall is not peer arrival or per-SCTP-packet attribution. No reliability/RTO/pacing/FIFO/protocol/timeout change.

SCTP full release196passed/1existing ignored plus1doc-test; enabled repeated-T3 endpoint passed and actualDrop emitted retainedTail rows. WebRTC standalone library50passed (first--locked attempt found missing standalone lock; offline generation succeeded; generated standalone lock archived under artifacts, rootlock unchanged). Standalone WebRTC uses its own resolved rtc dependencies, not proof of integrated production core; Native lab-capacity99library/strictall-targetsClippy/releasebuild0 cover integrated build. No full binary credential-suite claim. Independent connector-recent-recovery-lab.exe SHA256a8b8303cd621c909d2cf5e5406f44dea3de90329ad1653571d95390d872bfe6e; actual prebuildb79f253d EXE restored with matchingSHA. New module/driver/rootlock source snapshots+hashes in recent-recovery-source-snapshot and recent-recovery-native-status.json. Historical9a350candidate/evidence retained.

Original600s/10%seed7823/STUN/policy1/strict-discard, original5sec fence/control deadlines, same54f443Desk/6e073Host/6ed28Gateway started with newa8b830Native; session80310 live, artifacts/recent-recovery-strict-loss10-600s*. Poll this handle, do not restart on observation timeout. Pre-run read-only center metadataShell_SystemDialog; no pixel/input/external-window operation, protocol-only/noninteractive scope and original startup gate preserved. Not physical ownership/visible presentation/input acceptance. No deployment/push/installed-service or E:/YooDesk writes; fullP1–P6 and weak-network latency remain incomplete.

### 2026-11-30: late-ACK branch observed; strict-loss still fails on forward fence delivery

Latest session92188/runtime054549948963Z terminal runner1/sampler0. Original600s/10%seed7823/STUN/policy1/strict-discard ran84observations, final449590.8ms; FAILED original media continuity assertion. All84queries returned200/same-business/oktrue, max4500.4ms, including last0.9ms; no request/body failure observed in this run. Final mediafalse/fallback1/samebusinesstrue/sessionCreations1/decoded8175/epoch66/decode0/chunk0/gaps10. This is not a600second pass or a transport repair.

Actual late-ACK candidate branch now covered: Host hostRetiredAckSettlements3, decodedAcks7614/retiredAcks460/discard589/completedFences64/pending18/lastRejectionnull/proofEvictions0. This supports actual branch compatibility in this failed run, not full candidate acceptance. Fence65 began/wrote atUnix1796018025320; Native generictextcontrol65/64bytes/opcode129 read AND written at the same millisecond. Host fence-timeout at8030357 (+5037ms); browser received fence65 at8031104 (+5784ms from write,747ms after Host exit), synchronous decoder-reset/ACK enqueue/chain completion at that same recorded ms, local buffers0 at receive/afterchain. Thus this sample again localizes multi-second forward delay after Native write and before browser callback, not local Host/Native write or browser reset processing. Browser callback is not NIC-arrival time.

Important diagnostic limit: global SCTP recovery log reached4096 cap atUnix1796017965158, ~60s before fence65 write. Earlier recorded T3 batches generated packets, but NO terminal SCTP evidence exists for this fence; do not apply an earlier retry batch to the final failure. Next replace first-only logging with bounded recent-tail retention under a fixed memory/output budget, then correlate SCTP generation and actual UDP sending rather than increasing deadlines or repeating unchanged runs. Reported UDP write errors0 does not prove all sends/arrival.

Sanitized full report/build manifest/Host history/Native genericcontrol history/recovery tail/hashes: artifacts/sctp-retry-control-stage-strict-loss10-600s-summary.json. Executed media_smoke preimage and query-helper SHA retained; builds fingerprint helper. Resource summary0:48samples/44warm,runnerExitedtrue/remainingObservedProcesses0/cleanuptrue. This is sampled fixture cleanup, not leak/platform/stability acceptance. All runner/sampler/build/test handles terminal, no test process to poll. Native9a350/Desk54f443/Host6e073/Gateway6ed28; workspace Native restored to actual prebuildb79f253d. No deployment/push/installed-service or E:/YooDesk changes. Original P1–P6, weak-network tails, equal-quality/cost, actual worker/platform/HEVC/LTR/multiscreen/resources remain incomplete. The dated sections below are historical snapshots.

### 2026-11-30: localize failed fence to recovery backlog; retry-generation diagnostic

Session16584/runtime054205884461Z ended runner1/sampler0, actual-loss phase not accepted:12samples, last61910.1ms,12attempted queries but only11completed200/same-business rows (max2776.3ms). Final media stilltrue/samebusinesstrue/sessionCreations1/decoded1343/epoch9/fallback0/decode0/chunk0/gap1. Host end=receive at7428730 during teardown, NOT fence-timeout; completedFences8/hostRetiredAckSettlements0/lastRejectionnull. Original failure remains unclassified because rejected page.evaluate did not persist request metadata; timing suggests query deadline but is not direct proof. Native541 recovery rows; all observed final T3 expiries have actual generated retry packets, including at7423111/3515/4334/5939; latestRTO3200, pending50, lastSACK2822. This excludes absent packet generation for these observed retries, not UDP-send failure or actual downstream loss. Sanitized report/builds/host trace/recovery tail+SHA archived sctp-retry-batch-strict-loss10-600s-summary.json; executed fixture preimage retained sctp-retry-batch-executed-media_smoke.mjs. Resource summary0,11samples/7warm,runnerExitedtrue/remaining0/cleanuptrue; not a leak/stability verdict.

Fixture follow-up queryFixedLossControl now records fixed request/body stage, aborted deadline vs request/body failure, elapsed time, or existing HTTPstatus/same-business result. Five-second signal and success gates retained; failed queries still fail acceptance, no arbitrary exception/URL/payload persisted.4tests plus JS/Python syntax passed; start.py fingerprints helper. Original failure artifacts/preimage preserved. New same600s/10%seed7823/strict-discard probe with same9a350 Native now live session92188, sctp-retry-control-stage-strict-loss10-600s*. Poll this exact handle; no success claim. This instrumentation change is to classify the rejected query and distinguish it from fence timeout, not a product latency repair.

Follow-up Native diagnostic built: library99passed, strict all-targets Clippy0, release connector-http/lab-capacity build0. Independent media-p3/connector-sctp-retry-lab.exe SHA2569a35016120bd772dfa424119967147543572d98c1ff53851e4451ed404a031c8. Actual prebuild workspace default EXE was b79f253d3a092968c94c40acc549e1c0cf4b78fa4fa852e791a5b33dc37288f6 (do not assume historicala1d3); backup/restoration SHA matches. First helper launch could not resolve cargo through child PATH, no build step ran and EXE restored; corrected explicit toolchain cargo path. Logs/status retained, no full binary credential-suite claim. Original600s/10%seed7823/STUN/policy1/strict-discard run with unchanged54f443 Desk/6e073 Host/6ed28 Gateway and new9a350 Native now live session16584; run-sctp-retry-batch.py and sctp-retry-batch-strict-loss10-600s* artifacts. Poll same handle, do not restart on observation timeout. Read-only pre-run center metadataCASCADIA_HOSTING_WINDOW_CLASS; no external pixel/window operation. Protocol-only run does not establish physical input/visible presentation. No deadline/policy change or runtime success claim.

Continued runtime052617 offline correlation, without rerunning until success. Actual global-connector.log contains927 recovery records (edge-connector.log has none). Last SACK count6762 and fastRetransmits679 remain unchanged across T3 events at UTC1796016540781/1183/1996/3598/6812, RTO200/400/800/1600/3200ms before backoff. Inflight511bytes/4chunks stays constant; oldest753→6784ms, pending0→234. Fence27 begins/writes at6543876 inside this interval, exits6548918. This supports shared reliable recovery backlog, but timeout rows alone do not prove retransmission packet generation or repeated actual UDP loss.

Browser stats samples continue with ~1s timer cadence, ~0.1–0.3ms stats queries. At6546528→6547542, business received messages609→612 and RTC packets11238→11246 while cap2155/critical2632/normal544 remain unchanged; whole browser suspension or complete RTC receive silence is not supported by these samples. No fence27 receive event was retained; no exact frame/packet attribution or root-cause repair claim.

Connector rtc-sctp now emits opt-in t3-retry after bundling with numeric retryChunks/retryPackets, including empty batches, under the existing shared4096 cap. Counts mean packet generation only, not UDP send/arrival. No payload/identity, reliability, timer, FIFO or five-second deadline changes. Enabled repeated-loss endpoint regression passed and produced four1chunk/1packet retry batches; complete release SCTP193passed/1existing ignored plus1doc-test passed. Logs desk/artifacts/sctp-retry-batch-{tests,all-tests}.log. Source-only diagnostic not yet built into a new Native candidate or runtime accepted. Next build isolated Native candidate and correlate these rows in original strict-loss run to distinguish absent packet generation from downstream delivery loss; do not relax deadlines. Late-ACK candidate still lacks actual branch acceptance. No deployment/push/installed-service changes; full P1–P6 incomplete.

### Host late-ACK repair candidate built; real-loss acceptance running

最终结果：session19108/runtime052617884070Z 已结束，runner1/sampler0。原600秒目标仅完成24次观测，末次132497.7ms，未通过。Host fence27 于1796016543876开始并写出，1796016548918因 fence-timeout 退出（5042ms）；浏览器保留记录仅到fence26，不能虚构fence27接收时间。decodedAcks1633/retiredAcks172/discard150/completedFences26/pending18，lastRejection null、无SDK拒绝，但 hostRetiredAckSettlements=0，因此本轮没有实际触发修复分支，不能声称已运行验收通过。资源汇总exit0，末次runnerfalse/processCount0。脱敏report/build manifest及SHA保存于host-retired-proof-strict-loss10-600s-summary.json；失败原始证据保留。下一步是定位可靠传递延迟，并补实际迟到ACK分支验证，不重复跑至碰巧通过或提高期限。

用户明确回复可以复查，继续原任务。实际 runtime050527 捕获 SDK 的 evicted-reset-retired 拒绝：SDK retired proof 已淘汰，但 Host 仍有精确的已下发/已 fetched 账本记录。新增 decoded_v2_with_ownership：先检查 Host 精确账本，再执行原 SDK ACK；仅在 SDK 拒绝且 ownership 查询成功返回 false 时按 retired ACK 消耗这一条 Host 证明。不新增 decoded/QoS/窗口信用，不放开新 bootstrap；未知、重放、仍 owned 或查询失败仍拒绝。SDK 严格 ACK、ABI、协议和五秒 fence deadline 均未改变。

真实回归先红后绿，18 项媒体账本测试通过；最终插件209 passed/10 ignored，无 SDK 192 passed/0 ignored，release build exit0。独立候选 artifacts/media-p3/host-retired-proof-desk.dll SHA256 54f44358ffadd42c1e09145015a271b70ba2c053cca81cc77f96f6039ace6a4f。构建状态、红绿测试和源码 preimage 均保留。这是代码修复候选，尚非运行验收通过。

已启动 session19108，host-retired-proof-strict-loss10-600s*：使用该 DLL、Native4fa、Host6e073、Gateway6ed28，原10%/600秒/STUN/policy1/strict discard及资源采样不变。轮询同一句柄，不重复启动。保留物理窗口归属门禁；本协议 smoke 不证明可见呈现或输入验收。独立的 SCTP 可靠传递长尾及五秒 fence 超时仍待解决，不通过提高超时掩盖。

先前 runtime045635 与050527 的 report/build manifest 已递归去除 sessionId/businessSessionId/business_session_id/endpoints 后归档为对应 *-summary.json；两个资源汇总均 exit0，原始失败证据保留。资源统计通过不代表十分钟业务稳定性通过。完整 P1–P6 仍未完成，无部署、推送、安装服务变更或 E:/YooDesk 写入。

### Resumed real traces: forward reliable delivery exceeds fence deadline

User-ready run90675/runtime044220767390Z ended runner1/sampler0 after57observations/~298.54sec of configured600sec loss, not ten-minute acceptance. Samebusiness/sessionCreations1/decode0/chunk0, maxcontrol2375.9ms, normal gaps10. Host fence44 begun/written UTC1796014065141 (0ms local write), exits fence-timeout1796014070159 (+5018ms). Browser JS receive callback1796014070608 (+5467ms from write,449ms after Host exit); decoder reset accepted and ACK enqueued in~0.1ms, local buffers0 before receive and after chain completion. This excludes a long Host write or decoder-reset/app-enqueue wait in this sample; callback time is NOT NIC arrival. Native HostToClient EOF at4070162,3ms after Host exit. Actual4852 randomUDP drops/queue0; final received includes startup, so no exact loss-window ratio. Resource summarizer0/cleanuptrue/no observed remnants. Sanitized full report/traces/hash: reset-fence-stage-ready-strict-loss10-600s-summary.json.

Added Native generic WS control read/write timing only, no business JSON parsing/content or reliability/budget/timer change. Trace retains last64 numeric opcode/bytes/control ordinal/stage/time rows per max32 bridges, Drop also preserves outer-cancel history. Lab-capacity library99passed, all-targets strictClippy0/build0. Independent connector-control-forward-lab.exe SHA4fa722c2c5b7f1932504f2e648762c8a20c48d9ee6df19eb6860e4767fd42e2f; defaulttarget restored/verifieda1d3. No full binary-suite claim, historical4 secure-store Error8 failures remain. Current Host adcc unchanged.

Paired run14782/runtime045635940860Z then failed actual loss at12samples/~61.21sec, not startup. Host fence8 begun/written1796014682134; Native generictextcontrol8 (63bytes/opcode129) read AND written same Unixms2134. Host exits fence-timeout4687157 (+5023ms); browser receives fence4687825 (+5691ms), resets/ACK-enqueues within0.2ms with local buffered0. Native EOF followsHost6ms, criticaleventlater. Thus this sample excludes Native control-read loop and write_metered wait as multi-second source; remaining segment is after Native writes, including reliable carrier/yamux/RTC/browser scheduling. No SDK ACK refusal. All12controlqueries200/samebusiness,max2685.2ms,normalgap1,originalbusiness preserved/mediafallback1. Its complete sanitized/resource evidence archive still to finalize. No semantic fix or timeout increase.

Added fixture reliable_delivery_trace.mjs: every1s gets only fixed numeric RTC transport/selected-pair/data-channel counters and timer/query intervals; fixed roles include mainbusiness and media channels, no payload reads/labels/IDs/addresses/error text. Max16peers/16channels/192latest samples, failure counts only, timers stop atpeerclose. Two privacy/bounds/forwarding/timer tests plus existing4channel/fence tests =6passed. No product source/binary change for this browser helper. Also persist UDP start counters for future failure-window deltas. Current long protocol diagnostic81938 live (reliable-delivery-sctp-strict-loss10-600s*) with same4fa/adcc and existing bounded4096 SCTP_RECOVERY_DIAGNOSTICS=1, original600s/10%7823/strict discard and process sampler. Pre-run center metadata Shell_SystemDialog; this is protocol-only/noninteractive/no external-pixel sampling, not physical ownership acceptance. Preserve startup gate and all original checks. Prior runners terminal; poll81938, do not restart. Full P1–P6 goal incomplete, no deployment/push/installed-service changes or E:/YooDesk writes.

### User explicitly ready: paired-stage strict-loss recheck resumed (live)

User replied 可以复查. Read-only desktop-center metadata now CASCADIA_HOSTING_WINDOW_CLASS rather than Windows.UI.Core.CoreWindow; no pixels/window actions. User authorized continuation; blocker audit resets for this resumed work. Revalidated actual adcc/153124/6e073/6ed28 hashes and runner syntax. No source or binary edits. Launched same original policy1/v2/AV1/STUN/30FPS-request/nominal20Hz/600000ms/10%seed7823/--require-reference-discard with bounded periodic control/state, Host last64/browser last128 fence stages, existing5sec fence deadline, and owned process sampler10sec/max900sec. Session90675 live; reset-fence-stage-ready-strict-loss10-600s* logs/status/resource files. All prior handles terminal. Poll same handle; do not call startup or long stability passed before result. No deployment/push/installed-service changes or E:/YooDesk writes, full goal incomplete.

### Current execution status: blocked after third consecutive readiness audit

Third consecutive goal turn in the current recurrence again confirms desktop-center owner Windows.UI.Core.CoreWindow by read-only class metadata. No pixels, input, activation or external window action; no runner restarted. The preceding follow-up made no new acceptance progress and had no live job to wait on. All earlier runner/sampler/build/test handles terminal, current adcc diagnostic candidate retained; relevant independent plugin206/no-SDK189/browser4 checks already passed. Exact paired-fence runtime localization, representative desktop stability/quality/codec/resource and remaining platform gates cannot be established by repeating unchanged synthetic checks. A usable authorized desktop (and appropriate worker/platform environments for those remaining gates) is required. Marking goal blocked, not complete or user-paused; full original P1–P6 scope preserved. On user readiness/resume, start a fresh blocker audit, verify own-window ownership and continue original pending diagnostic scenario with existing five-second deadline. Pending readiness question not repeated. All changes/evidence preserved, no deployment/push/installed-service changes or E:/YooDesk writes.

### Current readiness blocker audit, second consecutive goal turn

Read-only center-window metadata revalidated Windows.UI.Core.CoreWindow again (ownerexiststrue); no pixels, input, activation or window changes. Previous goal turn was progress (normal-loss fence-timeout evidence plus diagnostic regression/build), but this follow-up has no new runtime acceptance and is not a verified live-job wait. No runner restarted. All prior runner/sampler/build/test handles had returned terminal; candidateadcc build and no-SDK Cargo0 remain current. Relevant independent compilation/unit/schema checks are already complete. Remaining exact fence-stage/ACK runtime localization and representative desktop quality/stability/resource/codec gates require a usable owned fixture; actual SYSTEM worker and other-platform matrix require appropriate authorized environments. Do not substitute repeated unchanged synthetic tests or raise deadlines to bypass the blocker. Same recurrence now confirmed for two consecutive goal turns after intervening successful desktop runs; keep goal active, not complete/paused/blocked yet. Prior readiness question remains pending, do not re-ask. Full original scope and all evidence retained; no deployment/push/service changes or E:/YooDesk writes.

### 2026-11-30 strict long-loss attempt fails on reset-fence deadline

Newest paired-stage runner78641/runtime040858106795Z ended runner1/sampler0 before random loss at startup-settling: only1decoded/required1/ACK1, no rejection or fence event. Pressure progress600/700ticks and matching paints/visible/not minimized; this does not prove scan-out capture or absence of occlusion. Host receive exit elapsed12001ms is failed-fixture teardown, not the prior fence-timeout cause. New paired fence diagnostics therefore NOT yet runtime-accepted. After failure, read-only desktop-center metadata again reports Windows.UI.Core.CoreWindow; no pixels/input/external-window changes. Physical continuation currently depends on desktop readiness; earlier readiness question still pending, not repeated. This is the first verified recurrence after intervening successful physical/file samples, not grounds to mark goal blocked yet.

Final source compatibility: plugin206passed/10ignored/releasebuild0, combined browser channel+fence diagnostics4passed/0failed, no-SDK189passed/0ignored/Cargo0. No SDK source or ABI change. Currenttarget/archiveadcc62079702f0fe80a38faf9498897a0f46a72600d2bf40976c7607cbdd8d5c; oldce3fe archives preserved. The latest process collector ends runnerfalse/processCount0 at52.05sec. Statistical resource summarizer FAILED insufficient observations after warmup; original thresholds retained, so only raw final cleanup is observed, no statistical resource acceptance. Failure/log preserved. Summary reset-fence-stage-strict-loss10-600s-summary.json; prior genuine fence-timeout sample sdk-ack-rejection-strict-discard-loss10-600s-summary.json. All runner/sampler/test/build handles terminal. Goal active/full scope incomplete, no deployment/push/installed-service change or E:/YooDesk writes.

Session82651/runtime040020797074Z runnerexit1/samplerexit0; configured600000ms but failed after8observations/~43.19sec loss, NOT a ten-minute pass. All8control requests200/samebusiness, max4063.2ms. First7snapshots dedicatedmedia/no fallback/gap0; last mediafalse/fallback1/gap1stalled, originalbusiness/sessionCreations1/decode0/chunk0. No forged receipt/binding or intentional fault reached. Thus this sample's stalled gap is in normal-loss execution, not the known deliberate-fault tail.

Host exits at Unix1796011294842/elapsed40305ms, end=fence-timeout/phase=refresh; Native HostToClientOk follows1ms later, critical-event438ms later. Host completedfences5/epoch7/pending18,discarded46/retiredAcks22/Hostproofevictions0/rejectionnull; no SDK ACK refusal. This locates a distinct initiating reset-fence timeout; do not conflate it with031642 ack-sdk. Exact delay stage unknown. Lossstarted~1796011257113, so Host exit~37.73sec into loss; next sample detects fallback~43.18sec. Finalresource sample runnerfalse/processCount0; summarizerexit0/cleanuptrue, not long-term business resource acceptance. Executed runner source matches reset-fence-stage-before/media_smoke.mjs hash. Failure lacked persisted UDP drop counters; limitation saved, no invented actual-loss count.

Added future failure-path UDP counters/profile snapshot before restoring loss, while preserving restore in finally. Added diagnostic-only Host last64 reset-fence stages (begun/write outcome/exact ACK received/SDK refresh), timestamp/elapsed/fence integer only; existing5sec fence deadline and10sec write limit unchanged. Browser fixture reset_fence_trace.mjs keeps last128 fixed metadata rows for receive/decoder consent/send enqueue/send-chain resolution plus numeric queue sizes; no payloads/URLs/IDs/errors. Original method calls, arguments/returns and send ordering preserved,2new tests pass; existing channel trace2also pass. Plugin206passed/10ignored and releasebuild0, SDK unchanged/no new SDK-suite claim. Archive artifacts/media-p3/reset-fence-stage-desk.dll SHAadcc62079702f0fe80a38faf9498897a0f46a72600d2bf40976c7607cbdd8d5c; current target this diagnostic, oldce3fe preserved. Not a semantic fix.

Same configured600s/10%seed7823 strict-discard scenario with newpaired stages and process sampler running session78641, reset-fence-stage-strict-loss10-600s*. Poll same handle; earlier82651 terminal. Source/preimages/tests/build and failing sample snapshots pending final archive update. Full goal active/incomplete, no deployment/push/installed-service changes or E:/YooDesk writes.

Previous goal turn made progress (configured full64MiB/5% passed, finalgap1 chronology limitation retained). Revalidated existing strict-discard long-loss contract: duration10000..600000ms; existing invitation request duration+180sec and runner duration+170sec remain unchanged, no renew/auth expiry bypass. Found fixed-STUN loss fixture previously checked control only once about3sec into loss. Added at most120 fixed-state snapshots and control replies at intervalmax(1sec,duration/120), with original AbortSignal5000ms and explicit elapsed<=5000/status200/samebusiness/media/no fallback/decode/chunk checks. First3sec query retained; remaining original duration/recovery/discard/settlement gates retained. Partial observations stay in report on failure. This changes diagnostic control workload and must not be called a pure comparison to the old one-query fixture. Preimage artifacts/media-smoke-before-bounded-fixed-loss-observation.mjs, node syntax check passed; production binaries unchanged.

Started strict policy1/v2/AV1/STUN30FPS-request/nominal20Hz/10%seed7823/600000ms with existingce3fe/153124/6e073/6ed28 and --require-reference-discard. Session82651 live; wrapper owns runner plus read-only process-tree sampler at10sec interval/max900sec, logs sdk-ack-rejection-strict-discard-loss10-600s*. Sampler tracks actual creation times/owned descendants and persists only numeric resources/process names, not command lines/credentials/window contents. Its exit/last sample must be verified, not assumed. No file/input workload this scenario, no substitute for already-passed original physical/file gates or full scope. Poll same handle, avoid new shell launches during workload, no concurrent runner. Goal active/incomplete; no deployment/push/installed-service changes or E:/YooDesk writes.

### 2026-11-30 configured-policy full-file SDK diagnostic passes; ACK cause still pending

Session6460/runtime034800474099Z ended0/reportpassedtrue. Same explicitce3fe/153124/6e073/6ed28,policy1/v2/AV1/STUN/30FPS-request/nominal20Hz pressure, per-direction1MiB/s/512KiB/64MiB/5%seed17 throughout transfer/readback. Both64MiB complete readbacks byte-exact, original business/media retained during file probe,321controls/max2207.9ms,concurrent171441.3ms,seed76840.1ms/upload171392.1ms/download147636.4ms. Observed74619991bytes below180140331bound;media7511127bytes/decoded2138->4796. Actual UDP received512006/drop25571 (toBrowser12604/toNative12967 random drops),queue drops0. Cleanup2/0/scratch0. Pressure progress68rows,100->6800frames and matching paint counts,visibletrue/minimizedfalse; not physical FPS acceptance.

Host disposable2653/required5903/decodedAcks7139/discarded693/retiredAcks679/fences55/epoch56/Hostproofevictions0, no SDK ACK rejection row. Browser generatedBefore693 equals accepted genuine settlements. After full file checks existing forged max-ID receipt triggers expected ledger not-pending rejection, Host end=discard/phase=discard at Unix1796010908743/elapsed395005ms; Native HostToClientOk follows1ms later, critical-event another1ms later. Browser14trace rows/no drops, final deliberate fallback preserves samebusiness/sessionCreations1/no decode/chunk errors/control200. No unexpected ACK/media exit captured; earlier031642 ack-sdk and old unexpected file failures remain unresolved, not repaired or erased.

Important evidence limit: final fallback snapshot has cumulative gaps1/lastGapstalled. The pre-intentional-failure snapshot was computed but not persisted, so this run cannot localize that gap to normal traffic versus the known forged-receipt path. Do not claim zero stalls. Added fixture-only report.beforeIntentionalFailure with snapshot+numeric observedUtcMs for future runs, no protocol/timing/gate change; node syntax check passed. Original executed media_smoke source preserved as artifacts/sdk-ack-rejection-files64-loss5-media_smoke-before.mjs; do not bind new field to old run. No product source/build/test-count change this turn.

Sanitized report/component/source hashes/paired diagnostics/full motion progress: artifacts/sdk-ack-rejection-files64-loss5-summary.json. Source/preimage/log/evidence snapshot artifacts/sdk-ack-rejection-files64-loss5-snapshot/manifest.json. All runner handles terminal. Full originalP1–P6, long tails, matched quality/cost, actual workers/platforms/HEVC/LTR/multiscreen/resources remain active/incomplete. No deployment/push/installed-service changes or E:/YooDesk writes. Next use persisted pre-fault state to classify normal gaps and seek actual SDK ACK refusal in required stability scenario; avoid treating another pass as repair.

Previous goal turn made progress: original default physical144FPS/input-files combination033821 passed, with explicit limitations and all earlier failures retained. Revalidated current component hashes ce3fe1331d4f1af84e6e1f239df986868005671e6be47b8f34587ce241ff8614 Desk,153124b4 Native,6e073 Host,6ed28 Gateway. No source edits or rebuild this turn.

Started original policy1/v2/AV1/STUN/30FPS-request/nonactivating20Hz/per-direction1MiB/s/512KiB/full64MiB/5%seed17 throughout files+readback. Existing pressure fixture now has own-window display wake, temporary awake request and bounded frame/paint progress. Session6460 live; sdk-ack-rejection-files64-loss5.log. All old runners terminal. Target remains exact initiating Host/SDK ACK classification or other exit, not a repeat-until-pass fix claim. Avoided additional shell launches while measured workload runs; only poll same handle and keep updates. Original budgets/deadlines/control5s gate/readbacks/continuity unchanged. New default physical success does not prove configured-policy persistence or resolve031642 ack-sdk. Full P1–P6/quality-cost/workers-platforms/HEVC/LTR/multiscreen/resources/tails remain active/incomplete. No deployment/push/installed-service changes or E:/YooDesk writes.

### 2026-11-30 original physical combination passes; metadata limitations retained

Session30695/runtime033821624176Z exit0/reportpassedtrue. Explicitce3fe diagnostic Desk/153124 Native/6e073 Host/reset-fence Gateway, policy0/v2/AV1/STUN, request144FPS/40Mbps, per-direction1MiB/s/512KiB queue, existing own-window wake flag1. Source143.98410/decoded142.22624FPS meets unchanged142floor. Both64MiB complete readbacks byte-exact;0%/5% each50 realF4 and all50 perphase fully overlap bothtransfers. Pixel expected colors captured/decoded within original tolerance. Original business/media preserved/no fallback/decode/chunk errors,225controls/max1910ms,concurrent123580.2ms,observed87764776bytes below129954330bound. Cleanup2/0/scratch0. This is one complete original physical combination passing sample, not public-network ICE/visible-presentation/fullP1–P6 or stability acceptance.

Input draw0% median301.15/p95698.3/max839.3ms;5%median772.1/p951825.8/max2594.9ms. Long tails remain. Host cleanup receive/receive at elapsed344972ms, rejectionnull/no SDK rejection row, decodedAcks36941/retiredAcks290/fences17/epoch18/pending0/proofevictions0. Prior031642 actual ack-sdk initiating exit remains unresolved; no semantic repair was made. Never erase failing samples or label this repeat a fix.

Original observer exited1/no file because browser OS title suffix; failure remains in report. Supplemental observer48276 exit0/253rows startsUTC1796010030546, so initial interval is NOT covered. In observed input intervals all recorded points show own center/foreground/not minimized; no abnormal sampled point overlaps any sent-to-observed input sample. First foreground lossUTC1796010160682 occurs32.8sec after lastinput; six later minimized/center-unowned points show fixedCASCADIA class, outside all input samples. Do not claim whole-run uninterrupted ownership or attribute an external window's cause. Initial/pre-input and bothpixel gates remain unchanged/passed. Corrected helper (exact own title or delimiter suffix) is ready for future runs; cannot retroactively repair initial observer gap. Supplemental source hash and all rows are saved separately from original runtime manifest's old-helper hash.

Sanitized full report/component hashes/paired diagnostics/supplement: artifacts/sdk-ack-rejection-owned-physical-input-files-summary.json. Source/preimage/two short own-window smoke traces and evidence manifest: artifacts/physical-motion-ownership-snapshot/manifest.json. All runner/observer handles terminal. Full goal active/incomplete; no deployment/push/installed-service changes or E:/YooDesk writes. Next preserve this passing default physical sample while pursuing actual SDK ACK refusal cause and original configured-policy stability/cost/platform/P1–P6 gates; avoid extra shell launches during measured phases where possible to reduce fixture focus disturbance without claiming a proven cause.

#### Observer implementation and launch history

Previous goal turn made progress (confirmed Host ack-sdk initiating exit plus final SDK87/plugin205 diagnostic regression and new ce3fe candidate). Added fixture-only observe_motion.py: read-only1Hz, maximum600 rows, parent process handle pins actual parent lifetime; exits on parent/window loss. Only fixed class enums/booleans/numeric time/ordinal, no pixels/input/activation/window changes/titles/PIDs/paths in rows. FPS runner starts/stops it and adds source-sample UTC; original measurement/gates unchanged. start.py hashes helper. Syntax checks pass. Actual own Tk fixture short smoke4rows verifies existing then destroyed window/normal exit.

Original policy0/v2/STUN144FPS/142floor/0-5%50inputs/64MiB/min10overlap ce3fe candidate session30695/runtime033821624176Z live; explicit existing DESK_ACCEPTANCE_MEDIA_WAKE_DISPLAY=1 wakes only own fixture, no unlock/saved power changes. Other components unchanged. Initial observer failed because Edge appends an OS window-title suffix; preimage artifacts/observe-motion-exact-title-before.py retained and runtime initial hash remains valid. Corrected helper accepts exact generated title or title plus delimiter/browser suffix; suffix short fixture smoke4rows exit0. Started supplemental metadata-only observer session48276 attached to the same live fixture parent, output motion-ownership-supplement.jsonl and source hash file. Initial interval is missing and must not be claimed covered. Supplemental current rows confirm own foreground/center/visible/not minimized. Primary observer failure must remain in report; no acceptance/root cause inferred. Poll both handles, do not restart. No product source/build change or new full-test count. Full goal remains active, no deployment/push/installed-service changes or E:/YooDesk writes.

### 2026-11-30 physical lifecycle recheck: real ACK-SDK exit captured

Latest terminal diagnostic run17693/runtime032802341541Z exit1 with newce3fe DLL: failed source animation did not meet configured FPS. Source72.56706/decoded78.71504FPS, floor142 NOT passed. Source intervals were about1FPS for first14 samples, transition3.98 then approximately144FPS for remainder; visibilityvisible/focusedtrue in all source samples is not continuous OS window-ownership proof. Initial and both pixel checks owned fixture, and two expected synthetic colors were correctly captured/decoded. Do not trim the slow interval or treat final144 intervals as a passing30s measurement.

File/input subprobes passed: both64MiB complete byte-exact readbacks,0%/5% each50 physicalF4 and all50 in each phase fully overlapped both transfers. Original business/media retained/no fallback/decode/chunk error;224 controls/max2835ms,concurrent124440.9ms,observed91223922bytes below130856839bound. Cleanup2/0/scratch0. Input decoded-draw p95/max0%=696.9/731.4ms;5%=2398.7/2779.4ms, not experience acceptance. Source/viewer open/connected at failure; close/disconnect onlycleanup. Host receive/receive exit elapsed354453ms is cleanup, ACK/admission/discard rejectionnull, no SDK rejection row; decodedAcks36953/retiredAcks400/fences17/epoch18. Diagnostic code is NOT a repair and this non-reproduction does not erase031642's confirmed ack-sdk failure. Sanitized full report/rows/hash: sdk-ack-rejection-physical-input-files-summary.json. All runners terminal. Next diagnose source1FPS interval with continuous metadata-only ownership observation, or capture specific SDK ACK refusal in a valid original configured scenario; preserve all gates/full scope.

Final diagnostic source regression/build session7124 exit0: SDK87passed/4ignored, static build0, plugin205passed/10ignored, release build0. Actual targeted strict ACK failure test with diagnostic flag on passed and emitted2 fixed-schema rows (first row shared the test-harness prefix; summary parser corrected to include it). Schema has only v/ordinal/relation/pending/retired/retiredEvictions/atUnixMs. Logging evidence sdk-ack-rejection-logging-{test.log,summary.json}; stage statuses sdk-ack-rejection-final-build-status.json. New independent archive artifacts/media-p3/sdk-ack-rejection-desk.dll SHAce3fe1331d4f1af84e6e1f239df986868005671e6be47b8f34587ce241ff8614; current target DLL now this diagnostic build. Old29489/58ec archives untouched. Diagnostic-only change, not an ACK repair.

Original full physical policy0 candidate recheck session17693 is live (sdk-ack-rejection-physical-input-files.log), explicitce3fe Desk/153124 Native/6e073 Host/reset-fence Gateway; all original FPS/input/file/overlap/ownership gates retained. Poll same handle; no acceptance or root cause assumed yet. Other runner handles terminal.

Session1024/runtime031642687302Z ended exit1. Owned fixture passed; source144.02068/decoded142.68909FPS meets unchanged142floor. Original paced file/input scenario completed0%50inputs,5%44inputs before input timing lost dedicated media. Whole run NOT passed, no final overlap acceptance. Primary64MiB download byte-exact and parallel upload completed, but file probe failed continuity-and-budget before complete parallel-upload readback. Concurrent117891.2ms/225controls/max2213.3ms, same business retained/mediafalse/fallback1/no decode or chunk errors. Cleanup2/0/scratch0.

Host at Unix1796008819451/elapsed182525ms exits end=control/phase=control, summary lastRejection=ack-sdk/lastAckRelation=pending, pending19/retiredAcks246/fences15/epoch16, Host retired-proof evictions0. Native HostToClient returnsOk at exactly same Unix time; critical-event follows239ms later. This directly locates this sample's initiating close at Host SDK decoded-ACK rejection; it does not prove all older unexpected closures had the same cause. Both source/viewer pages and browsers were open/connected at test failure; lifecycle close/disconnect events occur only during cleanup about49.6sec after Host exit. No source crash triggered this sample. Sanitized full report/paired rows/hash: host-stream-exit-physical-lifecycle-ready-input-files-summary.json.

SDK ack_v2 can reject an unavailable/closed cache or a non-owned/unfetched/blocked/missing PTS. Added opt-in bounded128 fixed-category SDK rejection rows without identities, PTS, payload or raw errors. Window now keeps diagnostic-only bounded64 evicted reset-proof identities and a saturating eviction count, never used for acceptance. Tests assert diagnostic history cannot restore evicted ownership; new pending/unfetched classification test verifies no mutation or ACK bypass. No timeout, window limit, acceptance or feedback rule changed. A preliminary SDK test run passed but overlapped subsequent diagnostic-source edits and is NOT final-source acceptance. Final stable-source SDK tests/static build/plugin tests/release build running session7124; archive sdk-ack-rejection-desk.dll only created if every step succeeds. Next use it explicitly in original physical scenario to distinguish actual SDK reason before choosing a repair. Goal active/full scope incomplete.

Previous goal turn produced matched-cost evidence, not a verified wait. Read-only current desktop-center class metadata now reports CASCADIA_HOSTING_WINDOW_CLASS rather than the prior Windows.UI.Core.CoreWindow; no pixels, titles, input or external window changes. User authorization for acceptance remains in force; rechecking fixture ownership needs no new permission. Started original physical policy0/v2/AV1/STUN144FPS/142floor/0-5%50inputs/64MiB/min10overlap runner session1024/runtime031642687302Z with bounded own-browser lifecycle instrumentation. Explicit29489 Desk/153124 Native/6e073 Host/reset-fence Gateway unchanged. Log host-stream-exit-physical-lifecycle-ready-input-files.log. Still live; don't restart, infer passing ownership or mark acceptance before final report. Other runner handles terminal. Full goal active/incomplete; no deployment/push/installed-service changes or E:/YooDesk writes.

### 2026-11-30 independent matched-quality diagnostic checkpoint

Previous goal turn made progress (no-SDK187 pass/Cargo0), not a live-process wait. Physical readiness question remains pending; this turn did not capture the desktop, send input or start a desktop fixture. Actual Windows service worker requires SYSTEM authentication, so no elevation/service/identity bypass was attempted.

Extended only ignored SDK synthetic_av1_reference_updates_and_single_frame_omission: finite quality ratios1..8, a dedicated-process test logger observes the actual upstream codec_thread_num return during the single AOM creation, and metrics include actualEncoderThreads. Later recommendation remains separately labeled. Verified Encoder::new directly calls AomEncoder::new and its enc_cfg uses that same return; no production adapter/ABI/default change. Current Desk DLL remains29489b218fb47e949a40c3ca5e6d35b201e2114f568511c85a3ec6359e9bc06a; no release product rebuild.

New1440p baseline Cargo test31304 exit0; then explicit synthetic test binary86983 ran sharedq2/q2.25/q2.5/default-afterq2, all4 exit0. Each40frames/32measured, actual source reconstruction SSE and reference/retained-image equality assertions. Controlled modes use actual shared scheduling. Five successes are diagnostic invocations, not a new full SDK suite count. Reports preserve source/test-binary hashes and the one-off orchestrator. No existing evidence overwritten.

Predeclared weighted420 YUV objective tolerance0.05dB, equal resolution/sample/warmup/actualthreads required. Baseline and sharedq2/q2.5 actual16threads: baseline37.561364dB, shared37.402375dB (delta-0.158989), bytes ratio1.09885176; neither objective-match accepted. sharedq2.25 actual8threads, excluded from cost ratios (PSNR37.465995dB cannot be used to claim matched conditions). Default-after16threads has identical bytes/SSE, but mean encode time+13.411%, so short candidate timing differences do not prove a policy effect. Source inspection confirms quantizer quality bounds clamp at ratio2; ratio2.5 raises target bitrate but produced identical candidate bytes/SSE in this input. Do not keep increasing target bitrate as proof of quality gain.

Evidence artifacts/av1-reference-matched-quality-summary.json and per-run reports/logs; runner artifacts/run_av1_matched_quality.py; source/log snapshot artifacts/av1-reference-matched-quality-snapshot/manifest.json. No cost/subjective-quality/desktop-throughput acceptance, no default activation. Need representative longer quality/byte/throughput evaluation with actual matched configuration, and the full original P1–P6 physical/stability/platform/HEVC/LTR/multiscreen/resources gates. All runners terminal. No deployment/push/installed-service changes or E:/YooDesk writes; goal active.

当前状态（2026-11-30）：继续完整P1–P6弱网验收。ACK重置／迟到回执修复已回归；物理024557的双向64MiB完整回读、0%／5%各50次真实输入及重叠通过，但解码141.91255FPS低于142门槛，后续页面关闭导致整轮失败。Host退出诊断及默认策略冒烟已验证；间歇断流、交互长尾和完整矩阵未完成。物理40884再次在连接前被Windows.UI.Core.CoreWindow遮挡，用户桌面可用性问题待回复；所有先前runner已终态。最新证据见文末，历史暂停／失败保留。不部署、不推送、不修改已安装服务或E:/YooDesk。

## 当前代码与工作区

- 工作区：`E:/YooDeskGroup`。计划见 `video-network-plan.md`，详细证据见 `video-media-acceptance.md`，测试说明见 `video-network-testing.md`。
- Desk 最新已提交：`fe74dd8`（SDK 实际 fetched 额度查询与账本登记校验），前一提交 `d8780c5` 为保守 H.264 非参考 P 帧分类器。
- Connector 最新已提交：`b4b56e1`（Native v2 协商、通道和分片转发），前一提交 `908a128` 为 v2 Backend 读取器。
- 当前 Desk **有未提交的主机 v2 接线代码**，不要误认为已经进入上述提交：
  - `src/http/media_stream_v2.rs`（新增）：每条 WS 的依赖封装、启动保护、账本与 ACK/丢弃回执事务。
  - `src/http/desk.rs`：泛型化有界 blocking 媒体调用；新增 `run_stream_v2`；增加开发开关与 WS 版本选择。
  - `src/business/desk_session.rs`：v2 独占视频订阅及 RAII 释放；扩展已有订阅/关闭锁序测试。
  - `src/http/media_discard_v2.rs`：增加当前 epoch 是否已解码的查询。
  - `src/http/mod.rs`：注册新模块。
- 本次暂停只写交接文档，未提交这些接线改动。此前本地提交均未在这一阶段 push；未修改已安装服务，未同步或写入 `E:/YooDesk`。

## 已完成且有证据的部分

P1/P2 已通过原计划的本机场景对照。P3 验收及 P4 开发仍在进行；P5/P6 尚未完成。

- 默认 NVENC 受限 VBR 去除大量 filler，正常 TURN 120 秒约 144.01 FPS。同条件历史 5 Mbps 对照约 34.5 → 65.3 FPS，约 5% 丢包对照约 29.7 → 52.6 FPS。输入响应长尾未解决，不可宣称差网络保持 144 FPS。
- 默认直接 IDR 请求约 25–30 ms，旧重建约 190–201 ms；单个 IDR 大小存在取舍，不能据此推断总恢复流量或等画质优越。
- v2 二进制依赖协议、控制消息、丢弃回执及共享正反向量已经实现；v1 历史资产保持原样。七份协议源同步，六份浏览器 SDK 同步。
- 浏览器 `MediaReceiverV2` 能在必需前驱已交付时跳过有证据的非参考缺失，先同步排入回执，再交付后续帧。预算、乱序、重复、u64、矛盾依赖和回调失败均有测试。
- 独立 `MediaPeerV2` 管理严格 v2 通道和身份校验，但**产品入口尚未导入/请求它**。
- Native 仅在显式 `+media2` 请求后创建 v2 通道。critical 可靠无序，normal 无序 TTL200；WS 版本必须匹配已鉴权 Peer，混合版本与 Backend 替换版本被拒绝。依赖消息 ID 由主机提供，Connector 不解析 codec/RustDesk。
- SDK 已有严格 ACK、原子批量 discard 和 fetched 额度查询，贯通内部 FFI、worker RPC、会话生命周期检查。discard 不产生解码 ACK、延迟或 QoS 样本。
- 主机账本按流保存主机 ID → PTS 映射，拒绝参考帧、未登记/已结算帧、错误 epoch 和重复回执；失败批次不提前删除映射。
- 主机 H.264 分类仅接受无歧义 Annex B/AVCC 非参考 P（slice_type 0/5，nal_ref_idc=0）；参数集、SEI、未知或歧义内容保留为 required。

## 本次未提交接线的具体行为

`YOODESK_MEDIA_V2=1` 且编译启用 `desk-engine` 时，已鉴权 stream WS 才接受 `raccess.media-ws.v2`；同时提供 v1/v2 会被拒绝。默认仍不启用新路径。

每个 v2 WS 拥有 `Arc<Mutex<StreamV2>>`，有界 blocking 操作串行处理额度查询、严格 ACK 和 receipt。同一 Desk 会话的 v2 视频订阅独占；已有普通订阅时不能进入 v2，v2 存在时不能再订阅另一条普通或 v2 视频流。RAII guard 随 WS 清理释放，避免不同 WS 操作同一 SDK 窗口额度。

新流先请求 fresh IDR，避免仅有缓存重放却没有 SDK 额度。每个视频消息当前要求恰好一个编码 picture；登记前通过会话包装查询 fetched/pending 额度，缓存、重复或已失去额度的帧不消耗消息 ID/epoch。新 epoch 在真实严格解码 ACK 前全部可靠传输，之后仅明确的非参考 P 可走 disposable。control/audio/cursor 使用 class 4 原可靠路径。

`media_drop` 在同一已鉴权 WS 内严格解码，并从本流账本解析主机 PTS，再调用 SDK 原子 discard；客户端不能指定 PTS。decoded ACK 同样先查本流映射，再调用严格 SDK ACK。Connector 的反向可靠字节桥保持不透明。

## 验证状态与限制

- 已提交 Native：完整回归 **118 通过，0 失败，1 项原有手动吞吐测试忽略**；全目标严格 Clippy 通过。日志 `artifacts/media-p3/v2-native-bridge-full-tests.log`。
- 浏览器上一轮完整回归：**573 通过，零跳过**；两端共享 56 个控制消息向量。自该轮之后没有改浏览器代码。
- fetched 查询提交：主机无默认 feature 完整回归 140 通过；SDK 聚焦桥接测试、静态库、worker 替换测试与 DLL 构建通过。日志前缀 `v2-owned-*`。
- 当前未提交 StreamV2：4 项状态机测试通过；**带 SDK feature 的主机测试链接并执行过这 4 项**，见 `artifacts/media-p3/v2-host-stream-link-tests.log`。
- 上述 feature 测试之后又增加了 fresh IDR 初始化和订阅独占测试断言；**这两处最终修改尚未重跑带 SDK feature 的构建**。
- 当前最终源码的无默认 feature 完整主机回归 **144 通过，0 失败，0 跳过**，见 `artifacts/media-p3/v2-host-stream-full-tests.log`。用户要求暂停时，该进程已确认成功结束。
- 当前磁盘上的 release DLL 是前一轮 `fe74dd8` 的构建，**不含未提交的主机 v2 串流接线**。
- 未做新 v2 的真实浏览器/Native/主机端到端、144 FPS、实际丢包或回退验收。不可用单元测试与通道属性测试替代这些证据。
- 无仍需等待的本轮工具进程；最后测试句柄 `36629` 已返回 exit 0。没有启动正式服务或 FPS 测量。

## 恢复后先处理的事项

1. 核对未提交 diff，完成最终源码的带 SDK feature 构建和相关测试，再考虑本地提交。
2. 检查恢复/新 epoch 的账本额度生命周期：SDK refresh 可能清除旧 pending，但流账本仍保留旧映射。新关键帧登记时可能碰到 64 项账本上限；迟到旧 ACK 与新 epoch 启动也需要真实时序验证。不能简单清空账本后把迟到 ACK 当成当前 epoch 解码成功。
3. 检查新流 fresh IDR、缓存重放、订阅取消、关闭及错误路径。独占限制只隔离同一 Desk 会话的两条 WS，不等于已完成 P5 多观众编码/QoS 隔离。
4. 浏览器产品入口显式接入 v2 profile、`MediaPeerV2` 和同流可靠 receipt enqueue；回执必须先于后续帧解码 ACK 排入同一可靠流，失败不得继续交付。不能对同一 Peer 猜测版本或静默重解释旧载荷。
5. 重建实际验收二进制，先默认编码器完整可靠依赖链基线，再使用明确的原生 NVENC 非参考实验路径验证真实网络跳帧。实验路径当前仍未支持默认直接 IDR API，不能直接推广为默认。
6. 完成 v2 真实正常链路/丢包/恢复/回执拒绝/回退测试，再继续 P3 共享 SID 文件+视频额度和完整权限矩阵、输入长尾，P4 LTR/恢复流量，P5 多观众隔离，P6 codec 协商及画质验收。完整范围见原计划，不以 v2 单项完成替代整个目标。

## 操作约束与构建环境

- 不启动子代理。若仓库根目录存在 `.codegraph/`，先用 CodeGraph；本阶段相关仓库未发现索引，不初始化。
- 不把运行时目录入库（可能包含鉴权密钥）；测试 artifacts 被忽略。所有文档/脚本显式 UTF-8，优先保持 LF。
- 不修改已安装服务、不部署、不 push、不写 `E:/YooDesk`；当前仅开发工作区。不要把早期历史的 push 请求当成本轮推送动作已完成。
- 不在真实 FPS 测量期间构建或跑网络单测。显示器此前由用户确认保持唤醒，不要无新证据重复询问。
- 保留权限、nonce、SID/generation/lease/resource 绑定、共享 SID 桶、Native 选择的 direct 豁免、输入/文件可靠性。Connector 始终保持 codec/RustDesk 载荷不透明。
- 每次 PowerShell 调用重新设置环境，不能依赖上一工具调用残留：

```powershell
$env:Path='C:/Users/coder/.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin;'+$env:Path
$env:RUSTFLAGS='-C target-feature=+crt-static'
$env:VCPKG_ROOT='E:/YooDeskGroup/desk/artifacts/hardware-pipeline/windows-sdk-46030739026'
$env:VCPKG_INSTALLED_ROOT=$env:VCPKG_ROOT+'/installed'
$env:LIBCLANG_PATH='C:/Program Files/Microsoft Visual Studio/2022/Community/VC/Tools/Llvm/x64/bin'
$env:DESK_ENGINE_CARGO_ARGS='--offline'
```

SDK 构建：Desk 目录 `python -I scripts/build_engine.py`。主机带 SDK 测试/构建使用 `cargo test/build --release --locked --offline --target x86_64-pc-windows-msvc`；无 SDK 完整库回归加 `--no-default-features --lib`。不要将无 feature 回归误称为 SDK 运行验证。真实验收的入口及参数见 `video-network-testing.md` 和既有 `gateway/scripts/desk_acceptance/start.py`。

## 恢复开发进展（2026-11-29）

用户新增优先级：切换期间不必过分在意限速，以保证业务为主。允许短时超出软限速，优先视频连续、输入响应、文件传输，稳态预算和权限隔离仍保留。已写入计划；Connector 的后续实现与验证见下节。

- 修复新 epoch 账本额度：关键帧登记前通过 SDK 核对旧映射，只保留仍 fetched 的条目。扫描与登记先在临时副本完成，查询或验证失败不提交任何账本变化。正常在途的旧 ACK 仍可结算，但不会让新 epoch 获得 decoded 状态。
- 新增满 64 项账本、refresh 额度失效、查询中断、旧 ACK 与新 epoch 启动的组合回归。
- 六份浏览器 SDK 显式 `media_profile=dependency2` 接入 `MediaPeerV2`，请求 `+media2` 与 v2 WS；默认维持 v1。Gateway 书签、Global/Edge 查询转发允许该配置，重复/未知配置仍拒绝保留。
- 同流可靠 WS 同步排入 `media_drop`，再交付后续画面；回执校验/入队失败终止交付。新增真实 websocket-driver 回环测试，验证回执先于后续解码 ACK，及队列满时的失败行为。
- Desk 产品按显式配置只请求 v2。新增 v2 协商失败后保留业务会话、只重新申请票据并重开可靠视频的回归。
- Gateway 嵌入适配器已重建；验收 FPS 脚本识别 dependency2 的 v2 通道。六份 viewer 保留各仓库现有差异，仅加入配置传递，不整体替换为 Gateway 的入口实现。

验证证据（`artifacts/media-p3/`）：

- `v2-resume-sdk-tests.log`：带 SDK 完整主机库回归 150 通过、0 失败、7 ignored；首次新测试的 required-chain 夹具错误已修正后完整重跑通过。
- `v2-resume-host-build.log`：最终主机带 SDK release 构建通过。新 DLL 位于 `target/x86_64-pc-windows-msvc/release/yoodesk_desk.dll`，不要选历史 `target/release` DLL。
- `v2-resume-*-browser-tests.log`：六份浏览器完整回归 588 通过、0 失败、3 跳过。随后增加 v2 业务回退测试，`v2-resume-final-focused-tests.log` 的 21 项相关测试全通过；最后的完整回归计数不包含该新增项。
- `v2-resume-go-tests.log`：viewerlaunch、edgefront、auth 三包完整测试通过；`v2-resume-gateway-build.log` 的 Gateway 构建通过。
- 隔离真实验收尚未连到 v2：测试画面的桌面中心采样点被 Windows `Shell_SystemDialog` 遮挡。已验证夹具窗口前台/可见，加入最多 2 秒等待后仍不属于夹具，因此保持验收失败门槛，没有跳过该检查。
- 失败运行：`gateway/scripts/desk_acceptance/runtime-20261128T232445333142Z`、`runtime-20261128T232556391075Z`，各自保留 `media-fps.json`。无有效 v2 FPS、丢包或恢复测量。测试进程均已退出。
- 已通过异步问题请用户处理该系统对话框；不要自动关闭不属于夹具的窗口，不要把显示器唤醒确认当作遮挡已消除。

真实验收必须显式选择这轮二进制：Gateway `desk/artifacts/media-p3/v2-resume-gateway.exe`，WebService `webservice/target/x86_64-pc-windows-msvc/release/web-service.exe`，Connector `connector/target/x86_64-pc-windows-msvc/release/connector-http.exe`，Desk DLL 如上；历史无 target 子目录的 WebService 会拒绝 144 FPS。入口 `python scripts/desk_acceptance/start.py`（不带 `-I`，当前 bcrypt 在用户 site），设置 `YOODESK_MEDIA_V2=1`、`DESK_ACCEPTANCE_MEDIA_PROFILE=dependency2`。不要输出运行配置、身份密钥和邀请内容。

后续：先解决桌面夹具遮挡，再完成 v2 正常/丢包/refresh/回执拒绝/可靠回退实测；接着按原计划处理共享 SID、输入长尾、LTR、多观众和 codec 验收。当前所有新改动仍未提交，未部署、未推送。

## 后续推进：业务优先切换与真实协议冒烟（2026-11-29）

- Connector 的已接受直连→中继切换现在立即补足既有桶容量内的一次突发，扣除旧在途预留；首次连接仍零信用，稳态仍按配置速率补充。HTTP/WS 共享该突发，重复中继代次不重新补发，旧代次不能改变路径或退款。切换阶段不再声称原严格跨切换限速包络成立。
- `viewer_rate_bucket.rs`、`viewer_rate_io.rs` 与 `resume_stream.rs` 回归覆盖即时交接、共享额度、旧代次和预留退款。完整 Native 回归 **119 通过、0 失败、1 项原有手工吞吐测试忽略**；严格 all-targets Clippy 与 release executable 构建通过，日志 `v2-business-handoff-native-*`。
- 主机现在合并检查所有 `Sec-WebSocket-Protocol` HTTP 字段，拒绝拆到不同字段中的 v1/v2 混合提议和非法字段，不依赖首个字段。带 SDK 完整主机回归 **151 通过、0 失败、7 ignored**，随后 DLL 构建通过；日志 `v2-business-host-*`。
- 新增 `gateway/scripts/desk_acceptance/media_smoke.mjs` 与启动参数 `--media-smoke`。它使用真实签名鉴权、Native、Desk DLL 和 WebCodecs，验证 v2 绑定/通道属性、初次解码、三次 refresh、非法回执后的可靠视频回退与业务会话查询；不采集屏幕像素、不声称 FPS/画质/输入延迟验收，也不跳过或修改 `--media-fps` 原桌面所属检查。
- STUN 真实冒烟通过：`runtime-20261128T233436915439Z`。后续增加实际候选对检查后，可续传入口通过：`runtime-20261128T233647526093Z`，初始候选对为 host/host。可靠视频回退后，切到 WSS 再回 STUN，保持同一视频 WS 和业务会话，并在每次切换后的 refresh 产生实际解码输出。
- 最终 TURN 真实冒烟通过：`runtime-20261128T233738857829Z`，实际候选对 relay/relay，三次 refresh 无解码/分片错误，拒绝非法回执后可靠回退并保留业务会话，业务查询 200。
- 每轮运行目录保存 `media-smoke.json` 与 `media-smoke-builds.json`，后者含 Gateway/Connector/WebService/Desk DLL/产品脚本/适配器/runner 的 SHA256。运行目录仍为忽略资产，不入库。

以上进展补足了真实基础互通、refresh、回执拒绝和可靠回退证据。**正常144 FPS、真实丢包下可丢帧、可见画质、输入长尾、共享 SID 并发额度、完整权限撤销矩阵、LTR、多观众和 codec 仍未完成**。全量帧率测量的系统对话框遮挡仍待用户处理；没有再次强行测 FPS 或自动关闭外部窗口。所有本轮工具进程已退出，未修改已安装服务、未部署、未推送。

## 实际 UDP 丢包与 SDK 回执结算（2026-11-29）

- 主机新增默认关闭的 `YOODESK_MEDIA_V2_DIAGNOSTICS=1`：流销毁时输出 `media_v2_summary`，仅含 admittedRequired/admittedDisposable/decodedAcks/discardedMessages 计数，每进程最多 128 条。无身份、PTS、消息 ID 或画面；SDK 调用失败、重放、非法批次均不增加成功计数。
- `DESK_ACCEPTANCE_MEDIA_SMOKE_LOSS=1` 在 STUN 冒烟中启用真实 UDP 代理丢包，要求显式 `DESK_ENGINE_NVENC_REFERENCE_MODE=manual` 与上述诊断。主机分类实际非参考 P，浏览器正常接收器自行生成回执；不在 JS 接收回调中伪造缺帧。仍无 FPS、画质或物理呈现结论。
- 首轮 `runtime-20261128T234350074031Z`：10 秒配置 10% 随机 UDP 丢包，229 个数据报被丢弃，10 帧真实回执成功结算，epoch 保持 4，无解码/分片错误和非预期回退。
- 检查取消路径又发现并修复独占租约寿命：取消等待者不会取消已运行的 `spawn_blocking` SDK 操作。独占订阅 guard 现在由 Arc 共享，v2 的 ACK、discard、fetched 查询与 refresh 的 blocking 调用均持有同一租约，直到实际操作返回；避免 WS 任务取消后新流提前进入旧 SDK 操作仍在运行的窗口。
- 回归同时验证实际 Tokio awaiter 取消时 keepalive 尚未释放，blocking 操作结束才释放；业务订阅在最后一份 guard 释放前拒绝普通/v2 新订阅。最终带 SDK 完整主机回归 **152 通过、0 失败、7 ignored**；DLL 构建通过。日志 `v2-loss-cancel-host-tests.log`、`v2-loss-host-build.log`。
- 最终真实丢包运行 `runtime-20261128T234838072921Z` 使用该 DLL：实际 STUN 候选 prflx/host；配置 10% 丢包、seed 7823，观测 10000.8315 ms，250 个 UDP 数据报丢弃、queueDropped=0。loss 前后 epoch 均为 4，解码输出计数 20→152，浏览器产生 6 帧回执，主机 SDK 成功结算恰好 6 帧；主机登记 required 83 / disposable 75，严格 SDK ACK 152 次。没有解码/分片错误或 loss 阶段回退。
- runner 在同一个 JS task 内先记录已生成回执数再排入伪造回执，要求主机成功结算数严格等于伪造前已生成数，避免把仅生成回执或被拒绝的回执算作 SDK 成功。伪造回执随后触发可靠视频回退，仍保留同一业务会话，业务查询 200。
- runtime 中保存 runner/UDP 夹具与二进制摘要；实际 native NVENC 生产回调的 `manual=true, fps=30, zeroDelay=true` 在 Host 日志中被断言验证。默认编码器保持原样，实验路径仍未补原生 direct IDR API，本轮 refresh 可能重建实验编码器，不冒称默认直接 IDR 性能。

这补足了**显式实验编码器下，真实网络丢失→浏览器安全跳过→同流可靠回执→主机严格 SDK 结算→后续解码**的基础证据。它没有证明丢帧画面的逐像素正确性、默认编码器帧率、跨公网效果或输入长尾。桌面中心已再次只读核对，仍由 `Shell_SystemDialog` 占用；正常144 FPS/可见画质验收继续受阻。共享 SID 并发额度、完整权限矩阵、LTR、多观众和 codec 等完整目标仍未完成。运行和测试进程均已结束，未部署或推送。

## 共享 SID 文件/视频真实并发与分片粒度（2026-11-29）

新增 `shared_io_probe.mjs`，由 `DESK_ACCEPTANCE_MEDIA_SMOKE_FILES=1` 选择 TURN smoke。启动器新增 `--relay-bytes-per-second`，仅修改本轮隔离 Gateway 的签名双向预算，不修改已安装服务。所有文件均在当前 runtime/shared-io 内生成和清理；通过生产页面 request 包装保留 CSRF/access-instance/资源绑定及同一载体，不直接绕过 Connector。

计量只累计本次新建文件下载和窗口内新生成的媒体原始 Backend WS 字节，排除 40 字节分片元数据与窗口之前的媒体；媒体创建时间额外留 500 ms 边界。分片可能小于时间戳头，故在最多 64 条、每条 46 字节前缀中处理极小/乱序头片。观测包络使用签名速率×窗口时长、原 200 ms 突发及 150 ms 观测容差，另加 4096 字节容差；缺失头片保守少计。这是当前同机 TURN 工况的正向证据，不是所有计费路径或所有网络条件的完整证明。

- 历史失败保留：runtime-20261128T235631738328Z 在文件并发阶段失败，原错误记录缺少具体原因；runtime-20261128T235844155321Z 在 refresh 阶段超时并发生可靠回退，尚未进入文件阶段。后续不把这两轮改写为通过；refresh 的偶发回退仍需可控时序复现。
- 加入诊断后基线 runtime-20261129T000248244352Z 通过并发校验：双向签名速率 1048576 B/s，窗口 8661.5 ms，下载 8388608 字节、新媒体 627785 字节，67 次查询最大 279.4 ms；最后一条累计分片诊断含 51866 个 under64。该轮未回读校验第二份并行上传，最终 runner 已补齐。
- Native `reserve_fragment` 现在复用原 SID 桶和 FIFO 合并信用，目标最多 1 KiB，低速率缩至约 10 ms 的信用并向上取整到一字节，同时受片长/既有 burst 限制。无填充、无额外额度；尾片按实收金额、取消与旧预留退款语义不变，直连及 unlimited 仍绕过限速。普通文件/控制的 reserve 保持原行为。
- 新增四项 Native 回归，覆盖合并/尾片、在途预留与取消后 FIFO、1 B/s 与 direct/unlimited、低速率等待粒度。最终 Native 全量 **123 通过、0 失败、1 项原有手工吞吐忽略**；严格 all-targets Clippy 与 release 构建通过，日志 `v2-media-quantum-*`。
- 计量夹具两项回归通过：极小/乱序时间戳头、旧媒体排除/元数据排除及 64 条有界前缀；日志 `v2-shared-probe-tests.log`。

最终使用默认编码器、30 FPS 请求、实际 relay/relay TURN、同一签名 SID、双向 1 MiB/s 的两轮记录：

| 运行 | 并发窗口 / 新媒体原始字节 | 查询 / 观测最大耗时 | 解码计数 | 最后一条累计 under64 |
| --- | --- | --- | --- | --- |
| runtime-20261129T000953281978Z | 8605.4 ms / 685979 B | 70 / 57.4 ms | 147→285 | 3 |
| runtime-20261129T001217325785Z | 8534.2 ms / 578663 B | 70 / 32.4 ms | 142→269 | 1 |

每轮包含 8 MiB 并行上传及 8 MiB 下载，随后再下载并校验第二份上传。两份文件使用不同的确定性内容，SHA256 均匹配，目录最终为空。合计观测业务字节分别 9074587 / 8967271，包络分别 9394514 / 9319855 字节，均通过。v2 视频流、业务会话保持，无解码/分片错误；后续非法回执仍被拒绝且可靠视频回退保留业务，查询 200。两轮 workload 比旧基线多一次回读，数字只作为本机场景记录，不推断统计显著的输入延迟改善。

主机 opt-in summary 另加固定阶段 `lastRejection`（ack-sdk/ack-ledger/null），不输出具体 ID/PTS/错误负载，用于后续定位 refresh 时序。对应聚焦测试见 `v2-shared-host-diagnostic-tests.log`；此前完整主机回归 152 项通过仍是完整回归证据。后续优先可控复现旧 ACK/refresh/epoch 时序，再继续完整权限撤销、输入长尾与原 P4–P6。桌面帧率/可见画质仍受系统对话框遮挡约束，未降低验收门槛。所有本轮进程均已结束，未部署或推送。

## 已复现并修复：刷新后真实迟到 ACK 触发回退（2026-11-29）

`late_ack_probe.mjs` 持有当前 epoch 中真实 VideoDecoder 产生的 ACK，暂停该 epoch 后续 ACK，发送一次 refresh；新 epoch 已有真实解码输出后，才从原已鉴权 WS 释放那条旧 ACK。它不伪造 PTS、不改视频字节，ACK 文本只在浏览器内存暂存，不写报告。由 `DESK_ACCEPTANCE_MEDIA_SMOKE_LATE_ACK=1` 启用，并与丢包/文件 probe 分开运行。

- 修复前受控 STUN 运行 runtime-20261129T001930528379Z 稳定触发回退：epoch 4→5 后释放一条真实 ACK，media=false、fallbacks=1；Host summary 的 lastRejection=ack-ledger。业务会话仍保留。这证明了一种具体的刷新竞态，不是将此前无诊断的失败泛化归因。
- 主机在成功 SDK refresh 清除旧额度后，同步把原 pending PTS 移入最多 64 项的主机退役记录；新关键帧扫描 SDK 已失效映射时也保存此证明。只有本流确实登记过、因 SDK 失去额度而退役的 PTS，才能一次性作为迟到 ACK 消耗。
- 退役 ACK 不调用 SDK、不释放新窗口额度、不产生解码/延迟/QoS 样本，也不改变 decoded epoch。未知、跨流、已经成功结算或已经消费过的重放 ACK 仍拒绝。记录保持有界；超过保留范围的旧记录不会变成宽泛的“所有小于当前 PTS 都忽略”。丢弃回执的原有严格验证保持不变。
- 新 epoch 仍必须真实 SDK ACK 才能启用 disposable。成功 refresh 与账本退役在同一有界 blocking 操作内、同一 stream mutex/订阅租约范围完成；失败的 SDK refresh 不先更改账本。
- 新增三项回归：使用实际 SDK Window.clear/ack 验证旧 ACK 在新 key 前、key 后、新 ACK 后都不触碰 SDK/新 epoch；64 项有界记录与重放拒绝；StreamV2 统计与启动保护。最终带 SDK 完整主机回归 **155 通过、0 失败、7 ignored**，DLL 构建通过，见 `v2-late-ack-host-tests.log`、`v2-late-ack-host-build.log`。随后补充失败 ownership 扫描不产生退役证明的断言，聚焦记录见 `v2-late-ack-atomic-sweep-test.log`。
- 修复后 STUN 运行 runtime-20261129T002538269003Z：同样释放一条旧 ACK，epoch 4→5，media=true、fallbacks=0、解码 18→35；Host decodedAcks=34、retiredAcks=1、lastRejection=null。
- 修复后 TURN / 双向 1 MiB/s 运行 runtime-20261129T002708284628Z：实际 relay/relay，epoch 恰好 4→5、gaps 0→0，释放旧 ACK 后解码 21→37，media=true、fallbacks=0、同一业务会话；Host decodedAcks=36、retiredAcks=1。随后未知-ID丢弃回执仍触发预期可靠视频回退且保留业务，查询 200。

该受控刷新竞态已修复。较早缺少诊断的失败运行仍保留，不能声称每次历史回退都已逐一归因。后续继续完整权限撤销矩阵、输入长尾、默认144 FPS/逐像素画质及原 P4–P6；已安装服务仍未更改，未部署或推送。

## 真实权限撤销与重新授权（2026-11-29）

新增隔离验收 `revocation_probe.mjs`，通过 `DESK_ACCEPTANCE_MEDIA_SMOKE_REVOKE=1` 和 `DESK_ACCEPTANCE_MEDIA_REVOKE_KIND=protocol|remote` 选择。实际 TURN relay/relay、双向 1 MiB/s 下，在 16 MiB 上传仍 pending 且 SDK 暂存已写入 262144 字节时关闭 Desk 协议或远程访问。要求旧视频 WS 和两条视频通道关闭、流清空、解码停止、上传拒绝、文件请求拒绝且不超时、SDK 暂存于夹具关闭前清空；恢复设置后旧授权和旧邀请仍无效，新上下文必须独立重新授权。

- `runtime-20261129T003723738826Z`（protocol）和 `runtime-20261129T003848171229Z`（remote）通过上述检查：上传 409，后续文件请求 403，旧授权和旧邀请 401，新邀请登录及 capabilities 200。两轮尚未包含恢复后实际新视频解码检查。
- `runtime-20261129T004531131913Z`（remote）另验证新邀请在独立浏览器上下文恢复真实视频解码：decoded=2、decodeErrors=0、chunkErrors=0。原上下文仍 401，旧视频保持关闭。撤销前后旧解码计数均为 25，SDK 暂存清空。
- `runtime-20261129T004901725044Z`（protocol）使用收紧后的 HTTP 拒绝断言通过同样的恢复出画检查：新上下文 decoded=2、无解码/分片错误，旧授权在恢复后及新登录后均 401，旧邀请 401，上传 409、文件请求 403、暂存清空。旧解码计数从撤销前 23 到排空后 24，随后稳定，允许关闭期间已提交的解码完成，不允许持续输出。进程退出码 0。
- 最初 `runtime-20261129T003430973970Z` 因夹具要求整个 Media Peer 关闭而失败，保留原结果。Host 业务授权与 Native 路由传输授权是不同层：本地设置撤销 Host 会话和邀请，旧视频通道必须关闭，但独立授权的路由 Peer/cap 通道可以保留以承载新登录。因此修正夹具的 Peer 关闭假设；没有证据表明旧业务权限复活。旧授权检查必须实际返回 401/403，不能仅凭 Peer 关闭代替 HTTP 拒绝证据。
- 普通 STUN runner 回归 `runtime-20261129T004226241027Z` 通过，共享 IO helper 两项测试通过。此轮仅改验收工具，未改生产权限逻辑。

这些结果只覆盖两个本地开关，不代表完整权限矩阵完成。真实跨会话、登出、密码变更、租约过期、恶意绑定/重放等仍需继续；默认144 FPS、逐像素画质、输入长尾及 P4–P6 保持未完成。未部署、未推送。

### 单浏览器退出登录

`runtime-20261129T005059021623Z` 使用 `DESK_ACCEPTANCE_MEDIA_REVOKE_KIND=logout`，经生产 request 包装调用退出接口，保留 CSRF/access-instance 校验而不执行 UI 主动断开，因而能观察服务端撤销效果。实际 TURN、1 MiB/s，16 MiB 上传已暂存 262144 字节且仍 pending：退出后 WS/两条视频通道关闭、flows=0，旧解码计数保持 24，上传拒绝（本轮 502，表示在途请求被中断，不代表理想的业务错误展示），后续文件请求 401 且不超时，SDK 暂存清空。旧授权退出后及新上下文登录后都为 401；旧视频保持关闭。

退出只撤销该访问会话：退出前签发但未使用的独立邀请仍可登录（200），新邀请及 capabilities 200，另一新上下文实际视频 decoded=4、无解码/分片错误。runner 退出码 0，共享 IO helper 两项回归通过。本轮只扩展验收工具；尚未证明另一个已登录会话在退出期间持续可用，也未覆盖密码变更、租约过期或完整跨会话攻击矩阵。前节“登出待验证”由本项基础真实证据补充，不等于整个登出隔离矩阵完成。

### 双浏览器退出隔离

后续 `runtime-20261129T005248215935Z` 在退出前先以独立邀请和浏览器上下文建立第二路真实视频。第二浏览器 decoded=3、fallbacks=0 后启动第一浏览器上传并退出。第一浏览器的旧视频解码停在 43、WS/视频通道关闭、上传 409、后续文件 401、暂存清空；退出及新登录后原授权仍 401。

第二浏览器在上述清理完成时已解码 53 帧，随后再次实际输出至 54 帧，media=true、fallbacks=0、decodeErrors=0、chunkErrors=0，capabilities=200。特意在清理后重新取解码基线并等待新增输出，避免将退出前积累的帧数误当作退出后的继续工作证据。独立未使用邀请仍可登录，新视频上下文也解码 3 帧、无错误。TURN relay/relay、双向 1 MiB/s，runner 退出码 0，manifest 的 revocationProbe SHA256 与本轮最终源码一致。

此项补足已登录第二浏览器的基础视频/授权隔离，不证明零停顿、输入长尾或多观众 QoS 公平性；未测量输出间隔分布。密码变更、租约过期、恶意绑定/重放等继续未完成。没有修改生产代码、已安装服务或部署状态。

### 密码变更及恢复后防复活

`runtime-20261129T005459306790Z`（`DESK_ACCEPTANCE_MEDIA_REVOKE_KIND=password`）通过：仅在本轮隔离 runtime 读取其生成的长期密码，以新随机密码调用管理接口，finally 经同一接口恢复原值；密码不写报告。实际 TURN、双向 1 MiB/s，16 MiB 上传 pending 且已暂存 262144 字节时改密。旧 WS/两条视频通道关闭、flows=0，旧解码计数停在 23，上传 409、后续文件请求 401 且不超时、暂存清空。

新密码生效期间旧密码登录 401、新密码登录 200。恢复原密码后原访问授权和原未使用邀请仍 401；新邀请登录及 capabilities 200，新独立上下文实际解码 1 帧、无解码/分片错误。新登录后原授权仍 401，旧视频保持关闭。runner 退出码 0，工具语法检查和共享 IO helper 两项回归通过。此项补足基础改密撤权/恢复防复活证据，不代表租约过期、完整跨会话攻击或所有长期密码登录场景已完成；仅修改验收工具，未触及已安装服务或部署。

### 邀请所绑定的访问租约自然到期

`runtime-20261129T005707633725Z`（`DESK_ACCEPTANCE_MEDIA_REVOKE_KIND=expiry`）通过。初始邀请有效 20 秒，沿用真实登录、V2 解码、三次 refresh；以 64 MiB 上传保证自然到期前仍有在途任务。实际 TURN relay/relay、双向 1 MiB/s，已暂存 262144 字节且上传 pending 时，租约尚余 16863 ms。客户端不主动关闭连接，不改系统时钟，不调用撤销接口，保留正常产品续期行为；邀请绑定的 absolute deadline 不能被续期延长。

浏览器在邀请期限后观测到 WS/两条视频通道关闭、flows=0，本轮观测偏移 +59 ms（同机轮询记录，不是服务端精确撤权延迟或统计指标）。旧视频在等待到期期间从 21 解码至 305 后停止，上传拒绝 409、后续文件 403 且不超时、SDK 暂存清空；旧授权及新登录后的原授权均 403。另一张独立有效邀请仍可登录 200，新邀请和 capabilities 200，新视频解码 2 帧、无错误，旧视频保持关闭。runner 退出码 0，两脚本语法检查和共享 IO helper 两项回归通过。

该项证明邀请限制的访问租约自然到期基础路径，不等于空闲 TTL、长期密码 absolute TTL、Native 路由 grant 到期或所有业务租约种类已验收。恶意绑定/跨会话重放、输入长尾、默认144 FPS/逐像素质量及 P4–P6 继续未完成。未修改生产代码或已安装服务，未部署、未推送。

### 新复现：慢观众拖低快观众吞吐

新增 `multi_viewer_probe.mjs`、`DESK_ACCEPTANCE_MEDIA_SMOKE_MULTI=1`，独立第二浏览器延迟真实解码 ACK 1000 ms 后原样释放，定时队列上限 64。不改媒体字节或伪造 ACK，不依赖被遮挡桌面的像素所有权，也不声称可见画质或正常144 FPS。

首轮 `runtime-20261129T010008613861Z` 在实际 STUN、默认编码器、请求30 FPS 下失败：双正常6秒两观众均约16.767解码 FPS；慢 ACK 12秒两边均降至11.484 FPS，快观众比值0.68494，低于85%诊断门槛。延迟真实 ACK 138次、已释放128次、pending10；两边无解码/分片错误或可靠回退。保留失败结果，不能把退出授权隔离通过等同于 QoS 隔离完成。

当前源码佐证共享调节路径：RustDesk `src/server/video_service.rs` 使用全局 `VIDEO_QOS`，`check_qos` 用其 `spf()` 调节采集；`src/server/video_qos.rs::adjust_fps` 取所有用户反馈 FPS 的最小值。仍需区分 QoS、共享帧等待和编码资源各自影响，不能仅凭此读码认定唯一根因。修复应提供真正分组或独立编码预算，不能把 min 简单换 max 后任意丢弃参考帧，亦不能忽略慢观众反馈来冒充隔离。完整 P4 依赖/恢复和 P5 资源上限仍需推进。

后续失败证据：`runtime-20261129T010152179056Z` 双正常快观众16.802 FPS，慢阶段12.152 FPS，比值0.72323；恢复时失败。该版夹具关闭延迟会让新 ACK 越过等待 ACK，故恢复失败不能直接归因产品。`runtime-20261129T010319175200Z` 改用递增截止时刻后，双正常16.788 FPS、慢阶段13.823 FPS，比值0.82340，恢复仍失败，Host 为 ack-ledger；保留未归因结果，不声称该夹具足以排除所有时序问题。

最终夹具改为显式 FIFO 队列，在同一个浏览器 task 取消待发定时器并原序排空 ACK，再允许新 ACK 立即发送；两项真实 hook 单元回归通过，覆盖旧 ACK 先排空及部分已发送时不重复。凭证和 ACK 载荷不写报告，仅记录计数。`runtime-20261129T010459827865Z` 更早在第二观众加入、双正常基线开始前就失败，尚未施加慢 ACK；Host summary 一路 admittedRequired=26 / decodedAcks=25 / lastRejection=ack-sdk，另一路1/1/null。因此还存在需定位的多观众加入/共享参考链与 SDK ACK 问题，不能把此轮归因为慢 ACK，也不能声称 FIFO 恢复路径已实测通过。四轮进程均已终止，失败记录均保留。

后续优先受控复现第二观众加入引发的 SDK ACK 拒绝，再定位慢观众恢复时的 ack-ledger；这是 P4 共享参考链正确性缺口，应先修复，再继续 P5 分组/独立资源设计和吞吐验收。默认144 FPS/画质的桌面遮挡门槛未绕过，未部署或推送。

### SDK 外部共享刷新导致的 ACK 竞态防护

代码确认：`video_bridge::request_refresh` 清理同显示器所有观众的 SDK pending，但只有直接发起 refresh 的 WS 能同步执行主机账本 `refreshed()`。其他观众在新 key 的所有权扫描之前释放真实旧 ACK，可能落入主机仍登记、SDK 已清除的窗口。仅先查询 is_fetched 再 ACK 不能原子消除此竞态。

SDK Window 现在在 clear 时最多保留 64 个确实 fetched、尚未结算的退役 PTS。新增内部版本化 C 符号 `yd_engine_video_ack_v2`，在同一 cache 锁内返回 0=真实解码、1=一次性退役、负值=拒绝；旧 ACK/strict ABI 语义不变。退役路径不调用 pending.ack、不生成反馈或解码指标、不释放新窗口额度。主机仍先验证本 WS 精确 PTS 成员，再按 bool outcome 移除该条映射；不累计解码成功，也不允许重放，退役 ACK 不能启动当前 epoch。worker RPC 同步传输严格 bool，旧业务授权和订阅租约校验保留。

验证：SDK 构建和带 SDK DLL release 构建通过；主机完整回归157通过、7 ignored，无 SDK 完整152通过；独立窗口15项通过，真实 SDK bridge ACK/discard 聚焦1项通过。SDK bridge 验证 clear 后的旧 fetched ACK 返回退役一次、重复/未知拒绝、新窗口额度与指标不变，新 ACK 仍能正常解码；Host ledger 另验证外部退役、失败原子性、重放拒绝和新 epoch 启动保护。日志为 `artifacts/media-p3/v2-external-reset-*`。

新 DLL 的双观众运行 `runtime-20261129T011111688421Z` 完成加入、慢 ACK、FIFO 恢复和退出：两边所有阶段保持同一业务会话、V2、零回退/解码/分片错误，Host 两路 lastRejection=null。但整体仍失败：双正常15.960 FPS、慢阶段10.822 FPS，比值0.67804，恢复阶段14.233 FPS，慢观众退出后快观众继续解码至344。此轮 retiredAcks 都为0，未命中新增 SDK 退役分支；它证明该轮流程正常，不足以声称历史多观众 ACK 拒绝全部修复或竞态已稳定复现后消失。SDK原子回归是新增分支的直接证据，后续仍需更强受控运行。

共享 QoS 最低帧率耦合仍未修复，P5 验收仍失败。所有历史失败保留；默认144 FPS、逐像素画质、输入长尾和 P4–P6 继续推进，未部署、未推送。

新 DLL 的 TURN / 1 MiB/s 迟到 ACK 回归 `runtime-20261129T011240440909Z` 通过：epoch4→5，释放1条旧 ACK，解码23→38，gap/fallback均0、同一业务；Host retiredAcks=1、decodedAcks=37、lastRejection=null。随后非法丢弃回执仍触发预期可靠视频回退并保留业务。该轮验证旧主机退役路径兼容性，不替代 SDK 外部刷新竞态的受控实测。最后补充的 ledger 新 epoch 断言聚焦1项通过，完整157项结果在该断言补充之前。所有本轮进程已退出。

## 用户调整范围：维持共享视频，不做独立编码

用户明确：“独立视频这个不需要”“有慢的就慢慢降就好了，大家一起降”。此要求覆盖原 P5 的快慢观众帧率隔离目标。保持每显示器共享 RustDesk 视频服务和 QoS，慢观众出现时共享码率/帧率逐步降低，恢复后回升；取消独立编码方案和“快观众吞吐不得低于85%”验收门槛。比值仍作诊断记录，不再因共享降帧判定产品失败。ACK 拒绝、解码错误、会话错误、恢复失败仍是需要修复的问题。

此前曾实现 Windows 独立编码开发原型，并在 `runtime-20261129T012130575382Z` 完成一次基础诊断（快观众15.129→17.060 FPS、慢观众15.628→9.238 FPS）；该原型已按用户要求撤回，不属于当前实现或交付。原型代码、开发开关、独立 QoS/通知键、两实例限制和 SDK 适配均已移除，保留历史报告而不部署。保留已有 SDK 外部刷新退役 ACK 修复及其回归；它对共享视频同样必要。后续以共享降级/恢复、业务连续性和其余弱网目标推进，不能恢复独立编码计划。

撤回后共享 SDK 与 Desk DLL release 构建均成功，日志 `v2-shared-video-restore-engine.log`、`v2-shared-video-restore-host.log`。检查实际 SDK 源码和构建入口，已无独立视频开关、scoped QoS/服务键或适配引用；视频 bridge 相比本轮开始前仅保留 ACK v2 修复。多观众 runner 脚本语法检查通过，尚未按调整后的共享验收条件重新实测；既有历史报告不改写。构建进程已退出，未部署或推送。

### 共享降级与恢复的 TURN 基础验收

`runtime-20261129T012641549885Z` 使用撤回独立视频后的 DLL，实际 TURN relay/relay、双向1 MiB/s、默认编码器、请求30 FPS。两独立授权浏览器观看同一显示器的共享视频；只对第二浏览器的真实解码 ACK 延迟1000 ms。新版 runner 每秒记录两边解码状态并发起业务 GET，恢复窗口扩为12秒，要求后半段解码吞吐回到各自基线85%；弱网期间允许大家一起降帧，不设原快观众85%隔离门槛。

- 双正常6秒：两边均16.821解码 FPS；12次查询，最大2.3 ms。
- 慢 ACK 12秒：两边均12.078解码 FPS；24次查询，最大13.2 ms。
- 恢复12秒：两边均15.973解码 FPS，恢复后半段均16.929 FPS，为基线1.00645倍；24次查询，最大5.1 ms。
- 60次查询均200且业务会话一致；各阶段均V2、同一业务、零回退/解码/分片错误。慢观众退出后剩余观众继续解码至543。后续非法丢弃回执仍被拒绝并可靠回退，保留业务。runner退出码0。

SDK metrics 另直接观测共享目标从30 FPS降到15、10 FPS，恢复至30；编码目标4734→4249→2640→1320→660 kbps，随后回升759、872 kbps。这个12秒窗口证明开始回升，不证明目标码率已完全恢复；目标值不等于真实交付带宽或可见画质。后续需延长观察并核对完整码率恢复，以及真实输入长尾、文件并发、切屏、资源上限和剩余P4/P6。此轮业务GET不能替代实际键鼠或文件传输证据，没有144 FPS或像素质量结论。运行已退出，未部署、未推送。

### 延长共享码率恢复观察

恢复窗口现可由 `DESK_ACCEPTANCE_MEDIA_MULTI_RECOVERY_MS` 设为12000..120000 ms（默认12000），阶段记录UTC起止时间。新增 `summarize_shared_recovery.py` 用真实阶段边界对齐 SDK metrics，每阶段及恢复末2秒均要求两个原生连接的样本；输出去身份化的目标时间线、首次达到基线时间、末段是否仍达到基线，并附原始报告/日志及工具SHA256。两项汇总回归验证阶段外旧样本不能混入、曾达到后又降低不能冒充末段恢复，以及缺少第二观众末段样本时拒绝；两项 ACK FIFO hook 回归也通过。

- 60秒恢复 `runtime-20261129T012948153379Z`：整体基础检查通过。基线目标4734 kbps，恢复末段最低4003 kbps，尚未达到基线；明确保留这个未完整恢复结果。
- 90秒恢复 `runtime-20261129T013211271936Z`：实际 TURN relay/relay、双向1 MiB/s、默认编码器、请求30 FPS、共享视频。两观众正常均16.800解码 FPS，慢 ACK阶段均9.400 FPS，恢复90秒均16.954 FPS，后半段均16.988 FPS（基线1.01123倍）。214次业务GET全部200且会话一致，观测最大33.4 ms；视频全程无解码/分片错误或回退。慢观众退出后剩余观众继续解码至1849；后续非法回执可靠回退仍保留业务。runner退出码0。
- 原生目标在慢阶段最低1320 kbps，恢复初期仍有滞后调整；首次回到4734 kbps基线发生在恢复后82564 ms，恢复末2秒两边样本的最低目标均4734 kbps。对应 `shared-recovery-targets.json` 的末段恢复判据为true。保留 RustDesk 原有3秒调节冷却和有条件的150 kbps增幅限制，没有另加快升算法；用时约83秒是本轮编码目标观测，不是解码恢复时间或屏幕呈现延迟。

这补足本机30 FPS请求、慢解码ACK场景的完整目标码率回升证据，不能泛化为真实UDP丢包/所有带宽条件、默认144 FPS或可见画质验收。实际输入长尾、文件并发、切屏/资源上限及其余P4/P6继续未完成。两轮进程均已退出，未部署、未推送。

## 用户新增约束：统一核心流程，停止特殊环境专项扩展

用户明确不希望为 Linux、Windows、macOS、Android 或特殊环境各搞一套处理。
因此停止此前准备推进的原生 NVENC 实验直接 IDR 专项；此专项尚未写入新代码，
没有待回收的构建/测试进程。后续弱网协议、ACK、窗口、共享 QoS 与恢复策略
必须复用同一核心流程，通过现有 SDK 的统一编码器能力接口承接底层差异，
不再增加 OS 条件或实验环境开关来实现另一套弱网业务策略。先审视通用恢复
接口及其能力反馈，再决定共用实现；历史实验不作为正式跨平台支持的证明。
此前共享视频与退役 ACK 修复保持，独立视频方案不恢复。未部署、未推送。

## 通用恢复调度：主机队列丢帧与客户端刷新共用合并策略

发现公共串流路径的实际不一致：客户端 refresh 有250 ms合并窗口，但广播接收 Lagged 分支绕过它、直接调用 SDK，且不更新合并时间。连续队列丢帧可重复刷新共享编码链。这与平台无关。

新增 `src/http/media_recovery.rs::Recovery`，V1/可靠视频与V2共用同一实现。客户端解码恢复请求和主机队列丢帧均先经过同一个250 ms窗口，最多保留一个待执行请求，定时轮询不会凭空产生新请求；V2启动刷新也计入窗口。队列丢帧立即隔离旧接收队列，待执行刷新期间暂停转发视频，避免继续发送已知断链画面；ACK、控制、光标和音频仍由原事件循环处理。SDK刷新、V2账本退役和订阅租约保持原有原子范围。没有新增OS条件、编码器专项或环境开关，C ABI不变。

带SDK主机完整回归159通过、7 ignored，release DLL构建成功。新增两项确定性时间回归覆盖客户端/主机混合请求、连续lag、250 ms边界、单个待执行重试、启动刷新及无幽灵重复。日志 `v2-common-recovery-host-tests.log`、`v2-common-recovery-host-build.log`。

真实验收先保留失败 `runtime-20261129T014051423531Z`：夹具错误地要求四请求必须产生两个可见epoch，等待超时；实际epoch4→5、解码持续至267，无错误/回退。SDK刷新次数不等于投递epoch数，待执行恢复可隔离前一次生成的key，所以不能用这个断言判定丢请求。夹具现要求至少一次恢复、最多两个投递epoch并继续解码；调度次数上界由调度器回归直接验证，不把可见epoch当SDK调用计数。

最终 `runtime-20261129T014240490241Z`（实际TURN relay/relay、双向1 MiB/s、默认编码器、请求30 FPS）通过：四次连续refresh合并后epoch4→5，解码22→34，无gap/回退/解码/分片错误、业务不变；再验证真实迟到ACK，epoch5→6、解码37→52，Host retiredAcks=1、lastRejection=null。非法丢弃回执仍导致预期可靠视频回退并保留业务，查询200。进程退出码0。

此轮验证公共调度器及真实V2控制/恢复，不声称真实主机广播过载注入、V1端到端或四个平台均已实机覆盖。实际输入长尾、144 FPS/像素质量和剩余恢复/codec等目标继续推进；未部署、未推送。

### 默认V1与V2共用同一真实验收流程

验收启动器新增 `--media-wire-version 1|2`，工具默认2保留原调用兼容，manifest记录版本。选择1时产品URL省略 media_profile，真实走产品默认配置，且本轮主机显式关闭V2；选择2才传已有dependency2参数。初次解码、三次refresh、四请求突发、非法控制拒绝、可靠视频回退和业务检查共用一套runner，只按版本核对已有协议字段。V2专用probe拒绝V1配置，避免误称V1已具备V2回执语义。没有产品默认值、传输协议或平台业务逻辑变更。

- `runtime-20261129T014512142586Z`（V1）：实际TURN relay/relay、双向1 MiB/s、默认编码器、请求30 FPS。协商真实v1 WS/cap/critical/normal通道，normal TTL200 ms。三次refresh通过，四请求突发epoch4→5、解码17→29，无gap/回退/解码/分片错误、同一业务。发送不属于V1的media_drop后被拒绝，可靠视频回退继续解码至31，业务查询200且会话不变。进程退出码0。
- `runtime-20261129T014618918539Z`（V2）：同一runner版本验证resume入口；四请求突发epoch4→5、解码16→27，无错误。非法回执可靠回退后，切到WSS再回STUN，保持同一视频WS和业务会话，每次切换refresh后均有新解码（28→29→33），业务200。进程退出码0。

启动器Python语法和runner Node语法检查通过。本轮仅扩展共用验收工具，没有新增系统判断或实验环境开关。补足当前DLL的默认V1基础恢复/回退证据，不能替代实际队列过载、物理输入、144 FPS/画质、完整切屏/资源上限及剩余P4/P6验收。两轮均已退出，未部署、未推送。

## 桌面遮挡已解除：当前默认编码器V2 144 FPS、像素夹具与真实输入

只读核对桌面中心不再为此前的 Shell_SystemDialog 后，重新运行原有完整夹具；没有关闭外部窗口或降低所有权门槛。`runtime-20261129T014936946699Z` 原门槛确认夹具前台、可见、中心 ownedByFixture=true、ownerClass=Chrome_WidgetWin_1、remoteSession=false。此前被遮挡的失败记录保持不变；当前不应继续把系统对话框当作未解决阻塞。

本轮使用当前共用恢复调度DLL、默认编码器（未选原生NVENC实验）、显式dependency2，真实STUN及校准UDP夹具，请求144 FPS。30秒正常动画源143.999 FPS、解码144.033 FPS，通过142 FPS门槛，零解码/分片错误。两次纯色验证对齐了源canvas、实际桌面采样与接收canvas，接收RGB相对源只差约1；静态 text-lines-colors-v1、2160×1040 RGB裁剪的MSE72.8064、MAE2.6066、PSNR29.5091 dB，exact=false（不是逐像素无损或所有内容画质结论）。

真实viewer F4→原生桌面事件→解码标记，每阶段10个样本，逐次验证测试窗口所有权、真实可信事件和业务会话一致。结果如下，单位ms：

| UDP配置 | 实际丢弃/收到 | 按键到应用 中位/P95/最大 | 按键到观测解码标记 中位/P95/最大 |
| --- | --- | --- | --- |
| 0% | 0/766 | 5 / 12 / 12 | 52.9 / 66.9 / 66.9 |
| 5%，seed17 | 49/1058，4.6314% | 13.5 / 109 / 109 | 72.35 / 305.6 / 305.6 |

两阶段均媒体保留、gap/fallback/解码/分片错误为0，真实输入送达和标记正确性通过。每阶段仅10样本，P95等于最大值，不能声称输入长尾已优化或形成稳定分位统计；5%丢包下305.6 ms的观测长尾需要继续定位。解码标记不是屏幕物理呈现，正常链路144 FPS数字也不是5%丢包阶段帧率。

runner整体通过，进程退出码0；日志 `v2-common-default-144-quality-input.log`，runtime保留 media-fps.json、源码/二进制摘要和仅夹具内容的quality参考/解码图。没有并行构建或测试干扰本轮测量，没有新增平台专项处理。后续应利用已恢复的完整夹具继续默认路径丢包/限速恢复与输入长尾对照，以及依赖恢复/codec等剩余目标。未部署、未推送。

## 通用输入路径：省掉正常批次的会话预取往返

定位到每批 `/input/` POST 之前都会额外 GET 访问会话。输入服务端本身在执行前验证访问实例与CSRF，所以前端现使用已绑定的实例和当前CSRF直接发送输入POST；只在明确的 csrf 阶段、可重试且未执行的拒绝后刷新一次令牌并以原请求ID重发一次。权限/实例不匹配、网络错误、执行结果不明均不自动重放；已取消或本地实例已改变时不发送。其他写操作保留原预取流程，输入批次顺序、取消与队列上限不变。没有平台判断、新环境开关或可靠性降级。

新增7项请求级回归覆盖正常单POST、CSRF轮换同ID重试、实例变化拒绝、网络/权限错误不重放、取消、非输入写操作保留预取，以及第二次CSRF错误不再重试。与输入队列/上传聚焦共22项通过；Desk前端完整104通过、1跳过，日志 `v2-input-preflight-browser-tests.log`。未修改Rust或C ABI，无需为此重新构建SDK。

真实对照使用同一当前DLL/其他二进制/runner/50样本input probe；manifest逐项校验唯一不同的摘要为deskApp。旧页面仅撤掉本次优化，快照在忽略目录 `artifacts/media-p3/input-preflight-baseline-21486f64`，不是git旧版本整文件替换。两轮均默认编码器、dependency2、同机STUN、30秒144 FPS、相同静态质量夹具，每阶段50个真实按键，UDP 5% seed17。没有并发构建/单元测试。

| 条件/指标 | 基线 runtime-20261129T015610178090Z | 优化 runtime-20261129T015814971142Z |
| --- | --- | --- |
| 正常解码FPS | 144.011 | 144.008 |
| 0%按键到应用 中位/P95/最大 ms | 4 / 20 / 36 | 2 / 4 / 6 |
| 0%按键到解码标记 中位/P95/最大 ms | 52.45 / 87.5 / 110 | 48.55 / 84.6 / 117.2 |
| 5%按键到应用 中位/P95/最大 ms | 27 / 217 / 297 | 2 / 68 / 229 |
| 5%按键到解码标记 中位/P95/最大 ms | 94.6 / 357.6 / 510 | 67.7 / 442.4 / 605.9 |
| 0%访问会话GET / 输入POST | 115 / 100 | 15 / 100 |
| 5%访问会话GET / 输入POST | 123 / 99 | 23 / 99 |
| 5%阶段实际丢包比例 | 5.2632% | 5.2349% |

访问GET总数包含后台其他写操作的预取，不能全部当成输入专属GET；输入POST可承载多个事件，个数不是按键次数。两阶段GET各减少100次，结合请求级回归证明正常输入少一次往返。两轮均送达/像素标记正确、保持同一业务与媒体、无解码/分片错误或回退，runner退出码0。对照摘要 `artifacts/media-p3/v2-input-preflight-comparison.json`。

结论限于本次单组对照：按键到应用阶段改善，正常144 FPS保持；按键到解码标记P95/最大在丢包阶段反而更高，不能宣称整体长尾已改善或统计显著。下一步需区分原生输入后采集、视频排队和解码段，不继续把所有延迟归到输入HTTP。两轮进程已退出，未部署、未推送。

## 输入长尾分段：修正夹具读回干扰，定位到解码前

新增首次匹配画面绘制时刻及解码提交→输出回调、绘制、观察器等待等记录。先运行 `runtime-20261129T020606151510Z`（通过，143.970正常解码FPS），仍在产品主画布上取像素：5%丢包直接绘制P95/最大256/418.6 ms，绘制自身中位11 ms。注意此前质量/像素检查及反复getImageData会使Chromium将主画布转为软件路径，旧输入数据包含这一夹具条件，不能当作无读回时的正常产品渲染性能。

夹具现改为：正常FPS之后、任何主画布像素读回之前测输入；在独立1×1画布读取同一VideoFrame的中心色，不读取或重配产品主画布。匹配颜色在按键发出前预先armed，记录首次匹配帧提交到产品画布的时间，不把后续Playwright轮询发现时间冒充绘制时间；逐次验证原生真实事件颜色和所有权。绘制/采样hook在finally恢复。采样开销单独记录，仍不等于物理屏幕呈现。

`runtime-20261129T020931245498Z` 通过，正常解码143.999 FPS：5%丢包直接绘制P95/最大655.8/1503.2 ms，解码提交到输出P95 12.9 ms、绘制P95 0.4 ms、私有读回P95 4 ms。最大样本应用101 ms、直接绘制1503.2 ms，解码6.2 ms、绘制0.2 ms、读回0.8 ms。此前并非所有长尾都来自观察器或解码，不能把更换夹具后的数值下降/上升算作产品优化。

进一步新增 `input_frame_timing.mjs`：复用当前V2 wire codec及产品protobuf字段读取器，关联已有host-created UTC与接收器按依赖交付时刻，按PTS仅在内存保留64条数字记录，不保存视频或输出PTS，不改变帧、ACK或转发。无V2时间元数据时只保留通用输入/绘制测量，不伪造主机时间。manifest补充工具和所用codec摘要。

`runtime-20261129T021347396778Z` 通过（正常解码143.993 FPS，默认编码器、dependency2、同机STUN、每阶段50按键、5% seed17，实际5.0737%）：

| 阶段P95 ms | 正常 | 5%丢包 |
| --- | --- | --- |
| 输入到应用 | 3 | 118 |
| 输入到首个匹配帧绘制提交完成 | 51.8 | 763 |
| 应用事件→主机封装 | 49 | 346 |
| 主机封装→接收器按依赖交付 | 1 | 466 |
| 接收器交付→绘制提交完成 | 0.6 | 14.3 |
| 解码提交→输出回调 | 0.3 | 14.2 |
| 主画布drawImage调用 | 0.2 | 1.2 |
| 私有1×1采样开销 | 0.8 | 5.5 |

最长匹配绘制954.6 ms：应用118 ms、主机封装前367 ms、封装到交付466 ms、交付后2.9 ms。另一例输入2 ms、封装前346 ms、封装后497 ms、交付后6.3 ms。由同一样本分段可确认数百毫秒等待在解码前；主机封装前含采集/编码/SDK窗口反压，封装到交付含桥接/传输/重组/依赖等待，不能分别误称纯编码时间和纯网络RTT。整数UTC与单调时钟有毫秒级量化误差，各阶段P95不可直接相加。

V2元数据关联无解析错误，正常阶段gap0、丢包阶段gap1（已恢复），均无fallback/解码/分片错误，业务与媒体保持。run退出码0。历史本轮字段hostEnvelopeToAssemblyMs/assemblyToDrawMs实际指上述依赖交付时刻，代码现改名hostEnvelopeToDeliveryMs/deliveryToDrawMs以避免混淆；仅命名调整后语法检查通过，未另重跑相同硬件场景。

后续重点：接收器对必需帧/缺失参考链当前至少等待800 ms才发恢复信号，需结合上述证据检查稳态恢复等待与SDK窗口反压；保留首个大关键帧的启动保护、可靠输入和共享QoS，不恢复独立编码或NVENC专项。三轮均已终止，没有并行构建/测试干扰测量。整体长尾仍未解决，未部署、未推送。

## 稳态恢复等待候选：保留启动保护，待真实性能对照

六份SDK同步加入当前epoch实际绘制完成标记。V2接收器只有已交付关键帧、当前epoch且未暂停/关闭时才接受decoded通知；新epoch清零。RemoteMediaSocket仅从产品真实mediaDecoded调用转交标记，800 ms gap-release定时器明确传false，不能冒充实际解码。首图、缺失reset和新关键帧仍保留至少800 ms保护；已出画代次的后续必需帧或缺失前序使用原waitMs函数（产品默认300 ms，保持60..800范围）判断无进展停顿。触发的是断链恢复，不产生required帧丢弃回执、不释放SDK额度；原协议、鉴权、共享QoS及输入可靠性不变。没有OS判断或新环境开关。

每份SDK新增5项回归，覆盖仅组帧不代表解码、稳态参考帧与缺失前序恢复、重复通知只恢复一次、新代次/不完整关键帧启动保护、旧epoch与gap定时器不能启动稳态。全部六份浏览器完整回归共630通过、3跳过。Gateway首次检查因嵌入adapter未重建失败；重建后完整重跑通过。viewerui无测试文件、viewerlaunch和edgefront Go回归通过，候选二进制 `artifacts/media-p3/v2-steady-deadline-gateway.exe` 构建通过。原 `v2-resume-gateway.exe` 保留用于基线，未覆盖安装服务。

FPS runner现在记录实际GET到的 `/yoodesk/transport/viewer.js` 字节数和SHA256。manifest中的adapter源码摘要明确标为工作区输入；使用预构建基线时不能把它误认为二进制内实际SDK。基线 `runtime-20261129T022439897875Z` 通过，servedAdapter=3822df48955e594dff3dc23f7ccac84e69d4c1eda488088db7fcab1b9e3a75cd，正常143.986 FPS；50按键/阶段，5%丢包首个匹配绘制P95/最大741/1328.6 ms，主机封装到依赖交付P95/最大598/1037 ms，gap0、无回退/解码错误。

候选性能运行 `runtime-20261129T022656030187Z` 在连接前失败：原所有权门槛发现中心被 Shell_SystemDialog 遮挡、ownedByFixture=false。未发送测试输入，没有候选FPS/输入长尾数据。这不是候选代码失败，也不能声称候选长尾改善。已只读确认对话框重现，并异步请用户关闭；不自动关闭外部窗口或降低门槛，不要重复要求用户处理同一对话框。当前无需桌面输入的工作仍可继续，不将整个目标标记blocked。

无需桌面输入的候选TURN / 双向1 MiB/s回归 `runtime-20261129T022919802567Z` 通过：初次解码3帧时steadyRecoveryReady=true；四refresh突发epoch4→5、解码19→34，真实迟到ACK后epoch5→6、解码36→54、retiredAcks=2、lastRejection=null，无gap/回退/解码/分片错误。非法回执仍可靠回退保留业务，查询200，runner退出码0。此证明实际解码回调接通和基础协议兼容，不覆盖丢包下更短稳态等待的效能。

日志 `v2-steady-deadline-*`；所有本轮进程已退出。候选策略尚缺可用桌面上的同条件性能对照，先完成对照再决定最终保留/调整，不能因单元测试通过把长尾目标标记完成。未部署、未推送。

## 默认编码器丢包与真实绑定拒绝（不依赖桌面输入）

继续在不发送按键、不读取像素的smoke中补证据。loss probe现在允许默认编码器，不再把通用UDP丢包恢复与必须生成非参考帧混成一个前提。若历史manual实验被显式选择，其真实输出/可丢弃分类/非零回执/严格SDK结算要求仍保留，没有将旧严格实验改成宽松通过；本轮未选择或推进该实验。报告scope明确区分通用恢复与选择性丢弃证明。

`runtime-20261129T023239552068Z` 使用候选Gateway、当前DLL、默认编码器、V2、实际STUN prflx/host。配置10%随机UDP丢包、seed7823，观测10001.4 ms，实际丢弃268个数据报、queueDropped=0。loss前解码36，仍在loss期间已达193，结束后193；epoch均5，steadyRecoveryReady=true，gap/fallback/解码/分片错误均0，业务保持。Host required=195、disposable=0、decodedAcks=193、discardedMessages=0、lastRejection=null。没有选择性丢弃证据，不能借此声称可丢弃帧或新超时改善已实测。随后未知回执仍被拒绝、可靠视频回退保留业务，查询200。进程退出码0。

同一个runner复用既有 `DESK_ACCEPTANCE_MEDIA_INVALID_BIND=nonce|peer|flow|replay` 选择，独立运行，保持合法绑定线格式，仅破坏指定绑定值或重放原已消费绑定；不把nonce/peer/flow内容写报告。验证媒体退回可靠视频、继续实际解码、业务会话不变，当前路径仍STUN、UDP代理的浏览器/Native端点组合一致。该观测不是完整载体身份或跨会话攻击证明。

| 模式 | Runtime | 可靠回退后解码计数 |
| --- | --- | --- |
| 错误nonce | runtime-20261129T023533918266Z | 31 |
| 错误peer | runtime-20261129T023644451554Z | 29 |
| 错误flow | runtime-20261129T023719944162Z | 28 |
| 已消费绑定重放 | runtime-20261129T023755252359Z | 27 |

四轮均通过：fallbacks=1，无解码/分片错误，sameBusiness=true，业务查询200、观测端点组合一致，仍STUN。每轮均使用真实鉴权、Native、Desk DLL和浏览器，进程退出码0；脚本语法检查通过。此轮仅改验收工具，未改权限实现或协议，未增加平台分支。完整跨会话/Origin/所有租约矩阵和高负载性能仍未完成。

桌面对话框问题仍等待用户处理，本轮没有再次请求或尝试关闭，也没有再次启动已知会失败的输入性能夹具；上述结果不替代该对照。日志 `v2-steady-default-loss-smoke.log`、`v2-binding-*-smoke.log`，所有进程已退出，未部署、未推送。

## 跨会话资源边界与多HTTP字段票据解析

`runtime-20261129T024215842988Z` 在两独立浏览器上下文/邀请、不同业务会话下通过双向所有权验证：自己的GET为200，对方业务GET为404；自己的空输入批次为400 invalid_request且非CSRF阶段，对方相同空批次为404 not_found。空批次不能产生键鼠事件，未绕过当前桌面遮挡门槛。校准自己的请求后再测对方，避免把无效CSRF误算为资源拒绝。共享视频正常16.289 FPS、慢ACK11.899 FPS，恢复后半段达基线0.9393倍，无回退/解码错误，退出后剩余观众继续解码。此轮证明基本资源隔离，不代表所有跨会话操作已覆盖。

进一步发现公共 `authorize_ws` 只读取第一个 Sec-WebSocket-Protocol HTTP字段，而媒体版本协商已检查所有字段。现新增共用 `stream_ticket_candidate`，收集所有重复字段再调用已有严格票据候选解析器；第二字段的候选不能被忽略，重复/空/超长候选或任一非法HTTP值统一拒绝，先整体校验再消费票据。保持票据优先和显式坏票据不回退Cookie规则，V1/V2及events/stream共用，不改协议或C ABI，不增加平台分支。

新增两项回归覆盖第二字段有效票据、跨字段重复候选、后续空/超长/非ASCII字段。带SDK主机完整161通过、7 ignored，release DLL构建成功，日志 `v2-ws-ticket-fields-host-tests.log`、`v2-ws-ticket-fields-host-build.log`。

真实票据探针在原所有权校验上增加：双向请求对方events/stream票据必须拒绝、自己签发201；正常events票据可打开且只回选固定业务协议，已消费票据重放、stream票据错用events、未知票据及第二HTTP字段中的未知票据均不能打开。原始重复字段仅在本次测试Socket的driver实例中构造，验证确有两字段，未修改产品SDK或全局Header行为。票据不进入URL或报告，异常回选协议也作脱敏，不记录原票据内容。

- `runtime-20261129T025012365063Z` 保留为夹具校准失败：误要求远程Cookie-only WebSocket必须打开；实际Cookie-only未打开，但有效票据能打开。修正为观察Cookie可用性、不强加此假设，不将其当成产品权限问题。
- 正式旧DLL基线 `runtime-20261129T025231131939Z`：第一字段的有效票据可打开，放在第二HTTP字段中的有效票据不能打开，因此失败。旧库使用已保留runtime插件快照，不从当前编译产物猜测版本。
- 修复后 `runtime-20261129T025401833403Z` 完整通过。逐项比对manifest，唯一不同的构建/探针摘要为desk DLL；两角色的有效单字段/第二字段票据均可打开，回选raccess.business.v2，五类拒绝（重放、错通道、坏票据、第二字段坏票据、第二字段重放）均未打开且非超时。对方资源GET/空批次/两类票据申请均404，自己的校准和签发正常；恢复后半段约基线0.9716倍，媒体/业务保持，无解码错误，剩余观众退出后继续，查询200。runner退出码0。

这直接证明合法多字段票据解析的前后差异及相关拒绝；本次远程Cookie-only WS未打开，不能声称已复现有效Cookie下的坏票据回退，更不能泛化为已发现远程越权泄漏。当前修复也使该规则在共同主机解析器上保持一致。最后的回选协议脱敏仅调整报告，语法检查通过，没有另跑相同硬件场景。

所有进程已退出，未部署、未推送。桌面输入性能对照仍待原归属门槛满足，不能用本轮权限成功代替稳态300 ms候选的长尾效能结论；Origin及其余权限/恢复/codec范围仍未全部完成。

## Origin单值检查与直连入口验证

只读确认桌面中心仍是Shell_SystemDialog，未重试物理输入或再次要求用户处理。继续检查公共WS入口，发现 `origin()` 仅取第一个HTTP字段。现明确只允许一个Origin字段；缺失、重复（即使同值）、不可解析值交给原精确Origin规则拒绝，events/stream共用，无OS/编码器分支或ABI变更。新增回归覆盖正确单值、缺失、同值/异值重复、非ASCII值及逗号拼接；完整主机162通过、7 ignored，release DLL构建成功。日志 `v2-ws-origin-fields-host-*`。

最初通过已验证Connector上下文修改原始WS Origin的两轮 `runtime-20261129T030031212726Z`（旧库）、`runtime-20261129T030153211450Z`（新库）均因夹具错误断言失败：原始错误/重复Origin仍能打开。读码确认 `webservice/src/http/mod.rs` 在验证Connector身份并解锁后，已用可信上下文替换Authorization/CSRF/Origin并去掉原Cookie/实例头。这是已有远程授权边界，不是此次Origin修复失败或已发现越权；原始头修改没有触及最终Origin检查。错误探针已从远程多观众probe移除，保留失败记录，不更改受信来源映射。

新增 `lan_origin_probe.mjs` 在同一隔离实例的真实HTTPS直连入口校验：使用本轮CA正常验证TLS，仅在内存读取本轮生成密码、管理Cookie/票据；创建只读本地会话、不发送输入。原始HTTP头数组构造单个/重复/缺失Origin，所有请求仍发往本轮Native地址，invalid.example只是头值，未访问该站点。验证Sec-WebSocket-Accept，协议回选脱敏；每个拒绝后用相同票据正常重试，验证检查在消费票据之前。finally删除只读会话、销毁Agent，清理状态204。不存在跳过TLS或桌面所有权检查。

- 基线 `runtime-20261129T031008578241Z`：正确Origin的Cookie WS为101；错误票据在第一/第二子协议字段均401、不回退有效Cookie。错误单Origin403且同票据随后101。重复Origin却101，并消耗票据，导致其正常重试401，因此失败。
- 修复后 `runtime-20261129T031207340375Z` 完整通过；manifest逐项对比仅desk DLL摘要变化。Cookie正常101，第一/第二字段坏票据均401；错误/重复/缺失Origin均403且未打开，三张票据在拒绝后均可正常101、回选固定业务协议。只读会话删除204，随后两远程浏览器的资源/票据隔离、共享慢ACK降级和恢复也通过，恢复后半段约基线0.909倍、业务查询200。进程退出码0。

该证据证明直连WS头规范化和先Origin后票据消费顺序，不据此泛化为跨站越权利用，也不覆盖远程签名上下文Origin绑定的全部矩阵。工具源码纳入manifest，语法检查通过。所有本轮进程均已终止，未部署、未推送；完整长尾性能对照、剩余权限/恢复/codec验收继续未完成。
## 活跃文件传输切换：子项通过，后续载体检查失败

活跃文件任务的自动载体恢复：增加显式测试选项YOODESK_MEDIA_SMOKE_CARRIER_LOSS=1，要求shared IO + resume；复用已有可靠视频回退后的同一WS与并发8 MiB上传/下载。在两任务仍未结束、STUN载体connected时，仅关闭该隔离浏览器当前RTCPeerConnection，不调用switchTransport切回WSS，观察产品原recover流程。随后仍由原文件任务完成与SHA-256读回验证；没有在夹具中重建或重试文件任务。新增manifest标记供后续运行记录，未增加产品开关/平台逻辑。多编码读码同时确认浏览器、主机帧封装与引擎取帧均限定H264，完整多编码协商仍未接通，不能仅改能力声明冒充完成。

真实 `runtime-20261129T040114626150Z`整轮通过、退出码0：切至STUN时下载进度212498字节，主动关闭RTC前298675字节，两个请求均pending；产品自动切回WSS约22ms，保留同一可靠视频Socket。下载及并发上传后读回均8 MiB且SHA-256正确，68次业务查询200、最大45.4ms，解码161→284、同业务保持，无额外媒体回退/解码/分片错误；后续普通切换与最终业务校验通过。该22ms是同机主动关闭已知载体后的恢复，不包含UDP黑洞/ICE故障检测延迟，不作为公网恢复或全部业务无重复执行证明。签名SID/限额一致，切换窗口仍标记direct-and-switch-window-exempt。合成文件清理、进程终止，2项原计量器回归及语法检查通过，未部署/推送。

### 撤回300ms必需帧恢复候选，统一保留可靠重传等待

结合上一组真实丢包/断流对照，不将更短恢复等待作为已接受优化。六份 `media-receiver-v2.js::tick`恢复所有必需帧/缺失参考链至少800ms无进展等待；已解码代次不再将其缩为disposable的waitMs（默认约300ms）。可丢弃帧仍按原短期限出回执，必需帧不产生丢弃额度。每个真实新增分片更新无进展起点，重复分片不延长等待。decodedEpoch仍保留真实解码诊断语义；报告steadyRecoveryReady=true不再代表启用300ms恢复。未添加OS判断/环境开关，未改变输入重放、共享QoS或鉴权。

六仓库同步调整原5项候选回归并各新增2项，验证实际解码不缩短必需帧保护、缺失参考等待、只恢复一次、可丢弃帧仍短期限过期、真实/重复分片计时差异。完整浏览器Gateway142、Desk115、WebService233、RDP52、SSH52、VNC52通过，共646通过、3跳过。Gateway首轮build-check因adapter未生成失败；重新生成后完整重跑通过。Go edgefront通过、viewerui无测试，六仓库目标diff检查通过。新二进制 `artifacts/media-p3/v2-reliable-deadline-gateway.exe`构建成功。

真实 `runtime-20261129T035743856307Z`整轮passed=true、退出码0：默认编码器/V2/STUN/30FPS，10% seed7823丢弃249个UDP数据报，期间解码33→165，gap保持0、epoch保持5。随后完全断流1104.2ms，丢弃23个数据报、解码停在165且单次业务GET仍pending；解除后426.7ms内通过至少6帧进展门槛（最终180），GET1446.9ms后200且同业务；无回退/解码/分片错误，后续既有非法回执可靠回退及最终业务校验通过。随机负载与时序未受控，此结果证明回退策略的该场景兼容，不是比旧800ms基线更快或物理输入长尾改善的统计证明。所有进程已终止，未部署/推送；完整目标继续未完成，后续不要再以300ms候选作为待发布默认。

短时UDP完全断流验收：在现有随机丢包probe之后增加显式测试选项YOODESK_MEDIA_SMOKE_OUTAGE=1（要求已有loss probe）。真实代理drop全部UDP约1.1秒，在断流开始100ms后仅调用一次浏览器业务GET，确认解除断流前仍pending；恢复后要求解码比断流前推进至少6帧、同一业务/媒体保留、请求成功且无解码/分片错误。finally始终解除drop；只记录计数和时间，不记录请求标识/响应内容。manifest记录outageProbe；语法检查通过，无产品或OS分支变更。calls=1仅证明夹具发起一次GET，不是服务端执行次数或所有业务无重放证明。

候选 `runtime-20261129T035251057931Z`整轮通过、退出码0：10% seed7823随机UDP丢包319个，期间解码29→98、gap0→2、epoch5→10，说明本次实际触发并恢复依赖断链，但并未证明选择性丢帧。随后断流1104.9ms、丢弃30个数据报，断流期间解码停在98且GET pending；解除后约458.7ms内通过解码进展门槛（98→111），GET约1477.6ms后200、同一业务、一次调用；断流阶段未新增gap，媒体保持、无回退/解码/分片错误。

保留旧Gateway对照 `runtime-20261129T035406861851Z`也整轮通过、退出码0：断流1103.5ms、丢弃27个数据报，GET确实pending；解除后约339.5ms通过解码进展门槛（192→208），GET约1340.9ms后200。随机丢包阶段gap仍0、epoch仍5。两轮为真实同机headless/default encoder/STUN，同一app/DLL/Connector与夹具，不是物理输入或画质对照。候选本轮反而刷新更多、断流后门槛更慢，不能宣称300ms候选改善；单组随机载荷/时序未受控，不能给出统计结论。需优先复查更短required恢复等待是否抢占正常重传，暂不将其性能验收通过。所有进程已终止，未部署/推送。

解码器跨重连异步回调：检查P6现状确认引擎初始化明确声明H264偏好/能力、浏览器只解析H264 SPS并配置avc1，当前并未接通AV1/HEVC能力协商，不能把硬件探测或isConfigSupported当作多编码支持。修复 `browser_static/app.js::ensureDecoder` 的生命周期遗漏：能力查询结果/拒绝和decoder error回调都先验证创建时的decoderGeneration及stream身份；旧回调不再改写新连接状态、提示或错误计数。新配置将codecSupported重置为null，查询拒绝仅记录codecSupportCheckFailed，不冒充实际解码失败，也不产生未处理Promise拒绝；当前解码错误仍按既有规则恢复。未等待能力查询阻塞视频、未改编码器重建或OS策略。

新增4项使用产品原函数的VM回归覆盖代次替换、连接替换、真实当前错误及当前/过期查询拒绝；完整Desk浏览器113通过、1跳过，JS语法及diff检查通过。真实 `runtime-20261129T035049326247Z`使用当前app静态资产（manifest记录SHA）整轮passed=true、退出码0：V2实际出画、刷新及突发恢复、可靠回退后WSS→STUN切换和最终同业务查询200通过。该smoke证明基本兼容，不代表真实运行注入了过期回调，也不证明输入长尾性能改善。进程已终止，未部署/推送；P6多编码协商及其他剩余验收继续未完成。

观众重新进入夹具校准：`runtime-20261129T034452736806Z`退出连续性后尝试将原访客storageState搬到新context且不带邀请，60秒内未恢复媒体，整轮退出码1。关闭后的访客授权可在新context复用并非已验证产品约定，该失败不能直接认定订阅泄漏；不改变授权规则。夹具现改为重新签发邀请、正常授权创建新业务，并安装同样的协议观察hook。start.py新增通用 `--desk-max-sessions` 正整数参数，直接配置本轮隔离Host已有max_sessions字段，manifest记录请求值；不新增产品平台策略。JS/Python语法检查通过。

容量重新接纳实测 `runtime-20261129T034734423289Z`整轮通过、退出码0。逐项只读核对本轮global-host/edge-host.json的max_sessions均为2。两观众真实出画并通过共享降级/恢复后，第二观众pending=10时关闭；剩余观众继续出画及业务查询。使用新邀请、新浏览器context的回归观众成功创建不同于原两者的新业务，V2实际解码3帧、无回退/解码/分片错误；原观众解码仍推进至713，同一原业务保持。证明在两活跃会话上限下，已退出会话不再阻止新会话接纳；不等于直接测得全部订阅、SDK线程或内存已回收，也不是长期稳定性证明。最终业务查询200、runner已终止。失败与成功证据均保留，未部署/推送，整体弱网目标继续未完成。

共享慢观众带待发送ACK退出：`multi_viewer_probe.mjs`在既有正常/慢ACK/恢复阶段之后，再启用1秒延迟ACK并观察6秒，确认pending>0后直接关闭第二浏览器上下文，不先flush；随后每秒检查剩余观众健康和业务，共4秒。之前的退出项先排空所有ACK，只证明正常退出。此轮仅加强验收，无产品平台分支或独立编码。

真实TURN双向1 MiB/s `runtime-20261129T034227866142Z`整轮通过、退出码0。第二观众关闭前pending=10、delayed=84、released=74；剩余观众解码581→597→612→628→642，4次查询均200且同一业务，V2媒体保持、fallback/解码/分片错误均0。前面共享恢复后半段为各自正常基线约1.055倍；跨会话所有权、票据和直连Origin既有校验也通过。工具语法与2项ACK夹具回归通过，进程已终止。该结果证明4秒范围的共享视频退出连续性，不证明订阅数量/内存回收、全部资源上限或长期稳定性；这些仍需独立证据。未部署、未推送。

V1兼容切路回归 `runtime-20261129T034100559455Z`通过、退出码0：同一新Gateway及DLL，显式wire-version=1、不带dependency2 profile，初始协议raccess.media-ws.v1。刷新/突发恢复、非法回执后可靠视频回退、WSS→STUN实际切换均保持同一业务与可靠视频Socket，解码继续，无解码/分片错误，最终业务查询200。此证明本次共用SDK改动兼容V1的该路径，不覆盖V1全部弱网/权限矩阵。进程终止，无部署/推送。

修复后的稳态TURN共享限额回归 `runtime-20261129T033929162977Z`整轮通过、退出码0：当前idempotent-switch Gateway、同一DLL、默认编码器、双向1 MiB/s，共享SID并发上传/下载8 MiB，下载及上传读回SHA-256均正确。观测8.7023秒，新下载加新鲜媒体合计9192882字节（媒体804274），低于原预算9496121字节；71次业务查询成功、最大83.6 ms，解码151→280、媒体及业务保持、最终查询200。预算仍按原steady-relay-enforced检查，无直连豁免。本轮进程终止，文件清理完成。另只读确认桌面中心/前台仍是Shell_SystemDialog，未触发物理输入测量，未重复向用户询问；性能候选对照继续未完成。

### 2026-11-29 后续修复：选择当前载体不再重复建立连接，整轮通过

授权准备失败排查：只读CredEnumerate计数为512（未输出凭据名/内容、未删除），结合反复创建隔离身份，怀疑系统Vault容量已满。使用Connector仓库原有lab-capacity + YOODESK_LAB_FILE_CREDENTIALS=1测试能力后，Global/Edge均成功上线；这支持存储容量解释，不等于已取得原失败的原生错误码。未新增产品平台分支。原默认Connector保存在 `artifacts/media-p3/connector-before-lab-capacity-20261129.exe`，测试构建为 `connector-lab-capacity-20261129.exe`，未改安装服务。manifest现记录fixtureCredentialStore；之前未记录该字段的 `033153732882Z`同样显式使用此测试存储。新身份在本轮ignored runtime内独立加密保存，未迁移已有用户身份。

`runtime-20261129T033153732882Z`及`033318033034Z`文件子项通过但再次选择WSS失败；Playwright异常首行分类修正后确认relay connection failed。CDP仅保存数字状态/有界常量，`runtime-20261129T033441972617Z`前三次WSS升级101，第四次429，旧WSS仍存活。源码 `gateway/internal/auth/edge_relay.go` 的run.relay原子门槛只允许一条中继；此时当前载体已是WSS，再选WSS会与自己的有效租约竞争。未放宽该资源约束。

Gateway/Desk/WebService三份resume-session.js同步：仅无在途协商、未取消、session仍attached且请求路径等于activePath时直接成功；丢失载体仍重连，TURN定时凭据替换直接调用switchCarrier不受此判断影响。未改鉴权、业务请求重放或OS策略。浏览器完整Gateway140/Desk109/WebService231通过，各1跳过；相关Go edgefront测试通过，viewerui无测试，Gateway新构建 `v2-idempotent-switch-gateway.exe`成功。

真实修复验收 `runtime-20261129T033736367449Z` 整轮passed=true、退出码0。两个8 MiB合成文件SHA-256校验通过，并发期间两次切换前下载进度163834/440855字节且上传/下载请求均未结束；68次业务查询正常、最大43.5 ms，解码158→278，保留同一可靠视频Socket及业务。随后重复选择当前WSS不增加relay握手数，再切STUN成功，最终业务200。原稳态TURN预算检查未放宽；本轮仅标记direct-and-switch-window-exempt，不宣称直连窗口符合稳态预算。合成文件清理完成、所有runner终止。最新JS/Python语法检查通过，未部署、未推送。该结果覆盖本轮切换问题，不替代仍未完成的性能、长尾及其余矩阵验收。

握手诊断准备：媒体脚本增加CDP relay握手观察，仅记录有界32项的序号、数字HTTP状态、关闭布尔值，URL/请求ID只在内存用于关联，不输出头或帧。`runtime-20261129T032737932557Z`在entry 1 native connection准备阶段失败，未进入该观察；前轮`032549889332Z`是entry 2准备失败。授权夹具随后新增严格白名单状态诊断；`runtime-20261129T032914840593Z`确认entry 1最终serverConnected=false、hasAccount=false、hasAuthorizationURL=false、state=error，因此不是已有账号会话单纯等待网络就绪。Connector源码对应poll失败会清除login并显示固定授权失败提示，具体请求阶段仍未知；不能据此断言网络错误或改成盲目重试消耗型exchange。三个runner均已退出。最新两脚本语法检查通过；产品代码未改，真实WSS协商原因仍待取得成功准备的运行后判断。

后续定位补充：`runtime-20261129T032301031881Z`在并发传输子项失败，旧诊断只归为request-or-stream-failed；不能声称每次文件切换都通过。新增脱敏switchAttempt阶段记录及已知常量错误分类，并为文件子项增加active-switch阶段、异常类型和已完成切换记录，不记录任意异常文本。`runtime-20261129T032415254189Z`文件子项再次通过（两文件SHA-256、68次业务查询、解码159→280），后续失败明确发生在再次选择websocket的negotiate阶段，切换前解码403、业务保持、解码/分片错误0；尚未获取具体协商错误，不能认定为重复载体请求、授权过期或产品缺陷的某一原因。扩充relay常量错误分类后的 `runtime-20261129T032549889332Z` 在authorize.cjs准备阶段失败（entry 2 native connection），未进入媒体脚本，没有media-smoke报告，不计作切换回归结果。三轮runner均已终止。最新脚本语法检查及2项计量器回归通过，真实链路问题仍待定位。

新增shared IO的resume验收入口，复用生产请求包装和现有8 MiB合成文件，不添加产品平台分支。先在WSS启动并发上传/下载，在下载已收到数据且两个请求都未完成时切至STUN再回WSS，检查可靠视频Socket身份、业务与解码连续性，下载及上传后读回均校验SHA-256。切换/直连窗口明确不套稳态TURN预算门槛，原TURN检查仍保留。上传活跃证据是请求尚未结束，并非逐字节上传进度证明。

真实运行 `runtime-20261129T032100244951Z`：sharedIO子项passed=true，两次切换前下载进度209997/428033字节，上传/下载均pending；两个8 MiB文件校验通过，67次业务查询正常，最大37.7 ms，解码155→286，同一可靠视频连接与业务保持。后续原有carrier-switch检查失败，整轮退出码1，不能报告整轮通过。该失败位置仍需进一步定位；报告保留。runner已终止。语法检查与原计量器2项回归通过；未部署、未推送，整体目标尚未完成。

## 持续UDP黑洞的自动恢复：新增通用确认进度检测

真实黑洞基线 `runtime-20261129T040350201080Z`失败：在并发文件任务中保持RTC对象打开，仅经已有UDP代理drop全部UDP，15秒内未自动恢复WSS，最终业务未保持。这与主动close RTC后22ms恢复不同，不能互相替代。夹具增加carrier loss的blackhole模式及manifest标记，不调用手动切回WSS，不重启文件任务。

Gateway/Desk/WebService三份续传SDK加入同一逻辑：从当前attachment观察已交给载体的字节偏移及有效续传ACK偏移；RTC存在未确认已发送字节，且连续无确认进展时，仅退役载体并走原recover流程，保留逻辑mux及去重/重放账本。无进展期限为至少3秒、按本次preface确认实测RTT的4倍留余量（最多60秒），每250ms检查。有新确认推进则重计时；重复ACK不延长；空闲及尚未交给载体的本地排队不触发；WSS不使用这项RTC检测。替换、断开和mux关闭均清除定时器。未增加平台条件、产品环境开关或HTTP业务重试，未改线协议、鉴权及共享限额。

每份SDK新增6项回归：黑洞只退役载体且可重放未确认字节、空闲/本地反压保护、慢但持续ACK进展、高RTT余量、重复ACK、旧载体定时器取消。三仓库完整Gateway148/Desk121/WebService239通过，共508通过、3跳过；Go edgefront通过、viewerui无测试，目标diff检查通过。新Gateway `artifacts/media-p3/v2-carrier-watchdog-gateway.exe`构建成功。

修复实测 `runtime-20261129T040901593822Z`整轮passed=true、退出码0。与黑洞基线的manifest对照仅Gateway及生成adapter输入摘要不同。STUN载体已connected、原8 MiB上传/下载均pending后持续drop UDP，约3368.1ms自动恢复WSS，保留同一可靠视频Socket；两个文件SHA-256正确、原任务完成，68次业务查询成功、最大3373ms，解码153→267、同业务保持。切换窗口仍豁免稳态预算，不宣称公网同等恢复时间，也不证明所有业务在服务器端恰好执行一次。

随机丢包的resume扩展 `runtime-20261129T041048121858Z`在10%丢包阶段触发自动WSS恢复，出现第二次成功101握手；最终快照视频仍解码、无解码/分片错误且同业务，但mediaFallbacks=1，原夹具强制0因此退出码1。该场景尚未完成其余步骤及完整选路验证，不算通过；保留失败记录及显式STUN原严格门槛，不据此放宽整体验收。

另增加outage-only夹具模式，将短断流与随机丢包分开。`runtime-20261129T041312121450Z` resume短断流整轮通过：阻断1103.5ms、103个实际数据报被丢弃，查询确实pending；解除后323.3ms达到解码进展门槛（27→37），单次GET1324ms后200，media保持、fallback/gap均0、epoch仍5。后续可靠回退、WSS/STUN普通切路和业务查询通过。这证明该短暂停顿没有引发媒体回退，不能代替所有随机丢包/高延迟情形。各轮runner终止，未部署/推送；完整目标继续未完成。

## 随机丢包下的续传选路：保留有进展链路，停滞后可靠回退

新增独立 `resume_loss_probe.mjs`，只用于resume随机丢包。保留固定STUN原有不回退/非法回执严格夹具；新probe不伪造回执，而是持续验证真实业务GET、同一业务身份、实际解码、最多一次载体退役及视频回退。有进展时允许保留STUN；若最终回到WSS，必须有一次真实载体退役诊断，可靠视频出画并且业务保持。原混合夹具 `041048121858Z`失败记录保留，不改写为通过。该拆分使不同路径的断言与产品能力一致，不放宽原固定STUN门槛。

三份resumableMux给原onCarrierLost回调增加有界常量原因ack-stalled/carrier-closed，resume-session将其写入原最多40项attempts诊断；不含数据、票据、ID、异常原文。检测/恢复逻辑及线协议未变。每份新增1项物理关闭原因回归并验证停滞原因，三仓库完整Gateway149/Desk122/WebService240通过，共511通过、3跳过。生成adapter及新 `artifacts/media-p3/v2-carrier-reason-gateway.exe`构建成功，工具JS/Python语法及目标diff检查通过。

默认10% seed7823 `runtime-20261129T041807082527Z`整轮通过、退出码0：10秒阶段丢弃375个UDP数据报，解码30→106，恢复阶段继续至159；33次业务查询全部200且同业务，最大1903ms。最终仍STUN、媒体保持、fallback=0、无载体退役、无解码/分片错误。这一轮没有必要切路，不能把它当作自动WSS恢复证明。

独立20% seed7823 `runtime-20261129T041954984456Z`整轮通过、退出码0：实际丢弃83个UDP数据报后，诊断明确STUN lost/ack-stalled→WSS connected，最多一次退役/视频回退；约3431.3ms时采样观察到WSS（不是精确切路用时）。解码28→136（仍在丢包阶段）→189，76次业务查询全部200且原业务保持，最大3315.6ms，无解码/分片错误。配置丢包率是20%；切到WSS后不再走故障UDP代理，所以实际丢包总数小于10%轮，不据此比较吞吐或推断实际百分比。测试参数YOODESK_MEDIA_SMOKE_LOSS_PERCENT仅用于resume probe，整数1..50、默认10，manifest记录请求与工具摘要。

这两轮分别覆盖保留链路和停滞后回退，验证业务连续性，不证明任意丢包模型、画质、物理输入延迟或所有业务恰好执行一次。两个runner均终止，未部署/推送。完整性能、稳定性、剩余资源/权限矩阵及多编码协商仍未完成，目标保持进行中。

## 自动恢复到WSS后的协议撤销与单观众登出

验收工具新增revoke-after-recovery组合：先用真实UDP黑洞触发ack-stalled自动恢复，要求原业务GET成功、WSS可靠视频实际新增至少3帧，再开始16 MiB上传，确认SDK磁盘暂存至少64 KiB且上传仍pending，随后执行撤销。verifyRevocation增加可靠视频模式，仅在该模式检查当前可靠WS关闭；原V2媒体撤销仍检查peer/flows/通道关闭。没有改变产品恢复、授权或平台策略，manifest记录显式测试选项。

保留 `runtime-20261129T042423638497Z`为夹具校准记录：脚本虽退出0，但准备阶段使用async waitForFunction谓词，错误记录约2ms恢复且没有解码进展，不计完整前置验证通过。当前Playwright最小实测async()=>false会直接返回false句柄，未继续等待；已将transport Promise解析移到轮询外，谓词改为同步boolean，并在结果处再断言实际解码进展。搜索本验收目录未发现其他async waitForFunction谓词。以下两轮使用修正后的脚本。

关闭协议 `runtime-20261129T042640839653Z`整轮通过、退出码0：252个实际数据报被丢弃，约3822.5ms完成WSS恢复和新增解码（31→34），原业务GET200、诊断ack-stalled。随后上传已实际写入262144字节仍pending；禁用Desk协议后可靠视频WS关闭，解码在观察窗口停止；上传中止409，后续文件请求403且非超时。恢复协议后旧授权仍401、撤销前未消费邀请401，新邀请登录/能力查询200且新V2视频实际解码；新上下文登录后旧上下文仍401，旧视频未重开。

单观众登出 `runtime-20261129T042821840058Z`整轮通过、退出码0：197个实际数据报被丢弃，约3413.2ms完成恢复及解码30→33，原业务GET200，诊断ack-stalled。登出后该观众可靠视频关闭、上传中止（桥接返回502），后续文件请求401且非超时；旧授权在新上下文登录前后均401、旧视频保持关闭。另一独立观众解码1→55，媒体保持、无新增回退/解码/分片错误、能力查询200。登出只撤销该访问会话，不要求未消费邀请一并失效；原夹具的区别保留。

两轮证明这些撤销动作在自动切路后仍生效，不代表全部授权类型、瞬时截止、线程/内存回收或长期稳定性已验证。JS/Python语法及目标diff检查通过，所有fixture runner终止，未部署/推送。整体弱网改造继续未完成。

## 动态码率更新失败：不虚报成功，不逐帧重试或直接重建

读当前SDK代码确认：普通FPS调整由check_qos直接更新采集spf，不要求修改编码器固定时序或重建。支持动态质量调整时使用原位set_quality；不支持的编码器仍保留原能力判断及已有必要切换路径，不新增OS策略。发现RAM包装层忽略set_bitrate错误却更新缓存，纹理包装层也吞掉错误；服务层还会先提交ratio，因此失败后可被误记为已调整且不再尝试同一目标。

新增通用 `scripts/video_quality_update.rs` 与 `patch_video_quality.py`，在已存在的隔离RustDesk 1.5.1构建树适配RAM/纹理两接口：原生设置失败先返回错误，保留旧缓存；共享服务仅在成功后提交ratio和编码目标码率。失败保留当前编码器及采集，冷却1秒后尝试最新目标，不逐帧重试、不由此触发SWITCH。通过build_engine.py统一接线，无新环境开关、C ABI或线协议变更，不扩展NVENC专项。补丁链顺序检查修正草稿初始化锚点冲突；frame-wait→pipeline→quality连续应用两次后源摘要一致，quality及pipeline初始化各一处。

4项纯状态故障注入回归覆盖成功提交/重复目标、失败不提交/冷却、重试最新目标、目标撤回；独立运行及SDK过滤测试均通过（SDK其他49项本轮未运行）。原生引擎release构建、主机完整162通过/7 ignored、最终release DLL构建通过。旧DLL保存在 `artifacts/media-p3/v2-before-quality-update-desk.dll`（SHA256 06d8f6b25b22c062764fad7f73cf91a24cc4683e913c3bfd00ecc0abf9da4005）；当前DLL SHA256 9e336b1b40a8c869f3978a73422ea31a0d4d0778297ff13bb5866a8bc367d270。Python语法及目标diff检查通过。

真实 `runtime-20261129T044142820032Z` 双观众TURN/每方向1 MiB/s/30FPS请求/max_sessions=2整轮通过：正常双方约14.65、慢ACK约11.99、恢复约14.56解码FPS；慢观众pending=10退出及新观众接纳通过，已有所有权/票据/Origin校验也通过。87条SDK指标中API接受后的编码目标出现600..4734 kbps多个值，WARN日志未出现质量更新失败。这些是编码目标，不是实测带宽或画质。

默认日志级别为WARN，不能用缺少INFO重建消息证明未重建。另以仅视频服务INFO的 `RUST_LOG=warn,librustdesk::server::video_service=info` 跑 `runtime-20261129T044504625354Z`，整轮同样通过。日志确有4次initial quality初始化哨兵且时间均可解析；按4个共享QoS阶段UTC窗口、额外保守放宽1秒时间精度比较，初始化可能重叠均0，整轮switch-to-change-quality及质量更新失败均0。正常/慢ACK/恢复分别约16.14/12.24/15.63解码FPS。摘要 `artifacts/media-p3/video-quality-shared-summary.json`。证明本轮共享降级阶段主编码器未重新初始化，不代表所有驱动或生命周期都不会重建。

两轮都是同机headless功能验收，不是144FPS、物理输入长尾或等画质对照；真实驱动失败未主动注入，错误路径由状态故障注入及原生返回值传播代码验证。两轮进程均终止，未部署/推送；完整目标仍未完成。

## 新观众加入：复用共享编码器的关键帧能力，统一预热保护

发现普通帧及静态补帧各有一处遇到新观众就无条件SWITCH的入口。新增通用patch_video_subscriber.py：在捕获循环统一接纳新订阅，使用已有EncoderApi.request_idr能力发共享关键帧请求，避免普通/静态两路径再次无条件重建。真实支持时保留编码器；接口返回不支持则保留原硬刷新回退，真实错误仍传播。桥接层原waiting_key门槛保持，新观众不会因提前接纳而收到依赖缺失的delta。未修改原生NVENC专门实现，也未做独立编码。

静态补帧在关键帧请求成功后重新开放已拥有画面的编码预算，保留source_ready校验及全部失败计数；不伪造源有效或编码恢复。静态路径真实产出也会更新捕获循环的预热状态。原refresh_allowed按OS区分的逻辑改为统一编码状态规则：已提交输入但异步编码器尚无输出时等待预热，未投输入、已出包或同步编码器保留原刷新路径。2项预热回归独立及SDK过滤运行通过（其他53项SDK测试本轮未运行），主机完整162通过/7 ignored，原生引擎和DLL release构建通过。补丁链连续重复应用通过，最终再应用也未改变已构建源摘要；上游静态补帧单元夹具显式补上调用者的订阅接纳步骤，这些上游测试未在本轮单独执行。

真实默认编码器双观众 `runtime-20261129T050540594644Z`整轮通过、退出码0：与参考 `runtime-20261129T044504625354Z` 的manifest逐项比较仅Desk DLL摘要不同；同机headless/TURN/双向1 MiB/s/30FPS请求/max_sessions=2，同样的加入、慢ACK、恢复、待ACK退出及新观众重入流程，INFO初始化哨兵从4次变为1次，成功共享关键帧请求12次、hard refresh切换0次。共享恢复后半段约各自正常基线1.018倍，退出时pending=10，新业务重入和原观众继续出画通过，所有权/票据/Origin原检查通过。仅说明该次能力路径的产品级初始化减少，不作为硬件内部状态、画质或输入时延提升证明。

使用原有software选择的 `runtime-20261129T050750012759Z`也整轮通过、退出码0：当前软件编码接口没有直接IDR能力，直接请求成功计数0、原硬刷新回退13次、初始化14次；共享恢复比例约1.039，退出及重入正常。这是能力不足时的既有回退验证，不是新建平台专用策略，也不能说软件编码本身物理上不支持IDR。摘要 `artifacts/media-p3/video-subscriber-summary.json`；当前DLL SHA256 8562475b95604c999dcae48cdbc1e9685670cdf37bfaf91c78b45fa6f6bd9322。

Python语法和目标diff检查通过。两轮runner均终止，未部署/推送。物理输入、144FPS弱网对照、剩余稳定性/资源矩阵与多编码协商继续未完成，目标保持进行中。

## 通用FFmpeg RAM关键帧能力：软件路径也不必因新观众重建

先用上一节DLL复验文件黑洞组合 `runtime-20261129T051305120438Z`，整轮通过：自动回WSS约3439.6ms，两个8 MiB文件校验正确，70次业务查询成功、解码149→282且同业务。只读确认桌面中心仍是Shell_SystemDialog，未运行物理输入/144FPS对照，未重复请求用户处理。

针对软件接口原先没有request_idr而重建的能力缺口，新增patch_ram_keyframe.py，在隔离hwcodec/RustDesk构建树接入通用FFmpeg RAM方法：实际编码上下文必须为H.264，且确有forced-idr选项；不存在则返回不支持、保留原回退，设置失败返回错误。成功后仅标记下一次实际接受的输入为I帧，利用forced-idr语义生成IDR；连续请求合并，输入拒绝不消费标记，接受后清除，恢复调用方原pict_type。不按编码器名称、厂商或OS分支，不增加产品环境开关或NVENC专门参数。新增仅为内部静态C绑定/Rust方法，公开插件/引擎C ABI及传输协议未变。同步纠正桥接层“请求关键帧”被写成“主动重建”的注释及共享QoS说明。

扩展原SDK软件回退回归：失败硬件后仍保留H264；在同一个libx264实例中实际编码合成中性YUV，先验证启动IDR，再连续请求两次，随后验证只有一张IDR（NAL type5）、包内具备SPS/PPS（type7/8），后续恢复普通帧；无效句柄返回负错误而非能力结果。SDK该项真实编码回归通过（其他54项未运行），原生引擎release构建、主机162通过/7 ignored及DLL构建通过。未主动注入驱动异常或avcodec_send_frame拒绝；相应控制路径由代码返回值处理，不冒充已实测。适配器重复应用不改变已构建源摘要，Python语法及目标diff检查通过。

真实软件共享轮 `runtime-20261129T053125201738Z`整轮通过、退出码0：与前一软件轮 `runtime-20261129T050750012759Z`的manifest逐项比较仅Desk DLL摘要不同，Connector虽路径不同但SHA256相同。同样的加入、慢ACK、恢复、退出及重入流程，初始化14→1、硬刷新13→0、成功共享关键帧请求12次。新观众真实WebCodecs解码成功，旧观众继续，共享恢复比例约1.056，pending=10时退出和新业务重入正常。摘要 `artifacts/media-p3/ram-keyframe-summary.json`；初始化计数不是吞吐、画质或端到端延迟比较。

新接口组合的真实软件文件黑洞 `runtime-20261129T053804955993Z`也整轮通过：约3359.9ms自动回WSS，同一可靠视频及业务保持，原上传/下载任务的两个8 MiB文件校验正确，69次业务查询成功（最大3357.4ms），解码148→261。此轮覆盖新通用接口后的弱网组合，不泛化为任意故障检测时间。所有runner终止，未部署/推送；完整目标仍未完成。

## P6基础：原生取帧实际格式标签贯通，不启用未经协商的编码

原来SDK只提取H264s，其他已知编码消息会被忽略；原C Frame没有格式字段。新增版本化内部yd_engine_poll_v2，沿用原Frame布局，单独输出u32格式标签：H264=1、HEVC=2、AV1=3、VP8=4、VP9=5。标签来自上游protobuf编码字段，与数据在同一缓存锁内取出；缓冲不足或参数非法不消费队列、不标记fetched。原yd_engine_poll和旧布局保留且仅允许H264，不能把其他格式误标为H264。消息提取保留原批次聚合语义；空包不作为视频进展。本阶段不承诺不同编码的多图/多PTS批次解码已处理。

主机worker增加独立poll_v2操作，输出真实格式并严格校验已知标签、key/PTS、非空数据等；未知/缺失/错误类型不默认H264。格式表在SDK与主机共用一份纯Rust定义。新版轮询仍使用8项媒体配额，新增溢出断言验证不占输入/ACK/文件通道；登录窗口已有轮询白名单同步允许新操作。原worker poll操作保持兼容。直接原生路径用类型化校验，不额外走JSON中转。公开插件ABI和原Frame布局未改；这里的接口v2与媒体V1/V2是不同层次。当前业务仍明确仅协商H264，其他格式在转发前拒绝，而非假装已支持。

4项原生元数据回归通过：上游5种消息字段映射、合法/未知标签、取帧格式与数据一致、旧接口边界及失败不消费；均为元数据/缓存向量，不是HEVC/AV1真实编码解码。SDK其他55项本轮未运行。主机完整166通过、7 ignored，涵盖新增回复校验和共享媒体配额；原生引擎与最终DLL构建通过。宿主dynamic_plugins回归1通过（独立VNC/RDP DLL的宿主兼容检查，不是Desk多编码实测），目标diff检查通过。当前DLL SHA256 854e0591b1af76e5218245b4938c199069a6ad256344bb8a25aed22d1893205e。

真实V2文件黑洞 `runtime-20261129T060603260124Z`整轮通过、退出码0：约3406ms自动回WSS，两个8 MiB文件校验正确，69次业务查询成功（最大3361.7ms），解码162→292、同业务/可靠视频保持。真实V1 `runtime-20261129T060841058956Z`也整轮通过：原产品profile、刷新/突发恢复、可靠回退、WSS/STUN切路和业务查询正常。两轮证明带格式取帧与当前H264 V1/V2兼容，不证明其他编码已可用。

后续仍需接浏览器实际解码能力、所有共享观众交集、引擎编码选择与订阅退出、格式变化时的参考链/ACK代次，以及各编码实际出画和同画质带宽验证；不能仅加标签就宣称P6完成。所有runner终止，未部署/推送，完整目标继续进行。

## P6原生共享能力交集：旧订阅保持H264约束

新增video_negotiation.rs，明确区分观众共同解码集合与当前可编码集合：共同集合保留真实客户端能力，不因编码器暂时不可用而伪改能力；选择只在双方交集中进行。兼容的明确偏好可选中相应编码，偏好冲突或无偏好时确定性保留H264优先，顺序无关。无共同可用编码时拒绝新接纳，既有观众及选择不变。旧yd_engine_subscribe明确以H264-only参与，原SDK保留ID1的偏好记录改为代表所有本地订阅的聚合能力，而非固定限制所有未来订阅。退出实际取消订阅后重新计算剩余集合。

内部版本化yd_engine_subscribe_v2与yd_engine_video_codecs_v2使用u32掩码（H264=1、HEVC=2、AV1=4）及格式标签偏好（0=自动），严格拒绝未知位、空集合、集合外偏好。能力更新不兼容时不提交；一致且无需调整时不发额外刷新。此接口目前尚未由主机/浏览器协商入口调用，旧公开业务仍H264，不等于HEVC/AV1已启用。

原生接收按订阅能力过滤过渡期间不支持的编码，仅释放SDK取帧等待，不伪造浏览器解码。实际格式改变时清理旧队列/关键帧、退休旧fetched证明并重新等待key；旧ACK只可按原有retired规则忽略一次，不增加新格式解码反馈。最终SDK向量验证这些缓存/确认边界，并非真实多编码解码。浏览器媒体代次/解码器切换仍需后续接通，不能用原生缓存处理替代它。

4项最终规则回归通过：旧观众加入约束及离开恢复偏好、无交集/编码不可用拒绝、偏好顺序无关、非法掩码/偏好；增强的格式切换/退休确认回归1通过（SDK其余测试未运行）。主机完整166通过、7 ignored，原生与DLL release构建通过。一次中间主机构建被过期SDK检查拦截，最终完整重建后通过；build.rs同时补齐本阶段及前面新增helper/适配器/原生源的跟踪，避免将旧静态库误连新源。当前DLL SHA256 b7fd0387b61e0e6bdd0c250bf8c9da6e6c6fd897ec7545f24b568786a183444c。

真实旧H264观众兼容 `runtime-20261129T063429691699Z`同机TURN/双向1 MiB/s/30FPS请求/max_sessions=2整轮通过、退出码0：两观众出画、共享慢ACK降级、恢复（后半段各自基线约1.034倍）、pending=14退出及新业务重入成功，最终业务200，既有资源/票据/Origin检查正常。证明旧调用在新的原生汇总逻辑下兼容，不是HEVC/AV1共享切换或跨格式画质证明。

目标diff检查通过，runner均终止，未部署/推送。后续仍需主机/浏览器能力与选择接线、格式变化时的媒体代次和批次确认、真实不同编码出画及带宽画质对照；完整弱网目标保持进行中。

## P6主机封装与V2代次：不将新格式误当H264或可过期帧

主机共享格式表移至不依赖原生feature的desk模块，新增proto/video.rs按已知编码类型封装/读取冻结protobuf已有的H264s/H265s/Av1s字段。原生业务循环直接消费带格式取帧结果，但公开订阅尚未完成浏览器协商，因此仍明确限制H264；未经协商的其他编码不会转发。空包、负PTS和本阶段不支持的格式不伪造H264。未修改历史v1消息定义或公开客户端默认配置。

V2中继不再只读取H264字段，按实际格式取得key/PTS；只对H264调用已有非参考证明，HEVC/AV1即使被传入disposable提示也只能记为必需帧。StreamV2记录已接纳格式，格式变化必须由已持有的关键帧开启；借用原每关键帧新epoch规则重置代次解码确认，未持有/重复帧不改变格式及身份，非关键帧切换拒绝。继续保留一次仅一条编码记录限制，不声称不同编码的多图/多PTS批次已处理。媒体V1仍维持H264专用兼容路径，不给未知编码套用旧过期规则。

新增冻结消息格式往返、空/不支持包拒绝及跨格式关键帧/代次/所有权/非过期断言，主机完整169通过、7 ignored；最终DLL release构建通过。新增中继用例首轮因复用描述帮助函数的固定payload断言失败，修正测试载荷后完整重跑通过，保留初轮日志。宿主dynamic_plugins回归1通过（独立VNC/RDP兼容，不是HEVC/AV1解码）。目标diff检查通过。DLL SHA256 4fbccd817e326b09c999e251799e132bee3093ddb065b537f52c52d74a64bfd8。

真实H264 V2组合 `runtime-20261129T065201267356Z`整轮通过、退出码0：文件传输中UDP黑洞约3379.2ms后自动回WSS，两个8 MiB文件校验正确，69次业务查询成功（最大3289.9ms），解码153→265。真实V1 `runtime-20261129T065400162776Z`也整轮通过，刷新、可靠回退和WSS/STUN切路正常。证明当前H264业务兼容，不是新编码实际出画、画质或时延提升证据。

所有runner均终止，未部署/推送。仍需把主机订阅能力接口与浏览器实际能力接通、实现HEVC/AV1配置及解码，并验证真实跨格式切换/批次确认和带宽画质；完整目标保持进行中。

## 浏览器格式配置初步回归

浏览器按冻结protobuf字段识别H264/HEVC/AV1，新增HEVC SPS及AV1序列头的配置提取，不按系统名分支。不同格式不能借用旧解码器；同格式无新配置时可复用。新增合成序列头、截断头、非法OBU及跨格式复用回归，更新旧解码生命周期夹具。全量首次执行发现连接测试仍以已改名的中文注释为截取终点，导致14项夹具语法错误；修复边界并加断言后，全量128通过、1跳过，node语法检查通过。日志artifacts/browser-codec-tests.log。

这里只验证元数据与生命周期，不是HEVC/AV1真实解码；尚未启用新编码协商。仍需真实编码输出、共享能力交集接线、格式切换及画质带宽验证。没有部署或推送，完整目标继续进行。

## 实际浏览器AV1合成出画与protobuf边界

新增scripts/video_codec_probe.mjs，用安全来源的headless Edge对合成色块编码，经产品实际videoConfig解析，再用解析结果配置WebCodecs解码；不记录视频内容。真实AV1输出4张、解码4张，解析av01.0.00M.08及320×180正确；当前浏览器HEVC编码能力为false，该项未验证。结果artifacts/browser-codec-probe.json。此处不是原生SDK输出、跨格式业务切换、桌面FPS或带宽画质证明，公开协商仍未启用新格式。

浏览器protobuf读取补充声明长度、固定字段长度、合法field编号和安全整数边界，避免截断数据被静默subarray接受；格式字段/多片拼接/不支持格式/混合编码及非法字段新增5项回归。ensureDecoder在尺寸变化且缺少序列头时保留原实例，不再重建并用null codec配置。最终前端全量133通过、1跳过，语法与diff检查通过。原生多图多PTS仍使用原聚合语义，待后续解决，不把当前向量当作批次ACK证明。未部署/推送，完整目标仍进行中。

## 主机/worker版本化订阅与能力更新接线

主机EngineBackend新增subscribe_v2与video_codecs_v2，调用已有SDK版本化接口；旧subscribe入口与H264约束保留，共用原权限提示/订阅结果/输入启用路径。worker增加对应操作及登录窗口白名单；能力掩码、偏好和订阅数值严格解析为u32，不允许截断溢出。新能力API要求正连接ID；display转换为i32时检查溢出。没有新增按OS区分的弱网策略。

RPC仅在subscribe_v2成功时登记当前worker代次归属；能力更新沿用已订阅连接检查，失败订阅、退出及worker替换不会授权后续更新。新增能力正负向向量，完整主机170通过、8 ignored；其中新增独立进程归属用例另行显式执行1通过，覆盖真实EngineBackend序列化、订阅失败、退出及换代拒绝。宿主dynamic_plugins 1通过（VNC/RDP宿主兼容，不是Desk新编码出画），release DLL构建成功、diff检查通过。DLL SHA256 c4badc55af01c9bdd52d1d72383c998303908f972c29b4f1feba3e08c5e2e94d。

新DLL真实H264 V2组合runtime-20261129T071238480194Z通过、runner退出0：UDP黑洞下自动可靠回退、8MiB上传及下载校验正确、68次业务查询成功（最大3429.5ms），解码156→272，业务会话及可靠媒体保持。日志artifacts/host-codec-capability-{tests,ownership,build,dynamic,smoke}.log。此轮仍通过旧H264业务入口，不是已接通浏览器能力，也不是原生HEVC/AV1验证。浏览器协商、原生多图批次/ACK、真实跨格式切换及带宽画质仍未完成；未部署/推送，完整目标保持进行中。

## 原生合成码流到浏览器：AV1真实错误与统一软件偏好回退

新增SDK显式ignored测试export_synthetic_native_codecs_for_browser，要求YOODESK_SYNTHETIC_CODEC_OUTPUT输出目录：同一scrap Encoder API分别使用libx264/libx265/AOM编码64×64中性色块，每种32条真实冻结protobuf消息，各32条编码记录。测试1通过、63过滤；内容只保存在忽略的artifacts/native-codec-synthetic，不包含桌面或凭据。新增scripts/native_video_codec_probe.mjs经产品实际protobuf及码流头解析、WebCodecs检查输出数量/尺寸/时间戳。

默认浏览器配置实际H264 32→32；HEVC解析hev1.1.6.L30.90/64×64正确但浏览器isConfigSupported=false，未实测HEVC出画；AV1虽报告支持av01.0.00M.08，却真实Decoding error，不能用能力查询成功代替出画。保留失败native-codec-browser-probe.json。对同一批AV1数据显式prefer-software后32→32且时间戳核对通过（native-codec-browser-software.json），证明本例码流可解码，默认实现选择有兼容问题。

产品ensureDecoder现仅在实际解码错误后，对该业务会话/精确codec字符串记住prefer-software，刷新请求仍走原共享关键帧路径；初次不强制软件、不按OS分支，不影响其他codec。旧代次/流错误无法修改选择，新业务创建清空偏好。产品实际ensureDecoder恢复探针native-codec-browser-recovery.json验证H264 32张正常且不回退、AV1失败后软件偏好32张真实出画；HEVC仍明确未支持。该探针只重放合成关键帧序列，不冒充真实业务自动跨编码切换或输入/FPS验收。

最终前端133通过、1跳过；原生静态库完整重建、主机170通过/8 ignored及DLL release构建成功，diff检查通过。DLL SHA256 ae1340d8b1fc912c74277e020df5b061926bb08dd67609c5752ca305215b4fb0。最终DLL的真实V1兼容runtime-20261129T072115024991Z整轮通过、runner退出0：刷新、可靠回退及WSS/STUN切路正常，业务查询200且同一业务。日志artifacts/native-codec-v1-smoke.log。浏览器能力协商、V1格式约束、共享降级/升级、多图多PTS批次ACK及画质带宽仍需继续；新格式未加入公开业务协商。runner已终止，未部署/推送，完整目标保持进行中。

## 原生多图批次分离与独立取帧身份

encoded_pictures_from替代原来整条消息拼接/最大PTS：只合并相邻且PTS相同的编码片段，不把不同PTS的图片合并或合并其key标记。负PTS、过大数据及过多图片拒绝。接收线程按图片分配原有本地单调PTS身份，逐张进入poll/host封装；启动时只保留首个key及之后的图片。源时间仍映射为现有本地身份，不宣称任意B帧展示时钟完整支持。

Window新增整批预留：先验证图片数、字节、严格递增身份，全部通过才提交；失败不留下半批。整条源消息仅返还一次SDK fetched额度，各图片分别需要真正host fetched才可参与原有累计解码ACK，不能用批次最后一张伪造未取出的图片已解码。超出队列额度时走已有共享刷新，非法视频不再悬置源额度。浏览器拒绝仍含不同PTS的多图消息，避免把它们错解为一张；新主机输出已逐图封装，同PTS参数片段保持兼容。

同时把源时间检查放到格式接纳之前：迟到旧格式不能先清空当前队列及fetched证明再被拒绝。原生格式分片/多PTS、原子预留/独立fetch、过期跨格式三项过滤回归均各1通过（其余SDK测试未运行）。扩展显式合成导出，把每种编码32张图片合成16条双图批次，再经产品同一拆分函数恢复逐图消息；真实H264及AV1每种32张全部出画，直接软件模式的时间戳/尺寸核对通过，产品ensureDecoder恢复模式也通过，AV1保留已验证的软件偏好回退。HEVC解析正确但当前浏览器四种hev1/hvc1配置探测均不支持，仍不声称真实HEVC出画。

证据artifacts/picture-batch-{codec-tests,window-tests,stale-codec-tests,synthetic-export}.log及picture-batch-browser-{software,recovery}.json；内容只来自合成画面。最终前端134通过/1跳过，原生库重建、主机171通过/8 ignored及DLL构建成功；DLL SHA256 62fa0d9db9f0382be7dd69093d73383c86edb5d924ca695b4e45ba230f42632d。完整目标尚未完成，浏览器能力协商、V1格式约束、真实跨编码共享切换、带宽画质及完整稳定性矩阵仍需继续。

最终DLL真实双观众TURN验收runtime-20261129T073322387311Z通过、runner退出0：共享慢ACK/恢复、pending=9退出、新业务重入和原观众继续出画正常；恢复后半段约正常基线0.995倍，最终业务200且同业务。这是同机headless功能及恢复检查，不是144FPS/输入长尾或多编码共享切换。真实V2黑洞/文件组合runtime-20261129T073516655234Z也通过、runner退出0，两个8MiB文件校验及业务连续性通过；日志artifacts/picture-batch-{multi,blackhole}-smoke.log。两轮runner均终止，未部署/推送，完整目标继续进行。

## 共享协商业务接线：真实AV1/H264交集切换

现有SessionCreate.options.video_codecs在Desk运行时接通：省略仍为旧H264-only；显式列表仅接受h264/hevc/av1、1至3项且不重复，首项表示偏好，不接受RFC profile字符串冒充格式。列表进入原生subscribe_v2参与既有共享交集，Host按该会话声明过滤实际取帧格式，不再无条件限制所有新订阅为H264。非原生后端必须在列表中具备H264。新V2正反向向量protocol/vectors-v2/desk-video-codecs.json已由Rust测试实际执行；兼容决策见docs/video-codec-negotiation.md，未修改历史v1布局或字段。

V1媒体仅允许省略能力或显式H264-only会话，多格式会话的V1请求返回409，不能把AV1套入H264过期规则。可靠business视频路径按实际字段读取H264/HEVC/AV1，保留同一业务及原流控。浏览器仅在显式dependency2 profile探测WebCodecs，2秒超时保留旧订阅路径；候选按AV1/HEVC/H264偏好，仅声明实际supported者。显式无可用格式不创建会话；无API和其他profile保持旧行为。client_features同步实际声明。能力查询成功仍不作为真实解码证明，实际失败的既有软件偏好回退保留。

最终主机173通过/8 ignored、前端139通过/1跳过，宿主dynamic_plugins 1通过，DLL构建及两仓库diff检查通过。DLL SHA256 146ae6b2da83edbedf657608e51632188d34a181079532f012d762f05a25d98d。协议AGENTS要求的scripts/check_docs.py及其引用agent/design文档在本工作区缺失，rg全工作区未找到，不能声称已跑该检查；本次协议语义由运行时向量、单测及真实验收覆盖。

首轮V2基础runtime-20261129T074418054965Z通过，但旧报告未记录codec，不能单凭它宣称AV1。补充仅含codec字符串的验收元数据后，混合能力首轮runtime-20261129T074613589707Z失败：试图用Playwright HTTP route改第二位观众POST，但业务HTTP在内部传输里，不触发route，legacySubscriptions为0，等待H264超时；保留失败报告，不算产品切换验证。改用第二浏览器isConfigSupported能力夹具，明确只支持H264并断言探测实际执行，不拦截业务或伪造解码。

最终runtime-20261129T074829247820Z整轮通过、runner退出0：主观众av01.0.12M.08（decoded=35）→H264-only观众加入后的共享avc1.4D4032（55）→旧能力观众pending=15退出后的av01.0.12M.08（605），无解码错误、同业务。包含共享慢ACK降级/恢复、所有权/票据检查和新业务重入；最后AV1可靠回退1次后decoded=688、错误0、仍同业务，控制200。该夹具模拟H264-only解码能力，不能说测了完整旧版本浏览器。真实V1兼容runtime-20261129T075038037712Z也通过、runner退出0，实际avc1.4D4032、业务200且同业务。

当前AV1真实黑洞组合runtime-20261129T075153735482Z通过、runner退出0：实际av01.0.12M.08，8MiB上传/下载均校验正确，解码136→245，65次业务查询成功（最大3357ms），控制200且同业务。日志artifacts/codec-negotiation-av1-blackhole.log。以上runner全部终止，未部署/推送。

HEVC真实解码、持续失败后的能力缩减、AV1同格式入场直接关键帧能力、等画质带宽/性能、物理输入及稳定性资源矩阵仍需继续，不标记完整目标完成。

## 持续无输出失败：同业务缩减解码集合并共享回退

原生后端在supported_features声明desk.video.codecs.reduce；新客户端看到声明后才会发送现有endpoint/上的video.codecs动作，不新增路由、不改变历史v1资产。HTTP沿用所有权、CSRF、租期并要求screen.view，允许只看观众降低自身能力。会话保存原始声明和当前缩减集合，保持Host静态格式许可作为过渡包上界；缩减不得扩大、清空或仅重排偏好，完全相同列表幂等返回changed=false。旧省略声明不可改写。SDK选择/更新成功后才提交当前集合；不兼容失败保持旧状态。端点严格拒绝conn等额外字段。

浏览器首先按原逻辑尝试软件解码；只有同格式连续无真实输出、软件也失败且有其他已声明格式，才把该格式在此业务中标为失败，并发送一次集合缩减。真实解码输出清零连续失败计数，避免把分散的弱网错误误当成不可解码。过渡期失败格式不解码、不伪造ACK，实际接收字节仍计入带宽统计；新格式key由共享编码器提供。迟到HTTP响应以业务ID及流引用保护，不修改替换业务或刷新旧流。没有OS/厂商规则或独立编码。

desk-endpoint-v2.schema.json候选动作同步Desk/Gateway/WebService/VNC/RDP/SSH六份。共享正反向向量protocol/vectors-v2/desk-video-codec-reduction.json由Rust运行时解析及六份AJV契约测试共同执行，含扩大、重排、空集合、重复、未知字段及旧声明拒绝。最终主机174通过/8 ignored，前端148通过/1跳过，release DLL构建、宿主dynamic_plugins 1通过；Node语法、Python预检和六仓库diff检查通过。DLL SHA256 0b62ab9eff5a83e6f06f267fd88c880b6daee0362780502b6eaa05ebb6e75b91。文档检查脚本缺失仍同上一节，不声称执行过。

新增codec_failure_probe.mjs仅在验收注入真正异步错误，不伪造输出/ACK，保留真实H264解码器。单观众runtime-20261129T080425606529Z通过：两次AV1错误（默认/软件），一次集合缩减，H264真实出画，原业务不变，随后可靠回退出画计数36、业务200。双观众runtime-20261129T080651272081Z通过：双方先真实AV1出画，之后仅主观众注入失败；两方共同切H264，未故障观众错误0且业务不变。

边界首轮runtime-20261129T080913288950Z因夹具期望跨会话403而失败，实际为既有DeskSessionManager.find隐藏资源的404；当时已恢复H264、错误仅两次注入、同业务。按源码修正为精确404，保留失败报告。最终runtime-20261129T081113032339Z全轮通过：注入2、缩减1，主/另一观众均avc1.4D4032，另一观众真实decoded=6、错误0、同业务；重复提交200/changed=false，扩大集合400，未知conn字段400，跨会话404。后续刷新/可靠回退/切路保持H264、decoded=44，最终业务200且同业务。新运行manifest记录故障模式及helper摘要；普通模式仍要求decodeErrors=0，注入模式精确要求2，不重置错误计数掩盖新增错误。

最终无故障V1兼容runtime-20261129T081236341622Z通过、runner退出0，实际H264、初始解码错误0、业务200且同业务。所有runner均终止，未部署/推送。

此节验证持续无输出且存在共同替代格式的回退，未验证任意驱动故障或同时文件传输中的缩减。HEVC出画、AV1直接关键帧、等画质带宽/性能及完整稳定性资源矩阵仍未完成，目标保持进行中。

## 本次暂停快照（2026-11-29）

用户再次明确要求写交接后停止。当前停止开发、测试、部署和推送；所有已启动的本轮 runner/构建句柄均已确认终态，没有待继续轮询的任务。未提交的既有改动全部保留，不清理、不回退；未修改已安装服务或 E:/YooDesk。恢复开发必须由用户明确指示。

### 最后一组未完成的改动：AV1 直接关键帧

- 新增scripts/patch_aom_keyframe.py，接入scripts/build_engine.py，并在build.rs跟踪适配器及实际AOM源，防止旧静态库误连。只在忽略的构建树适配上游，不修改参考检出。
- 使用libaom公开的AOM_EFLAG_FORCE_KF，标记下一次实际接受的输入；重复请求合并，验证长度或编码调用失败时不消费标记。实现已有EncoderApi.request_idr能力，不增加OS/厂商分支、不改变公开插件ABI、不做独立编码。
- desk-engine/src/video_codec.rs新增同一实例实际编码回归，并扩展显式合成导出：第16张输入前请求关键帧两次，保留从此关键帧开始的新解码器夹具。scripts/native_video_codec_probe.mjs记录freshKeyStart。
- 原生video_codec::tests串行运行3项通过，64项过滤：AV1请求/重复合并/拒绝输入后保留请求、显式合成导出、原有H264软件回退与直接IDR。日志artifacts/aom-keyframe-native-tests.log。
- 浏览器实际软件解码探针通过：中途请求的AV1关键帧开始，完全新的解码器真实输出后续16张，尺寸/时间戳一致；原完整及双图归一化夹具各32张也通过。HEVC仍不支持，未算出画通过。结果artifacts/aom-keyframe-browser.json，合成文件artifacts/aom-keyframe-synthetic，均已忽略且不含桌面内容。
- 适配器重复执行保持源字节和mtime不变，Python语法预检通过。完整SDK静态库重建、主机174通过/8 ignored及最终release DLL构建通过；没有启动新DLL的业务验收。

当前最新DLL：target/x86_64-pc-windows-msvc/release/yoodesk_desk.dll，SHA256 b757b97fec11465dad5ce79979dd83016634a25d04b7be40523c9bea679e5577。它包含最后这组AOM改动，**构建通过但尚未业务验收**。对应日志artifacts/aom-keyframe-{engine-build,host-tests,host-build}.log。

前一阶段已验收DLL已保存在artifacts/media-p3/v2-before-aom-keyframe-desk.dll，SHA256 0b62ab9eff5a83e6f06f267fd88c880b6daee0362780502b6eaa05ebb6e75b91。不要把两个DLL或各自验证范围混为一谈。

### 旧DLL对照失败，不能当作通过的配对基线

暂停前最后一次真实runner为runtime-20261129T081909849700Z，使用上述旧DLL、TURN、双向1MiB/s、30FPS请求、max_sessions=2、普通AV1双观众，并以RUST_LOG=warn,librustdesk::server::video_service=info记录生命周期。它在shared-video-adaptation阶段失败：shared video did not recover to 85% of its own baseline；当时AV1 decoded=493、解码错误0。整轮退出1，未完成后续退出/重入验证。INFO统计初始化13次、硬刷新11次、直接关键帧0次；这些是该失败运行的部分流程计数，不是完整对照性能结论。报告和artifacts/aom-keyframe-before-multi.log保留。

原计划下一步是用新DLL运行同场景，核对相同输入和生命周期计数，验证加入/刷新是否复用编码器，以及共享恢复是否达标。**该步骤未执行，现不继续启动。** 新旧初始化计数尚无有效配对，不能宣称新实现改善了业务帧率、恢复时间、画质或带宽。

### 阶段状态和恢复后的开发任务

已进入P6开发；P1/P2有原计划对照证据，P3/P4/P5仍有未完成验收和能力项。多编码是原计划P6，不是新增的临时目标。当前H264/AV1真实业务出画、共享AV1→H264→AV1切换，以及持续无输出失败后缩减能力、全体共同退到H264，已有前述真实证据；默认V1仍H264，多编码只在显式dependency2模式启用。

1. 完成新AOM关键帧DLL的真实业务验收，调查旧基线未达共享恢复门槛的原因；验证同格式入场/刷新不重建、重入和资源清理，不降低既有门槛。
2. HEVC真实浏览器解码及业务矩阵仍缺失；当前环境的原生RTP和WebCodecs均未声明HEVC可用，不能把解析或软件编码成功当成真实出画。
3. 做同画质的H264/AV1/HEVC带宽、画质、编码/解码耗时及延迟对照。相同目标码率流量大致相同，换编码不自动省流量；目前没有本项目可承诺的节省比例。
4. P4参考帧恢复、按真实能力支持的LTR/参考帧失效及选择性丢帧证据仍不完整；不继续扩展已被用户停止的NVENC专项。
5. P3/P5长期弱网/丢包稳定性、文件与输入并发、缩减能力时的文件传输、切屏、退出/重入、资源上限及内存/线程回收完整矩阵未完成。
6. 真实144FPS弱网对照、物理输入及整体长尾问题未完成。此前前台所有权检查被Shell_SystemDialog阻挡；恢复时先重新只读核对，不关闭外来窗口、不把headless功能验收当作物理性能证明。

本机Edge只读RTCRtpSender/Receiver.getCapabilities('video')探测声明AV1、H264、VP8、VP9等，没有HEVC。项目当前走WebRTC DataChannel承载自有视频消息并用WebCodecs解码，不是原生RTP视频轨道；RTP声明不能替代本项目真实编解码测试，也不保证其他浏览器或硬件的能力。

开发约束继续有效：共享编码与共享渐进QoS；按能力统一策略；切路以业务连续为先；不做独立视频编码；保留可靠传输和授权/会话隔离。运行环境、构建变量、Lab凭据存储、二进制路径及历史失败见上文；凭据/真实视频内容不输出，运行目录保持忽略。缺失的scripts/check_docs.py仍未执行。完整任务未完成，**此处记录的是暂停时状态，最新状态见下文**。

## 恢复验收：AV1 直接关键帧与弱网稳定性（2026-11-29）

用户明确恢复开发和验收，当前重点是弱网稳定性；此前暂停指令已解除，仍不部署、不推送、不修改已安装服务或 E:/YooDesk。继续保留未提交改动。使用新 DLL b757b97fec11465dad5ce79979dd83016634a25d04b7be40523c9bea679e5577，未改动其源码或重新构建。

首轮 runtime-20261129T082613994701Z 在原生授权准备阶段失败，未进入视频测试：恢复操作遗漏了既有 lab-capacity Connector 和 YOODESK_LAB_FILE_CREDENTIALS=1，并误选早期 v2-resume Gateway。已纠正为旧对照实际使用的 v2-carrier-reason-gateway.exe、connector-lab-capacity-20261129.exe 和隔离文件凭据存储。保留 artifacts/aom-keyframe-after-multi.log，不算视频实现失败或视频验收证据。

### 新 DLL 双观众整轮通过

runtime-20261129T082813333162Z 使用 TURN、双向各 1048576 B/s、30 FPS 请求、max_sessions=2，普通 AV1 双观众整轮通过，runner exit 0。正常阶段双方约 14.639 解码 FPS，延迟第二观众真实 ACK 1000ms 后双方约 12.242，恢复阶段约 14.494；恢复后半段双方约 15.004，均为各自基线的 1.02491 倍，通过既有 85% 门槛。慢观众带未结 ACK 退出、重新邀请创建新业务加入，以及原观众继续出画均通过；重入时 AV1、解码和分片错误均为 0。

INFO 生命周期记录初始化 3 次、switch to refresh 0 次、shared keyframe requested without encoder rebuild 14 次。初始化均在 08:28:46–08:28:50 UTC；后续 08:29:35 的重入直接关键帧请求未伴随初始化。与暂停前旧 DLL 对照的 manifest 比较，除 desk DLL 外其余全部已记录摘要一致。旧轮 13 次初始化/11 次硬刷新/0 次直接关键帧且恢复失败，新轮整轮通过；这只是单轮对照，不能据此声称普遍帧率、画质或带宽收益。日志 artifacts/aom-keyframe-after-multi-corrected.log。

### 新 DLL 文件黑洞组合整轮通过

runtime-20261129T083000196125Z 使用 resume、相同预算及 30 FPS 请求，UDP 黑洞下约 3401.8ms 自动回 WSS；原上传和下载任务均 pending 时发生切路，同一可靠视频及业务保持。双向两个 8 MiB 文件逐字节校验正确，65 次业务查询成功，最大 3303.6ms；解码 147→243。最终后续切路与业务检查通过，runner exit 0。AV1 解码和分片错误均为 0；日志 artifacts/aom-keyframe-after-blackhole.log。此轮是同机功能与故障恢复证据，不代替长期稳定性、144 FPS 或物理输入延迟验收。

### 10% 随机丢包短轮通过，扩展持续观察

runtime-20261129T083115994775Z 的 resume 随机丢包整轮通过，runner exit 0。默认编码器、seed=7823，实际观察约 10498.8ms，丢弃 212 个数据报；解码 30→195→242，66 次业务查询成功，最大 519.1ms。保持 STUN 和原媒体、原业务，回退 0 次，解码和分片错误 0。日志 artifacts/aom-keyframe-after-loss10.log。

为继续稳定性验收，Gateway 验收夹具新增 DESK_ACCEPTANCE_MEDIA_SMOKE_LOSS_DURATION_MS（10000–600000ms，仅 resume 随机丢包模式可扩展），报告记录请求时长和采样间隔，约 120 次丢包阶段观察加 12 次恢复观察，保留原 160 项记录上限。启动器按增加的时长扩展超时，产品逻辑、协议和 DLL 未变。JS/Python 语法及四项启动参数拒绝检查通过（过短、过长、非整数、错误模式），均在创建环境前 exit 2。

首次两分钟轮 runtime-20261129T083257780734Z 在 Gateway 初次启动遇到 turn-retirement 文件 Access is denied，未进入授权或视频测试；保留 artifacts/aom-keyframe-after-loss10-120s.log。未删除状态或改动权限，重新创建独立 runtime-20261129T083342757469Z 后整轮通过，runner exit 0，日志 artifacts/aom-keyframe-after-loss10-120s-retry.log。

两分钟轮实际观察 120154.7ms，10% 随机丢包、seed=7823，实际丢弃 2039 个数据报；解码 28→1793→1844。118 次查询全部成功，最大 1811.8ms，记录数低于 160 项上限；采样间隔配置 1000ms，实际相邻观察间隔最大 2834ms。保持 STUN、原媒体和原业务，回退 0 次，解码和分片错误 0。采样不是逐帧呈现测量，不能从它推导最大可见停顿或物理输入延迟；两分钟通过不标记长期稳定性完成。

### 50% 随机丢包可靠回退通过

runtime-20261129T083642854131Z 整轮通过，runner exit 0。50% 随机丢包、seed=7823、实际观察 10060.9ms，丢弃 38 个 UDP 数据报后约 3233.2ms 观测到自动 WSS 回退，退役原因 ack-stalled。仅一次载体退役和一次视频回退；解码 30→129→175，77 次业务查询成功，最大 3229.9ms，原业务保持，解码和分片错误 0。UDP 回退后不再承担后续流量，不能把这轮称为连续十秒 UDP 在 50% 丢包下保持性能。日志 artifacts/aom-keyframe-after-loss50.log。

### 双观众重复验收通过与本轮状态

runtime-20261129T083753978264Z 按相同 TURN、双向各 1 MiB/s、30 FPS 请求和 max_sessions=2 再跑普通 AV1 双观众，整轮通过、runner exit 0。双方正常约 15.126 解码 FPS，慢 ACK 阶段约 12.484，恢复阶段约 14.903；后半段约 15.047，为各自基线 0.994765 倍，通过原 85% 门槛。退出/重新邀请入场通过，仍同业务、无解码或分片错误。INFO 初始化 3 次、硬刷新 0 次、直接关键帧 15 次。日志 artifacts/aom-keyframe-after-multi-repeat.log。

新 DLL 的共享恢复已连续两轮通过，本轮六个成功业务轮（双观众两轮、文件黑洞、十秒10%丢包、两分钟10%丢包、十秒50%丢包）均已结束。JS/Python 语法、启动参数拒绝检查、Desk/Gateway diff 检查通过；DLL 哈希未变。本轮没有构建、部署或推送，没有修改已安装服务和 E:/YooDesk。

本轮补齐 AV1 直接关键帧真实业务验收和更长随机丢包观察，但不标记整体目标完成。下一步仍为长期丢包及输入/文件并发、解码能力缩减时的文件传输、切屏、资源上限和内存/线程回收矩阵；物理输入与144 FPS对照、P4参考帧能力、HEVC真实出画和同画质对照继续保留为未完成。用户目标保持进行中。

## 持续验收：长轮授权、文件中缩减能力与资源观察（2026-11-29）

### 十分钟首轮失败：夹具授权时长不足

runtime-20261129T084038405896Z 请求十分钟10%丢包，约五分钟时失败，runner exit 1；最后成功的丢包观察在 291610.3ms，AV1 decoded=4367、解码/分片错误0、原业务和STUN仍在。失败快照 decoded=4448、原业务不再匹配，报告通用错误未分类，不能当作十分钟通过。

发现夹具邀请固定 expire_seconds=300；WebService access/invitations.rs 的 lookup 把该 expires 直接复制到 Grant，invitation_allows 按相同时间检查权限。原邀请不足以支持十分钟观察。现仅在长 resume 随机丢包测试开始前按“观察秒数+180秒余量，至少300秒”显式签发，报告记录 invitationLifetimeSeconds；十分钟请求780秒邀请，运行期间不续期、不替换业务、不绕过授权。原到期撤销测试仍20秒。失败报告与 artifacts/aom-keyframe-after-loss10-600s.log 保留。

新增只读 sample_process_tree.ps1 及 summarize_process_tree.py：记录隔离runner进程树的私有内存、工作集、线程和句柄，不记录命令行/凭据/桌面。首轮20次采样，预热后17次、21–22个进程，私有内存最后比首个预热样本增加25161728字节，句柄变化-9、线程变化-1；runner退出后观察过的进程残留0。此为失败轮的部分资源证据，不是十分钟通过或业务级无泄漏证明。汇总 artifacts/aom-keyframe-loss10-600s-resources-summary.json；4项汇总回归通过，含未结束/残留子进程不得判清理通过及不完整证据拒绝。

### 文件传输中 AV1 失败并缩减到 H.264：通过

新增 DESK_ACCEPTANCE_MEDIA_SMOKE_CODEC_FAILURE=files，配合 TURN 和 FILES=1。先真实 AV1 解码，再在两个文件任务都进行中、下载已有进展后启用既有异步故障注入；要求默认/软件两次错误、一次缩减并恢复 H.264。恢复时两任务仍必须进行中，不允许靠文件早已完成来满足并发检查。

runtime-20261129T084726960826Z 整轮通过、runner exit0：AV1→avc1.4D4032，恢复约1287ms，下载进度73703→1188826字节，两任务均pending且原业务保留。两个8MiB文件校验正确，76次查询成功、最大33.7ms；稳态视频+下载观测9688234字节，不超过原预算上界10163645，未放宽预算。后续刷新及可靠回退保持H264，错误计数仍为注入的2、分片错误0、同业务。日志 artifacts/codec-failure-during-files.log。未注入任意驱动故障，也未证明所有故障组合。

### 当前进行中的后续验收

runtime-20261129T084848929124Z 使用780秒邀请重跑十分钟丢包，现已整轮通过、runner exit0，独立资源采样也已exit0。实际观察602465.4ms，10%丢包、seed7823，实际丢弃8209个数据报；解码31→8822→8867，128次业务查询成功，最大3042.8ms，同业务、解码/分片错误0。约547419.8ms首次观察到因ack-stalled自动回WSS，仅一次载体退役/视频回退；后续恢复阶段继续真实出画。后半段已是可靠WSS，不能声称十分钟均在UDP或UDP性能一直不变。

资源采样43次，预热后40次、进程数21/22/24/25（含启动/转换期间子进程变化）；预热后私有内存988262400–1046167552字节，最后比首个预热样本少37564416字节，句柄变化-765、线程变化-78。最终runner已退出、观察过的子进程残留0，清理检查通过。此证据覆盖整个隔离夹具退出，不证明每个业务退出后的内存/线程回收或任意长时间无泄漏。日志 artifacts/aom-keyframe-after-loss10-600s-grant.log，资源 observations 为 artifacts/aom-keyframe-loss10-600s-grant-resources.jsonl，汇总 artifacts/aom-keyframe-loss10-600s-grant-resources-summary.json。

另已接入可选容量检查 DESK_ACCEPTANCE_MEDIA_SMOKE_CAPACITY=1，要求MULTI=1及--desk-max-sessions 2，第三个只读业务应429/capacity_exceeded，原两位观众必须保留；退出/重入检查仍执行。可选REENTRY_CYCLES=1–5每次新邀请/新业务/真实出画，原观众每轮继续解码；超过1次仅允许max_sessions=2，避免提高上限掩盖槽位未释放。四项次数参数拒绝检查（0、6、非整数、错误模式）通过。

容量首轮runtime-20261129T085956210970Z在shared-video-adaptation阶段失败，通用未分类错误，未得到capacity结果，原观众AV1仍出画且无解码/分片错误；不记为通过，日志 artifacts/aom-keyframe-capacity-reentry5.log。增加阶段及HTTP状态/JSON格式的有界诊断后，runtime-20261129T090209894586Z在更早的首次refresh失败：首次出画epoch1、decoded1后，等待显式刷新时epoch3、decoded2，期望epoch2。日志 artifacts/aom-keyframe-capacity-reentry5-diagnostic.log保留。

夹具现先等启动epoch稳定600ms且已真实解码至少3帧，再执行各次显式刷新，保持原每次epoch只加1的门槛；等待上限10秒，仍检查原业务、原媒体及错误计数，不跳过失败。该围栏避免把排队中的启动关键帧和独立刷新混在同一测量窗口，报告startupSettling保留前后快照。

runtime-20261129T090338681712Z通过启动围栏及刷新，失败定位到capacity浏览器求值；追加固定传输错误分类后runtime-20261129T090527247145Z仍未分类，追加阶段及数字源码位置后runtime-20261129T090739534787Z定位到响应处理。最终发现新夹具把浏览器Response.ok布尔属性误写成Playwright APIResponse.ok()方法调用，收到容量响应后抛错。已改为属性读取；不是已证实的产品容量故障。上述三轮均exit1，日志前缀分别aom-keyframe-capacity-reentry5-{settled,transport,stage}，全部保留，不当作通过。

runtime-20261129T090853797988Z使用修正夹具重跑容量和五次重入，现已整轮通过、runner exit0，日志 artifacts/aom-keyframe-capacity-reentry5-fixed.log。第三业务精确返回429/capacity_exceeded、JSON有效，原两业务GET均200且身份匹配；共享恢复后半段均为自身基线1.012324倍，通过原85%门槛。随后五次新邀请/新业务入场均真实出画（分别3/3/3/6/3帧），无解码错误，原观众每轮继续出画（decoded644→668→696→723→747）、原业务保持。两会话上限下槽位可重复复用得到实际证据，不等于每业务内存/线程都已证明释放。

夹具已有的Windows turn-retirement文件Access is denied识别重试现复用于首次启动和授权后重启；仍仅重试已退出且明确匹配该错误的进程，最多三次，保留每轮日志与原状态，不放宽其他失败。正常启动路径随容量轮验证，未主动注入文件锁故障。

只读前台检查当前类为CASCADIA_HOSTING_WINDOW_CLASS，不再是先前Shell_SystemDialog；尚未启动物理输入/FPS夹具，不能据此声称遮挡或物理性能门槛通过。

### 本轮结束快照（目标仍在进行）

本轮新增三个成功业务整轮：文件中AV1失败缩减、十分钟随机丢包及自动回退、容量上限和五次退出重入。所有runner及采样器句柄均终态，无待轮询任务；最终只读进程检查本轮Gateway/Connector/Host残留0。失败记录全部保留，未改变产品DLL（仍b757b97fec11465dad5ce79979dd83016634a25d04b7be40523c9bea679e5577）、未构建/部署/推送或修改E:/YooDesk。源码未提交改动保持原状。

后续继续弱网输入并发与物理输入/FPS对照、切屏、多业务反复退出后的内存/线程回收与媒体队列上限。更长时间、多丢包种子/模型及跨物理网络证据仍需补齐。HEVC真实出画、参考帧能力和等画质对照仍按原计划保留，整体目标不标记完成。

## 物理输入恢复验收：AV1 色彩信令缺口（2026-11-29）

本轮桌面归属已实际通过，源动画约144 FPS；不再沿用旧Shell_SystemDialog遮挡解释。使用原b757b97f DLL、显式dependency2、144 FPS请求、STUN和真实F4输入夹具：

- runtime-20261129T091228282115Z实际解码63.922 FPS，输入首样本报matching source frame timing unavailable；原时序观察器只解析H264字段，不识别AV1。该轮没有codec元数据，不能单靠偏好推定实际格式。日志stability-v2-144-input.log。
- 时序观察器改为识别H264/HEVC/AV1、严格单图片PTS，4项正反回归通过；FPS快照增加实际codec，输入报告改为逐步保留部分样本，失败路径不再自动保存画布截图。
- runtime-20261129T091548910780Z确认av01.0.12M.08，源144.024、解码64.066 FPS；正常网络完成6个输入样本后等待超时，未取得50个样本或5%丢包统计。日志stability-v2-144-input-codecs.log。
- 增加阶段及有限RGB诊断后，runtime-20261129T091819656892Z确认同一AV1、源144.003、解码64.019 FPS；第7次可信F4已到达源窗口，但合成标记期望[32,224,32]、实际解码[17,194,26]，超出原±20阈值，故marker未命中。视频持续出画、解码/分片/时间戳观察错误均0；不是该次按键未送达。日志stability-v2-144-input-observed.log。以上整轮均失败，未放宽帧率或颜色门槛。

### 原生合成色块与通用修正

扩展现有显式合成导出：使用真实libyuv ARGBToI420把27种饱和RGB颜色转为AOM输入，真实AV1编码后由产品消息/序列头解析和WebCodecs解码，再私有1×1画布读回颜色。旧编码器av1-colors-before颜色误差最大31，解码器报告BT709、有限范围；灰色夹具无法暴露该问题。该合成夹具不含桌面内容。

新增scripts/patch_aom_colors.py，只在忽略的SDK构建树适配公共AOM控制：原8位SDR RGB/sRGB输入经libyuv BT601有限范围转换，序列头显式信令BT709 primaries、sRGB transfer、BT601 matrix、有限范围；接入build_engine.py及build.rs源跟踪，不新增平台/厂商分支、ABI或协议布局。

仅设matrix/range的中间版本实际序列头已为mc6/range0，但原浏览器配置仍使用BT709，颜色复测仍失败，结果av1-colors-after-browser.json保留。现av1Config继续读取序列头色彩字段，将已知字段传给VideoDecoderConfig.colorSpace；不猜测未指定字段。相同codec/尺寸但色彩配置改变时重新建立解码器，delta无新头时仍复用原实例。最终发送端补齐完整色彩三元组，使浏览器输出有效色彩描述。

最终合成复测av1-colors-full-browser.json通过：27帧全输出、最大通道误差3，实际VideoFrame色彩为bt709 / iec61966-2-1 / smpte170m / fullRange=false；原±20门槛不变。原生video_codec测试3项通过、64过滤（含关键帧复用/拒绝输入保留、合成导出、H264软件回退）；完整前端150通过/1跳过，主机174通过/8 ignored；SDK静态库和release DLL构建通过。HEVC在本环境仍不支持，不算出画通过。

新DLL SHA256 ddf8d27bb8c3a7441c2b21a20b35a5077e1d7ea8b5d35bc86334604b94aa69d7；原b757版本已保存artifacts/media-p3/v2-before-aom-colors-desk.dll，不混用各自验收范围。日志前缀av1-colors-full-{engine-build,native,host-tests,host-build,browser}及av1-colors-frontend-full.log。

### 当前物理输入复测

runtime-20261129T093350695756Z已使用新DLL、原AV1偏好、相同144FPS/十秒窗口及每阶段50输入样本结束，runner exit1：颜色修正后两个阶段各50样本全部完成，时间戳观察错误0，正常与5%丢包后均原媒体/原业务，无解码/分片错误、无gap/回退；最后蓝色标记期望[32,32,224]、实际[31,32,223]，正确命中。正常到应用median2/P95 3/max6ms，到解码标记median57.75/P95 71.4/max77ms；5%丢包到应用median2/P95 15/max86ms，到解码标记median69.95/P95 235.6/max1340.3ms。输入送达及色彩修正有真实证据，但丢包长尾仍超过一秒。

该轮源动画144.023 FPS、实际AV1解码62.141 FPS，最终因new media lane did not meet configured decoded FPS失败，不记整轮通过，不降低原144目标或142 FPS左右的容差门槛。日志stability-v2-144-av1-colors-fixed.log。

另生成忽略的artifacts/stability-h264-preferred-assets对照页面，仅将真实能力探测顺序改为H264优先，所有AV1/HEVC/H264支持查询仍保留；preference-fixture.json记录源/候选app摘要。用于同v2、同DLL和同夹具定位约64 FPS瓶颈，不改产品默认偏好，也不拿较易通过的格式替代AV1失败结论。

runtime-20261129T093557192329Z已完成该对照，整轮通过、runner exit0；实际H264、源144.010 FPS、解码144.101 FPS，像素和各阶段50输入样本通过，原媒体/业务、零gap/回退/解码及分片错误。正常到应用median2/P95 3/max7ms，到解码标记median46.5/P95 53.9/max55.7ms；5%丢包到应用median2/P95 71/max438ms，到解码标记median216.5/P95 673.5/max1064.3ms。日志stability-v2-144-h264-preferred.log。其5%阶段25335个数据报中丢弃1289个（5.0878%），AV1轮12750中638（5.0039%）；同seed17不代表两个格式丢的是同一批包。

两轮manifest比较，除deskApp偏好次序外其余全部记录摘要一致，包括实际DLL、Gateway/Connector/Host、runner、input probe和时间戳/UDP工具。该单轮对照说明本机此AV1路径未满足144目标，H264能满足；不证明等画质或统计显著性能差异，也不能把H264整轮通过替代AV1失败。

延迟分段：H264的5%丢包应用→主机封装P95 331/max535ms、封装→接收交付P95 400/max606ms、交付→绘制P95 15.9/max18.7ms；AV1相应为69/max1177、170/max175、9.8/max16.5ms。分位数不能相加；这些阶段分别包含上游反压/采集编码、传输/重组依赖等，不是纯网络延迟。下一步重点仍是上游积压和可靠传输等待长尾，不能宣称已解决弱网响应。

### 新DLL回退与兼容补验

runtime-20261129T093918488804Z默认V1 TURN整轮通过，runner exit0，使用正式产品资产而非H264偏好夹具；日志av1-colors-new-v1-smoke.log。

runtime-20261129T094035907173Z已在正式AV1偏好页面完成resume UDP黑洞+双向文件并发，整轮通过、runner exit0。约3408.2ms自动回WSS，原两项8MiB上传/下载均pending时切路，最终逐字节校验正确，66次查询成功、最大3349.5ms，解码165→282、同业务及可靠视频保留、无解码/分片错误，后续切路/查询通过。日志av1-colors-new-blackhole-files.log。原b757版本十分钟和容量证据不移用为新ddf8版本的验收结论。

### 本轮状态与继续入口

本轮修正了AV1颜色信令及浏览器配置，并修复输入时序探针的多编码支持。最终原生3项、前端150通过/1跳过、主机174通过/8 ignored，SDK/DLL构建通过，最终适配器重复应用不改变源码或mtime；Gateway输入时间戳解析4项通过。所有本轮runner和构建句柄均终态，无待轮询任务。修改仍未提交，未部署/推送，未修改已安装服务或E:/YooDesk。

正式AV1页面已完成正常/5%丢包各50次真实F4注入与应用/解码标记观察，但144FPS请求仅约62FPS，整体FPS轮失败；H264偏好对照达到144FPS且整轮通过，不代表产品默认AV1偏好已达标。两种格式5%丢包仍有超过1秒的响应长尾。下一步继续上游反压/封装前积压和传输等待诊断，结合实际能力处理AV1吞吐限制，并继续切屏、输入与文件并发、业务级资源回收和完整弱网矩阵；不把颜色修复或窄场景通过标记为整体目标完成。

## 长尾细分与小写入合并候选（2026-11-29）

### 新测量将传输等待进一步拆开

当前MediaReceiverV2实现及回归明确为required帧保留800ms可靠重传保护；本轮未修改该期限或SCTP重传参数。输入时序观察新增首片到达、分片到达跨度、完整帧依赖等待，仍只在内存中用PTS关联，最多64项，不保存视频或消息ID；安装前已有半帧不能伪报完整观察，epoch切换清除旧记录。7项正反回归通过。

runtime-20261129T094850475371Z使用DDF DLL及H264偏好对照、144FPS、原seed17的0%/5%各50个F4样本，整轮通过，解码144.083 FPS。5%到应用P95 220/max426ms，到解码标记P95 633.7/max1282.5ms。最慢样本中：到应用426、应用到封装193、封装到首片659、分片跨度1.3、依赖等待0、交付到绘制4.1ms。此样本的主要等待在首片之前，不支持直接缩短接收器期限来解决。日志stability-h264-fragment-timing.log。

runtime-20261129T095126269516Z开启既有SCTP_RECOVERY_DIAGNOSTICS，整轮通过，解码144.249 FPS；5%到解码标记P95 550.8/max983.3ms。global-connector.log中436条fast、37条timeout有界记录；最慢样本时窗内4次timeout、RTO最高400ms、pendingChunks最高175、oldestMs最高611。另两个慢样本窗口pending最高267/248、oldest789/576ms。它们支持积压叠加重传的方向，不是完整因果证明。日志stability-h264-sctp-timing.log。

### 公共字节流发送合并候选

六份SDK的channel.js仅在DataChannel承载的Yamux字节流上合并小写入：MessageChannel安排下一发送任务，单组合包最多1024字节，大帧保持原发送路径；pending字节计入原64KiB数据/额外16KiB控制上限，连接关闭取消任务并关闭端口，异步send失败关闭mux。没有改变协议字段、可靠性、SID桶、Native编解码不透明性或默认编码偏好；resumable载体自身帧格式未改，不声称所有路径均获同样收益。

5项发送回归覆盖跨await合并、顺序/大帧、背压/低水位、关闭取消和失败传播。保留各仓库bind代码，未整文件覆盖；六份完整前端共725通过、3跳过，生成适配器均更新。WebService原公平性测试改为等实际SYN发送后再模拟交付；其引用Desk生命周期的失效注释分界改为readVarint函数分界，原断言保留。Gateway无自身ESLint配置，本轮仅对改动文件显式使用Desk现有共享配置；其他五份使用各自配置，均通过。

Go首次test ./...被忽略artifacts目录中多个main阻断；git ls-files artifacts为空。仅在忽略的gateway/artifacts增加本地go.mod隔离生成物，未排除生产源码；随后完整go test ./...及go vet ./...通过，原失败日志保留。没有新增依赖或修改Native重传算法。

保留原六份channel源码于artifacts/small-frame-batch-baseline。使用同一当前Go/SDK源码分别生成原channel与候选channel二进制：v2-batch-baseline-gateway.exe、v2-small-batch-gateway.exe；构建helper为artifacts/build_small_batch_pair.py，finally恢复候选源码/适配器。工具链使用现有.ci-tmp Go，显式GOOS=windows/GOARCH=amd64/CGO_ENABLED=0。所有操作限于工作区，未部署/推送。

### 物理A/B受桌面遮挡，协议A/B已有结果

runtime-20261129T101652863530Z在连接前失败：自有动画窗foreground=true，但中心点root owner是Shell_SystemDialog，未得到FPS或输入样本。已通过异步问题请用户处理，未关闭外来窗口、未跳过门槛。日志small-batch-baseline-input.log。物理延迟改善尚未验收。

新增control_write_probe只记录载体写次数/字节，不查看载荷；实际授权GET业务应200，POST空输入批次应400/invalid_request且不是CSRF失败，不执行任何键鼠。基线runtime-20261129T102157396514Z、候选runtime-20261129T102435194016Z均整轮通过、runner exit0：各20 GET和20 POST、原业务保持。GET每次4→1条载体消息，POST每次8→1；两组总字节分别9100/16320，前后一致。该结果证明实际载体合并及互通，不等于UDP包数、带宽节省或物理输入长尾改善。日志small-batch-{baseline,candidate}-control.log。

### 文件混合负载继续验收

候选TURN、双向1MiB/s的runtime-20261129T102856717787Z因insufficient concurrent control/media evidence失败。加入既有不抢焦点的20Hz压力动画并增加量化诊断后，runtime-20261129T103431241333Z仍未通过：并发8087.2ms，mediaBytes60675、rawMediaBytes64725、168片/158条新媒体消息，68次查询、最大35ms，解码217→385，上传完成、主下载校验正确；不足原65536字节新媒体门槛，未执行后续并行上传读回，不记整轮通过。日志small-batch-turn-files[-motion].log。没有降低门槛。

新--media-smoke-motion仅允许smoke，不能用于FPS；现有动画窗ShowWithoutActivation，不关闭其他窗口，不作为144FPS或物理呈现证明。runtime当前正在双向0.5MiB/s、相同8MiB和原门槛下延长并发窗口，日志small-batch-turn-files-half-mib.log，尚未取得结果。

候选真实长尾、页面退出与资源回收以及完整大负载矩阵仍未完成。DDF DLL和Native二进制本轮未改；整体目标继续进行。


### 补充验收结果（2026-11-29）

0.5 MiB/s TURN 文件并发 runtime-20261129T103651384222Z 整轮通过、exit 0；并发窗口 16332.3ms，新媒体 126220 字节，128 次控制查询、最大 73.4ms，两项 8MiB 文件读回逐字节校验通过。保留此前 1MiB/s 两轮媒体证据不足的失败，不降低原门槛。

候选双观众/容量2/五次重入 runtime-20261129T104057036122Z 整轮通过、exit 0；恢复尾段各 29.241 FPS，恢复比 1.07737；重入耗时约 1884/5866/8087/5641/5902ms，原观众持续出画，无解码或分片错误。该结果不等同于业务级内存/线程回收验收。

用户已处理前台系统对话框并授权重测，现运行同源基线物理输入重测 small-batch-baseline-input-retry.log。用户要求后续不主动弹 UAC，如确需管理员脚本，使用指定账号尝试；凭据不写入文档、仓库或日志。当前未执行提权。

### 同源物理输入 A/B 已完成

基线 runtime-20261129T104413289427Z 与候选 runtime-20261129T104617353586Z 均整轮 exit 0，自有动画前台及中心归属检查通过；同 DDF DLL、Native、Host、H264 偏好夹具及所有测量脚本，manifest 仅 Gateway 哈希不同；实际 servedAdapter 分别 67f54b59…/fe154675…，不以工作树 adapter 哈希代替。解码分别 144.102/143.916 FPS，均通过原门槛。

正常网络输入到解码标记 median/P95/max：基线54.5/57.6/60.1ms，候选64.85/74.6/79.4ms；到应用2/3/6与5/12/17ms。5%丢包对应222.3/572.8/1803.5与150.7/570.5/680.7ms，到应用2/141/293与5/146/224ms。两轮均50+50个真实F4输入，实际丢包1314/25822与1121/22192。原业务、媒体持续，无回退/解码/分片错误。基线有1次stalled gap（810.8ms），候选0；基线最慢样本首片前1429ms，伴随gap恢复。

正常/丢包阶段载体发送数基线2587/2839，候选1460/1095，包含背景控制，不可按不同轮次总字节推导带宽节省。无视频20次能力查询均成功，median/P95/max为31.8/609.5/1058与6.3/615.2/1573.4ms。单轮候选最慢输入较低但P95几乎相同，正常网络及无视频最大延迟存在回退；不认定已改善整体长尾。当前继续独立5%丢包控制请求A/B，日志small-batch-candidate-control-loss5.log。

### 独立控制请求 5% 丢包 A/B

候选 runtime-20261129T104823386780Z、基线 runtime-20261129T104915530962Z 均整轮 exit 0，20 GET200与20空输入POST400/invalid_request，CSRF及业务身份检查通过。基线/候选 GET载体消息94/20，总字节10659/9100；POST187/24，总字节18884/18346（均包含背景控制）。GET P95/max为14.2/60.4与2.2/2.2ms，POST158.3/193.3与4.8/130.8ms。真实丢包分别26/568与5/158；短窗口不同包序列且损失样本少，不能认定统计意义或保证长尾改善。正式AV1资产，未执行键鼠或保存真实桌面。日志small-batch-{baseline,candidate}-control-loss5.log。

当前补跑patched yamux独立模块回归，日志channel-batching-yamux-tests.log；此前一次辅助命令的可执行路径输入错误，仅命令未找到，未执行测试或产生变更，现已使用绝对Go路径纠正。仍未部署/推送/提权。

### 持续弱网与资源观察进行中

patched yamux独立模块 go test ./... 已通过（54.870s），日志channel-batching-yamux-tests.log。反向物理重复的候选 runtime-20261129T105122515131Z 在连接前因中心owner再次为Shell_SystemDialog而失败，未产生FPS或输入样本；small-batch-candidate-input-repeat.log保留。核对start.py/media_fps.mjs/pin_motion.py/motion.ps1未发现主动提权调用，本轮未执行UAC或账号提权，未操作外来对话框。反向基线未启动。

已改为不依赖前台的正式AV1、resume、10%随机丢包600000ms候选验收，保持seed7823及所有原门槛；启用既有20Hz不激活烟测动画、双向1MiB/s、max_sessions2，同时每15秒只读采样自有测试进程树。运行日志small-batch-loss10-600s.log与.stderr.log，资源small-batch-loss10-600s-resources.jsonl，PID记录.pid；runner PID18104，工具session59929，已确认python存活及runnerAlive=true采样。当前尚未终态，不得重复启动。结束后先轮询session59929，检查media-smoke.json/原业务、原媒体、实际丢包、恢复与错误；再用summarize_process_tree.py生成资源汇总，确认cleanupPassed，不把进程树采样当业务级泄漏证明。

整体目标仍active；AV1约62FPS瓶颈、弱网输入长尾、受遮挡未完成的反向物理A/B、切屏、输入与文件并发、业务级内存线程回收及完整矩阵未完成。

### 运行中资源诊断补充

新增summarize_process_tree.py分进程统计（PID/进程名、warm样本数、首末采样时间、各资源首末/范围/差值、是否仍在最终样本），保留原总量和清理门槛；拒绝重复或变化身份，避免总内存因其他worker退出而下降时掩盖单进程增长。test_process_tree_summary.py共6项通过，包括总量下降但单进程增长的场景；Gateway diff --check通过。本改动只影响离线汇总，未改当前运行测量器、协议或DLL。

session59929已再次确认存活，资源样本约138秒、runnerAlive=true。当前Host在30秒后的增长包含连接及编码器初始化，不据此断言泄漏；需比较后续稳定段及最终退出样本。10分钟测试仍无终态，继续轮询同一session，勿重复启动。

### 前台阻挡来源已定位

只读WindowFromPoint/GetWindowThreadProcessId与Get-Process确认中心Shell_SystemDialog来自PickerHost（PID28204、18:50:17启动），不是凭窗口类名推断的UAC；未读取标题/命令行或操作该对话框。已异步请用户关闭应用选择对话框，等待回复，后台10分钟轮继续。session59929已再次确认live；约245秒资源采样runnerAlive=true。60秒后Host私有内存289.73–290.84MB、线程106–110，尚不能判为最终稳定或无泄漏，等待完整报告及清理。

### 候选十分钟长测终态与限制

runtime-20261129T105252921567Z整轮media-smoke passed=true/step=complete；工具session59929终态exit0，samplerExit=0。外层Start-Process对象未保留runner ExitCode（日志runnerExit为空），不将其描述为单独测得的Python退出码；以完整JSON和无stderr为整轮业务通过证据。10%随机丢包、seed7823、实际观测601692.5ms、丢5527个数据报。128次原业务GET全部成功，最大4206.8ms。约271330.6ms观测到一次ack-stalled退到WSS，之后保持原业务，结束decoded60→15508→15595，无解码/分片错误，仅一次视频回退。该轮不是UDP持续10分钟稳定证明。

资源43个采样、40个warm样本、总641991.9ms，最终runnerExited=true、remainingObservedProcesses=0、cleanupPassed=true。Host从60秒起私有内存约289.73–291.83MB，线程106–110、句柄599–615；没有把编码器初始化分配或进程退出当单业务回收证明。资源/进展汇总分别small-batch-loss10-600s-{resources,progress}-summary.json。最大采样间隔9225.6ms，连续相同解码计数采样跨度仅3.1ms；仍不能排除采样间的逐帧停顿。

新增离线summarize_resume_loss.py及4项测试，连同资源汇总共10项回归通过；记录采样间隔、相同解码计数跨度、控制耗时与实际路径，拒绝计数倒退/时间倒退/业务或查询失败，不把失败run提升为通过。旧120秒报告复核输出av1-colors-loss10-120s-progress-summary.json，仅诊断，不移作新版本证明。

当前补跑候选V1 TURN兼容烟测，日志small-batch-v1-smoke.log；之后需要同源基线十分钟配对，区分随机弱网回退与候选影响。物理复测仍等待PickerHost处理，整体目标active。

### 候选V1通过，十分钟同源基线已启动

runtime-20261129T110445148359Z候选Gateway默认V1 TURN、正式资产、30FPS/双向1MiB/s/max_sessions2整轮通过，session23536 exit0；实际H264、raccess.media-ws.v1，刷新及主动可靠回退后同业务查询200、无解码/分片错误。日志small-batch-v1-smoke.log。

为核对候选约271秒退化的来源，现启动同源基线v2-batch-baseline-gateway.exe配对：正式AV1、resume、10%/seed7823/600000ms、30FPS/双向1MiB/s/max_sessions2、相同20Hz烟测动画和15秒资源采样。当前工具session50202、runner PID24832，已确认Get-Process存活与15.6秒采样runnerAlive=true。日志small-batch-baseline-loss10-600s.log/.stderr.log，资源small-batch-baseline-loss10-600s-resources.jsonl及.pid。必须先轮询同一session，不重复启动。外层本次在Start-Process后立即保留Handle，并显式拒绝缺失ExitCode，防止上轮退出码空值被视为实测Python exit0。

结束后对基线生成resources/progress汇总，比较实际路径退化、错误、原业务、控制耗时、稳定段资源及最终清理；同seed不等于相同丢包序列，不把单轮退化时间差当因果证明。之后继续候选resume黑洞+文件并发；物理反向复测等待用户处理PickerHost，AV1吞吐、输入长尾和其他原计划缺口仍未关闭。

### 长测归因范围与切路观测区间修正

源码核对rtc.js::acceptCarrier与resume-session.js::session.confirm确认resume走独立resumableMux，未调用本次修改的dataChannelMux小写入合并函数；因此同源resume长测不能用于证明该合并收益或直接归因其导致ack-stalled。正在运行的基线仍补同场景持续稳定性证据，保留但不泛化。现有watchdog保留真实累计ACK进展、3秒下限及确认RTT的4倍预算；本轮未改判定或SCTP参数。

离线进展汇总增加pathSampleCounts与pathTransitionObservationWindows。候选实际50个STUN/78个WSS采样，切路仅能定位到263379.1–271330.6ms采样区间；之前文中271330.6ms是首次观测时刻，不是精确切路时刻。已重新生成small-batch-loss10-600s-progress-summary.json，相关测试共11项通过。slow-control复核显示78.35秒时已有4206.8ms查询但仍STUN，不能把整轮最大耗时全归于最终切路。基线session50202仍在运行，继续轮询原句柄。

### 同源基线十分钟已完成，强运动文件并发进行中

runtime-20261129T110606476692Z基线resume长测整轮通过，session50202终态runnerExit=0/samplerExit=0。10%/seed7823实际观测603584.8ms，丢9362个数据报；128次原业务查询成功、最慢3558ms，decoded54→12860→12928，无解码/分片错误。92个STUN、36个WSS采样，唯一ack-stalled切路区间474926.1–483494.7ms。最大采样间隔8568.6ms。资源最终runnerExited=true、剩余进程0、cleanupPassed=true。基线与候选记录manifest除Gateway摘要外全部一致（包括旧motion脚本摘要）。两轮resume均有回退，无法证明UDP持续十分钟稳定；此路径不调用合并函数，不从切路时间差推导合并收益或回退因果。

增强motion.ps1自有320×180、20Hz不激活表面的运动细节（24个有色矩形），不更改FPS或物理门槛、不捕获/保存桌面。保留原渐变背景/白块/计数和点击穿透；新增临时画刷逐次Dispose。此源码改动未影响已启动且已编译的基线动画进程，已完成两轮长测均使用旧源。PowerShell语法及Gateway diff检查通过。

当前使用新运动细节重跑候选TURN、1MiB/s、相同8MiB文件与原65536新媒体字节门槛，日志small-batch-turn-files-detailed-motion.log、工具session31339（实际返回句柄）。若失败保留原门槛，不拿0.5MiB/s成功替代该项；之后继续resume黑洞文件并发。

### 1MiB/s强运动文件并发整轮通过

runtime-20261129T111741281191Z使用候选Gateway、正式AV1资产、增强合成运动、TURN双向1MiB/s、原两项8MiB文件与原门槛，session31339 exit0。并发8086.9ms、新媒体161929字节（超过65536）、67次原业务查询、最大33.7ms，decoded281→509，原媒体及业务保留；两项8MiB读回逐字节正确。聚合观测8550537字节小于原预算上界8850827，签名预算仍双向1048576；最终回退/业务检查通过。此前无运动/弱运动1MiB/s失败和0.5MiB/s成功保留，成功未降低媒体、文件或速率门槛，但刺激内容不同，不混作同源性能A/B。新motion脚本已通过实际编译启动与整轮烟测。

当前继续候选resume UDP黑洞+文件并发，small-batch-blackhole-files.log；需以工具返回的实际session句柄继续轮询，不重复启动。

### 候选黑洞文件并发终态

runtime-20261129T111930743517Z候选resume黑洞+文件并发整轮通过，工具session8015 exit0。正式AV1、增强合成运动，约3420.3ms自动回WSS，原上传和下载在切路前后均pending，sameVideo=true。并发11102.1ms，65次原业务查询、最大3337.8ms，decoded284→459；两项8MiB读回均byteExact。mediaBytes=0属于direct-and-switch-window-exempt场景，不作为稳态媒体字节/预算证明；原签名预算保留但此切路窗口不做steady-relay聚合验收。随后业务检查通过，无解码/分片错误。日志small-batch-blackhole-files.log。

本轮两个十分钟长测及V1、1MiB/s强运动文件、黑洞文件runner均已终态，没有待轮询测试。整体目标继续active：10%下UDP持续稳定未达、正常/弱网输入长尾未解决；小写入合并的物理A/B尚缺反向重复且正常网络/无视频最大延迟存在回退，仍为未最终验收候选。物理复测等待用户处理PickerHost；继续业务级资源回收、输入+文件并发、切屏及AV1吞吐诊断，不以进程完全退出代替单业务回收。未提权、未部署或推送，未修改已安装服务及E:/YooDesk。

### 单业务退出/重入资源观察已启动

为避免以全进程退出代替单业务资源回收，multi_viewer_probe增加可选YOODESK_MEDIA_SMOKE_REENTRY_SETTLE_MS=10000（默认0不新增等待），在首次重入前及每次新观众退出后保留10秒存活观众窗口，记录UTC起止、ready/closed时刻及解码进展，原共享恢复/容量429/新业务和幸存业务检查保留。start.py只允许0或10000且必须multi/max_sessions2，manifest记录请求值并按6个观察窗口扩展外层超时；sample_process_tree新增UTC时间以关联阶段，不记录命令行/标题/凭据或桌面。JS语法、2项慢ACK回归、Python语法、4项参数拒绝（在建环境前exit2）、PowerShell语法及diff检查通过。

实际运行候选TURN/正式AV1/增强合成运动/双向1MiB/s/max_sessions2/五次重入，每次退出观察10秒，同进程每5秒只读采样。工具session40511，runner PID31500，已Get-Process确认存活，21.5秒资源采样runnerAlive=true。日志small-batch-reentry-resources.log/.stderr.log，原始资源small-batch-reentry-resources.jsonl，PID .pid。尚无终态，先继续轮询同一session，不重复启动。结束后核对media-smoke.json内multi-viewer报告实际键名，将beforeReentries和各reentry.settled时间区间对齐UTC资源样本，分析Host/Native的稳定段变化与存活业务进展，再检查最终清理；有限次数黑盒采样仍不能证明所有业务资源绝无泄漏。

### 重入业务通过，资源采样发现PID复用误归属并已修正

runtime-20261129T112254882823Z整轮媒体/业务passed=true，session40511 runnerExit=0/samplerExit=0；容量溢出429/capacity_exceeded且现有两业务正常，共享恢复比各1.07121；五次新业务重入约1740/1852/1924/1934/1707ms，每次10秒单观众窗口仍增加158/157/142/154/148解码帧。原资源汇总命令exit1、cleanupPassed=false（最终4个WPS相关进程），保留原始JSONL与失败summary，不记资源验收通过。

只读CIM确认四个进程1:25:27–1:25:28创建，早于本轮19:22:54；wpscloudsvr保留父PID28448，而该PID本轮被新Connector复用。原采样器只核对当前父进程身份，遗漏子进程创建时间不得早于父进程，因而误收早已存在的WPS进程。修正sample_process_tree.ps1子进程发现时同时要求child.CreationDate>=parent.CreationDate；未关闭/杀死外来进程。PowerShell语法、创建时间正反检查与diff通过。此前长测最终0残留记录不改写，本轮受污染数据不滤掉后冒充通过。

阶段关联分析工具artifacts/analyze_reentry_windows.py已产出small-batch-reentry-resource-windows.json；仅作为本轮有限次采样诊断：Host私有内存六窗口292810752→294776832（+1966080），线程107/109/109/109/106/108、句柄599/615/609/609/601/607；Native私有内存非单调变化。有限样本及受污染总进程树不能证明绝无泄漏，需用修正采样器重验。

同配置重测已启动：工具session77239、runner PID30928，21.4秒采样runnerAlive=true且Get-Process存活。日志small-batch-reentry-resources-retry.log/.stderr.log、资源small-batch-reentry-resources-retry.jsonl、PID .pid。后续先轮询同一session，待完整结果再运行阶段分析与最终清理汇总，不重复启动。

### 资源采样退出竞态修复与有效重验

runtime-20261129T112643246779Z业务整轮通过、session77239 runnerExit=0/samplerExit=0，最终原始样本runnerAlive=false/processCount=0。但122011.6ms处一个浏览器子进程在属性读取中退出，产生name/privateBytes等null；严格summarize_process_tree拒绝missing process identity，不删除此样本后冒充全量资源验收通过。保留retry.jsonl与阶段分析，阶段样本有效但全量汇总失败。

sample_process_tree已增加读取前后Refresh/HasExited检查；属性不完整仍报错，只在确认进程已消失时容许退出竞态。随后runtime-20261129T113033147410Z同条件五次重入（session84803，新句柄）整轮及资源汇总均通过，runnerExit=0/samplerExit=0，最终0残留；六个单观众观察窗口均有1–2个有效样本、解码增加205/160/149/141/158/133。Host私有内存292544512→293941248（净+1396736，过程中有301854720峰值），句柄607→607、线程110→106；Native净+1003520、线程39→38、句柄185→189。有限次数未见线程/句柄线性累积，不证明长期绝无泄漏或所有分配归属。资源与阶段摘要small-batch-reentry-resource-{summary,windows}-retry2.json；旧两轮诊断失败保留。

### AV1流水线定位与新增物理送达失败

只读中心归属已回CASCADIA_HOSTING_WINDOW_CLASS，无需等待异步回复再次请求许可。正式AV1/当前候选Gateway/DDF DLL/144FPS/原0与5%各50输入条件，启用既有pipeline与SCTP数值诊断；start.py的两类manifest现记录这两个诊断开关的presence，与实现启用条件一致。runtime-20261129T113339465733Z实际窗口归属门槛通过，源144.0255FPS、解码63.6295FPS，整轮exit1。45个流水线窗口capture_ms中位4.853、encode_ms中位9.889、wait_ms中位0.036，hardware=false，采集/编码FPS中位64.33。encode指标围绕handle_one_frame（含编码处理与发布），不是独立libaom CPU基准；不能把确认等待当主要正常网络吞吐瓶颈。保留144目标，不用H264替代通过。

正常网络50输入完成：到应用median5/P95 12/max16ms，到解码标记66.3/84.1/90.5ms。5%只完成3样本，pending index3/step=application-event，源事件总53；第4次尚未被物理源观察到，不能描述为纯颜色/解码超时。末态媒体/原业务仍在，decodeErrors/chunkErrors/gap/fallback均0，实丢424，源lastTrusted=true。当前记录不足以区分请求失败、按键状态或焦点变化，5%阶段不通过。

input_probe新增有界HTTP完成元数据（256条、状态/耗时/未完成数、白名单错误名；不读正文/头/凭据，不替换原fetch Promise），并记录自有F4重复按下/抬起及最后事件；恢复原hook/监听器。新增3项请求观察回归与7项时序回归共10项通过，语法/diff通过。现按原正式AV1条件复测，日志stability-av1-input-completion-diagnostics.log，工具session32130仍在运行；先轮询该句柄，不能重复启动。当前没有并发构建或网络单测。

### 输入完成诊断复测终态

runtime-20261129T113834295790Z（session32130）整轮exit1，仅最终144FPS门槛未达：源144.0083、AV1解码63.9268 FPS。0%/5%各50个真实F4样本完成，源100次非重复按下/100次抬起、repeatEvents0；199个输入POST全部200，inFlight0，无解码/分片/gap/回退。正常到应用median5/P95 9/max13ms，到解码标记65.95/77.8/82.3ms；5%到应用5/73/327，到解码标记79/504.7/582.3ms。此前runtime113339的第4次5%物理送达超时未复现，仍保留未定位失败，不能称已修复。

### 反向H264物理A/B补齐

候选runtime-20261129T114049353274Z（session2712）、基线runtime-20261129T114246176361Z（session10561）均整轮exit0；同H264偏好对照资产、DDF/Native/Host、当前输入完成探针、pipeline/SCTP诊断及所有记录配置，manifest仅Gateway摘要不同，实际servedAdapter为fe154675…/67f54b59…。解码144.2245/143.9997 FPS，0%与5%各50输入、100按下/100抬起，所有输入POST200，无重复/解码/分片/gap/回退。

按候选/基线列：正常到应用median/P95/max 6/11/16与2/4/8ms，到解码标记57.6/64.2/65.5与51.25/57.7/59.7ms；5%到应用3/67/485与2/65/99ms，到解码标记102.85/711.9/838.2与109.5/988.3/1884.8ms。候选/基线实丢1063/20816与1284/25202。载体发送正常1410/2565、丢包1041/2719（含背景控制）；无视频20查询P50/P95/max 7.6/1045.8/1218.5与112.8/1233.4/1649.4ms。

结合前一配对，候选两轮最慢输入均较低，但P95一轮近乎不变、一轮较低，正常网络到画面慢约6–10ms；不是统计保证，也不能把载体消息减少等同UDP包或带宽节省。不改默认AV1偏好，不把H264通过代替AV1吞吐失败；合并保留为待综合验收候选，长尾尚未根治。原遮挡导致反向失败的记录保留，此次为新的完整对照。

本轮所有runner已终态，无待轮询任务。下一步补同业务真实物理输入与合成文件并发（先核对文件单请求上限与预算路径，保留原50+50输入及文件完整性检查），并继续定位偶发输入送达失败、AV1采集编码耗时、10%下UDP退化与切屏等原计划缺口。未部署/推送/提权或改安装目录，整体goal继续active。

### 同业务物理输入+32MiB文件并发新增严格验收（失败，不关闭缺口）

核对Host上传按128KiB块落盘、引擎单文件1GiB上限后，新增YOODESK_MEDIA_INPUT_FILES=1，仅STUN media-fps且INPUT_PROBE=1可用。默认8MiB smoke不变，新模式两项32MiB合成文件；种子上传后等待并行上传已发起且主下载已有字节，再开始原0%/5%各50输入。要求每阶段至少10项完整输入时间窗落在两项传输同时pending区间，未完成50样本不能通过。复用UDP夹具每方向8388608bit/s（1MiB/s）、队列524288字节；STUN直接路径不把签名中继速率当作实际执行，结果scope为udp-fixture-paced，并明确FPS先于文件负载测量，不冒称并发144FPS。sharedIO保留64KiB新媒体、完整性、连续性和预算门槛，新增文件窗口元数据；start manifest记录模式/文件大小/速率/队列与sharedIO摘要，新模式外层360秒。语法、14项相关Node回归、4项错误参数在建环境前exit2及diff检查通过。

候选runtime-20261129T115122370613Z（session89385）与基线runtime-20261129T115724374757Z（session91529）均exit1，正式AV1、同DDF/Native/Host/脚本/参数，manifest仅Gateway摘要不同；不是较易H264场景。源143.9681/143.9588FPS、初始解码62.1155/63.8480FPS。两轮0%随机丢包阶段50输入完成，到应用median/P95/max549/890/946与627.5/891/947ms，到解码标记675.55/976.7/1034.5与730.6/963.9/1041.7ms。此阶段仍有限速/排队，不能称纯无损LAN。

候选5%只完成17输入，第18项已送达并命中颜色但来源帧时序不可用；基线只完成7项，第8项同类失败。源68/58次按下和抬起，repeat0，已记录输入POST无非200。失败末态原业务ID保持、STUN载体保持，但mediaLane=false、mediaFallbacks=1、decodeErrors/chunkErrors=0。该时序探针只跟踪专用媒体重组器，因此转可靠通道后缺少原来源/分片时序；不能把该报错描述成物理按键未送达，也不放宽专用媒体连续性门槛。此前113339偶发未送达失败仍独立未定位。

文件并发候选/基线窗口71581/70662.2ms，新媒体8253732/8366122字节，132次控制查询、最大3579.6/4135ms；上传完成、主32MiB下载byteExact，但因专用媒体连续性失败，上传文件读回校验及后续预算断言未执行，不记文件全通过。随机/总丢包字段dropped为3267/3345，其中queueDropped为2616/2979（队列丢包是dropped子集，勿相加），因此不是纯5%随机丢包；队列峰值545461/546516字节为双方向合计峰值。候选5%已完成样本窗口Native SCTP诊断200条：RTO中位200/max800ms、pending中位81.5/max469、oldest中位132/max3056ms；0%输入窗口无Native恢复记录，不支持只归因Native。两轮scratch含隐藏项均确认0遗留合成文件，测试进程均终态。

基线复现说明该饱和直连负载下的失败并非本候选独有，但仍不能保证候选无影响。检查确认media数据通道固定1MiB ceiling是为40Mbps/100ms RTT保留在途容量；ViewerRateState的direct分类使签名中继桶豁免，不能拿中继速率当真实STUN带宽简单缩窗。当前总队列统计不分方向，下一步先增加上传/下载方向的队列丢包和峰值统计，再判断浏览器文件发送、Native媒体排队及RTT/带宽窗口的影响；可靠重传/协议/原门槛未改。整体goal保持active，当前无live runner。

### 队列方向化与64MiB覆盖修正进行中

UDP代理新增toBrowser/toNative各自的接收/转发/拒绝、随机/强制/队列丢包、当前/峰值排队字节与排队等待累计/最大值；不改变丢包种子推进、负载、转发顺序、队列或定时策略。browser_udp_fixture.stats对嵌套计数深拷贝，防止before快照后续被活对象污染；input_probe记录各阶段前后方向快照，失败finally也保留即时方向计数。真实UDP定向溢出/强制清队测试及现有来源隔离、输入/时序/媒体计量共16项回归通过，Python/JS语法与diff检查通过。

核对旧32MiB窗口时间戳，候选上传结束1795953214180，0%阶段最后样本结束1795953216417；基线同样在5%开始前上传已结束。因此旧两轮不能证明5%输入与两项文件同时进行，也未通过重叠门槛。新INPUT_FILES模式改两项64MiB（默认smoke仍8MiB，允许32MiB旧诊断），外层时限480秒，保留原50+50及每阶段至少10项完整测量落在双传输窗口内的门槛；文件更大为增加覆盖，不改写旧失败。新manifest记录64MiB。

input_probe在来源时序断言前明确拒绝专用媒体丢失，失败观察增加sameBusiness/mediaLane/fallbacks；sharedIO证据增加原业务/媒体/错误状态，避免将合法物理送达后的视频回退误报为输入未送达。未放宽专用媒体/文件/预算/输入门槛。

当前已启动正式AV1、候选Gateway、原DDF/Native、144FPS/1MiB每方向UDP夹具/512KiB队列/0与5%随机丢包的64MiB方向诊断，日志stability-av1-input-files-directions.log，工具session61115仍运行。先轮询原句柄，禁止仅凭观察超时重启；结束后读取input各阶段udpDirectionsBefore/After、udpDirectionsAtEnd与inputFiles.statsAfter，并按方向计算增量与排队等待，再判断浏览器上传还是Native发往浏览器侧主要拥塞。新负载尺寸不同，不与旧32MiB结果当同条件性能A/B；所有旧失败保留。当前没有并发构建/网络单测，未提权/部署/推送，goal继续active。

### 64MiB方向诊断终态：主要上传方向排队，末尾授权覆盖不足

runtime-20261129T120845604160Z（session61115）终态exit1，错误file/input file probe failed at verify-parallel-upload，初始源144.0061/AV1解码63.7812FPS。100真实F4按下及抬起全部完成，无repeat；0%随机阶段到应用median/P95/max1002.5/1211/1556ms，到画面1069.85/1353.6/1647.2ms。5%全50样本到应用129/844/1343、到画面386.2/1097.1/2135.8ms；但其中双传输仍active仅27项，不能把后段上传结束后的低延迟当丢包改善。双传输窗口内0%50项、5%27项覆盖满足数量门槛；5%该27项到应用216/1154/1343，到画面435.6/1422/2135.8ms。整轮仍失败，不替代旧32MiB失败。

0%输入窗口方向增量：发往浏览器（下载）36331接收、0随机/队列丢包、排队平均12.43ms、当时方向峰值89804字节；发往Native（上传）59172接收、0随机/1队列丢包、排队平均391.69ms、方向峰值524286字节、最大等待558.36ms。5%全阶段上/下随机丢包1396/1304，均无新增队列丢包；上传结束影响后段均值。全运行上传队列丢1678、下载0；上传最大排队558.36ms，下载124.67ms。数据表明此负载主要浏览器上传方向拥塞，不能只归因Native媒体固定1MiB上限。

文件并发141445ms、专用媒体13424853字节、247次控制查询max1802.4ms；上传和主64MiB下载完成且主下载byteExact，窗口末原业务/专用媒体保留、fallback0/解码与分片错误0，原聚合预算检查已进入后续读回阶段。最后64MiB上传文件读回报request-or-stream-failed（无HTTP状态）；约page303.4秒失败快照sessionId=null/reconnect=session_closed，接近FPS夹具固定300秒授权，需修正授权覆盖后排除，不冒称HTTP读回已通过。

过期后SDK清理未能删除两项64MiB合成文件。已只读确认路径仅runtime120845/shared-io/{seed.bin,parallel.bin}，逐一比较生成算法SHA256并确认父路径/大小后本地删除，未递归删除；两项均与合成算法哈希一致，但本地核验不代替远端读回门槛。旧报告与失败完整保留。

修正media_fps仅INPUT_FILES长测签发600秒邀请（480秒执行+裕量），正常仍300秒，报告与manifest记录请求寿命，不在测量中续期/更换授权；JS/Python语法及diff通过。现有引擎对JSON files.write/read明确返回file payload requires the binary transfer interface，不能把保留字段schema当可用分块API。逐块确认上传尚未实现；若采用需设计兼容二进制偏移与能力声明，保留原授权/游标/完整性约束，不改可靠传输语义。

当前仍按原全流64MiB上传、正式AV1、原速率/队列/0及5%与原门槛复测，只扩大测试授权覆盖以便完成读回；日志stability-av1-input-files-grant600.log，工具session16573已确认live，先继续轮询，不重复启动。未改变Native/Host/DLL二进制或部署，goal继续active。

### 600秒授权下文件读回完成，物理输入首样本归属失败

runtime-20261129T122050524091Z（session16573）终态exit1，错误input target is not the owned foreground fixture；input phase0/index0/foreground，未产生物理输入样本，未执行5%随机丢包。因此不作为弱网输入+文件并发通过，也不能与上一轮50+50输入的负载结果直接归因对比。邀请寿命实际记录600秒，page315.7秒后原业务仍在，无session_closed，说明当前授权覆盖充足。

文件子项passed=true，两项64MiB远端读回均byteExact，原业务与专用媒体保留、无解码/分片错误/回退；窗口132848.8ms，新媒体10406776字节，255次控制查询max2361.9ms，观测77515640字节<=预算139673161（UDP夹具范围，不是STUN执行签名中继预算）；scratch含隐藏文件确认0遗留。初始源144.0385/AV1解码63.6415FPS，原144门槛仍未达到。旧300秒关闭失败保留，不能说已证明其只有授权这一原因。

为定位前台干扰，input_probe每次输入前重新bringToFront自有source，再执行原所有权门槛，pending保存foreground/centerOwned/ownerClass布尔/类名，不保存窗口标题或外来像素。pin_motion新增ownership-only，输入检查不采像素；初始/颜色验证只在确认中心归属自有窗口时取RGB，外来窗口rgb=null。start manifest补pinMotion源哈希。JS/Python语法及diff通过。后续完整测试期间只轮询已存在工具进程句柄，终态前不额外启动shell读日志，以减少可能的前台抢占；这是一项测量干扰防护，不把旧偶发送达失败归因已解决。

下一轮计划继续同条件64MiB/600秒授权/正式AV1并发，日志stability-av1-input-files-focus.log，session以工具实际返回为准。现有Yamux已有标准PING请求/ACK，可作为约束批量上传写入预量的候选机制；尚未实现或验收上传确认窗口，不把保留JSON files.write字段当可用引擎API。下一阶段优先验证已有协议机制的关闭/取消/超时与真实互通，避免凭Native固定窗口猜因果。goal继续active，未部署/推送/提权。

## 上传接收确认窗口候选（未最终验收）

### 完整64MiB物理并发基线已取得

runtime-20261129T123320498299Z（工具session49500）终态exit1，唯一最终错误new media lane did not meet configured decoded FPS；源144.0218/AV1解码63.0937FPS。600秒测试授权、source每样本bringToFront/原归属门槛、期间仅轮询工具句柄后，0/5%各50真实F4全部完成，按下/抬起100/100、repeat0、输入POST无非200，原业务/专用媒体保留，gap/fallback/解码/分片错误0。旧113339偶发未送达仍保留未定位，不把本轮成功当已证明其原因。

两项64MiB远端读回byteExact、文件子项passed=true，窗口143742.5ms、新媒体11857865字节，251控制查询max1861.5ms，观测78966729<=预算151096034（UDP夹具口径）；双传输内完整输入覆盖0%50、5%31，scratch0残留。0%到应用median/P95/max897.5/1238/1348ms，到画面1051.95/1445.3/1463.3；5%全50为122/544/1339与452.35/949.8/1710.4ms，实际双传输31项为144/544/1339与464/949.8/1710.4ms。功能送达与完整性有证据，但交互延迟仍差，144FPS未过，goal不完成。

### SDK候选实现与检查

使用既有标准Yamux PING(SYN)/ACK、stream0、32位nonce，不新增文件HTTP字段/JSON块入口或变更Native协议。ping待确认最多32、超时15秒；取消/关闭释放计时器，迟到/错nonce/异常ACK不完成等待，id不回绕。确认仅证明此前字节到对端解析器，不证明HTTP执行、落盘或视频解码。

新增upload-window.js按同一mux共享发送信用，大块application/octet-stream在达到约64KiB阈值后等对端确认，HTTP分片与小前缀可能有一个分片级偏差；小JSON/小二进制绕过，取消或部分发送不盲退未知信用，下一有效确认覆盖之。提前最终响应取消上传等待但保留403等状态及JSON正文。RTC和resumable启用，普通WSS默认路径保持原配置；未改授权/CSRF/资源绑定/重传/默认编码偏好。固定64KiB尚属性能候选，需真实丢包/高RTT/退出/切路与吞吐对照，不宣称最终策略。PING超时等低层错误到产品提示的映射在验收前仍需复核。

已按各SDK原差异同步六仓库，未整文件覆盖Gateway较新Yamux/HTTP实现到其他仓库。21个实际存在模块基线保存artifacts/upload-ack-baseline（VNC/RDP/SSH无resume-mux，不假造模块）；sync_upload_ack_sdk.py对全部替换先验证后写，草稿锚点不符时未修改目标，已完成一次同步，勿直接重复执行旧锚点脚本。六套完整前端821通过/3跳过，六套目标lint通过，生成适配器全部更新；新增Gateway切路确认回归单独通过（旧载体回复不完成等待，新载体重放后原确认可完成）。Gateway首次全测因适配器过期失败已保留log，重新生成后全套通过。最终Gateway全测日志gateway-frontend-upload-window-final.log以实际结果为准。

### 同源二进制与真实Native互通

构建helper artifacts/build_upload_ack_pair.py，临时还原Gateway四模块做基线，finally恢复候选源码/适配器再构建候选；新upload-window模块基线未引用。基线v2-upload-ack-baseline-gateway.exe SHA256=8e6b0ebf48e96b7e44d336024ae595eeb192f7caaecd25d84d3a401d59f7d5d7，与上述完整并发基线所用v2-small-batch-gateway.exe逐字节相同。候选v2-upload-ack-window-gateway.exe SHA256=59e9c53b9a2f94ae1dc05f282953f966fac38829f34f42921bdec5a1c4083d46；适配器基线fe1546757ac8714601c23626224c55ecaf4e04c1115b5a74d06f63d8d7c64153/候选eff39a2f0addf31f9cd1cf371f5d434845f7f5f2cc50dd48e8006e5a51e642aa，记录upload-ack-pair.json。原Native/Host/DDF二进制不变。

Gateway完整go test ./...、go vet ./...、patched yamux go test ./...均通过，后者53.503s，日志upload-window-{go-tests,go-vet,yamux-tests}.log；50238/39050/16109均终态。真实TURN双端relay、正式AV1/30FPS/双向1MiB/s/两项8MiB文件runtime-20261129T131614962823Z整轮通过（session50181 exit0），原业务/媒体、两项byteExact、新媒体227752字节，8160.8ms窗口、68查询max28.3ms，聚合8616360<=8928317；说明现有Native与新SDK确认窗口能完成真实文件互通，不等于已证明弱网延迟改善。日志upload-window-interop-turn.log。

下一步使用候选二进制跑同条件正式AV1/64MiB/每方向1MiB UDP夹具/512KiB队列/0与5%/50+50物理输入，与已验证完整基线123320对照，核对全部manifest（实际servedAdapter为准）、方向队列、输入、文件、重叠覆盖、吞吐及最终清理。旧基线二进制已证实逐字节相同，可复用但其余记录摘要若不一致不得宣称严格配对；必要时补新的基线。测量期间只轮询进程句柄，终态前不启动额外shell/构建/单测。日志计划upload-window-av1-input-files.log，实际session以工具返回为准。未发布/推送/安装/提权，goal继续active。

### 首轮64MiB确认窗口实测：上传排队下降，但5%阶段失败

runtime-20261129T133055697258Z（session40217）终态exit1，错误input timing lost dedicated media lane；实际servedAdapter=eff39a2f0addf31f9cd1cf371f5d434845f7f5f2cc50dd48e8006e5a51e642aa，与123320完整无确认基线manifest除gateway/browserAdapter外全部一致。初始源144.0348/AV1解码64.8956FPS，144目标仍未达。

0%阶段50输入完成：到应用median/P95/max11/310/344ms，到画面178.4/488.9/515.1ms；对应基线897.5/1238/1348与1051.95/1445.3/1463.3。上传方向排队平均388.14→7.90ms、峰值524288→63319字节，无确认基线该阶段队列丢2、候选0；下载方向平均13.12→110.30ms，峰值89893→157854，无队列丢。说明上传瓶颈明显缓解，但并非所有方向都改善。

5%仅完成22项，第23项已物理送达并命中颜色，但专用媒体已回退；源73次按下/抬起、repeat0、输入POST无非200，原业务保留。文件并发154867.3ms、新媒体11258098字节、上传与主64MiB下载完成（主byteExact）；控制监测器有一次5秒TimeoutError，62次已完成查询max1571.4ms，此max不含失败那项。监测错误优先返回，上传文件读回/最终连续性与重叠断言未执行，不能记文件全通过。SDK清理后scratch含隐藏项0文件。旧失败/数据完整保留，尚未验收候选。

### 有界标准PING探测修订（假设待实测）

停等确认可能让SCTP尾部丢失缺少后续TSN以触发快速重传；这是待验证机制，不能把上轮失败唯一归因于它。新增同nonce标准PING的100ms有界探测，最多额外6次，不重发HTTP/业务数据、不改15秒总期限、800ms参考帧保护、SCTP参数或载体监测。Native vendor/yamux::on_ping已只读确认stream0 SYN可重复回ACK。关闭/取消清理deadline+probe两计时器，最多32个等待与64计时器；probeLimit仅0..6。零探测对照保留一次请求的原wire行为。

新增纯数值_pingStats（请求/成功发送/额外探测/完成/失败/超时、完成耗时总量与最大值），Node验收通过media socket的_stream.conn只读采样白名单数字，记录阶段前后/失败时与文件前后；不保存nonce、业务正文或凭据，旧mux返回unsupported，快照不后续变动。两个快照回归通过。失败提示映射为Upload connection stopped responding，内部cause保留供诊断，取消reason原样传递，不对未知发送退款。

修订同步六SDK，旧确认窗口源码27个实际模块归档artifacts/upload-ack-no-probes，旧二进制v2-upload-ack-window-gateway.exe保持59e9c53b…不覆盖。六套完整前端852通过/3跳过，目标lint全部通过，适配器更新；PING专项新增延迟回执、有界次数/期限、零探测、非法配置覆盖，切路回归仍通过。

新helper build_upload_probe_pair.py只改Gateway默认probeLimit=0/6构建两端，finally恢复6。统计无探测基线v2-upload-ack-stats-gateway.exe SHA256=df1a77c80f74dc22077681209863b472bc3b65047951c26599e20386fd84fc3c，adapter=c56e3b6498a52c30c6aa41a9fd9c3bb3f16eb78c5ae35be45018edb3434726d1；探测候选v2-upload-ack-probes-gateway.exe SHA256=bfb8458b74efdc356dbe54118369c80fce9fd497a6a85665bde4b82a282bcccb，adapter=761b0116e08c4c8d66de517df328603801cbfcfddb37c9015150d94917c62793。清单upload-ack-probes-pair.json，尚未实测该对子。

当前只有完整Go检查仍live，工具session22588，日志upload-probes-go-tests.log；vet已通过（upload-probes-go-vet.log），构建49706终态成功。先继续轮询22588，结束并确认成功后再开始0探测基线/6探测候选同条件64MiB物理并发，实际receipt snapshot的probeLimit/完成数/探测数应与二进制配置对应。不得在Go检查仍运行时启动真实性能测量。全部Native/Host/DDF二进制不变，未发布/推送/提权，goal继续active。

Go完整检查session22588已终态exit0，vet与构建亦通过。现启动统计无额外探测（probeLimit0）新基线物理64MiB并发，日志upload-ack-stats-av1-input-files.log，工具session以实际返回为准；测量期间仅轮询该句柄，禁止额外shell、构建或单测。结束后先核对receipt快照probeLimit0/计数，再跑probes6候选，旧失败保持。

### 新零探测物理基线被前台阻挡，后台黑洞恢复通过

runtime-20261129T141337733706Z（session57408）在连接前因fixture desktop is occluded before connection失败exit1。自有source foreground=true且visible/topmost，但中心ownedByFixture=false、ownerClass=Shell_SystemDialog、rgb=null，未产生FPS/输入/文件性能数据；该轮不能当probeLimit0性能基线。只读进程确认中心来自PickerHost PID7480、创建22:13:42，父svchost1860，未读取/记录标题、命令行、外来像素，未操作外来窗口。创建时点与启动相近但尚未定位来源，不把它断言为测试自己或用户引起。已异步请求用户处理，继续可独立后台验收；不触发UAC。

media_smoke finally新增安全数值uploadReceipts快照（SDK旧媒体socket对应逻辑mux，旧实现可unsupported），语法/diff通过。真实probes6候选resume黑洞+8MiB文件runtime-20261129T142353793203Z（session74985）整轮exit0：自动恢复3407.8ms，切路时双传输pending、原可靠视频socket同一；两项8MiB远端byteExact，66次原业务控制查询max3304.6ms，decoded228→387，原业务/媒体连续。该窗口budgetScope=direct-and-switch-window-exempt、mediaBytes0，不作为稳态预算或专用媒体保留证明。

真实确认统计enabled=true、probeLimit6、pending0，requests/sent/completed均256，failed/timeouts0，completed耗时总1205.6ms、最大22.5ms，probes0。说明实际Native确认功能与自动回退互通，但本轮未触发额外探测，不能宣称真实迟到确认被探测救活或本次挂起PING跨黑洞（已有的节点模拟切路回归不等同此实测）。scratch含隐藏项0文件，全部测试/构建/Go检查句柄均终态，当前没有live runner。

新SDK确认候选仍未验收：旧0%上传平均排队约388→7.9ms、到应用median897.5→11ms已观察到；5%媒体回退/5秒查询Timeout失败仍未解决。额外6PING只是待实测机制，不改800ms参考保护/15秒PING期限/SCTP恢复参数。后续优先补probeLimit0/6同条件64MiB物理对照，先确认前台归属；等待用户窗口处理期间可做受控ACK延迟的Native互通/退出测试，以真实触发额外探测（该诊断尚未实现，不替代原64MiB严格门槛），并完成高RTT吞吐影响及其他原计划缺口。goal保持active，未推送/部署/安装/提权。

### 受控200ms ACK延迟真实Native互通对照通过（不代替弱网物理门槛）

复查中心仍Shell_SystemDialog，尚未收到用户处理反馈；未关闭外来窗口或启动新物理测量。独立后台诊断新增receipt_ack_delay.mjs，仅延后收到的、匹配当前等待的stream0/PING/ACK/空body，普通DATA与未知回执直接放行，不伪造ACK；最多256个计时器，溢出标记失败，退出恢复原处理器并清理延迟回调，关闭mux不再投递。Node回归3项加数字快照2项均通过，4项非法/错误模式参数在建环境前exit2。YOODESK_MEDIA_SMOKE_RECEIPT_ACK_DELAY_MS仅0或200、独立v2/TURN/文件烟测，manifest记录值与helper摘要；ACK延迟观察要求>=195ms（5ms计时裕量）、有真实延迟回执、无溢出且恢复成功。正常模式默认0未变。

候选6探测runtime-20261129T143443813244Z（session92708）整轮exit0：512个真实ACK被延迟、最小观察200ms、无溢出、restore成功且无待清计时器；实际配置enabled=true/probeLimit6，requests256/sent573/probes317/completed256，failed/timeouts/pending均0，完成耗时总53230.9/max218.3ms。两项8MiB远端byteExact，原业务/媒体保留，文件窗口27023.9ms、新媒体562124字节、242查询max32.6ms，原签名稳态预算断言通过。

零探测对照runtime-20261129T144101428728Z（session14296）整轮exit0：256个真实ACK被延迟、最小200.1ms、restore/无溢出/无待清回调；probeLimit0，requests/sent/completed256，probes/failed/timeouts/pending0，完成耗时总53361.2/max243.4ms。两项8MiB远端byteExact，原业务/媒体保留，窗口27182.9ms、新媒体541038、243查询max36.4ms，预算通过。两轮scratch0文件，全部runner终态。

该对照真实触发额外探测并验证Native接受同nonce重复请求、客户端容忍迟到回执及资源清理；因为所有ACK均人为延后200ms且SCTP未施加随机丢包，两端完成时间相近符合设计，不能将最大值差异当统计收益，不能声称已证明SCTP尾部丢失快速恢复或原64MiB/5%通过。旧实际5%媒体回退与监测Timeout失败保持。

下一步原0/6探测64MiB物理对照仍待前台PickerHost处理（已异步请求）；期间可继续新窗口的真实授权撤销/中断清理与高RTT吞吐影响验证，禁止用较小受控场景替换原验收目标。当前无live runner，未改Native/Host/DLL/安装目录、未提权/推送/部署；goal保持active。

### 真实Native待确认上传主动取消与信用恢复通过

新增receipt_cancel_probe.mjs及YOODESK_MEDIA_SMOKE_RECEIPT_CANCEL=1，限独立v2/TURN/文件烟测，不能与200ms ACK延迟组合。receipt_ack_delay支持验收专用held模式：只扣留真实匹配PING ACK、不投递伪造确认，最多256项，恢复时丢弃所扣元数据并删除hook。sharedIO二进制验收包装新增可选signal，原两参行为不变（仅测试包装，不改产品API）。手动扣留/信号转发及旧计量/快照共9项回归通过，3项参数拒绝在建环境前exit2，语法/diff通过。

runtime-20261129T145451956101Z（session52157）整轮exit0。先创建自有1MiB未完成作业，实际ACK已被扣留、额外探测已发送后，主动AbortController取消；pendingBefore1→pendingAfter0，错误AbortError，transportClosed=false，发送计数取消前2/750ms后仍2，观察额外探测1。扣留真实ACK2项恢复时丢弃，restore成功、无溢出，SDK作业取消后staging为空。此为明确客户端取消，不描述为服务端撤权或网络丢包证明。

随后在同一mux完成原两项8MiB远端byteExact，窗口8183.8ms、新媒体155526字节、68次控制查询max39ms、原业务/媒体保留、预算8544134<=8952434。总确认requests258/completed257/failed1（主动取消预期）/timeouts0/pending0，说明未知信用未盲退且下一次真实确认后可继续正常上传。源文件完整性/正常互通未因取消而卡死。

### 服务端实际协议撤销通过（独立现有验收）

runtime-20261129T145717185133Z（session17673）新probes6候选使用现有verifyRevocation、kind=protocol，整轮exit0。16MiB上传实际staging262144字节且仍pending时，测试Host禁用desk协议返回200；旧视频socket关闭、2个视频数据通道关闭、flow0，进行中上传被拒绝409，后续文件请求403且非deadline，staging清理。协议恢复200后旧授权401/旧未用邀请401；新邀请200、能力200、新视频解码3帧且无解码/分片错误，旧授权仍401、旧视频保持关闭。底层共享media-cap/peer未必关闭（peerClosed=false、capClosed=false），不将合法剩余传输能力当越权；业务撤权由原权威检查证明。确认requests/completed11，failed/timeouts/pending/probes0。未声称该轮正好在挂起PING时撤权，挂起等待的主动取消由上一独立实测证明。

全部runner均终态、当前无live测试。Gateway全套前端含新包装回归日志gateway-frontend-receipt-cancel.log以实际结果为准；其他五SDK未变，不重复已通过完整检查。物理64MiB/5%仍待用户处理PickerHost，旧失败和AV1约63FPS瓶颈不关闭。下一步还有高RTT下确认窗口对吞吐的影响（固定64KiB需真实对照，不用人工200ms ACK延迟冒充实际网络高RTT），以及原64MiB/5%物理对照与其他矩阵缺口。未提权/部署/推送/安装，goal继续active。

### 真实UDP高RTT文件吞吐对照：固定64KiB确认窗口出现回退

新增验收专用YOODESK_MEDIA_SMOKE_UDP_FILES_DELAY_MS（空值禁用，0/50启用），仅独立v2/STUN/FILES可用。复用固定peer UDP代理，在ICE/DTLS/SCTP整条路径每方向施加50ms真实延迟（名义RTT100ms），文件阶段每方向8388608bit/s与524288字节队列；不是只延后ACK。默认TURN/resume烟测不变，签名中继桶不冒充STUN执行限速。保留两项8MiB远端完整性、64KiB新媒体、原业务/媒体和原预算断言；明确不含物理输入/可见FPS，不能替代64MiB/0及5%严格物理对照。manifest记录延迟/速率，sharedIO增加seedUploadElapsedMs/uploadElapsedMs/downloadElapsedMs，避免混合窗口误当上传耗时。语法、4项建环境前参数拒绝及3项现有计量/信号包装回归通过。

原无确认8e6b0…版本runtime-20261129T150628582489Z（session86546）整轮exit0，实际profile delayMs50/rateBps8388608/queueBytes524288/lossPercent0，selected STUN。种子上传15586.5ms、并行上传10156.9ms、主下载16023.2ms，37查询max524.5ms、新媒体265840字节；两项8MiB读回byteExact、原业务/媒体保留、预算通过。dropped3890均queueDropped，不称纯无损路径；确认快照enabled=false/unsupported，符合原基线。

固定64KiB+probes6候选runtime-20261129T150925953446Z（session38993）整轮exit0，manifest除Gateway外全部摘要/参数一致；实际profile同上。种子上传28382.1ms、并行上传32364.5ms、主下载13657.4ms，122查询max397.6ms、新媒体671985字节；两项8MiB读回byteExact、原业务/媒体保留、预算通过，dropped/queueDropped均0。确认enabled=true/probeLimit6，requests/completed256、sent525/probes269、failed/timeouts/pending0，完成等待总36923.7/max335.2ms。

单轮并行上传10.16→32.36秒（约3.19倍），种子15.59→28.38秒；下载16.02→13.66秒，控制最大524.5→397.6ms，且排队溢出消失，但不足抵消上传吞吐回退。此为原无确认版本与整体确认候选的真实网络对照，不将变化唯一归因额外PING。固定64KiB停等候选不能最终验收，不通过降负载或放宽时限把它说成稳定优化。

下一阶段需改为适量在途的滑动/适应性接收确认信用（尚未实现），保留同mux共享配额、小请求独立路径、部分/未知发送不盲退款、每请求取消隔离、迟到/跨载体回执不会错放信用、等待数/内存/计时器有界。要重新证明低RTT原388→8ms排队改善、高RTT吞吐不显著回退，并复测取消/撤权/黑洞/原64MiB与5%媒体连续性。物理部分仍等PickerHost处理，不把本组8MiB后台通过代替。当前全部runner终态，没有live测试；原Native/Host/DDF均未改、未部署/推送/安装/提权，goal保持active。


### Gateway 滑动上传确认候选及真实对照（尚未最终验收）

本节依据保留的 JSON 报告重新写入，修复先前通过 PowerShell 管道追加中文造成的问号乱码；未改写此前历史结果。前一目标轮次为 progress，产品代码、回归、二进制和真实报告均已改变。本轮继续轮询原 session27025 至终态，未因观察超时重复启动。

Gateway 的 upload-window.js 改为每65536字节发出真实累计 PING 回执，最初共享上限262144字节、最多4个在途回执。HTTP chunk 前后缀也计费，所以16384字节载荷首次满额阻塞时累计245760字节。只按回执标记前的字节释放信用；乱序旧回执不回退已确认位置；部分失败与取消保留未知债务。错误按请求 signal 隔离，新 owner 可用新真实栅栏恢复。满额等待的主动取消可立即离开队列，其他 owner 回执保持有效。新增 finish 在关闭 HTTP 写侧前等待本请求回执；403提前响应保留原状态/body。累计位置超过 JS 安全整数前拒绝，避免复用身份。小控制请求仍绕过批量队列。

其他五份 SDK 暂保持固定窗口，不能称六份已同步滑动策略。独立二进制全部保留：

| 候选 | SHA256 |
| --- | --- |
| v2-upload-sliding-gateway.exe，最初256KiB | 5a9d5311b152659c20591f434404f6e6eb4b09d30bb0adad828f56e463293a8f |
| v2-upload-sliding-cancel-gateway.exe，补即时取消 | cbe21f69a26cf9b2fcc5b33804edf6d2ac749f00c986e2042a0c38e30e5d39b5 |

即时取消版 adapter 为 e90978eb2888268ecd739da3e7c66e1be3dd4f2dad4299e31a5f01cb1a39f9ff，源码与 manifest 保存在 desk/artifacts/upload-sliding-snapshot/。10项窗口回归通过，Gateway全套179 pass/1 skip（upload-sliding-cancel-frontend.log），目标 ESLint 通过。首次全套在生成SDK前因旧生成物 build-check 失败，执行 node build.mjs 后全套通过。此次 Go 未改，只构建 Gateway，不宣称重跑 Go 全套。

真实 UDP 文件测试全部使用双向8MiB远端读回逐字节校验、原业务/媒体连续性和原预算断言。每方向1MiB/s、队列524288字节；delay50 为每方向50ms真实延迟，delay0 为无注入延迟。不含物理输入和可见 FPS，不替代64MiB物理门槛。下表全部终态 exit0，文件、连续性和预算通过：

| 版本/注入延迟 | runtime | 种子上传ms | 并行上传ms | 主下载ms | 控制次数/最大ms |
| --- | --- | ---: | ---: | ---: | --- |
| 最初256KiB / 50ms | runtime-20261129T152929175646Z | 10196.4 | 13152.4 | 13659.9 | 32 / 416.4 |
| 即时取消256KiB / 50ms | runtime-20261129T153430761920Z | 9301.4 | 12871.5 | 13748.7 | 33 / 396.7 |
| 即时取消256KiB / 0ms | runtime-20261129T153613110049Z | 8643.6 | 9755.1 | 9754.1 | 28 / 335.9 |
| 原无确认 / 0ms | runtime-20261129T153740546155Z | 10096.3 | 9590.1 | 13955.8 | 31 / 669.4 |
| 原无确认 / 50ms复测 | runtime-20261129T153948508690Z | 11506.2 | 9203.6 | 17110.3 | 37 / 856.3 |

对应 session 依次4241、8825、60742、81384、27025，均已终态。对应日志为 upload-sliding-udp-delay50.log、upload-sliding-cancel-udp-delay50.log、upload-sliding-cancel-udp-delay0.log、upload-baseline-udp-delay0.log、upload-baseline-udp-delay50-repeat.log。两轮256KiB高RTT回执均256完成、failed/timeouts/pending0，额外探测394/379；低RTT候选256完成、305额外探测、无失败/超时/残留。

排队均值按 statsBefore/After 的 queueWaitSumMs 和 queueWaitSamples 作差计算，避免混入启动样本；高RTT均值包含50ms固定单向传播。原高RTT无确认首轮上行151.79ms/3890队列丢包，复测137.51ms/1418丢包；256KiB即时取消版72.18ms/0丢包。低RTT原版149.44ms/642丢包，候选84.46ms/0丢包。低RTT上传+1.72%，控制最大约减半，下行也更快；这只是同规格单轮证据，不声称统计显著。原64MiB物理固定窗口8ms与这里负载不同，不能混称已保留同等改善。

高RTT原版并行上传两轮10.16/9.20秒，256KiB滑动两轮13.15/12.87秒，吞吐差距得到重复证据，不能认定达标。汇总见 desk/artifacts/upload-window-comparison.json；manifest除 Gateway 及标明仅为工作区输入的 browserAdapter 摘要外一致，实际嵌入版本以二进制为准。

即时取消256KiB版真实 TURN 取消恢复 runtime-20261129T153255505929Z（session17056）exit0，upload-sliding-cancel-receipt.log：真实ACK扣留后 pending3→0、AbortError、transportClosed=false，sent取消前6/等待750ms后仍6，probes3；held6回执恢复时丢弃，stagingCleaned=true。随后同mux双向8MiB读回准确，窗口8092.4ms，67控制max33.4ms，原媒体/业务保留、预算通过。总 requests260/completed257/failed3（预期主动取消）/timeouts0/pending0。这是客户端取消，不替代服务端撤权证明。

严格64MiB、默认AV1、144FPS请求、0/5%各50输入重测 runtime-20261129T153150907639Z（session23147）exit1，upload-sliding-av1-input-files.log。连接前 fixture desktop is occluded before connection：source foreground/visible/topmost=true，但中心 ownedByFixture=false、ownerClass=Shell_SystemDialog、rgb=null；没有输入或FPS性能数据。没有操作外来窗口、记录其标题/命令行、保存桌面内容或绕过归属门槛。未触发 UAC、提权或将凭据写入脚本/日志。

当前新试验将 Gateway 共享窗口从256KiB改为384KiB（393216字节）、最多6个在途回执，仍按64KiB间隔标记。边界、乱序和取消10项回归已通过，尚待构建及真实高/低RTT复测。256KiB源码/二进制均保留，384KiB不视为已接受。后续还需策略取舍、五SDK同步、撤权/切路/黑洞、64MiB/5%物理以及原计划其余矩阵。Native/Host/DLL未改，未部署/推送/安装，goal保持active。

### 384KiB扩窗实测反向，已撤回；继续隔离额外探测影响

384KiB候选完成构建和Gateway全套179 pass/1 skip、目标ESLint；其10项窗口测试验证最多6回执和393216字节边界。源码快照为desk/artifacts/upload-sliding384-snapshot/，二进制v2-upload-sliding384-gateway.exe SHA256 c9e49f5235fe05945b56eb8553ddc2c51e06bd8bc24884824d4af6949a017822，adapter c26f3d016d9269706c10686a44ada6a9fea15ef7bbb0c7a629df483c6a6ec03b，均保留。

runtime-20261129T154413414429Z（session92927，upload-sliding384-udp-delay50.log）终态exit0，实际100ms RTT/每方向1MiB/s；两项8MiB读回准确、原业务/媒体与预算通过，但种子9114.9ms、并行上传15146.4ms、下载13632.1ms，24控制max1079.6ms，上行平均等待96.42ms、峰值338701字节、无队列丢包；回执256完成、986发送/730额外探测、最大1029.1ms，failed/timeouts/pending0。相对256KiB吞吐和控制响应均更差，不因整轮passed而接受。已从保留快照恢复Gateway的256KiB产品源码、原测试和生成adapter，实际adapter恢复为e90978eb2888268ecd739da3e7c66e1be3dd4f2dad4299e31a5f01cb1a39f9ff。

下一项是只改变额外PING探测的诊断对照，不能先认定探测为原因。helper desk/artifacts/build_sliding_no_probes.py 暂将默认probeLimit6改0，构建独立v2-upload-sliding256-no-probes-gateway.exe后finally恢复原源码及adapter，并验证字节一致；其余共享窗口/真实回执/15秒期限都保留。诊断二进制SHA256 029f54fda981c9f1c6e013a5f697b2f4d68cc499972f43f621597a72267c68c8，诊断adapter 7c1ccd47db9ff1d96301e56709f935fe93099e4c51edea0210a51f1c473719fa；产品默认仍为6探测，不是永久关闭恢复机制。构建摘要见sliding256-no-probes-build.json。

已启动同规格真实100ms RTT诊断session91717，upload-sliding256-no-probes-udp-delay50.log，本段写入时live，只能继续轮询同句柄，不重复启动。其他runner均终态。汇总工具desk/artifacts/summarize_upload_windows.py仅从已完成报告提取合成指标，不读取令牌/载荷；目前已收录原基线复测及384KiB结果。原物理遮挡和AV1门槛仍未解除，goal保持active。

### 关闭额外探测未恢复吞吐；试验更细的信用释放

session91717已终态exit0，runtime-20261129T154641905105Z，真实100ms RTT/每方向1MiB/s。两项8MiB远端准确、原业务/媒体及预算通过，种子9391.8ms、并行上传12670.1ms、主下载13747.1ms，34控制max365.8ms，上行平均等待72.59ms、峰值193838字节、无队列丢包；实际probeLimit0，requests/sent/completed均256，probes/failed/timeouts/pending均0。关闭额外探测仍约12.67秒，未恢复原无确认9.20/10.16秒吞吐，不支持将主要回退归因探测流量；不将单轮差异视为严格统计因果证明。已收录汇总JSON。产品默认仍probeLimit6。

恢复256KiB/64KiB标记源码及adapter后，Gateway全套再次179 pass/1 skip，日志upload-sliding-restored-frontend.log。随后新候选保持256KiB共享硬上限，将标记间隔缩至32768字节、最多8个在途回执，单次write仍限65536字节（实际HTTP块约16392字节）。首次标准HTTP满额仍为245760载荷字节，此时7个回执；测试以8×32768字节验证8个回执和262144总债务上限、取消立即离队但不取消其他owner。10项窗口回归、目标ESLint、Gateway全套179 pass/1 skip均通过，日志upload-sliding32-frontend.log。此为减少信用释放粒度所致空档的待测假说，尚未证明收益。

新二进制v2-upload-sliding32-gateway.exe SHA256 01ce3abaa2d4fcf7f136849ef05f78ba70d9ad52556d7ca39225cb7c75804665，adapter 65fe956a82c38e81d193cc4e9888b2f355c4951d62fbacf9d7817f020d164593；源码及manifest保存在desk/artifacts/upload-sliding32-snapshot/，所有旧候选均保留。只更新Gateway，其他五SDK未同步这个试验。真实100ms RTT/相同8MiB文件测试session85543已启动，日志upload-sliding32-udp-delay50.log；本段写入时live，继续轮询同句柄。没有其他live测试。未修改Native/Host/DLL、未提权/部署/推送/安装，原64MiB物理/5%及完整矩阵仍未完成。

### 32KiB标记反向，恢复64KiB并增加有界耗时观测

前一目标轮次为progress，本轮继续同一session85543至终态exit0，runtime-20261129T154913117773Z；未重复启动。真实100ms RTT、每方向1MiB/s、两项8MiB完整性/业务/媒体/预算均通过，但种子9717.3ms、并行上传16749.7ms、下载13629.5ms，27控制max1576.4ms，上行平均等待86.63ms、峰值208769字节、无队列丢包；回执512完成、1509发送/997探测，最大1649.3ms，failed/timeouts/pending0。比64KiB标记的两轮约13秒更差，不接受这个试验；已从保留快照恢复256KiB窗口/64KiB标记/最多4回执和相应测试。汇总JSON已收录32KiB结果。

接下来不依据回执总耗时直接猜测瓶颈：Gateway UploadWindow增加聚合数值计量（_uploadWindowStats）：capacityWaits/Ms、slotWaits/Ms、operationMs、finishMs、writes/reservedBytes、peakDebtBytes、receiptStarts/peakReceipts及配置上限。分别观察信用等待、回执槽位等待、实际write操作等待与收尾；不保存逐请求记录、身份、路径、header或载荷，不添加计时器。计量与15秒期限/重传次数/信用规则无关，不算业务ACK或磁盘提交证明。

snapshotUploadReceipts仅复制显式白名单中的有限非负数值，旧mux给uploadWindow=null，既不复制mux对象也不暴露任意属性。窗口10项与快照2项回归通过，Gateway全套179 pass/1 skip及目标ESLint通过（upload-sliding-timing-frontend.log）。源码、快照helper与manifest保存在desk/artifacts/upload-sliding-timing-snapshot/。其他五SDK尚未同步。

计量候选真实100ms RTT测试session86485已启动，upload-sliding-timing-udp-delay50.log；本段写入时live，继续轮询同句柄，不因观察超时重复启动。其他runner已终态。原物理遮挡、AV1及原计划范围保持未完成，未提权/部署/推送/安装，goal保持active。

### 高RTT计量实测完成，继续实际5%丢包文件/控制/媒体验收

session86485已终态exit0，runtime-20261129T155212222423Z，两项8MiB远端byteExact、原业务/媒体及预算通过。种子9577.1ms、并行上传12911.5ms、下载13669.4ms，33控制max407.3ms，上行平均等待76.03ms、峰值195610字节、无队列丢包。回执256完成、643发送/387探测、failed/timeouts/pending0。计量版吞吐仍约12.91秒，与原256KiB候选约13秒相近，不是性能修复。

真实计量为两次上传合计：1024个受控write、保守预留16785408字节（16MiB加HTTP块前后缀），峰值债务245880；capacityWaits218/12620ms，slotWaits0/0ms，operationMs7571.2，finishMs449.4，receiptStarts256、peakReceipts3。它将信用等待与底层write等待分开，不等同纯网络RTT、CPU耗时或可见输入延迟；单凭该数据还不能归因每段等待内部原因。计量候选二进制SHA256 fe18fe85b881be4ab4f1ae522cc6ec85bd15398e88dc223b5cff056ff87ce8f6，adapter231311811bae5028caa06536635d432a19af699afd0e998896b18a5496bb4103，快照manifest已保留。

为继续原弱网稳定性目标，新增验收专用YOODESK_MEDIA_SMOKE_UDP_FILES_LOSS_PERCENT=0/5，仅配合已存在的独立v2/STUN/FILES UDP pacing模式，5%固定seed17；不修改产品协议、SCTP设置或视频恢复参数。manifest记录丢包率/种子，报告记录真实profile及各方向丢包；成功门槛额外要求真实profile一致且两个方向都观测到randomDropped增加。原双向8MiB读回、64KiB新媒体、原业务/媒体、5秒控制请求期限、原预算断言和180秒总期限均保留。不是只延后ACK，不含物理输入、可见FPS，也不替代64MiB/5%严格物理验收。

Python编译、JS语法及2项快照回归通过；3个非法配置（1%、5%未启用UDP文件模式、5.0字符串）均在创建fixture前exit2，并确认runtime目录集合不变。已启动实际5%随机UDP丢包/零注入延迟/每方向1MiB/s/session56320，日志upload-sliding-timing-udp-loss5.log；本段写入时live，继续轮询同句柄，不重复启动。其他runner已终态。当前仍为Gateway单仓试验，五SDK策略同步及整体目标保持未完成。

### 实际5%丢包首轮通过，继续异种子及大文件覆盖

session56320已终态exit0，runtime-20261129T155602115182Z，实际profile lossPercent5、delayMs0、rateBps8388608、queueBytes524288、seed17。两项8MiB远端byteExact，原业务/媒体连续、原预算通过，种子9222.3ms、并行上传20129.8ms、下载16764.8ms，47控制max1215.3ms。上行31822个接收包中1581随机丢弃，下行29682中1462随机丢弃，两个方向queueDropped/forcedDropped0；实际profile与双向随机丢包证据断言通过。上行文件阶段平均队列等待3.88ms，下行3.67ms，不能因代理队列低就声称应用无等待或控制低延迟。

回执256完成、576发送/320额外探测，failed/timeouts/pending0，最大1162.2ms。两次上传合计capacityWaits27/5849.1ms、operationMs23203.7、finishMs128.7、slotWaits0；丢包下底层发送等待明显增加，不能把全部等待归因共享信用。文件暂存目录全部文件（含隐藏、无扩展名项）为0。此为真实协议/解码/文件证据，不是64MiB物理输入、健康144FPS或跨公网打洞证明；高RTT吞吐回退仍未解决。

验收工具现支持独立UDP文件模式下8或64MiB，默认8不变；64MiB使用独立480秒执行上限与600秒明示邀请，沿用原物理64MiB的同量级期限，不给8MiB测试放宽原180秒期限，也不续期/替换授权或改变到期回收。共享IO原有64MiB参数通路直接复用，完整性、媒体/业务、预算和5秒单次控制查询门槛不变。新增可复现loss seed参数，范围1..2147483647、默认17，只有5%丢包模式允许自定义seed；manifest与报告记录大小/seed。Python编译、JS语法及7项非法seed/大小组合建环境前拒绝通过，runtime目录集合不变。

当前先运行相同8MiB/5%但seed7823以隔离种子变化：session27840，upload-sliding-timing-udp-loss5-seed7823.log，本段写入时live，继续轮询同句柄。后续还需64MiB/5%业务传输、原物理输入/144FPS及其余矩阵，不能用新增后台模式替代这些门槛。产品二进制仍为计量版fe18…，未改Native/Host/DLL、未提权/部署/推送/安装，goal保持active。

### 异种子8MiB通过，启动64MiB全程5%丢包业务验收

session27840终态exit0，runtime-20261129T155937235633Z（upload-sliding-timing-udp-loss5-seed7823.log）。同一计量候选fe18…，实际5%随机丢包、seed7823、零注入延迟、每方向1MiB/s。两项8MiB远端byteExact，原业务/媒体和预算通过，新媒体472196字节；种子11596.1ms、并行上传18823.5ms、主下载15524.9ms，45控制max1105.3ms。上行32348接收/1670随机丢弃，下行30514/1485，queueDropped/forcedDropped均0。回执256完成、571发送/315额外探测、最大1281.4ms、failed/timeouts/pending0。暂存目录全部文件0，已并入汇总JSON。两种子通过不等于长期或全矩阵稳定证明。

已启动64MiB/全程5%/seed17的独立后台业务测试session63256，日志upload-sliding-timing-udp-loss5-64m.log。本段写入时live，继续轮询同句柄，不能因暂时无输出重复启动。采用独立480秒执行/600秒明示授权、Host请求30FPS；不是144FPS/物理输入测试，全部原文件/媒体/业务/控制/预算门槛保留。其他runner均终态。新模式说明已补入video-network-testing.md。高RTT吞吐代价、被遮挡的物理验收与P3–P6其余范围仍未解决，goal保持active。

### 64MiB文件阶段全程5%丢包通过，继续黑洞及撤权验收

本轮最初为对同一live session63256的verified wait，随后得到终态exit0，runtime-20261129T160150198814Z，未重复启动。两项67108864字节远端读回完整性校验通过，原业务/媒体保留、新媒体5853596字节、原预算通过。种子上传77600.1ms、并行上传161786.7ms、主下载133889.2ms，326控制max2417.7ms，没有5秒查询超时；2.42秒仍是可感知长尾，不称低延迟已解决。实际邀请600秒，未续期或替换。文件暂存目录全部文件0。已收录汇总JSON。

真实profile为零注入延迟、每方向8388608bit/s、队列524288字节、配置5%随机丢包、seed17；文件阶段从种子上传直到两项读回均施加丢包，连接建立/前置刷新不属于此丢包窗口。上行256648接收/12858随机丢弃，下行241120/12026，两个方向queueDropped/forcedDropped0。上行文件阶段平均队列等待3.82ms、峰值26407字节，下行3.58ms/21308字节。代理队列低不等于SCTP或应用等待低。

回执2048完成、4893发送/2845额外探测、failed/timeouts/pending0，最大2629.3ms。8192个受控write，保守预留134283264字节；capacityWaits401/76290ms，slotWaits0，operationMs162595.3，finishMs142，峰值债务245880、峰值3回执。实际使用计量候选fe18…，Host请求30FPS，结果只证明后台协议/解码/文件/业务，不替代144FPS、物理输入、64MiB/0及5%各50输入重叠门槛，也不证明此前物理媒体回退或5秒控制超时已修复。

高RTT吞吐取舍已通过异步问题征询用户偏好（优先交互/稳定性保留上传代价，或要求上传也接近原版），目前尚未收到答复，不把预选项或等待时间当接受；先保留高RTT吞吐未达标状态，继续独立的稳定性/撤权范围。

已启动同一候选的真实UDP黑洞+双向文件自动WSS恢复session82326，upload-sliding-timing-blackhole-files.log；本段写入时live，继续轮询同句柄。UDP文件pacing/丢包/64MiB参数已显式恢复默认，不把恢复窗口豁免当稳态限速证明。完成后还需当前候选的服务端协议撤权、原物理及完整矩阵。其他runner均终态，未提权/部署/推送/安装，goal保持active。

### 黑洞自动恢复失败，优先定位业务中断

session82326终态exit1，runtime-20261129T160933354277Z，upload-sliding-timing-blackhole-files.log。不是文件提前结束的夹具失败：从WSS切至STUN时uploadPending/downloadPending均true、下载已163834字节、同一可靠视频；随后黑洞阶段automatic-carrier-recovery报automatic carrier recovery failed，15秒内未恢复WSS。未达到两项文件最终读回/连续性/预算门槛，不能用此前64MiB/5%成功覆盖这个失败。

最终逻辑观察sameBusiness=false、media=false、fallback1，decoded224、decode/chunk/gaps均0。上传回执requests138/completed135/failed3/timeouts1/pending0；成功回执max11.5ms不包含那个15秒超时，不将其当作全过程最大等待。窗口capacityWaitMs约14999.9、operationMs23988.8，峰值债务245880。暂存目录残留1个合成文件，未将其算成清理通过。与旧固定窗口先前的黑洞成功结果不同，但单轮尚不能确认是滑动窗口回归还是切路竞态，不能宣称根因已定位。

只新增夹具诊断、不改产品二进制或期限：shared_io_probe.mjs在黑洞前后记录有限状态（当前path、muxClosed、videoOpen、sameBusiness及最多40条路径/结果/原因枚举），不复制业务ID、票据、URL、payload或任意异常文本，未知值统一other。新增carrierRecovery在失败报告中保留，成功也可复查切换前后状态。JS语法与diff检查通过；仍采用同一fe18…候选。

带诊断的同规格重测session6379已启动，upload-sliding-timing-blackhole-recovery-trace.log；本段写入时live，只轮询同句柄，不重复启动。其他runner均终态。当前优先处理直接中断业务的恢复失败；协议撤权尚未开始，高RTT吞吐取舍未获答复，物理输入/144FPS和其余矩阵继续保留未完成。

### 两轮普通黑洞重测通过，但尚未修复间歇性中断

session6379终态exit0，runtime-20261129T161452481139Z：自动ack-stalled退休STUN并恢复WSS约3396ms，切换前后muxClosed=false、videoOpen=true、sameBusiness=true，原可靠视频socket保持。双向8MiB远端读回通过，65控制max3293.1ms，文件窗口11067.9ms，媒体decoded223→365；回执256全部完成、probes/failed/timeouts/pending0，最大28ms，暂存文件0。mediaBytes0、budgetScope=direct-and-switch-window-exempt，不作为新媒体64KiB或稳态签名限额证明。

随后同一产品二进制fe18…再测session36757终态exit0，runtime-20261129T161735191663Z（upload-sliding-timing-blackhole-recovery-trace2.log）：恢复3401.2ms，仍是ack-stalled→websocket connected，前后逻辑mux/原业务/原视频保持；双向8MiB读回通过，64控制max3323ms，文件窗口11072.7ms、decoded279→447，回执256全部完成、probes/failed/timeouts/pending0，最大19.4ms，暂存0。产品未改，因此只能说明间歇性现象，不能把两次通过称修复。

失败轮CDP有4条relay握手101、两轮成功各3条；握手计数本身没有精确阶段时间，不能仅据此断言哪条对应哪次恢复或确认失败点。失败轮3个回执失败含1次15秒超时，而这两次成功没有真正挂起的回执跨越黑洞（probe0、完成回执最大28/19.4ms），覆盖的切断时机不同。三轮脱敏汇总见desk/artifacts/upload-recovery-comparison.json，原失败及暂存残留记录保持，不回填为通过。

为覆盖缺失时机，新增验收专用YOODESK_MEDIA_SMOKE_CARRIER_RECEIPT=1，只允许独立v2/resume/FILES/blackhole。给所有该轮UDP代理双向各50ms真实延迟，在双向文件仍pending时等待真实mux PING未完成再切断UDP；不扣留/伪造ACK，不改产品参数、15秒恢复门槛或180秒总期限。切断前后记录未完成回执数，nonce仅留在至多32项的局部闭包，报告只记原回执仍挂起的数量；额外要求最后一次WSS前观测仍有原回执挂起，以及实际延迟profile50ms和双向forcedDropped增长。成功后仍须完成原两项文件、原业务/视频、控制和预算范围。

Python编译、JS语法、diff检查及4项非法模式在建fixture前拒绝通过。真实pending-receipt黑洞测试session3631已启动，upload-sliding-timing-blackhole-pending-receipt.log；本段写入时live，继续轮询同句柄，不重复启动。仍使用原fe18…二进制，未修改Native/Host/DLL或产品协议，普通成功和原失败均保留；协议撤权仍待继续，整体目标active。

### 真实100ms RTT暴露初始媒体能力晚到，已实现同业务升级候选

session3631终态exit1，runtime-20261129T162215827259Z，失败在initial-decoder-output的60秒门槛；没有进入文件/挂起回执切断阶段，不能算已复现该目标。可靠视频decoded1222、AV1、media=false、fallback0、没有解码/分片错误；当时sameBusiness=false源于尚未设置测试比较基准，不能据此断言业务已丢失。

只增加脱敏逻辑状态快照后同版再测session59737终态exit1，runtime-20261129T162729037417Z（upload-sliding-timing-blackhole-pending-receipt-trace.log），同样初始门槛失败。可靠视频decoded1645，media=false、fallback0、无解码/分片错误；新增logicalTransport显示path=stun、mediaAvailable=true，attempts为websocket connected→websocket lost/carrier-closed→stun connected。证明RTC媒体能力已就绪，但Desk仍停留在最初可靠视频流。源码openStream仅在订阅时读取一次WebSocket.mediaAvailable，与该时序一致。

snapshotLogicalTransport只等待已知ready Promise最多1秒，复制路径/结果/原因枚举和媒体可用布尔，未知异常返回null；不导出身份/URL/票据。4项快照回归通过。初始比较基准未设时sameBusiness现明确为null，不再把“尚无比较基准”记成业务丢失。

Desk browser_static/app.js已实现修复候选：复用已有1秒心跳检查晚到的媒体能力，可靠首图照常显示；当当前可靠视频仍有效、能力就绪且未发生实际媒体故障时，仅尝试一次升级。复用视频恢复控制器/4500ms期限，先等待旧视频close再申请新视频票据，防止两个独占视频订阅竞争。保留同一业务、事件通道、输入控制器及文件，不创建新业务或重放输入/文件；若升级失败，先回到可靠视频，权限401/403不作可靠重试。用户停止、代次变化、已有恢复、已显式禁用媒体时不升级；控制器/关闭监听在完成或取消时清理。

新增6项实际函数回归验证晚到能力、同业务/输入保留、旧视频关闭顺序、重复心跳不重复订阅、失败可靠回退、取消代次和权限拒绝；Desk全套182 pass/1 skip（late-media-frontend.log），目标ESLint与JS语法通过。未改插件ABI或Native/Host/DLL。源码与测试/夹具快照在desk/artifacts/late-media-snapshot/，Desk app SHA256 1202bffa8853f5633d7303092b76cb459b42e7128c6659d39a2621b42e76836d。

真实修复候选仍用Gateway fe18…与原Native/Host/DLL，显式使用当前Desk assets。pending-receipt/真实100ms RTT黑洞测试session59702已启动，日志upload-late-media-blackhole-pending-receipt.log，本段写入时live，继续轮询同句柄，不重复启动。原黑洞间歇性失败尚未归因或修复，初始能力升级也待真实验收；协议撤权、高RTT吞吐取舍、物理输入/144FPS及其余矩阵保持未完成，goal active。

### 真挂起回执跨切路通过，但首个升级实现尚未证明保留原业务

session59702终态exit0，runtime-20261129T163440698485Z。原Gateway fe18…配合首个Desk app 1202…，已进入v2媒体、真实刷新/解码及文件阶段；挂起回执黑洞覆盖命中：切断前后原PING均2个pending，最后一次WSS前仍2个，恢复后原pending0；实际代理双向50ms，forcedDropped上行67/下行238，自动恢复约3.02秒。两项8MiB远端读回通过，原文件阶段业务/可靠视频保持，65控制max3447.3ms，全部256回执完成、12探测、failed/timeouts/pending0，最大3015.8ms，暂存0。budgetScope仍direct-and-switch-window-exempt、mediaBytes0，不当作稳态签名限速或专用媒体持续保留证明。

不过初始升级指标只有mediaUpgradeAttempts1，startup-settling及后续刷新中mediaUpgrades仍0、mediaUpgradePreservedBusiness仍null。尽管整轮旧门槛passed，不能据此认定初始视频升级保留了原业务；也不能仅凭这个null就断言一定已重建。该实现等待旧WebSocket正常close，其传输关闭超时5秒，而视频恢复控制器只有4500ms，存在不适合视频替换的等待路径。

已进一步实现单流取消：Gateway和Desk各自的RemoteSocket增加可选abort()，清理本socket待发帧、结束本socket并发送其yamux RST；不关闭mux/其他流，不重放任何HTTP/输入/文件，普通close()仍走RFC6455关闭握手。关闭后忽略迟到open/data/message，Desk补上在途write被取消后的队列身份检查，防止完成回调将已清零队列扣成负数。保持两仓原有差异，没有整文件互抄；其余四SDK尚未同步此接口。RST为已有标准协议，未改Native/Host/DLL。

Desk升级现在仅在socket支持abort时启用，旧SDK保持可靠视频，不冒险进入不兼容替换；升级使用单流取消，仍等待close观察再申请新票据。新增加的sessionCreations计数不记录业务ID；真实验收对有升级尝试的场景要求mediaUpgrades1、mediaUpgradePreservedBusiness=true、sessionCreations1，并复制枚举化lastReconnectReason，防止把另建业务后的出画算升级成功。没有降低初始媒体、刷新/解码、恢复15秒、总180秒或文件/控制门槛。

7项Desk晚到媒体回归及Gateway/Desk各4项真实WS握手取消回归通过，涵盖在途写计费、握手中取消、迟到事件、普通关闭、旧SDK兼容、权限拒绝、取消代次、视频替换顺序与业务/输入保留。Gateway全套183 pass/1 skip、Desk187 pass/1 skip，目标ESLint、JS语法通过，日志late-media-abort-{gateway,desk}-frontend.log。SDK生成物已更新；未宣称其他四仓全套或Native Cargo本轮已执行。

新候选v2-late-media-abort-gateway.exe SHA256 eeff14dbf81e0deb40410528d63341e261f636fbd7565284f1e041bf9e7093bf，Gateway adapter904eff972887b4695386110a38c81392478a5cc344cabbfbd7ea2f686b8714fb，Desk app3201f18e7b60c724d10f82f1db160bdc56a67a520ba34edded4a229d6b77723f；源码/测试/manifest在desk/artifacts/late-media-abort-snapshot/，旧候选保留。

新候选真实100ms RTT/挂起回执黑洞重测session66386已启动，upload-late-media-abort-pending-receipt.log，本段写入时live，继续轮询同句柄。其他runner均终态，未提权/部署/推送/安装，原间歇性黑洞失败、高RTT吞吐和物理/完整矩阵仍未最终接受，goal active。

### 新门槛查出业务确已重建：可靠首流缺少V2重订阅宽限

session66386终态exit1，runtime-20261129T164448324840Z，失败在startup-settling的late media upgrade did not complete（0!=1）。初始/稳定阶段均mediaUpgradeAttempts1、mediaUpgrades0、preservedBusiness=null、sessionCreations2，说明页面实际另建了业务；不是“指标稍晚才更新”便可放行。已出v2媒体和实际解码，但未进入文件/黑洞阶段，不能算整轮通过。lastReconnectReason为other（此前枚举尚未细分session_closed），未记录任意异常文本。

服务端根因已找到：desk/src/http/desk.rs在video WS结束后，仅media/media_v2流等待5秒再close_if_no_streams；可靠首图的普通业务WS立即执行无流关闭。Desk结束旧可靠流准备升级时，服务端便关闭整个业务；客户端收到session.closed后重连，所以新的业务可直接选择已就绪RTC并出画，却不是同业务升级。单流RST本身不能替代服务端重订阅宽限。

已修正HTTP生命周期：复用现有media_v2_enabled判定；已启用V2时，可靠首流也沿用现有5秒无流回收宽限，允许可靠→媒体重订阅。未启用V2时旧可靠流仍原样即时回收。没有新增wire字段、延长授权或租期；显式关闭、到期和撤权的session.closed/close仍立即生效，5秒只延迟“没有视频订阅”的回收检查。新订阅存在时close_if_no_streams保持原子检查，不关闭活动业务。没有OS分支或另造恢复策略。

含desk-engine的release业务会话12项回归通过；同配置完整库174 pass/8 ignored（late-media-grace-all-tests.log），包括授权到期、会话上限、取消资源与视频订阅/最终关闭原子性；ignored未当作通过。release/locked/offline/windows-x64/static-CRT构建成功，未改ABI、Native Connector或Host EXE。原ddf8…DLL在构建前逐字节摘要校验并保留为desk/artifacts/media-p3/desk-upload-baseline-ddf8.dll，后续旧版对照应明确使用该路径，不能再把target目录默认DLL视为ddf8基线。

新DLL为desk/artifacts/media-p3/v2-late-media-grace-desk.dll，SHA256 b58273a86327310f43eb13e24d80de839e1ee42caf90f7f281972c8f8b3a8457；当前target/x86_64-pc-windows-msvc/release/yoodesk_desk.dll也已是新构建。源码及manifest保存在desk/artifacts/late-media-grace-snapshot/。新DLL尚未真实验收，不替换安装目录或服务。

当前真实组合：Gateway eeff14…、Desk app3201…、新DLL b582…、原Native/Host。强门槛挂起回执黑洞测试session11379已启动，upload-late-media-grace-pending-receipt.log，本段写入时live，继续轮询同句柄。其他runner均终态。仍要求升级完成、preservedBusiness=true、只创建一次业务，再验证真挂起回执/文件/控制/视频，不把整轮“能出画”替代业务保持。协议撤权、高RTT吞吐取舍、物理输入/144FPS及完整矩阵仍未完成，未提权/部署/推送/安装，goal active。

### V2可靠首流宽限组合真实验收通过，继续验证权限及时收回

session11379终态exit0，runtime-20261129T165138573796Z，upload-late-media-grace-pending-receipt.log。实际组合Gateway eeff14…、Desk app3201…、DLL b582…，原Native/Host。startup-settling前后均mediaUpgradeAttempts1、mediaUpgrades1、mediaUpgradePreservedBusiness=true、sessionCreations1，初始独立v2媒体及实际AV1解码/刷新通过，无解码/分片错误或初始回退。这次同业务升级有明确证据，不再只以出画作为成功。

随后强挂起回执黑洞覆盖通过：真实双向50ms、切断前后原PING2个pending、最后一次WSS前仍2个，WSS选择时原2个仍挂起，最终256回执全部完成、12探测、failed/timeouts/pending0，最大2972.5ms。实际forcedDropped上行63/下行157，自动WSS恢复约2964.8ms；原业务、逻辑mux和可靠视频socket前后保持。双向8MiB远端读回准确，66控制max3419.3ms，文件窗口11270.7ms，decoded342→528，暂存全部文件0。mediaBytes0、direct-and-switch-window-exempt，不当作稳态限速或独立媒体在黑洞中仍存在的证明。

已将首个弱门槛出画结果、强门槛失败和本组合通过写入upload-recovery-comparison.json，含实际Gateway/DLL/app摘要与初始升级指标，不改写历史失败。该结果证明晚到能力及单业务视频替换问题在此场景修复；仍不把单次成功称为原零延迟间歇性黑洞中断已完全消失，后续需要重复/其他边界。

新5秒宽限必须验证不延迟权限收回。当前同组合协议撤权真实测试session10073已启动，late-media-grace-revoke-protocol.log；此模式关闭文件pacing/黑洞/挂起回执专用开关，使用原16MiB传输中禁用协议、上传拒绝/旧资源与授权拒绝/新邀请恢复门槛。此段写入时live，只轮询同句柄，不重复启动；后续还需到期场景。其他runner终态，未提权/部署/推送/安装，整体目标active。

### 协议撤权通过；到期场景补足真实在途及关闭计时

session10073终态exit0，runtime-20261129T165517750786Z（late-media-grace-revoke-protocol.log），Gateway eeff…/DLL b582…/app3201…。16MiB上传已实际进展3014656字节且pending时禁用Desk协议200；视频socket关闭、flows0、2个视频数据通道关闭，上传409拒绝、后续文件403且非deadline、暂存清理。恢复200后旧授权401、旧未使用邀请401；新邀请200、能力200、新视频实际解码1帧且无解码/分片错误，旧授权仍401、旧视频仍关闭。peerClosed/capClosed为false是剩余传输能力，不代表Desk授权仍有效。回执requests59/completed58/failed1（撤权中止）、timeouts/pending0。此轮尚未记录精确关闭耗时，不把15秒旧门槛当作即时收回的计时证据。

新增计时门槛：非到期撤权从发起操作到视频关闭须<4500ms；到期关闭相对真实lease deadline须在[-1000,4500)ms，排除新增5秒无流宽限被错误用于权限。没有改时钟或续期。STUN到期首轮session83790终态exit1，runtime-20261129T165957109916Z（late-media-grace-revoke-expiry.log）：视频到期后25ms关闭，flows0/视频通道关闭，但检查时64MiB上传已completed，未满足在途上传拒绝门槛。该轮没有上传完成时间，不能据此断定完成发生在到期前或后，未接受为完整到期验证。

为明确覆盖新增finishedUtcMs及相对expiry时间，上传若早于到期超过1秒结束则报告未命中在途覆盖，而不伪称撤权中止；拒绝和旧权限/暂存清理门槛仍保留。采用真实签名1MiB/s TURN承载64MiB，20秒授权与原期限不变，确保到期时仍有真实上传；不扣留ACK或用人工暂停替代业务进度。

TURN到期重测session9578终态exit0，runtime-20261129T170333624091Z（late-media-grace-revoke-expiry-turn.log），同b582组合。实际上传262144字节且pending、剩余租期14732ms；视频到期后18ms关闭、flows0、2视频通道关闭，上传到期后131ms以409拒绝，后续文件403且非deadline，暂存清理。旧授权403（仍不可访问）、旧视频保持关闭，新邀请/能力200、新视频真实解码3帧无错误。该case中检查的未使用300秒独立邀请仍200，过期的单一Viewer租期不应撤销独立邀请，不与协议关停后旧邀请401混淆。回执245全完成、probes/failed/timeouts/pending0。到期验证未继承5秒宽限。

### 显式协商重订阅能力，防止新客户端误替换旧端可靠流

客户端仅依赖RTC媒体可用不足以判断Host是否保留可靠首流业务。现利用既有v2 CapabilitiesResponse.data.supported_features可扩展列表增加desk.video.stream.reopen：仅native视频后端且V2已启用时声明，承诺现有5秒无视频订阅回收宽限，不改变授权/到期/显式关闭。客户端同时要求该精确能力、媒体可用和socket.abort接口才尝试一次升级。旧Host无声明、旧SDK无abort、错误类型/近似名称都保留可靠视频。没有增加wire字段/路由或放宽Schema，也未改历史v1资产。

兼容决策desk-video-reopen-v2.md和14个正反向/边界向量desk-video-reopen.json已同步七份protocol快照及README链接（原有README按字节追加，缺少索引的稀疏目录新增索引）。覆盖未知能力、旧端、类型错误、条目/数组上限及Unicode码点边界；六份既有CapabilitiesResponse列表Schema均验证，未松绑约束，七份文档/向量字节一致。协议AGENTS引用的docs/agent/START_HERE.md、RULES.md及scripts/check_docs.py在当前提取仓库未找到，未宣称该旧检查器通过或协议正式冻结；真实互通仍单独验收。

可选Socket.abort及迟到事件/在途写计费保护已按锚点同步六SDK，保留各仓差异；普通close保持原关闭握手。新增4项Socket回归各仓通过，六仓当前全套：Gateway183 pass/1 skip、Desk209 pass/1 skip、WebService270 pass/1 skip、VNC/RDP/SSH各82 pass；合计908 pass/3 skip，未将skip算通过。仅Socket接口统一，上传滑动策略仍Gateway试验，其他五仓UploadWindow未同步该试验。其他四仓原Socket备份在socket-abort-baseline/，主Gateway adapter仍904eff…，未被嵌套生成物覆盖。

含SDK release完整库174 pass/8 ignored、无默认SDK完整库166 pass，静态CRT/locked/offline/windows-x64新构建成功。新能力DLL v2-video-reopen-cap-desk.dll SHA256 08bbe269ca9169bce7379faa1632d7a3d1dba88e67e918967e669affbc11ae76，当前target DLL也为该构建；旧ddf8及b582候选均保留。当前Desk app ef0a7d9f89c93cfc3051cd1dc7fb7085526637b3190eb6e61fe2876e588382d6，Gateway仍eeff14…/adapter904eff…；源码/合同/测试快照在video-reopen-capability-snapshot/。未改Native或Host EXE，未改安装目录、未提权/推送/部署。

新能力组合真实100ms RTT/挂起回执黑洞session42530终态exit0，runtime-20261129T173045014436Z（video-reopen-cap-pending-receipt.log）：实际mediaReopenSupported=true、升级1次、preservedBusiness=true、sessionCreations1，初始AV1/v2解码及刷新通过。切断后原2回执保持至WSS前，WSS选择时仍2个，最终256全完成、12探测、failed/timeouts/pending0，最大3415.6ms；forcedDropped上行81/下行280。自动恢复3403.8ms，两项8MiB读回、原业务/可靠视频保持，65控制max3890.2ms，暂存0。恢复窗口仍豁免，不当稳态限额证明。原零延迟间歇失败尚需更多重复，不能扩大为全场景修复。

已启动该最新能力组合的带<4500ms计时门槛协议撤权重测，日志video-reopen-cap-protocol-timed.log；当前live句柄以工具active_acceptance为准，继续轮询，不重复启动。后续还需最新组合到期/旧端兼容实测、原物理输入/144FPS、重复稳定性、资源/平台及编码器矩阵；高RTT吞吐取舍未获答复，goal保持active。

### 最新能力组合协议撤权计时通过

上述session53799已终态exit0，runtime-20261129T173509820694Z。最新Gateway eeff…/DLL08bb…/app ef0a…，16MiB上传已3538944字节且pending时撤销协议，发起操作到视频socket关闭165.83ms，小于4500ms门槛；flows0、2视频数据通道关闭。上传409拒绝，后续文件403且非deadline，暂存清理，旧授权恢复后仍401，新邀请200、新视频实际解码1帧且无错误。66回执全部完成、probes/failed/timeouts/pending0。peer/cap未全关仍为合法其他传输能力，不将其误报为权限泄漏。

已启动最新组合的20秒租期/真实1MiB/s TURN/64MiB在途到期复测，video-reopen-cap-expiry-turn.log；当前句柄以active_acceptance为准。其他runner全部终态，未提权/部署/推送/安装；全目标仍未完成。

### 最新到期边界通过，开始真实混合版本兼容验收

前一目标轮次为progress，本轮先继续同一session55500至终态exit0，runtime-20261129T173742818460Z。最新Gateway eeff…/DLL08bb…/app ef0a…，真实1MiB/s TURN、64MiB上传已262144字节且pending、剩余租期14752ms；视频在真实deadline后95ms关闭，上传在deadline后104ms以409拒绝，后续文件403且非deadline，暂存清理。新视频真实解码3帧无错误、旧授权仍403不可用。未续期、改时钟或把5秒无流宽限套用到权限。

新增独立REOPEN_COMPAT=server/client验收模式，只允许v2/resume、无文件/黑洞/撤权等专用模式组合。实际UDP双向各50ms，等待可靠解码及RTC媒体已就绪，然后验证旧能力边界：无服务端声明或无socket.abort时，必须零升级、仅创建一次业务、原可靠视频socket及业务保持，解码继续、控制200。该scope明确排除独立媒体/FPS/物理输入/文件吞吐；原正向独立媒体门槛在正常模式完整保留，不能用兼容通过替代正向验收。Python编译、JS语法及4项非法组合建fixture前拒绝通过。

首次旧服务端兼容session99520终态exit1，runtime-20261129T174247237200Z，失败在就绪阶段，decoded0且没有业务创建指标，未产生有效兼容覆盖。初版夹具直接在等待谓词中await启动Promise，改为轮询公开解码/媒体就绪状态后再检查当前逻辑路径；最终断言未减少，不将初次失败回填为通过。

同组合重测session12179终态exit0，runtime-20261129T174458608519Z（video-reopen-compat-old-server-ready.log）。使用新Gateway eeff…/当前app ef0a…和真正旧DLL ddf8基线：实际path=stun、UDP每向50ms、mediaAvailable=true、abortSupported=true、reopenSupported=false；前后均原可靠raccess.business.v2、升级0、业务创建1、fallback/decode/chunk错误0，decoded11→59，sameVideo/sameBusiness=true，控制200且匹配原业务。验证新客户端不会误替换不声明能力的旧服务端视频。

只读桌面中心复查仍为Shell_SystemDialog，pixelsRead=false，没有操作外来窗口或读取其标题/命令行；尚不能进行原物理输入/FPS验收。

旧SDK/新服务端组合session26453正在运行，video-reopen-compat-old-client.log；使用原fe18…SDK（二进制无abort）和最新DLL08bb…/当前app，继续轮询同句柄，不重复启动。其他runner终态。原零延迟间歇黑洞失败仍需重复、高RTT吞吐取舍未获答复、物理及完整矩阵未完成，goal保持active；未提权/部署/推送/安装。

### 混合版本第二项通过，开始最新组合普通黑洞三轮重复

session26453终态exit0，runtime-20261129T174612680501Z（video-reopen-compat-old-client.log）。旧fe18…SDK/新08bb…DLL/当前app：真实每方向50ms、path=stun，abortSupported=false、reopenSupported=true、mediaAvailable=true。前后均可靠raccess.business.v2、升级0、业务创建1、fallback/decode/chunk错误0；decoded16→62，sameVideo/sameBusiness=true，原业务控制200。与旧服务端组合一起证明两个能力缺口都不会触发不安全的视频替换，不作为独立媒体已验收的替代。

最新Gateway eeff…/DLL08bb…/app ef0a…的普通零注入延迟黑洞现进行三轮独立冷启动重复，日志video-reopen-cap-natural-repeat1/2/3.log。三轮在同一工具会话中顺序执行，每轮仍走原完整文件/控制/同业务与可靠视频门槛及15秒自动恢复期限；任一失败立即停止后续轮次，保留失败，不能只记最终退出码或把未执行轮次算通过。当前live句柄见active_acceptance（mode=three-sequential-natural-blackhole-runs），只轮询该句柄，不重复启动。没有其他live runner；原间歇失败尚未归因，不以三次计划代替执行证据。

### 普通黑洞三轮均通过，补同进程重入资源观察

本轮继续原session34421至终态exit0，三份完成JSON逐轮核查，不以包装器最终0替代逐轮证据。runtime依次20261129T174858185878Z、20261129T175003065162Z、20261129T175107043269Z，实际Gateway/DLL/app摘要三轮完全相同（eeff…/08bb…/ef0a…）。恢复分别3923.4/3390.6/3384.2ms，65/66/65次控制最大3920/3386.7/3386.5ms；每轮两项8MiB读回、原业务与可靠视频保持、256回执全部完成，probes/failed/timeouts/pending0，暂存全部文件0。摘要video-reopen-natural-repeat-results.json已保存。此三轮真实复现条件未再出现原15秒中断，不宣称统计显著、绝无再现或单独因果已证实；普通切断仍未必挂起PING，真正挂起跨切路由另一个强门槛用例证明。

当前改测同一Host/Native进程中的5次新业务退出重入、每次10秒单观众稳定窗口；同时保留双观众共享慢ACK/恢复、退出时真实ACK仍pending、第三业务容量拒绝和幸存者控制/解码门槛。新增私有资源包装器desk/artifacts/run_reopen_reentry_resources.py只用隐藏控制台启动已授权隔离fixture及只读采样器，直接记录子进程真实returncode，不从退出后的PID重新猜ExitCode。使用当前eeff…/08bb…/ef0a…，未另起独立编码或放宽会话上限。

现有sample_process_tree.ps1仅将CIM查询收窄为ProcessId/ParentProcessId/CreationDate，继续保留父PID重用及进程退出竞态保护；不读取命令行/路径/窗口标题/桌面内容，输出仍只有自己进程树的name/pid/privateBytes/workingSetBytes/handles/threads。摘要器6项回归、PowerShell AST语法与Python编译通过。以5秒间隔观察，原身份/缺项/清理校验不放宽，窗口及最终资源汇总必须分别核对；有限重入不等同长期无泄漏。

资源组合工具session31017已启动，mode=five-reentries-with-process-sampler；日志video-reopen-reentry5-resources.stdout.log/.stderr.log，原始采样.jsonl、采样stderr、summary/status/manifest均同名前缀。本段写入时live，已13个采样且最近runnerAlive=true/27个自有进程，字段白名单符合预期；这只是正在运行的观察，不当成最终通过。继续轮询同句柄，不重复启动；其他runner终态，原物理/144FPS、吞吐取舍和完整矩阵仍未完成，goal active，未提权/部署/推送/安装。

### 最新组合五次同进程重入及资源观察完成

session31017终态exit0，runtime-20261129T175627006039Z。包装器实际runnerExit/samplerExit/summaryExit均0，业务整轮complete。第三业务429/capacity_exceeded，原两业务控制200；双观众共享实际解码22.65→11.56→21.48 FPS（正常→第二观众真实ACK延迟1000ms→恢复），恢复尾段比各1.016，未做独立编码/快慢帧率隔离。退出时仍有10条真实解码ACK挂起，幸存者持续解码与控制。

五次不同新业务重入约2036.8/1604.3/1897.5/1872.1/1824.0ms；六个10秒单观众窗口解码分别增加203/148/158/167/158/164。完整30个资源样本覆盖156152.5ms，身份/数值严格汇总通过，runnerExited=true、remainingObservedProcesses0、cleanupPassed=true。未删除原始样本或将null属性填成0。结果与原始JSONL、status/summary/manifest均在video-reopen-reentry5-resources同名前缀。

时窗分析另有明确缺口：首个10秒窗口后5秒无样本，只有+4846ms处，下一点+10275ms已在窗外；不能称六窗都有后半段样本。最初严格“每窗后5秒”分析因此失败，未作为资源失败或通过伪造。最终windows.json保留这个事实：首窗前已执行四次幸存者1秒等待，采用保守至少3秒已静置下界，取窗内+4846ms点；后五窗只取记录关闭后至少5秒的点（+8990/+8025/+6807/+5709/+9969ms）。所有点仍属断开宽限后的单观众观察，但不是六个完全相同时点或分配归属证明。

按进程名分组（每组两进程，不误标成单个全局Host）首末观察：web-service私有内存+1232896字节、句柄+5、线程-5；Native组+1585152字节、句柄+3、线程-3；Gateway组-897024字节、句柄+13、线程-2。Host私有内存有小幅持续增长，Gateway句柄也有增加，有限5轮不能下长期无泄漏结论；必须结合更长观察，而不把最终进程全部退出当活进程内存完全回收的证明。

已启动最新eeff…/08bb…/ef0a…的600000ms、10%真实随机UDP丢包resume长测，并继续独立进程资源采样；包装器run_reopen_loss10_resources.py，输出video-reopen-loss10-600s-resources.*，1000秒资源观察上限覆盖原长测期限。使用已有长测/同业务控制/解码/自动切路门槛和明示长授权，不假定UDP始终保持，也不重放业务或改时钟。session79321当前live，mode=ten-minute-resume-loss10-with-resource-sampler，继续轮询同句柄，不重复启动；其他runner终态。物理/144FPS、吞吐取舍、平台/编码器及资源完整矩阵仍未完成，goal active，未提权/部署/推送/安装。

### 最新组合十分钟10%丢包长测完成：业务连续，但UDP提前退休

本轮继续原session79321至终态exit0，实际runner/sampler/summary均0，runtime-20261129T180406600285Z。10%随机UDP丢包、seed7823，实际观察602628.7ms，丢5529个数据报；130次原业务查询全部成功、最大2625.1ms。原业务保持，decoded57→15767→15853、无解码/分片错误，仅1次媒体回退。约242236.6ms首次观测到ack-stalled后WSS，46个STUN/84个WSS采样，最大采样间隔7632.3ms。不能称UDP独立媒体持续10分钟稳定，也不从相对旧版本的切换时刻差推导改善或故障因果。

完整121资源样本覆盖645856.1ms，身份及值检查/清理汇总通过，runnerExited=true、remainingObservedProcesses0、cleanupPassed=true。30–60秒与末尾活进程30秒按进程名组中位数比较：Host组私有内存+2469888字节、句柄0、线程-7；Native组+282624字节、句柄-11、线程-2；Gateway组+57344字节、句柄-4、线程-5。前后载体不同且非分配归属证明，不能据此断言无泄漏。原始/summary/status/manifest与windows分析均在video-reopen-loss10-600s-resources同名前缀，未删除样本。

### 高RTT吞吐：合并HTTP块写入与发送边界对齐候选

长测终态后才开始新实现和构建，避免重构/编译干扰该轮资源与控制计时。源码确认原HTTP块的prefix/data/CRLF分三次write，16384字节body又超过RTC yamux单帧body16372；resume另有11字节载体头，可能产生额外小尾片。此为优化假说，不等于已证明此前吞吐回退原因。

Gateway当前候选将每个HTTP chunk的合法十六进制前缀、完整payload及CRLF合并为一次写入，按mux发送提示/帧body上限保守扣8字节后分块（最大仍16KiB），不改变文件总字节、chunked协议、权限、早期403 body、256KiB共享信用、回执/取消或测试期限。resume仅增加preferredWriteSize=DC_MAX_FRAME_BODY-11发送提示，不降低maxFrameBody接收校验，避免拒绝Native仍可能发送的合法满帧。其他五SDK未同步这个试验。

13项窗口/完整chunked解析/两种载体边界/合法满帧接收回归、目标ESLint与Gateway全套186 pass/1 skip通过（upload-aligned-gateway-frontend.log）。旧测试不再按单次裸payload写入长度猜字节数，而解析真实HTTP分块并验证内容/边界/控制绕过和共享上限；不因块长改变放宽完整性或额度约束。基线http/resume-mux/测试源码保存在aligned-upload-baseline/，候选源码/manifest在upload-aligned-snapshot/。

新Gateway二进制v2-upload-aligned-gateway.exe SHA256 87e461139a40db123c0fcb0a951844e9e434de100fcfdbc0377526049f9a044b，adapter2ef00186f69f3fc0dd280c2348dc3e0d98ea449737a1f9bc7e58f6643db4f8fb。旧eeff…和所有其他候选保留，DLL/app仍08bb…/ef0a…。真实100ms RTT/每方向1MiB/s/相同两项8MiB测试session65384已启动，upload-aligned-udp-delay50.log；此段写入时live，继续轮询同句柄，不重复启动。结果后还要补相同最新DLL/app下旧Gateway对照，不能直接拿历史不同组合数字判定收益。原吞吐取舍、物理/144FPS、UDP持久性及完整矩阵仍未完成，goal active，未提权/部署/推送/安装。

### 合并块写入候选首轮通过业务，但吞吐收益未证实

session65384终态exit0，runtime-20261129T182129476581Z，实际Gateway87e4…/DLL08bb…/app ef0a…，每方向50ms真实延迟、1MiB/s、两项8MiB远端读回/业务/媒体/预算通过。种子上传9802.2ms、并行上传12703ms、主下载13634.7ms，32控制max414.6ms，双向队列丢包0，上行平均等待74.62ms、峰值199652字节。回执208全部完成、601发送/393探测、failed/timeouts/pending0，最大385.7ms；窗口峰值债务261952、capacityWaitMs9233.4、operationMs10959.1。统计已写入upload-window-comparison.json。

相对历史原滑动约12.9秒暂未显示明显吞吐提升，不能只因写次数减少而接受为性能修复。当前以同一最新DLL/app/夹具启动原eeff…Gateway对照，upload-original-chunks-udp-delay50-current.log；新候选不覆盖旧二进制，接收上限未改，实际served版本以Gateway二进制为准，工作区browserAdapter摘要不能冒充旧嵌入版本。当前live句柄见active_acceptance，继续轮询，不重复启动。

### 同条件对照收益未证实，撤回合并写入候选

session64143终态exit0，runtime-20261129T182441599931Z。原eeff…Gateway/当前08bb…DLL/ef0a…app的同100ms RTT/1MiB/s/8MiB测试通过两项读回、原业务/媒体与预算，种子9552.3ms、并行上传12918.6ms、下载13699ms，33控制max451.7ms、上行均值74.50ms、无队列丢包；256回执全部完成，failed/timeouts/pending0。

与合并候选runtime182129比较，manifest仅Gateway SHA不同（包含夹具及DLL/app在内其余均相同）；上传12918.6→12703ms约1.67%，种子反而9552.3→9802.2ms，上行等待74.50→74.62ms。单轮差不足认定高RTT回退已解决，也不足归因控制最大值差。因此已核对当前三个实验源码SHA仍等于快照后恢复http/resume-mux/窗口测试基线，保留候选源码、13项测试和二进制供审阅；生成adapter恢复904eff…，Gateway全套183 pass/1 skip通过（upload-aligned-reverted-gateway-tests.log）。没有将未证实的发送提示/合并块策略同步其他SDK。原256KiB信用与高RTT吞吐取舍仍待解决，未假装已验收。

当前恢复最新已验证组合eeff…/08bb…/ef0a…，重新执行64MiB文件阶段全程5%随机UDP丢包/seed17/零注入延迟/每方向1MiB/s，日志video-reopen-cap-loss5-64m.log。采用原独立480秒执行/600秒邀请和文件/业务/媒体/控制/预算门槛，Host请求30FPS；不替代原144FPS与物理输入。当前live句柄以active_acceptance为准，继续轮询，不重复启动。其他runner全部终态，原物理遮挡、UDP持久性、吞吐和完整矩阵保持未完成，goal active，未提权/部署/推送/安装。

### 最新完整组合64MiB/5%通过，收紧固定STUN恢复观察

本轮继续同一session86177至终态exit0，runtime-20261129T182943182642Z。最新eeff…/08bb…/ef0a…，实际文件阶段全程5%、seed17、零注入延迟/每方向1MiB/s。两项67108864字节远端读回准确、原业务/独立媒体和预算保持，新媒体5003162字节；种子87214ms、并行上传172537.1ms、主下载145069ms，325控制max3432.9ms（没有5秒超时）。上行258422接收/12891随机丢弃，下行241790/12117，双向队列丢包0。2048回执全完成，5152发送/3104探测、failed/timeouts/pending0，最长3739.2ms；暂存全部文件0。已加入upload-window-comparison.json。仍不是物理输入/FPS证明，不将3.43秒长尾说成低延迟已解决。

只读Win32可见性复查表明，中心Shell_SystemDialog确实visible=true、cloaked=0、bounds[999,446,1560,933]、extendedStyle0x240008，不是已隐藏或透明层；没有读取像素、标题或命令行，没有操作外来窗口，也没有绕过物理归属门槛。已异步请用户处理，后台继续；未使用用户凭据或触发UAC。

固定STUN/10%/seed7823旧门槛首轮session72297 exit0，runtime-20261129T184125379560Z，实际约10001ms/丢109包、decoded60→272、独立媒体/原业务保持、SDK decodedAcks272、discardedMessages0。但源码审计发现原恢复谓词比较的是丢包前帧数，不能证明撤掉丢包后的进展；原控制GET也仅在丢包后，因此不将旧绿灯扩大为丢包中控制或严格恢复证明。

已收紧夹具：在真实丢包进行约3秒时执行带原5秒期限的原业务GET并确认身份；补足原10秒丢包窗口，再要求撤掉丢包后decoded>during+5且during/after均保留独立媒体，原15秒恢复期限不变。没有放宽产品代码、改变Codec或虚构ACK。

新门槛session19832 exit0，runtime-20261129T184432916494Z（video-reopen-cap-stun-loss10-recovery.log）：实际10002.5ms/10%/seed7823/丢106包，丢包中GET200且原业务、耗时4.6ms，decoded49→257→263，恢复等待260.9ms；before/during/after均独立媒体、fallback0、无解码/分片错误。Host admittedRequired263/decodedAcks263、disposable/discarded0，未伪称选择性丢帧或LTR已验证。最终原业务控制200。

只读编码策略审计：AOM已采用实时speed10、ROW_MT=1，不能假设再开这些选项就解决AV1约63FPS。原生C ABI已有preferred=0入口，但HTTP当前明确把video_codecs首项作为偏好，原生无偏好路径又是H264兼容基线优先，不等同已实现“自动选择最快硬件”。尚未改公共字段、默认偏好或AV1验收门槛，不以H264成功替代AV1失败。

目前顺序执行最新组合remote/logout/password三种撤权，video-reopen-cap-revoke-{remote,logout,password}.log，mode=three-sequential-revocation-kinds；任一失败即停止后续、保留报告，不能把未执行项算通过。当前live句柄见active_acceptance，继续轮询，不重复启动。其他runner终态；协议/到期已有证据仍不替代三项，原物理/144FPS、吞吐取舍、UDP长期及完整矩阵保持未完成，goal active，未提权/部署/推送/安装。

### 三类撤权补齐，核对V2关闭时的旧路径

本轮继续原session66884至终态exit0，三轮完成JSON均单独核查，汇总video-reopen-cap-revocation-matrix.json，不记录任何测试密码内容。最新eeff…/08bb…/ef0a…组合：

- remote：runtime-20261129T184945033587Z，实际上传5505024字节且pending，远程总开关关闭后132.34ms关闭视频；上传409拒绝、后续文件403非deadline、暂存清理，旧授权仍401。
- logout：runtime-20261129T185037181668Z，上传3932160字节且pending，退出14.21ms关闭视频；上传409拒绝、文件401非deadline、暂存清理，旧授权仍401；另一独立观众仍出v2媒体、decode/chunk/fallback0、能力200，未跨访问会话误撤销。
- password：runtime-20261129T185141050047Z，上传3670016字节且pending，改密177.18ms关闭视频；上传409、文件401非deadline、暂存清理，旧授权仍401；变更期间旧密码401、新密码200，真实恢复检查通过。没有日志化密码或将新设置写入安装服务。

三种均满足新增<4500ms计时门槛，5秒视频重订阅宽限未套用到权限收回；协议关闭和真实到期的既有结果仍独立保留，不把传输peer/cap未全关误报为Desk权限残留。有限测试不等于全部授权平台矩阵。

已启动最新组合YOODESK_MEDIA_V2=0、media-wire-version1、固定STUN/Host请求30FPS的旧路径基础互通，video-reopen-cap-v1-default.log；当前句柄见active_acceptance，继续轮询，不重复启动。它只验证旧V1/缺省功能开关兼容，不以H264结果替代正式AV1/144FPS失败，也不属于新增NVENC专项。其他runner终态，原物理对话框、AV1/高RTT吞吐、UDP持久性及其余矩阵仍未完成，goal active，未提权/部署/推送/安装。

### V2未启用时的V1基础互通通过

session46257终态exit0，runtime-20261129T185450423465Z，video-reopen-cap-v1-default.log。当前08bb…DLL/eeff…Gateway/ef0a…app在YOODESK_MEDIA_V2=0、wire1/固定STUN/30FPS请求下完成实际H264/v1媒体出画、独立刷新、可靠回退和原业务控制。没有把V1兼容成功计入AV1/144FPS或物理输入门槛。三类撤权汇总及此轮均为真实JSON证据，不把编译/Schema或声明能力当运行结果。

本段写入时所有runner终态，active_acceptance=null。最新已验证运行组合及工作区仍eeff…/adapter904eff…/DLL08bb…/app ef0a…，合并块试验未保留到产品源码；其余上传窗口统一选择、高RTT取舍、AV1吞吐/能力策略、参考帧/LTR、HEVC实际浏览器支持、同画质对照、切屏、原物理输入/144FPS和完整矩阵仍未完成。桌面可见系统对话框的异步处理请求及吞吐偏好问题未获答复，不把等待或预选项当同意。未提权/部署/推送/安装，goal保持active。

### AV1 CPU 监测诊断与初始化修复

用户已回复系统对话框处理完毕，可以重测；此前“尚未答复”的记录仅代表当时状态。用户另要求后续不弹 UAC；本轮未提权，也未将凭据写入文件或日志。

实际生产链路诊断 runtime-20261129T191758895176Z / av1-production-thread-policy.log 已终态 exit0：32 核、47GiB，CPU sample=None、线程建议1。它是请求144FPS的媒体烟测，不是物理FPS通过。嵌入式 yd_engine_init 未运行上游 core_main/server 的 CPU 监测启动，缺样本时上游 codec_thread_num 保守回退1。

新增 ignored 合成诊断 synthetic_av1_wrapper_throughput，原报告 synthetic-av1-wrapper-throughput-patterns.json 含两种分辨率/两种运动图案/三种质量比。QHD滚动纹理单线程平均约25ms；简单棋盘不能代表复杂运动负载。真实监测对照 synthetic-av1-wrapper-throughput-real-cpu.json / 同名-tests.log（session29217 exit0）等待约2317ms得到真实PDH样本，建议线程8～16，QHD滚动纹理平均4.37/5.04/4.90ms。未注入CPU数据，线程数是构造前后建议而非直接读取libaom内部线程；该结果不含采集/转换/网络/解码/呈现，不是等画质比较或144FPS验收。

video_codec::initialize 已补上上游幂等监测启动，在硬件探测前启动、注册后最多等至启动后3秒。PDH不可用时保留上游保守回退，未改编码线程计算、QoS、协议、ABI或默认codec。SDK 完整回归 session87653 exit0，65 pass/3 ignored；静态库构建 session80990、插件构建 session48547 均exit0。插件完整回归 session30760 exit0，174 pass/8 ignored。

新候选 artifacts/media-p3/v2-cpu-monitor-desk.dll SHA256 a999da5e681c883c572b3a4a7b2ad10375cfa0e912640f1855d5d1f343db5152；当前target DLL亦为此构建，旧08bb独立候选保留。源码及库摘要在 cpu-monitor-snapshot/，构建/测试日志 cpu-monitor-{sdk,plugin}-{build,tests}.log。

物理重测 session56295 exit1，runtime-20261129T192656849872Z / cpu-monitor-av1-physical144.log，尚未连接：fixture foreground=true，但中心点 ownedByFixture=false、ownerClass=Shell_SystemDialog，rgb=null。未绕过归属检查、未操作外来窗口，已再次异步告知用户本次仍遮挡。不是AV1性能失败，也不是FPS通过。

后台真实链路 smoke session45178 exit0，runtime-20261129T192755219133Z / cpu-monitor-av1-production-smoke.log：新a999 DLL、eeff Gateway、afb00 app，AV1/v2、请求144、固定STUN烟测通过。global-host.log 上游记录32核、CPU Some(3.7095...)、47GiB、线程建议8；证实真实生产启动恢复采样，不是只改了合成测试。该scope没有物理FPS门槛，不改写原约63FPS失败基线。

本轮结束所有runner终态，active_acceptance=null。初始化修复已有回归/构建/真实链路证据，144FPS、物理输入、上传高RTT代价、UDP持久性及剩余矩阵仍未完成；整体弱网目标仍 active，未提权/弹UAC/使用或落盘凭据，未部署/推送/修改安装服务。

### 新CPU监测候选的10%弱网回归

新a999…DLL配eeff…Gateway/afb00…app，Host请求144，测试均为后台媒体scope，不是物理FPS/输入验收。首轮 runtime-20261129T192931370230Z / cpu-monitor-stun-loss10.log 因漏设YOODESK_MEDIA_V2_DIAGNOSTICS=1被夹具在探测前拒绝（session22991 exit1），保留记录，不算产品丢包失败或覆盖。设置必需诊断后重新执行独立测试。

固定STUN session16567 exit0，runtime-20261129T193026294837Z / cpu-monitor-stun-loss10-checked.log：10%/seed7823，实际10004.2ms、153个真实UDP丢弃；丢包中原业务GET200约616.4ms，decoded51→267→273，撤掉丢包后新增6帧约306.9ms。三个阶段原业务/独立媒体保持，fallback/decodeErrors/chunkErrors均0；不声称选择性丢帧/LTR或144FPS通过。

审计resume_loss_probe发现恢复等待仍引用丢包前decoded。已改为report.during.decoded+5，保留原20秒期限，增加recoveryMs；JS语法检查通过。最终after>during和业务/载体/控制断言仍保留，未改产品代码或传输失速期限。

收紧后resume session85171 exit0，runtime-20261129T193131470968Z / cpu-monitor-resume-loss10-120s.log：实际120647.0ms/10%/seed7823、252个真实UDP丢弃，128次控制均成功、max2989.9ms，decoded50→2755→2831，撤损后新增6帧约202.5ms，同业务、解码/分片错误0。但STUN约在10142.7～14139.5ms观察区间以ack-stalled退WSS，独立媒体转可靠视频一次；10个STUN/118个WSS样本。因此仅证明本次自动退路后业务连续，不证明UDP持续2分钟，更不替代旧10分钟基线；CPU监测修复未解决UDP失速。摘要cpu-monitor-resume-loss10-120s-summary.json，包含源报告/汇总器SHA。

本轮所有runner终态，active_acceptance=null；物理遮挡请求尚待答复，未再次打扰或操作系统对话框。下一步应调查真实UDP ACK停滞及退路代价，保留原期限和真实性门槛，不因新测试绿灯宣称整体完成。goal active，未提权/部署/推送或修改安装目录。

### UDP ACK 停滞诊断：两个带观测的新样本未重现退路

本轮审计 Gateway resume-mux watchdog：只在实际发送位置大于确认位置且确认持续不前进时退载体，原期限max(3000,min(60000,4*RTT))未改。尚无真实证据确认误判或根因，不能通过放宽期限宣称修复。

新增夹具 resume_progress_probe.mjs，只对raccess.resume.v1渠道记录完整carrier record的数值偏移、记录数、ACK最后前进时刻和关闭时队列，不持久化载荷/地址/渠道身份。media_smoke仅resume随机丢包模式安装，resume_loss报告carrierProgress；不改产品或协议。其node单测1 pass，验证发送对象不替换、握手/媒体排除、数据/ACK计数及重复ACK不算进展；三个相关JS语法检查通过。该观测不是UDP投递或SCTP ACK证据，只看到浏览器send/message边界完整记录。

新a999…DLL/eeff…Gateway/afb00…app、请求144、10%/seed7823、无额外延迟：

- session98102 exit0，runtime-20261129T193617473662Z / resume-ack-progress-loss10-60s.log，实际60028.2ms，1867真实UDP丢弃，85控制max1846.7ms，撤损新增6帧53.7ms。85个样本均STUN，fallback0/解码与分片错误0、同业务。最终sentEnd=acknowledged=275699、receivedEnd=ackSent=219076，未关闭。最长不变解码采样区间约1565ms，不是逐帧停顿测量。
- session67812 exit0，runtime-20261129T193821911646Z / resume-ack-progress-loss10-120s.log，实际120692ms，3176真实UDP丢弃，98控制max3340.3ms，撤损新增6帧263.2ms。始终STUN/独立媒体、fallback0、错误0/原业务；最终sentEnd=acknowledged=493061、receivedEnd=ackSent=337889，未关闭。

两轮摘要resume-ack-progress-loss10-{60s,120s}-summary.json含来源与汇总器摘要。它们没有重现上一轮10～14秒ack-stalled退WSS，不推翻旧失败，也不能称监测已修复根因或UDP长期稳定。应继续更长观测/退路样本，取得关闭时未确认区间证据。当前所有runner终态，active_acceptance=null，物理遮挡仍待用户答复；goal active，未提权/部署/推送/修改安装服务。

### 带ACK观测与资源采样的十分钟长测正在运行

本轮核对a999 DLL摘要不变。新包装器 artifacts/run_cpu_monitor_ack_loss10_resources.py 从原十分钟包装器生成，仅使用独立输出前缀cpu-monitor-ack-loss10-600s-resources、新a999 DLL、Host请求144及安全codec日志；保留600秒10%/seed7823、每5秒资源采样、原期限/清理和runner/sampler/summary三重终态。旧报告未覆盖。诊断源及包装器快照resume-ack-progress-snapshot/含摘要；资源汇总器6项单测通过。

执行句柄session99777，mode=cpu-monitor-ack-loss10-600s-resources，physical=false。本段写入前同句柄仍确认live；资源JSONL已18样本/约91秒，24个隔离后代进程，尚未有最终业务/路径/ACK/资源和清理结论。继续轮询原句柄，不因观察超时重启。active_acceptance保留99777，其他runner终态。未改变产品失速期限，也未将短测绿灯当长期UDP稳定；原物理遮挡、144FPS、其他矩阵继续未完成，goal active。

### 十分钟长测完成：捕获真实ACK停滞，业务退WSS保持

session99777已继续轮询至exit0，runtime-20261129T194207839479Z。cpu-monitor-ack-loss10-600s-resources.status.json：runner/sampler/summary均0；122资源样本覆盖647442.7ms，最终remainingObservedProcesses=0、cleanupPassed=true，active_acceptance已清空。新a999…DLL/eeff…Gateway/afb00…app，请求144，后台媒体scope不证明物理FPS。

实际10%/seed7823窗口603625.2ms，1718真实UDP丢弃；131次控制均成功，max3036.7ms，decoded最终13790，原业务保持、解码/分片错误0。撤损后新增6帧约211ms。14个STUN/117个WSS样本；约72513.3～77913.7ms观察区间因ack-stalled退WSS，独立媒体转可靠一次。不是UDP稳定十分钟。业务摘要cpu-monitor-ack-loss10-600s-business-summary.json绑定源报告摘要。

carrierProgress捕获关闭：sentEnd286715、acknowledged283915，即2800字节未确认；lastAckProgressMs78153.7、closedMs81507.2，相差3353.5ms；bufferedAtClose=0，receivedEnd=ackSent=172501。支持真实carrier ACK不前进而非空闲误判，但这些是浏览器send/message边界观测，发送队列空不代表UDP已投递，也不能单凭此定位SCTP/Native ACK排队根因。产品失速期限未改。

资源窗口比较按每目标名称组2进程筛选，warm30～60秒和最终仍有全部目标进程的30秒各6样本，末样本642281ms。Host组private+3465216B/handles+1/threads-7；Native组+155648B/-11/-2；Gateway组+1404928B/-6/-5。初步尝试要求整树24进程时暖窗无样本，计算未生成报告，随后改为明确目标组配对而不改原采样；报告cpu-monitor-ack-loss10-600s-resource-windows.json明确不同载体且不作泄漏结论。

下一步须补对端ACK发送/接收数值证据或SCTP统计，区分重传阻塞和对端处理；不可把3.35秒停滞直接当SDK计时bug或放宽期限。物理遮挡仍待用户处理，144FPS、上传高RTT代价、参考能力及其余矩阵未完成。goal active；未提权/弹UAC/部署/推送或修改安装目录。

### 重要诊断更正：原ACK观测未处理Native拆分/合并，精确字节结论撤回

进一步审计connector/src/rtc.rs发现Native以任意16KiB字节块泵送DataChannel；原resume_progress_probe仅接受单消息恰为一条carrier记录，可能漏掉拆分/合并的ACK。因此此前各轮carrierProgress的精确offset/计数/最后ACK时间不可靠，尤其十分钟报告“2800字节、3.35秒”撤回为待重新测定。旧JSON保留、不改历史数据。产品carrierDecoder本身支持流式解析，产品ack-stalled原因和业务/path/解码/资源结果不因夹具缺口失效，但不能从旧诊断推出更精确根因。

夹具已改为每方向流式解析，只保留11/12字节header，跳过payload，支持拆分/合并及确认前缀；错误只记录parseFailures并停该方向观测，不改传输。新增每秒RTC数值统计、仅保留最后12样本，白名单字节/包数/RTT/数据通道消息数，不输出候选ID/地址/label。2项node测试通过，覆盖拆分header/payload、合并ACK、原字节对象保持、重复ACK、仅数值统计和身份字段排除。产品失速期限与协议未改；需带新观测真实复测后再判断ACK精确区间。

### 流式ACK观测复测：确认可靠DataChannel交付停滞，尚待Native侧定位

首轮新观测session20441 exit1，runtime-20261129T195624838764Z / resume-stream-ack-stats-loss10-120s.log，在resumable-random-loss阶段约6个成功查询后失败，最后成功control2484.7ms、decoded207；最终decoded265/原业务/STUN仍在。异常被既有安全处理归为通用Error/unclassified，未保留失败查询或carrierProgress，不能可靠追认5秒超时根因。该失败保留，不算通过或完整120秒覆盖。

为避免失败丢诊断，media_smoke finally现在也在关闭浏览器前保存流式carrierProgress；query在页面内仅返回白名单错误类型、耗时、null状态，observe先记录失败查询及状态再断言，5秒期限不变。源码快照resume-stream-ack-retained-snapshot/；原修正版本在resume-stream-ack-stats-snapshot/，均含摘要。相关JS语法与2项观测回归通过，未改产品/协议/超时。

保留失败诊断后的复测session3357 exit0，runtime-20261129T195817387904Z / resume-stream-ack-stats-loss10-120s-retained.log：实际120081.9ms/10%/seed7823，1215真实UDP丢弃、121控制全成功/max3501.7ms，撤损新增6帧256.4ms，原业务/错误0保持。约53687ms观测到WSS，ack-stalled退载体一次，最终decoded2814。摘要resume-stream-ack-stats-loss10-120s-summary.json。

新观测parseFailures=0/statsFailures=0，流式接收2864条记录、1626条RTC消息（合并记录得到正确识别）。sentEnd238782、acknowledged236423，未确认2359字节；lastAckProgressMs54003.7至closedMs57274.7约3271ms，关闭发送队列0。54725～56737ms期间DataChannel receivedMessages1626/receivedBytes194379不变，但transport packetsReceived6205→6210、bytesReceived2970772→2973041；发送carrier位置继续前进。支持可靠DataChannel交付停滞且并非RTC总收包完全停止，但RTC聚合统计不能区分SCTP重传和Native处理/排队，也不能将缓存的ICE RTT当当前延迟。下一步需Native ACK发送侧数值证据。

所有runner终态，active_acceptance=null。前十分钟旧观测的精确2800/3.35秒结论仍撤回；仅本轮零解析错误的新数值可用于精确区间。原物理/FPS、完整弱网/平台矩阵未完成，goal active；未提权/UAC/部署/推送或修改安装目录。

### Native/浏览器联合证据：ACK已写入RTC，SCTP退避期间未交付

Connector resume_stream新增既有YOODESK_MEDIA_V2_DIAGNOSTICS开关下的可选数值观测，每秒记录已读数据/已写ACK偏移、记录数和写等待；默认不输出，不保存载荷或身份，不改产品流控/协议/重传期限。新计数回归及传输库96项通过；all-targets严格Clippy通过。完整Connector测试在凭据套件19 pass/4 fail，Windows安全存储error8，与既有容量问题表现一致但本轮未重现底层容量因果；该源码未改。不能称全套通过，未删除系统凭据。日志native-ack-counters-{all-tests,lib-tests,build,clippy}.log。

独立新Native候选connector-ack-counters-20261129.exe SHA256 a1d3cfb1e5178e3c0bc3a9334025e8dbd09fdefdf97f862abd4f7e952fe09fc3，源码快照native-ack-counters-snapshot/；旧a59e…候选保留。启用既有隔离文件凭据存储和既有SCTP_RECOVERY_DIAGNOSTICS，未修改SCTP算法。

session89808 exit0，runtime-20261129T200526574262Z / native-browser-ack-loss10-120s.log：新Native配a999…DLL/eeff…Gateway/afb00…app，请求144，实际120192.7ms/10%/seed7823，831真实UDP丢弃、126控制全成功/max3151.9ms，撤损新增6帧272.8ms，原业务/解码错误0保持；约38494ms观测ack-stalled退WSS，最终decoded2831。后台scope不证明物理144FPS或持续UDP稳定。

直接载体末次Native数值received_data_end=written_ack=179540、write_pending_ms0；浏览器sentEnd179540/acknowledged177262，parseFailures/statsFailures0，末次ACK至关闭3268.2ms。Native已读全部数据并写回对应确认到RTC字节流，写回不等于网络送达。同期已有SCTP诊断共228条（低于4096上限），SACK停在2191，T3退避400→800→1600ms，末次inflight1160B/outstanding1/oldest2840ms、pending378。支持确认写入RTC后的可靠通道拥塞/重传阶段停滞，而非Native未生成ACK；缺少逐块身份，尚不直接断言具体重传缺陷。联合数值与源报告/Native日志SHA在native-browser-ack-loss10-120s-diagnosis.json。

下一步应核对这类SACK冻结/T3退避下的可靠交付与恢复行为，优先复用现有SCTP回归，不盲调全局RTO或延长浏览器失速期限。Connector MIGRATION/PROGRESS已同步。所有runner终态，active_acceptance=null，goal active；原物理遮挡、完整矩阵等仍未完成，未提权/UAC/部署/推送或改安装服务。

### SCTP连续丢失回归：能复现数秒退避并可靠恢复，未证实生产重传缺陷

本轮无live runner起始，未重跑已结束任务。新增Connector vendor/rtc-sctp端点测试 reliable_control_survives_repeated_t3_losses_and_unblocks_queued_control：真实丢弃初始1160B可靠消息数据报与前三次T3重试；首次T3后排队64B控制消息，验证缩窗背压；第4次允许真实重传和SACK后，两消息完整按序且仅交付一次。

首次沿用既有测试no_update=true，未注意该测试属性也禁用RTO backoff，得到201/402/603/804ms而断言失败，日志sctp-repeated-t3-control-tests.log保留。改为no_update=false（期间没有新RTT样本）后生产退避启用，实际重试201/602/1403/3004ms，4次T3且最终恢复；日志sctp-repeated-t3-control-enabled-tests.log。仅修正测试配置，无生产RTO或超时修改。完整SCTP库193 pass/1既有ignored，另1doc-test通过（sctp-repeated-t3-all-tests.log）。源码快照sctp-repeated-t3-control-snapshot/，Connector PROGRESS/MIGRATION同步。

这说明重复真实丢失可产生数秒等待、端点可完成恢复，不证明此前浏览器实际连续丢失链或排除运行时发送路径问题，不能据此认定根因修复。核对runtime-20261129T200526574262Z的Host安全统计：admittedRequired925/admittedDisposable0/decodedAcks850/discardedMessages0/retiredAcks18。默认AV1消息全部为必需媒体，Native critical通道可靠、normal通道才有TTL；二者与控制共享同一SCTP拥塞窗口。因此独立通道并不能消除整窗丢失的等待，后续应继续计划P4真实参考能力/共享恢复和跨层发送验证，不能伪造可丢弃能力或盲调RTO。

本轮所有命令终态，无新产品二进制，active_acceptance=null；物理遮挡仍待处理，原144FPS与其他完整矩阵继续未完成，goal active，未提权/UAC/部署/推送或修改安装目录。

### 默认AV1参考依赖实测：跳过一帧失效，关键帧可恢复；未实现可丢弃/LTR能力

本轮核对AOM包装器仅向上输出key/pts/data，未提供参考刷新位；已安装libaom有相关decoder控制声明，但声明不能当支持。新增ignored合成诊断 synthetic_av1_reference_updates_and_single_frame_omission，在128×128确定性合成纹理上运行默认AOM编码和两个libaom解码器，仅跳过第8帧作对照，不改变生产编码标志或ABI。

首次session21092 exit101：将控制查询都假设成功而断言失败，日志synthetic-av1-reference-default-tests.log保留。改为逐项记录状态及失败空值后session65078 exit0，报告synthetic-av1-reference-default.json、日志*-status-tests.log。40帧刷新查询AOMD_GET_LAST_REF_UPDATES均OK，首帧mask255，后续循环1/2/4/8/16/32；AOMD_GET_LAST_REF_USED均AOM_CODEC_ERROR，usedMask=null，不能据此推导具体前驱。完整流40帧均出图；跳帧前两个解码器亮度一致，跳第8帧后余31次未产出图像。该报告初版未单独记decode status，不追认全部错误类型。

补充对照session10066 exit0，synthetic-av1-reference-idr.json / *-idr-tests.log：第24帧调用现有request_idr，实际关键帧索引0/24。第9～23帧共15次AOM_CODEC_CORRUPT_FRAME且无图；24～39共16帧均出图，亮度与完整流解码一致，关键帧refreshMask255。该测试后续版本逐帧保留解码状态；显式环境DESK_TEST_AV1_REFERENCE_REPORT指定新报告路径，DESK_TEST_AV1_REFERENCE_REQUEST_IDR控制本ignored诊断的恢复对照。

证据支持第8帧不能随意丢弃、现有关键帧请求能修复本合成依赖损坏，不证明每一帧都不可丢、等画质/浏览器/实际桌面、可丢弃帧或LTR能力。下一步P4需要实际参考配置/真实安全元数据适配及编码解码丢帧验证，不能仅把当前必需消息改成disposable来降低SCTP积压。源码和报告摘要快照av1-reference-diagnostic-snapshot/；只有ignored测试变化，未重新构建/替换a999生产DLL，后续构建仍须遵守静态库新鲜度检查。

所有runner终态，active_acceptance=null。原物理遮挡/144FPS、高RTT代价、完整矩阵未完成，goal active；未提权/UAC/部署/推送或修改安装目录。

### P4显式AV1参考控制候选：零刷新帧跳过后Y/U/V完全一致，尚未接入生产

新增可复现适配 scripts/patch_aom_nonreference.py：内部EncoderApi默认configure_non_reference/request_non_reference均unsupported；AOM只有首个成功输入前可显式配置参考模式，配置后使用AV1E_SET_SVC_REF_FRAME_CONFIG管理一条slot0参考链，单帧hint不刷新任何槽，关键帧优先，拒绝输入不消耗请求。默认路径不配置、不调用，未改C ABI/wire或QoS。build_engine在原AOM关键帧适配后应用，新脚本纳入build.rs静态库新鲜度检查。不要盲跑整个prepare（仍含旧NVENC适配）；本轮仅手动运行此新适配。

失败历史均保留：首次脚本相对路径错误导致未应用、后续Rust缺少方法，session76533 exit101（synthetic-av1-nonreference-hint-tests.log）；正确应用flags-only hint后session77992 exit0，但报告synthetic-av1-nonreference-hint.json实际refreshMask4、跳帧后无图，属于不满足目标，不是安全丢弃通过。随后显式参考适配重跑暴露重复插入方法的脚本幂等缺口，synthetic-av1-explicit-reference-tests.log构建失败；已修正重复插入和旧诊断迁移，fresh+repeat脚本回归1项通过，实际SDK依赖也编译通过。

显式模式首次session24568 exit0，synthetic-av1-explicit-reference.json / *-idempotent-tests.log：第8帧实际refreshMask0，跳过后第9～23帧均产图且亮度一致；正常参考mask1、关键帧255。该早版报告scope仍沿用default/luma描述，仅作为早期诊断，精确范围以新YUV报告为准。

最终session91715 exit0，synthetic-av1-explicit-reference-yuv.json / *-yuv-tests.log：128×128彩色运动合成输入，完整解码与跳过第8帧的解码逐字节比较Y/U/V三平面（不保存像素）。第8帧非关键帧实际refreshMask0；第9～23帧和第24帧关键帧后的所有16帧均完全一致。断言还覆盖首帧后不能改配置、拒绝空输入不消耗hint、同时请求关键帧与non-reference时关键帧优先。LAST_REF_USED仍返回错误、保留null，不虚构具体前驱。SDK常规全库65 pass/4 ignored（av1-reference-adapter-sdk-tests.log），该ignored诊断单独1pass，不混入常规总数。

当前只有ignored测试调用新入口；没有SDK生产调度、没有对外声明disposable/LTR能力，没有重新构建/替换a999 DLL，也没改其他codec。显式单参考链会改变编码决策，其码率/质量/吞吐代价尚未测，不能宣称收益或等画质。后续仍需长序列/多次丢帧、浏览器解码、真实依赖元数据与版本化SDK出口、共享调度及弱网对照后决定启用。源码与摘要av1-explicit-reference-adapter-snapshot/，保留所有先前候选和报告。

所有runner终态，active_acceptance=null；原物理遮挡/144FPS、高RTT代价和其余矩阵仍未完成，goal active，未提权/UAC/部署/推送或修改安装目录。

### P4六百帧/198次省略与真实Edge像素对照通过，必需帧负向像素检查拒绝

扩展ignored参考诊断：DESK_TEST_AV1_REFERENCE_LONG_SEQUENCE=1生成600帧（未按真实时间播放，PTS每帧10ms，不是十分钟长测或144FPS），首8帧后每第三帧请求零参考更新并省略，实际省略198帧；关键帧索引0/24/144/264/384/504。可选DESK_TEST_AV1_REFERENCE_FIXTURE_DIR指定不存在的新目录导出纯合成AV1 packet及manifest，拒绝覆盖。生产默认调用/调度未改。

session13206 exit0，synthetic-av1-reference-600.json / *-600-tests.log：198个省略帧refreshMask均0，所有保留帧与完整解码逐字节Y/U/V一致。合成packet在synthetic-av1-reference-600-fixture/，没有实际桌面图像。此次只扩展ignored测试，非test代码未变，未重复宣称执行上轮65项常规回归。

新增独立av1_reference_browser_probe.mjs，只读显式合成manifest/packet，复用当前app的codec配置解析，Edge WebCodecs软件偏好，完整与省略两次解码；复制实际输出格式像素并在页面内做SHA256比较，报告不保存像素。fixture总量上限32MiB/2000帧、本地解码队列有界，输出报告拒绝覆盖，失败也保留阶段/白名单错误与数值结果。

首次session14133 exit1（synthetic-av1-reference-600-browser.json）通用错误。增加安全诊断后第二轮diagnostic报告显示完整600帧无解码错误，但强制I420 copyTo选项逐帧NotSupportedError（synthetic-av1-reference-600-browser-diagnostic.json）；这是夹具像素导出路径失败，不追认成功。改为实际native格式复制并比较格式/尺寸/全字节摘要后，synthetic-av1-reference-600-browser-native-format.json exit0：full600、retained402/expected402、allRetainedPixelsMatch=true，全部输出I420，codec av01.0.00M.08，源fixture与parser摘要在报告内。

负向夹具synthetic-av1-reference-600-required-drop-negative/从同一合成packet复制，仅额外省略实际refreshMask1且非关键帧的index9。synthetic-av1-reference-600-browser-required-drop-negative.json exit1（预期拒绝）：full600、retained401/expected401，仍均出图，但allRetainedPixelsMatch=false。证明此夹具能检测无显式解码错误的参考损坏，而非只检查帧数。原正负报告均保留；最终脚本/测试源码及报告摘要快照av1-reference-600-validation-snapshot/。

该结果仅证明本128×128确定性彩色合成序列下，显式参考候选产生的所测零刷新帧可省略并保持后续像素；未证明LTR、不同分辨率/画面、硬解/其他浏览器、等画质码率或吞吐收益。下一步需真实元数据出口与版本化SDK/共享调度，以及充分码率/质量对照后再决定生产启用。未构建/替换a999 DLL，未改变协议或默认媒体分类；所有runner终态，active_acceptance=null，goal active，物理遮挡/144FPS/高RTT及其他矩阵仍未完成，未提权/UAC/部署/推送。

### 显式参考候选的短序列码率/质量/耗时成对测量正在运行

本轮扩展同一ignored诊断的可选metrics模式：尺寸128×128/1280×720/2560×1440、quality ratio1/2/8；实际CPU监测就绪后沿用上游线程建议，记录40帧中8帧预热后32帧的编码均值/P95、输出字节、目标码率和源重建Y/U/V SSE/样本数/PSNR。编码计时不含生成/解码/PSNR，未按真实时间播放，PTS100FPS，不是144FPS或等画质验收。默认配置不省略输入；显式配置以每第三帧hint并验证省略后像素保持，所有编码输出均计入字节。报告的旧omittedIndex8仅为候选目标位置，实际省略以每行deliberatelyOmitted为准，默认metrics行全部false。

首个720p/q1/default session75470 exit0，av1-reference-cost-720-q1-default.json。随后包装器artifacts/run_av1_reference_cost_matrix.py顺序执行两分辨率×两quality ratio×默认/显式共8组，拒绝覆盖，最终才生成av1-reference-cost-matrix.json并绑定源报告和SDK源码摘要；常规生产调度未改，没有新DLL。

当前句柄session37073仍live，mode=av1-reference-cost-matrix，physical=false。已完成720p/q1默认与显式、720p/q2默认，其余仍执行。继续轮询同一进程，不重启或把部分结果算全矩阵。相同quality ratio/目标码率不代表相同PSNR，各次线程建议也须核对；目前未认定候选收益或生产启用。goal active，原物理遮挡/144FPS/高RTT与其他矩阵未完成。

### 八组短序列代价测量完成：有额外字节代价，不默认启用显式参考候选

session37073继续原句柄至exit0，8份报告齐全，av1-reference-cost-matrix.json绑定每份报告及SDK源码摘要，av1-reference-cost-comparison.json保留成对差值；源码/包装器/汇总快照av1-reference-cost-snapshot/。无live runner，active_acceptance=null。每组40帧、8预热/32计量、相同彩色确定性源、PTS100FPS未定时、相同quality ratio/目标码率参数；显式模式198省略长测不是本次时长，本次候选40帧中11次省略均保持后续像素，默认metrics不省略。不能称等画质或真实FPS验收。

720p quality1/2两对上游线程建议默认16、候选8，不是受控线程对照，耗时/码率/PSNR差异不能单独归因于参考模式。观察字节分别+6.44%/+8.69%；编码均值5.896→6.327ms、6.814→7.471ms。报告只记录构造后建议，非读取libaom实际上下文线程数。

1440p两对线程建议均16，但仍是单轮短测。quality1：字节+7.99%，编码均值19.478→17.374ms，Y/U/V PSNR差+0.193/+0.024/+0.004dB。quality2：字节+10.05%，均值19.400→20.932ms，PSNR差-0.447/+0.220/+0.089dB。PSNR为源重建平方误差聚合，不是保留帧正确性比较；后者仍要求逐字节一致。没有单向的耗时改善，输出字节存在额外代价，不能宣称省带宽或等画质收益。

决定保留当前生产默认和a999 DLL，不启用候选。后续如继续推进需真实编码元数据出口/协商和共享调度，并在相同实际配置下核对传输收益是否覆盖代价；现有数据不证明LTR、不同画面或浏览器/平台全矩阵。原物理遮挡/144FPS、高RTT及其他任务未完成，goal active，未提权/UAC/部署/推送/修改安装服务。

### P4内部输出元数据候选：显式状态绑定真实PTS/关键帧，默认仍未知

新增patch_aom_reference_metadata.py和内部EncodedReferenceMetadata/output_reference(pts)：只有已配置显式参考链的AOM返回，其他编码器/default返回None。元数据绑定实际输出PTS与关键帧，缓存只保留本次输出、上限16条，单帧查询要求恰好一条；不匹配PTS、异常多输出或未知链初始化均保持未知，关键帧重建前驱根；拒绝输入清掉旧输出元数据且保留下一输入hint。没有C ABI/wire出口，未开启生产调度。

先尝试仅读取AOM_FRAME_IS_DROPPABLE：session82973 exit0 / synthetic-av1-output-reference-metadata.json，但实际第8帧mask0而输出位没置，元数据disposable仍false。不能将这个调用成功当目标完成。最终改为已接受的显式all-slot刷新控制状态，结合实际输出key/PTS生成规范化元数据；它不是libaom DROPPABLE位的直接映射，也不是默认模式的通用依赖推断。requiredPredecessorPts是此显式参考链的前驱，默认/不支持路径不猜测。

开发时重应用补丁遇到旧片段锚点变化、重复getter的幂等冲突，均在编译/运行前被拒绝，修复了新补丁的稳定标记，并手动清除了本轮临时artifact里的重复getter。复核又发现旧patch_aom_keyframe完整重应用会覆盖flags或重复request_idr；已加稳定唯一标记。新交叉适配回归从初始锚点依次应用keyframe/nonreference/metadata，再全链重应用字节相同，1项通过；原nonreference回归1项通过。真实artifact上keyframe/nonreference/metadata/colors全链重复应用也字节不变，未运行含旧NVENC准备的整个build_engine。

session53400 exit0，synthetic-av1-controlled-reference-metadata.json：600条元数据中198条disposable，与libaom解码器实测refreshMask0逐帧一致；省略这些帧后Y/U/V一致，首个省略后的必需帧前驱仍为70而不是被省略的80，关键帧24前驱None。随后补齐未知输出链重置及常规生命周期测试，session68507 exit0：SDK66 pass/4 ignored（av1-reference-metadata-sdk-tests.log），新增测试覆盖默认unknown、显式开启、精确当前PTS/旧PTS失效、拒绝输入清理且hint保留、关键帧优先与禁止中途切换。

从该最终编译单测exe直接再执行ignored诊断（不是绕过编译，exe路径取自本轮Cargo日志）：synthetic-av1-controlled-reference-metadata-final.json为600帧/600条元数据/198disposable；*-default.json为默认40帧/0条元数据。各日志*-final-tests.log、*-default-tests.log，避免重复Cargo重建干扰。输出缓存/依赖逻辑的最终版本已编译并实际验证，现有a999 DLL及默认编码参数未替换。

该内部候选尚需版本化C ABI/worker出口、Host到既有media2账本的映射、兼容回退和共享调度，以及前轮额外字节/质量代价对照；不能将元数据测试通过当P4、LTR或弱网完整验收通过。所有runner终态，active_acceptance=null，goal active；原物理遮挡/144FPS、高RTT及其他矩阵未完成，未提权/UAC/部署/推送或改安装目录。

### P4共享编码消息的私有元数据旁路：身份绑定/有界弱引用与实际发布路径验证

发现video_service原来只发布protobuf Message，元数据不能仅靠PTS跨显示器/重启关联；video_bridge还会把源PTS改写为每连接单调PTS。因此未直接把源依赖值塞入旧Frame/C ABI。新增video_reference_messages.rs：按精确Arc消息身份+源PTS查询的私有泛型侧表，最多256消息/每条16值，仅Weak引用，不持有载荷；过期、淘汰、错PTS、同值不同消息、非法重复PTS等均返回unknown。多观众可重复读取，不互相消费。

新增video_reference_service.rs及patch_video_reference_messages.py，把已编码Message/当前Encoder交给私有封装，校验单条AV1输出、实际key一致、非空数据/非负PTS、合理前驱，注册有效内部元数据，再通过现有send_video_frame_shared发布同一个Arc。未向protobuf加字段，没有wire/业务路由/C ABI扩展，默认编码器元数据None时不注册侧表。正常路径仍用相同共享消息传给所有观众。脚本纳入build_engine和静态库新鲜度检查，手动只应用此补丁，不重跑旧NVENC准备。

session15343 exit0，video-reference-sidecar-sdk-tests.log：SDK71 pass/4 ignored（较前轮66新增4项侧表+1项真实AOM/共享封装回归）。覆盖同PTS同内容不同消息不串、Arc克隆观众重复读、错PTS拒绝、强引用计数不增长/载荷及时释放、容量淘汰unknown、非法重发布清理旧值。实际AOM默认/显式两模式经上游共享封装验证查询结果及key不匹配拒绝，并非仅测独立容器。重应用补丁两次，video_service源码字节和mtime均不变，避免构建反复改写。

源码/摘要video-reference-sidecar-snapshot/。此阶段尚未在bridge消费该旁路，尚未建立源PTS→连接PTS映射，也没有新C ABI出口或生产调度；只有内部传递路径和安全边界已验证。下一步应先处理逐连接映射和刷新/切屏/编码代次的失效，再定义兼容的版本化SDK出口，不能直接把源PTS当媒体ID。前轮额外字节/质量代价仍保留，a999 DLL及默认行为未替换。所有runner终态，active_acceptance=null，goal active；物理遮挡/144FPS、高RTT和其他矩阵未完成，未提权/UAC/部署/推送。

### P4逐观众PTS映射与帧队列携带已实现：旧ABI尚不输出元数据

新增desk-engine/src/video_reference_map.rs：将已验证的源参考PTS转换为每个观众自己的单调输出PTS，可省略帧不推进必需前驱；真实关键帧允许源编码器PTS重启但不允许观众输出回退。未知、错key/前驱、重复源PTS、负值或输出回退会清掉参考链，直到新有效关键帧；reset保留输出单调栅栏。映射只保存最后源PTS/必需前驱常量状态，无无界map，不改QoS。

video_bridge在信用批次准入成功后，从同一共享消息旁路取源元数据，实际推入帧队列时保存映射后的依赖（内部Packet增加第五项，旧四个字段不变）。提取公共Cache::invalidate_video，编码器切换/刷新/队列容量拒绝统一清帧、缓存关键帧、pending与参考链；窗口拒绝随后仍走现有共享刷新，不新增恢复算法。带元数据的缓存关键帧只有在必需参考尚未前进时可重放，否则走现有新关键帧请求；默认无元数据路径保留原行为。旧poll/poll_v2/Frame布局和视频protobuf保持原样，尚不输出第五项。

先运行session4192 exit0，video-reference-map-sdk-tests.log，SDK76 pass/4 ignored：新增5项映射检查覆盖两个观众PTS隔离、刷新后待新key、编码源PTS重启而输出不回退、unknown/错前驱/重复PTS/非法key失效、缓存key重放边界。再补实际路径集成与统一失效helper，session10184 exit0，video-reference-map-integration-sdk-tests.log，SDK77 pass/4 ignored。实际AOM显式输出→共享封装/旁路→图片提取→两个Cache推入队列，验证前驱分别映射为各自100/900序列并绕过可省略帧；清理后旧非关键帧拒绝映射，新源PTS0关键帧重建。现有旧ABI codec poll、窗口/QoS/ACK等回归仍通过。

源消息接收路径ConnInner::send直接把同一Arc放入视频channel，没有序列化复制；与前轮旁路身份匹配。actual source_at仍由原refresh_at检查过滤旧消息，本轮未放宽。此为合成/单元集成，不是真实多屏、物理键鼠或长期弱网验收。

源码/日志摘要快照video-reference-map-snapshot/，新映射文件已加入静态库新鲜度检查。下一步应定义不可变版本化SDK C出口及零值/标志兼容，再接worker/Host现有媒体账本；不能把当前内部Option/Rust结构体跨库传递。未启用生产参考候选或替换a999 DLL，前轮字节/质量代价仍待处理。所有runner终态，active_acceptance=null，goal active；原物理遮挡/144FPS、高RTT及其他矩阵未完成，未提权/UAC/部署/推送或改安装目录。

### SDK poll v3可选C出口完成：原子帧/依赖读取，旧接口兼容，独立DLL基础验收通过

先定义desk-engine/docs/poll-v3.md与include/desk_engine_v3.h，再新增yd_engine_poll_v3/FrameV3。新结构仅size_t/int32/u32/int64，64位size40、PTS偏移16/flags24/parent32；旧Frame保持24字节、旧poll/poll_v2参数及格式不变。reference_flags=0为unknown可靠，KNOWN=1、DISPOSABLE=2必须与KNOWN及非key组合；reserved始终0，未知或known key的前驱-1，known delta为本连接更早PTS。无Rust对象/Option/分配器跨C边界。新API本身不启用参考编码模式。

video_bridge共用同一队列锁取帧，成功才一起写payload和结构、消费队列并记fetched；空/关闭/参数错/容量不足输出不变且不消费。内部异常引用导出unknown。SDK回归session54028 exit0，poll-v3-sdk-tests.log：81 pass/4 ignored，含旧结构布局、C布局偏移、合法/非法flag和sentinel，以及真实导出函数的短缓冲/空指针/unknown到known帧转换/空/关闭状态下输出不变。C和C++头文件分别clang-cl /W4 /WX编译通过（poll-v3-header-{c,cpp}.log及smoke.c），是Windows64目标检查，不冒充所有平台ABI验收。

SDK静态库与主插件release/locked/offline/static-CRT构建session66177 exit0；llvm-nm确认静态库yd_engine_poll_v2/v3定义同时存在（poll-v3-static-symbols.txt）。独立DLL artifacts/media-p3/v3-reference-poll-desk.dll SHA256 ee8b52dfa9f4bbc83418445ef275f2c302d25cc77263aab577d9b48c06af66e3；当前target release DLL亦为此构建，旧a999及其他候选保留。源码/header/合同及摘要poll-v3-abi-snapshot/。

宿主dynamic_plugins 1pass（poll-v3-host-dynamic-plugins-tests.log），是已有VNC/RDP独立DLL的宿主HTTP/WS/登录兼容，不是Desk v3元数据通过Host。Host构建前复制host-before-poll-v3-regression.exe保留旧对照；回归前后Host target SHA仍772240d5…，未变。

新DLL实际基础互通session33824 exit0，runtime-20261129T212336890919Z / poll-v3-default-v2-smoke.log：eeff Gateway/a1d3 Native/7722 Host/afb00 app，新ee8b Desk DLL，固定STUN/AV1/v2、请求144的后台出画/刷新/可靠回退和原业务控制通过。该场景仍走已有worker/v2调用，不证明Host已消费v3元数据或物理144FPS；参考候选默认未启用。主插件完整session78747 exit0，174 pass/8 ignored（poll-v3-plugin-tests.log）。

下一步仍需worker协商/回复严格校验与Host账本映射，且保留原代价和兼容回退；新增C入口不等于生产disposable/LTR能力。所有runner终态，active_acceptance=null，goal active；原物理遮挡/144FPS、高RTT和完整矩阵未完成，未提权/UAC/部署/推送或改安装目录/服务。

### Worker poll v3协商/严格校验已接入，Host媒体账本尚不消费参考

先定义docs/worker-video-poll-v3.md。既有认证IPC framing/nonce hello-ready/v1头不变，现有只读capabilities回复新增私有_worker_protocol v1/features声明video.poll.v3；旧DeskCapabilities类型忽略扩展，公共HTTP能力仍经原类型输出，不增加网络能力声明。新父进程只有本代明确声明后才发poll_v3，缺省/未知正版本走poll_v2；非法v1声明使本代失效。set_transport清声明；迟到声明不能写进新代。

新增engine/video_poll.rs：present=false必须唯一字段/无payload；present=true严格7字段、非空≤8MiB、布尔key/已知codec/合法i64和u32、reserved0、KNOWN/DISPOSABLE及前驱sentinel/先后关系校验。未知保留None可靠。坏v3回复只失效匹配代次，既不重试poll_v2也不回退服务父进程本地SDK；失败命令不重放。poll_v3使用原8个媒体名额，连接所有权/回收/输入32名额保留。

Worker共同dispatch增加严格单正i32 conn的poll_v3与login-window只读允许项，正常/登录窗口capability都保留原权限布尔并附私有声明。旧poll_v2明确仍调旧native v2并发旧回复，新op调native v3。非服务本地EngineBackend已读v3 SDK并严格校验RawFrameV3布局/字段；服务从本代协商选择回复解析。VideoPacket现携带可选reference，但业务媒体账本尚未读取它，默认参考编码仍未启用。

常规插件181 pass/9 ignored（worker-poll-v3-plugin-final-tests.log）；新协商测试因永久代理状态需独立进程运行，1 pass（worker-poll-v3-negotiation-final-tests.log），覆盖旧worker、声明前不猜测、有效v3/正确元数据、不属于本代的conn不请求、v3媒体配额、换代清声明、迟到声明/旧坏回复不关闭新worker、错误不重试、坏声明/帧回复关代。另5项原有代理所有权/换代/二进制文件/慢IO/媒体名额隔离测试各独立进程通过，结果worker-poll-v3-rpc-compat-results.json；不是把9 ignored都算通过。此前首次简版协商日志保留。

独立新DLL worker-reference-poll-desk.dll SHA256 e26ef4735a4a32740f2c4750d8a88b65efa7fba64c7f74690f3ae6a4cc851b0f，当前target亦为此构建，ee8b/a999等旧候选保留。宿主dynamic_plugins1 pass（既有VNC/RDP兼容scope，不证明Desk worker跨进程），worker-poll-v3-host-dynamic-plugins-tests.log。合同/源码/日志及DLL摘要worker-poll-v3-snapshot/。

新DLL真实本地SDK v3基础互通session91120首轮exit0，runtime-20261129T214052234067Z / worker-poll-v3-default-smoke.log；随后固定STUN/10%同句柄第二轮exit0，runtime-20261129T214129093025Z / worker-poll-v3-stun-loss10.log。两轮eeff Gateway/a1d3 Native/7722 Host/afb00 app，请求144的后台scope，未测物理FPS。丢包10001.4ms/124包，GET200/同业务4.3ms，decoded50→283→295，撤损后≥6新增帧约598.5ms；独立媒体/原业务保持、fallback/decode/chunk错误0。

上述桌面实测为非服务本地v3读取，worker新旧/换代为transport模拟和私有codec向量，不冒充真实跨进程、多平台服务worker验收。下一步需Host媒体账本消费/依赖代次验证、编码候选调度和真实worker矩阵，前轮额外字节/质量代价仍未接受。SDK原81项本轮未重复执行（SDK源未变），不另造总数。所有runner终态，active_acceptance=null，goal active；原物理遮挡/144FPS、高RTT和完整矩阵仍未完成，未提权/UAC/部署/推送或改安装目录/服务。

### 切屏源码审计：修复主动选择被当成异常退避，真实多屏仍缺环境

本轮开始active_acceptance=null，没有漏轮询runner。只读Win32可用监视器数为1、未读像素，不能伪造第二显示器或把同屏重连算实际多屏切换。源码表明当前选择通过options.display_id创建新业务；现有el('display').addEventListener('change',restartConnection)会把Event对象作为unexpected真值，在先前失败后的重连退避中等待，主动切屏因此可能继承8秒/更长延迟。

已将监听显式改为restartConnection(false,'display_changed')，使用现有正常重启路径：取消旧连接任务、隔离代次/输入并等待原cleanupTail后创建新会话；没有更改后台display API或假装同业务切屏。原异常断线退避仍保留，用户已停止时不重启。新增3项真实restartConnection函数及实际监听 wiring回归覆盖主动切屏立即调度、异常退避不回退和停止后无操作。目标ESLint、JS语法与Desk全套212 pass/1 skip通过（display-change-desk-frontend.log），其余SDK代码未变，不重跑无关套件。

当前Desk app SHA256 afb00dba88ad470c99073123938c760748d8d6dcf5baee45410593ab43091b32；原ef0a版本在display-change-baseline/app.js保留。Gateway/DLL仍eeff…/08bb…，未改ABI或Native/Host EXE。夹具快照新增multiDisplay/displayCount，仅复制能力布尔及页面中真实显示器列表数量，不记录显示器名称、标题或图片。

最新资产V2基础真实互通session49417 exit0，runtime-20261129T190051967361Z（display-change-v2-smoke.log），真实AV1/v2出画、刷新、可靠回退及原业务控制通过；页面由真实API得到displayCount1、multiDisplay=false。该scope不触发不同显示器事件，不能算真实多屏验收，也不将此30FPS烟测替代原144FPS/物理输入。需多屏环境后继续验证两个观众、旧输入释放、资源/隐私屏与权限边界。

当前所有runner终态，active_acceptance=null。新监听修复有unit与基础互通证据，真实多屏、原物理遮挡、AV1/高RTT、UDP持久性、参考能力/HEVC/画质与其余矩阵继续保留未完成。未提权、未使用用户凭据或触发UAC、未部署/推送/安装，goal active。

### 最新检查点：Host源参考账本接入，默认AV1健康144目标两次通过

本节为最新状态，覆盖上文历史记录中的“物理遮挡仍待处理/默认AV1约63FPS未过”现状描述，历史失败原样保留。goal仍active，未完成整体目标。

新增Host私有desk/video_reference.rs：每业务Session只在有效SDK参考出现后创建有界弱引用侧表，绑定精确广播Arc和PTS；同内容/同PTS另一对象或另一业务不能借证据，不保留视频载荷。Native/worker VideoPacket参考在protobuf序列化后附到同一广播对象，不增加视频wire字段；公共类型位置调整不改变IPC v3字段。默认SDK无参考时侧表保持未初始化。

media_stream_v2消费此旁路并分别跟踪SDK源必需前驱和既有wire最新必需消息。启动阶段可省略帧仍升级为required，但不会推进SDK源前驱，因此后续合法依赖不会误判；wire仍保守串起这些升级帧，满足原v2最新required链。只有实际decoded-key ACK后，源前驱匹配当前链的SDK可省略帧才用flags0；未知已准入元数据/refresh清资格至新known key，错父链拒绝且不改序号，未拥有的旧图不提交新状态。既有H264 NAL证明保留为SDK证据缺失时的旧路径，简单bool不能授权AV1/HEVC可丢弃。没有客户端参考输入。策略文档docs/host-source-reference-policy.md，现有media-lane-v2格式/flag含义未变。

回归：session19149首次192 pass/9 ignored。补上“Host消息身份→wire账本→同一SDK Window代码”的合成释放测试后，session76714最终193 pass/9 ignored（host-reference-ledger-integration-tests.log），无SDK路径178 pass/0ignored（host-reference-ledger-no-sdk-tests.log）。集成测试用合成picture和模拟fetch序列，调用实际Window的discard/ack实现：required伪造回执不进SDK，合法disposable释放后decoded ACK计数不变，后续真实ACK累计释放required；不是实际编码/网络丢帧证明。另新worker协商测试从最终SDK特征test exe独立执行1pass（host-reference-ledger-worker-negotiation-tests.log）。

独立DLLhost-reference-ledger-desk.dll SHA256 9c927e3f7abe86bb524b1296f91c8ce294b6d41c7baf74dbbf7e0f06b94ba0c1，当前target DLL亦为此构建；旧e26/ee8b/a999/08bb候选保留。源码/日志摘要host-reference-ledger-snapshot/。SDK库/C ABI没有新变更，本轮不重复宣称执行原81项SDK回归。生产编码器显式参考候选仍未启用。

真实默认路径session60122 exit0，runtime-20261129T220046352076Z / host-reference-ledger-stun-loss10.log：eeff Gateway/a1d3 Native/7722 Host/afb00 app/新9c DLL，后台请求144，10%/seed7823实际10001.7ms/179包，丢包中GET200同业务约1.7ms；decoded58→359→365，撤损新增6帧182.9ms，独立媒体/原业务保持、fallback/decode/chunk错误0。安全Host统计admittedRequired369/disposable0/discarded0，确认本轮默认路径未启用候选，不能算实际SDK非参考丢帧验收。

只读复核中心窗口归属已不再报告旧Shell_SystemDialog，未读像素/标题或操作外来窗口；随后按原自有窗口归属门槛重测。session21103 exit0，runtime-20261129T220750547496Z / host-reference-ledger-av1-physical144.log：自有fixture foreground/center ownership均true，仅自有图案采样，STUN/AV1 av01.0.12M.08/独立media，30样本约30383ms，目标144原floor142未改，解码143.07296FPS、源143.99405FPS，测量样本mediaGap/fallback/decode/chunk均0。摘要host-reference-ledger-av1-physical144-summary.json。

再执行旧/新组合对照，同一句柄26982最终exit0，av1-physical-cpu-pair-status.json保留baselineExit1/candidateExit0：旧08bb runtime-20261129T221246642226Z / av1-physical-cpu-baseline08bb.log，中心归属true、源144.010FPS、AV1解码64.03436FPS，唯一门槛错误为decoded FPS不足；CPU日志None/建议1线程。当前9c复测runtime-20261129T221404300304Z / av1-physical-cpu-candidate9c-repeat.log，中心归属true、源144.02521FPS、解码143.17007FPS、无错误，CPU Some(3.5326…)/建议8线程。两轮各30样本约30.4秒、STUN独立media、gap/fallback/decode/chunk均0；av1-physical-cpu-pair-summary.json绑定原报告SHA。和已验证CPU监测机制吻合，但DLL代次还有其他变化，不宣称严格单因素因果或长期稳定。

默认AV1健康链路解码输出门槛现已两次通过；不能混称屏幕实际呈现、物理键鼠、文件并发或弱网144FPS全矩阵通过。旧约63/64失败保留。自有窗口归属本轮已通过，旧遮挡不再是当前等待用户的必需阻塞；后续每次物理测试仍需重新验证归属。下一步可继续原F4/文件重叠0/5%物理验收，同时仍需显式参考编码调度/真实端到端非参考丢帧、跨进程worker、平台/多屏/HEVC/等画质及高RTT吞吐等原任务。所有runner终态，active_acceptance=null；未提权/UAC/使用用户凭据/部署/推送或修改安装目录服务。

### 最新交接：2026-11-30 用户要求停止，任务暂停

本节覆盖上文仍为 active 或建议立即继续的描述。所有已知 runner 均已终态，无在途验收；active_acceptance=null。保留全部未提交改动及失败证据，不再开发、测试、推送、部署或修改安装服务。用户要求后续不要弹 UAC；本轮未提权、未使用凭据，不将凭据写入文档或日志。只有用户明确恢复后才继续。

#### 输入单独验收通过交付正确性，延迟长尾仍存在

session97507 exit0，runtime-20261129T222313564896Z；日志及摘要为 desk/artifacts/host-reference-ledger-input-0-5-50.log 和同名 -summary.json。使用 9c927 DLL、eeff Gateway、a1d3 Native、7722 Host、afb00 app。输入前健康解码142.93548 FPS，源143.99846，原门槛142未改。0%与5%各50次F4，实际可信 viewer→Native 桌面→自有源事件及匹配解码标记均通过；源100次事件、100次keyup、0repeat。独立媒体保持，无fallback/mediaGap/decode/chunk错误。

0%应用耗时 median/P95/max=7/11/14ms，首次匹配解码canvas提交=51.4/55.5/60.1ms；5%实丢909/17789=5.1099%，应用=4/168/342ms，解码提交=91.1/596.7/678.2ms，后续观察=92.95/601.9/683.1ms。此项仅证明交付正确性，夹具没有低延迟体验门槛，不代表实际屏幕呈现或长尾已解决。

#### 输入与双向64MiB文件并发两次失败，未验收

原门槛保留：INPUT_PROBE/INPUT_FILES、AV1目标144、v2 dependency2/STUN、双向各64MiB、UDP每方向1MiB/s与512KiB队列；每输入阶段50样本且至少10个完整样本与双向文件pending重叠。FPS测量在文件负载之前。

首次session27311 exit1，runtime-20261129T222918534744Z；host-reference-ledger-input-files-0-5-50.log、host-reference-ledger-input-files-failure-summary.json。健康解码143.20761/源144.00255。0%完成50且全部双向重叠，5%仅完成3，样本3停在decoded-marker；失败 input timing lost dedicated media lane。业务保留，媒体fallback1，可靠视频继续，最终报告STUN；mediaEpoch/resets均6，decode/chunk0。0%负载下应用median/P95/max=137.5/455/601ms，解码提交=308.2/640/791.6ms。文件 continuity-and-budget 失败，原因为 file concurrency replaced business or media flow；种子上传70120.3ms、并行上传90960.6ms、下载99780.4ms；244次控制查询成功、最大2607.8ms。并行上传完成且种子下载逐字节校验通过，但并行上传完整回读尚未执行，不能声称全部文件完整性通过。随机UDP丢包444（上212/下232），queueDropped/forced0；独立检查scratch目录剩余文件及字节均0。

诊断复测session3230 exit1，runtime-20261129T224842370068Z，host-reference-ledger-input-files-diagnostic.log，仍使用9c927，开启既有MEDIA_V2_DIAGNOSTICS与SCTP_RECOVERY_DIAGNOSTICS。健康解码143.33820/源144.00255；0%50完成，5%仅1完成，样本1未完成，同样失败。逻辑传输始终STUN、mediaAvailable=true、attempts仅stun/connected，并非整个RTC载体退休。媒体关闭code1011/wasClean=true/reason=desktop stream control failed，at143186.2ms、UTC1795992698553。Host summary：admittedRequired13543、disposable0、decodedAcks13439、discarded0、lastRejection=ack-ledger、retiredAcks9。已定位为Host拒绝video_received PTS账本归属，根因尚未证明；重复ACK、乱序累计排空、退休证明被淘汰等仍需区分。文件同样未过连续性；清理请求2、失败0，但此轮scratch未独立清点。

#### 最新诊断代码与二进制：仅构建/单测通过，未运行验收

desk/src/http/media_discard_v2.rs新增highest_decoded_pts、retired_evictions、cumulative_drained_extra及纯诊断ack_relation/ack_counters；退休证明容量仍64。media_stream_v2.rs在既有ACK错误记录last_ack_relation，opt-in summary增加关系、关闭时pending/retired数量、淘汰及累计排空计数。不改变ACK接受条件、超时、证明容量、路由或QoS。

session58150 exit0，插件193 pass/9 ignored；日志input-file-ack-diagnostics-plugin-tests.log及input-file-ack-diagnostics-plugin-build.log。当前desk/target/x86_64-pc-windows-msvc/release/yoodesk_desk.dll SHA256为9dc2458a6d9c6416063f658d5bb6cb16c8597a40c8d25c8a4983873930f98cca，尚未复制为独立命名候选，也未运行验收。已实测命名候选desk/artifacts/media-p3/host-reference-ledger-desk.dll仍为9c927e3f7abe86bb524b1296f91c8ce294b6d41c7baf74dbbf7e0f06b94ba0c1，勿混淆。

Gateway夹具未提交修改：input_probe.mjs增加脱敏逻辑传输起止及分阶段快照；media_fps.mjs增加有界关闭信息、结束传输快照，以及最新尚未运行的成功video_received发送计数观察（每socket消息/重复/倒序/最大回退，内部512个PTS有界集合，最多16socket摘要，不输出实际PTS、不改变send行为）；shared_io_probe.mjs始终返回数值清理结果。语法检查通过。video-network-testing.md将每阶段样本10纠正为50并补充64MiB/min10重叠要求，验收门槛未降低。

恢复后优先用新诊断同时区分客户端ACK顺序与Host拒绝关系，再作行为修复。decoded_v2目前先消费一次retired精确匹配，否则要求pending精确匹配；SDK true会排空至该项的整个前缀，SDK false仅移除该项。浏览器decoder output即使submitted.get(pts)为undefined仍会draw/count/ACK，值得核实但尚未证明为根因。不能通过忽略未知ACK、盲目放大证明容量、降低门槛或启用未验收编码候选绕过失败。显式参考生产调度仍关闭，实际端到端AV1可丢弃流量未验收；其余跨进程worker、平台、多屏、HEVC、等画质、高RTT吞吐及完整资源矩阵仍保留。整体目标未完成。

### 恢复验收：客户端无重复/倒序，Host退休记录淘汰需要精确核实

将9dc245诊断DLL独立保存为artifacts/media-p3/input-file-ack-diagnostics-desk.dll，使用eeff Gateway/a1d3 Native/7722 Host/afb00 app重跑原144FPS、双向64MiB、0/5%各50输入验收。session12605 exit1，runtime-20261129T231544529869Z；日志artifacts/input-file-ack-diagnostics-acceptance.log。健康解码142.78684、源143.98202 FPS，原floor142通过；并发仍因独立媒体丢失失败，原业务保持STUN，媒体fallback1，decode/chunk0。文件主下载逐字节校验通过，但连续性失败且并行上传回读未执行，不能宣称完整文件验收通过。cleanup请求2/失败0，未独立清点scratch。

浏览器12539条成功发送ACK，重复0、倒序0。Host admittedRequired12559、decodedAcks12415、retiredAcks30；拒绝ack-ledger/unmapped，pending18、retired64、evictions32、cumulativeDrainedExtra0。支持调查退休证明淘汰，尚未证明失败PTS确实被淘汰。新增最多64条evicted_retired_pts仅作精确诊断，不参与decoded_v2接受、SDK调用或QoS；新回归验证精确匹配/容量淘汰/不授予ACK信用，插件194 pass/9 ignored。后续构建和实测结果另记，不扩大既有64条接受证明容量或放宽门槛。

#### 精确复测确认：真实迟到ACK命中已淘汰的退休记录

session89832测试/构建exit0，194 pass/9 ignored。独立候选artifacts/media-p3/input-file-ack-evicted-desk.dll SHA256 0faffb4a992a0c4622d0dc6b29a9c7c3df135b6acfa3eb661b636b442353cd47；不覆盖旧命名候选。session49665真实验收exit1，runtime-20261129T232203980277Z，日志artifacts/input-file-ack-evicted-acceptance.log，脱敏摘要artifacts/input-file-ack-evicted-summary.json绑定源码及DLL摘要。

健康解码142.82769、源144.02197 FPS，通过原floor142。0%输入50完成、5%完成3后失败；浏览器13272条ACK重复0/倒序0。Host admittedRequired13292、decodedAcks13087、retiredAcks97，明确ack-ledger/evicted-retired：失败PTS精确属于被淘汰的退休记录；pending18、retired64、evictions26、cumulativeDrainedExtra0。已证明本轮断流由真实已登记的迟到ACK在退休证明淘汰后被拒绝触发，不是本轮重复ACK、倒序或累计排空。不能据此排除其他场景问题。

业务及RTC载体保持STUN，独立媒体fallback1、decode/chunk0；文件连续性失败，主下载验证通过、并行上传完成但回读未执行，cleanup2/失败0，未独立清点scratch。所有本轮runner终态。尚未实施行为修复或通过并发验收；下一步应处理刷新与旧代ACK结束的有序栅栏及有界账本生命周期，保留精确归属/重放拒绝，不能靠忽略未知ACK或盲目增大容量绕过。原P1–P6完整目标仍active，未部署、推送或改安装服务。

### 重置栅栏候选：显式协商、旧代确认后清理，真实基础互通通过

先定义protocol/desk-media-reset-fence-v1.md及正反向量，同步七仓；六SDK同步接收器最低epoch栅栏、可靠流确认和能力声明。仅新SDK声明WebSocket.mediaResetFence=1且新app显式提供raccess.media-reset-fence.v1时启用，所选协议仍media-ws.v2；旧app/SDK不提供，旧Host忽略可选offer。Connector保持原样透明转发，不解析Desk控制/codec。历史v1 schema和media2二进制布局不改。

Host在刷新或接入未经确认的下一关键起点前发送唯一video_reset_fence，停止新视频准入但继续消费广播及控制；客户端提升接收epoch下限（晚到旧关键帧也不能恢复交付）、同步失效旧Decoder后才同可靠流发送精确video_reset_fence_ack。前序真实ACK仍按原归属处理；只有匹配确认+SDK刷新成功后清pending/retired，不产生decoded/QoS信用。错版本/错号/重放/未知ACK仍拒绝，五秒栅栏超时关闭媒体；外围session.closed优先选择仍即时处理撤权/到期。退休证明接受容量仍64，没有扩大或忽略未知ACK。

SDK插件最终197 pass/9 ignored（reset-fence-plugin-final2-tests.log）、无SDK182 pass/0 ignored（reset-fence-no-sdk-tests.log）；覆盖5轮各64帧刷新、无证明淘汰、旧ACK不触达新SDK、错误确认/重放/超时及SDK失败不提交。六浏览器完整结果：Desk231 pass/1 skip、Gateway201/1、WebService288/1、RDP/VNC/SSH各100/0，总1020 pass/3既有skip。聚焦43项含真实websocket-driver有序回环、同步Decoder失效、旧关键帧阻断、队列满/未同意/未协商/重放失败。同步时误覆盖的Gateway专有shim卸载保护被其回归捕获，已恢复，最终回归通过；旧失败日志保留。Gateway viewerui/viewerlaunch测试及同范围vet、CGO0本地构建通过；不是完整Go或平台发布矩阵。旧文档引用scripts/check_docs.py及docs/agent在当前Desk不存在，未声称执行。

独立候选DLL artifacts/media-p3/reset-fence-desk.dll SHA256 dcb86a943aead4fdeda70a89cece4c2f1dc1ea6a8c84abe4e932f4eb5e9f2df7，Gateway artifacts/media-p3/reset-fence-gateway.exe嵌入新适配器；Native仍a1d3、Host仍7722。session38778原物理144FPS/双向64MiB/0与5%各50输入验收exit1，runtime-20261129T233906658152Z：连接前中心归属Shell_SystemDialog/rgb=null，未读取像素或操作外来窗口，无FPS或输入结果；已异步询问用户处理。不能跳过/替代此门槛。

session94414 exit0，runtime-20261129T234035313082Z，reset-fence-v2-smoke.log：真实STUN/AV1/v2基础互通、三次refresh及合并burst、非法receipt后的可靠回退/原业务控制通过；Host completedResetFences4、decodedAcks47、evictions0、lastRejection=null。这证明当前Native透明转发能承载该扩展，不是物理输入、FPS或完整并发通过。目前另运行独立64MiB/5%文件协议scope，结果另记；原完整计划仍active，未部署/推送。

#### 64MiB/5%文件协议scope、三类兼容与协议撤权完成

session32940 exit0，runtime-20261129T234235361697Z，日志reset-fence-files64-loss5.log，脱敏摘要artifacts/reset-fence-files64-loss5-summary.json。双向各64MiB，全文件阶段真实5% UDP/seed17，每方向1MiB/s、队列512KiB，沿用原480秒独立大文件期限；非激活20Hz协议动画、Host请求144，不读取桌面像素或发送物理键鼠，不能当144FPS或输入并发证明。

主下载及并行上传完整回读各67108864字节、byteExact=true；原业务/独立媒体与预算均保持，327次控制全成功、max3730.1ms，控制长尾仍存在。并行阶段174062.2ms（种子上传另79656.6ms，完整并行上传173962.8ms、下载145831.5ms）；报告计时不能混为整轮时长。真实随机丢包上12693/下11930，队列/强制丢包0。2048上传回执由原夹具检查，cleanup2/失败0，另独立递归清点自有shared-io目录0文件/0字节。后续非法receipt导致的回退为原负向步骤，文件阶段mediaPreserved=true。

Host admittedRequired7277、decodedAcks6754、retiredAcks513、completedResetFences35、退休证明淘汰0，pending/retired关闭均0、lastAckRelation/lastRejection=null。与旧失败精确归因结合，证明本候选在本文件协议负载下通过反复刷新和旧窗口ACK生命周期；仍未复现原物理输入+144FPS负载，不扩大为完整问题最终验收或长期稳定证明。源码/合同/六SDK/相关测试68份及SHA256在artifacts/reset-fence-validation-snapshot/。

session1905顺序两项均exit0：新SDK/新app配旧0faf Host（runtime-20261129T235032100283Z）、旧eeff Gateway内SDK/新app配新dcb Host（runtime-20261129T235109274777Z）。session81644 exit0：新SDK/Host配真实归档afb00旧app（runtime-20261129T235215171977Z，显式--desk-assets指向旧运行的纯代码assets/desk，不复制授权材料）。三项均固定STUN/30FPS请求的协议互通/刷新/回退/业务scope，非FPS测量。新Host后两项completedResetFences均0；旧app仍有1条退休ACK按旧路径接受。摘要artifacts/reset-fence-compatibility-summary.json绑定实际构建摘要，不靠模拟旧端或推断版本。

session30617 exit0，runtime-20261129T235321232986Z，reset-fence-protocol-revocation.log及同名前缀-summary.json：新组合协议关闭到视频关闭153.25ms，在途上传409、后续文件403、暂存清理、设置恢复、新邀请可出画且旧视频仍关闭；新Host已完成4次栅栏。该项验证通常路径撤权，不声称专门覆盖“确认被挂起时撤权”；如补该矩阵，应显式记录挂起确认且保留原4500ms关闭门槛，不能等五秒栅栏超时冒充即时撤权。

本轮所有runner均终态，未部署/推送/更改安装目录或服务。用户处理Shell_SystemDialog的异步问题仍未收到回复。恢复物理验收时必须重新检查自有前台/像素归属，使用dcb DLL+reset-fence Gateway，重跑原144FPS、0/5%各50真实输入、双向64MiB及每阶段至少10完整重叠样本，不能改小样本/文件/门槛。随后继续长尾、挂起栅栏撤权、真实worker/平台、多屏、HEVC/等画质、生产参考调度与原完整资源/弱网矩阵；总体目标active，尚未完成。

### 确认挂起时四类即时撤权：新增夹具与真实矩阵通过

本轮只修改Gateway验收夹具及文档，不修改产品逻辑、DLL或Gateway EXE。增加显式YOODESK_MEDIA_SMOKE_PENDING_FENCE_REVOKE=1模式，仅v2 STUN即时撤权可用，拒绝expiry/可靠回退组合。夹具在真实上传已进展且pending之后，请求refresh并拦下当前已协商媒体流实际生成的一条栅栏确认（不保存/重放其载荷，其他ACK/控制/文件保持原发送）；撤权前必须确认流仍打开、上传仍pending、确认挂起不足500ms。另记录浏览器关闭事件，要求挂起到关闭和原撤权到关闭均<4500ms，不能把5000ms栅栏超时误计为即时撤权。原上传拒绝、文件拒绝、清理、新旧登录及独立观众门槛保留。

node --test scripts/desk_acceptance/pending_reset_fence.test.mjs两项通过；四个非法模式组合在provision前返回2，结果pending-fence-revocation-negative-modes.json。start.py编译和两个JS语法检查通过。代码/测试摘要在artifacts/pending-fence-revocation-validation-snapshot/，正向结果及实际组件/脚本摘要在artifacts/pending-fence-revocation-summary.json；不将旧产品单测重复计为本轮新执行。

session35063 exit0：protocol，runtime-20261129T235756327941Z，挂起到关闭17ms，撤权到Node观察关闭200.31ms。session56500三项顺序均exit0：remote/runtime-20261129T235925350531Z为11/128.07ms；logout/runtime-20261130T000017305925Z为11/17.99ms；password/runtime-20261130T000119729213Z为11/145.56ms。各项动作前挂起年龄仅2–4ms；上传409、文件403、暂存清理，新邀请有效且旧授权/旧视频仍拒绝。logout独立观众继续，password旧密码401/新密码200。四轮各自revocation-io另独立递归清点0文件/0字节。日志前缀pending-fence-{protocol,remote,logout,password}-revocation。

当前另以未挂起确认的原独立expiry模式运行限速TURN到期验收（session61499，日志reset-fence-turn-expiry.log），不把四类即时撤权扩展为到期证明。原物理输入/FPS遮挡及完整计划仍保留，整体目标active；未部署、推送或修改安装服务。

#### 新组合限速TURN到期通过，物理入口再次确认仍被遮挡

session61499 exit0，runtime-20261130T000249519530Z，reset-fence-turn-expiry.log及-summary.json：原独立expiry模式，真实TURN、每方向签名预算1MiB/s、30FPS请求/非激活协议动画。未挂起确认、未改时钟/租期，租期后18ms视频关闭、14ms在途上传409，后续文件403、暂存清理；旧视频仍关闭。自有revocation-io另独立清点0文件/0字节。该结果不代表“恰有挂起栅栏时到期”或弱网/FPS通过。

上述全部验收进程终态后，session66934按原144FPS/STUN、INPUT_PROBE/INPUT_FILES、双向64MiB、每方向1MiB/s/512KiB队列和0/5%各50样本再次重跑入口，exit1，runtime-20261130T000427289128Z；reset-fence-input-files-recheck.log及-summary.json保留。连接前归属检查仍显示自有前台/可见/topmost均真，但中心ownerClass=Shell_SystemDialog、ownedByFixture=false、rgb=null。没有读取外来像素、发送F4、连接媒体或产生FPS/输入/文件性能结果；未自动关闭/更改外来窗口，未降低门槛。

本轮所有runner均终态，dcb DLL及reset-fence Gateway EXE未改；只增加验收夹具、测试和文档，无新产品构建/部署/推送。用户处理遮挡的既有异步问题仍未收到回复。整体目标active；下一步仍须解除真实物理遮挡后跑原输入并发门槛，并继续挂起栅栏时租期到期、长尾/持续UDP稳定性和原完整P1–P6矩阵。四类即时撤权与通常到期各自的证据不得相互替代。

### 确认挂起跨租期到期通过；新组合120秒/10%仍因ack-stalled退WSS

仅扩展验收夹具，未改产品或二进制。pending-fence模式新增expiry支持（STUN或TURN；即时撤权仍限STUN，先恢复可靠流组合仍拒绝）。在真实到期前约2000ms请求刷新并拦下实际确认，不修改时钟/租期。纯校验器pendingFenceExpiryEvidence要求实际挂起距到期1500–2500ms、浏览器关闭事件在到期后0–999ms，原4500ms关闭、真实上传在途/拒绝/清理仍保留。否则5000ms栅栏超时可能落在旧4500ms到期容差里，不能算通过。测试专门用“挂起后5000ms关闭、到期后3000ms”夹具确认拒绝该假阳性，并拒绝提前关闭、无效时钟和错误挂起窗口。

pending-fence-expiry-fixture-tests.log为3 pass；pending-fence-expiry-negative-modes.json为5个非法组合provision前返回2。start.py编译及JS语法检查通过，代码/测试及摘要在artifacts/pending-fence-expiry-validation-snapshot/。这是验收逻辑的增量，没有重跑或重计197项等旧产品回归。

session41508 exit0，runtime-20261130T000818136833Z，pending-fence-turn-expiry.log及-summary.json：真实限速TURN/1MiB/s，确认在真实到期前1977ms被挂起，当时媒体仍打开/64MiB上传pending、挂起年龄6ms；挂起到关闭1990ms，浏览器关闭事件在到期后13ms（Node观察22ms），在途上传在到期后86ms以409拒绝，后续文件403、暂存清理、旧视频仍关闭。自有revocation-io另独立清点0文件/0字节。明确早于5000ms栅栏超时；不把TURN证据扩展为STUN挂起到期、恢复后权限或物理/FPS证明。

随后session87019 exit0，runtime-20261130T001002419453Z，reset-fence-resume-loss10-120s.log及-summary.json：原resume loss夹具，配置120000ms/10%/seed7823，实际120071.1ms，Host请求30FPS/原20Hz非激活动画，不测可见FPS或物理输入。124次同业务控制查询全200，median1.4ms/max2090.8ms，采样解码计数增加3137、decode/chunk0；但在[41593.3,44687.5]ms采样窗口因ack-stalled退WSS，STUN/WSS样本37/87，fallback1。最长未见解码计数增加的采样跨度3094.1ms，不能当精确逐帧停顿或低延迟体验通过。实际丢弃1069个UDP数据报；退WSS后UDP不再承载主体业务，不能说UDP持续稳定120秒。撤损后新增6帧约244.3ms发生在WSS，不是恢复UDP证明。Host旧媒体流completedResetFences9、retiredAcks38、淘汰0、lastRejection=null，关闭pending18是该流终止状态；这次没有重现ACK账本误拒绝，但可靠载体失速和长尾仍未解决。摘要绑定原观察/汇总器及实际组件/脚本SHA256。

该网络验收完全结束后session50907再次原参数重跑物理入口，exit1，runtime-20261130T001333305054Z；reset-fence-input-files-second-recheck.log及-summary.json。仍在连接前被Shell_SystemDialog中心归属拦下，rgb=null、FPS为null，没有F4/文件负载或性能结果。没有关闭外来窗口/绕过归属检查，原144FPS、0/5%各50真实输入及双向64MiB/min10重叠仍待用户处理遮挡后验证。

本轮所有runner终态，dcb DLL和reset-fence Gateway未改，无部署/推送或安装服务变更。整体目标active；后续需继续可靠载体ack-stalled/长尾及原物理并发门槛，并保留真实worker/平台、多屏、HEVC/等画质、生产参考调度和完整资源/弱网矩阵。不能仅因协议/权限及业务恢复子集通过就结束整个目标，也不能靠放宽RTO/ACK/输入期限绕过未通过项。

### 1KiB媒体发送片对照未显示收益，已精确撤回源码和工作区Native

复核前轮流式计数：浏览器关闭时仍有1323字节未确认、ACK约3091ms未前进；唯一精确最终位置匹配的Native代次已收到并写出ACK至201597，写等待0。SCTP尾部有200/400/800ms退避、pending约123–166、SACK停滞证据。日志不带association/消息身份，不能据时间相关证明某个丢包序列或RTO实现缺陷。安全计数分析见artifacts/media-fragment-prior-stall-analysis.json及analyze_media_fragment_run.py。

尝试仅将Native媒体发送片上限由4096降至1024；线上profile上限4096、YDM2布局、可靠性、同SID预算、直连豁免、FIFO及全部超时不改。数据契约已允许1..4096。1KiB加40字节媒体头能容纳于当前默认SCTP 1160字节有效载荷，意在减少消息内二次分片；不声称解决全部队列阻塞。独立候选connector-media-fragment-1k.exe SHA256 d01a36a08118bf1fa0f82f57bd9392892a2a8b099bf3654db9b8722c79cba465，代码及摘要保存在media-fragment-1k-candidate-snapshot，试验前源码在media-fragment-1k-before。

Native传输库96 pass；完整命令因HTTP binary中4项既有Windows凭据PlatformFailure(Error(8))返回101（该binary另19 pass），不得算全套通过。候选release构建和all-targets严格Clippy均exit0；没有改系统凭据设置。日志media-fragment-1k-native-{tests,build,clippy}.log。Gateway验收清单新增分片诊断开关记录，py_compile通过。

session57060两项顺序均exit0，同一Gateway/Host/dcb DLL/app/SDK、30FPS请求/20Hz协议动画、resume/120秒/10%/seed7823、1MiB/s原签名中继预算，SCTP/分片诊断开关相同。该场景是随机丢包对照，并非收紧限速；原STUN直连豁免不改。除Native外所有组件和夹具摘要一致。

原a1d3：runtime-20261130T002309610454Z，实际120768.9ms，114样本全STUN，未回退，控制max1650ms；最长未见解码计数增加的采样跨度3946.6ms。1KiB候选：runtime-20261130T002550306149Z，实际120086.7ms，在[59451.7,63796.0]ms窗口ack-stalled退WSS，STUN/WSS样本52/68，控制max3336.7ms。候选实际sendFragmentMax1024、atLeast2048片数0，双方协议fragmentMax均4096；因此改动实际生效，但本轮没有支持采用的收益。候选整体控制中位数低包含较多WSS样本，不能冒充STUN延迟改善；采样计数也不代表逐帧停顿测量。日志/摘要media-fragment-{baseline,1k}-loss10-120s.*，合并对照media-fragment-1k-comparison.json。

已将connector/src/media_bridge.rs按试验前快照逐字节恢复，并验证SHA256相等，保留用户原有未提交改动；connector/target/x86_64-pc-windows-msvc/release/connector-http.exe亦恢复为原a1d3。独立d01候选和全部证据保留，未部署/推送。后续正式验收优先显式使用artifacts/media-p3/connector-ack-counters-20261129.exe以免混淆；不要把候选构建当默认接受。dcb Desk DLL和reset-fence Gateway保持原样。所有runner终态，整体目标仍active，原物理/144FPS/输入文件重叠、可靠载体失速/长尾及完整P1–P6矩阵未完成。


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
### Host stream exit diagnostics and physical recheck (2026-11-30, in progress)

Independent follow-up after user-readiness question: reviewed current tree (no CodeGraph), full P1–P6 and worker contract. Windows actual service worker authenticates SYSTEM; no service/elevation/auth bypass attempted, actual worker/platform gate remains unverified. Ran current Host diagnostic no-default-features --lib release/locked/offline suite:187passed/0failed/0ignored. Initial PowerShell wrapper returned1 despite all-pass footer; direct subprocess confirmation with explicit cargo.exe returned0. First confirmation launcher failed executable lookup before Cargo ran, corrected without source changes. Evidence artifacts/host-stream-exit-no-sdk-{tests.log,confirmed-tests.log,test-status.json}. Target DLL and archived host-stream-exit-desk.dll both SHA29489b218fb47e949a40c3ca5e6d35b201e2114f568511c85a3ec6359e9bc06a, unchanged by tests. Updated document top summaries to current evidence, retaining historical records. Physical readiness still pending; no new desktop capture/input attempted. Goal active/incomplete.

Final checkpoint this turn: physical lifecycle session40884/runtime030526407256Z ended exit1 before connection. Exact ownership gate again reports Windows.UI.Core.CoreWindow at center, foregroundfalse/ownedByFixturefalse/RGBnull. No input/files/FPS started. New own lifecycle diagnostics show source page/browser still open/connected at failure; close/disconnect events occur only in cleanup, so this is occlusion rather than an established source crash. Asked user asynchronously to handle system interface again and reply when desktop can remain available. Do not bypass external window or infer this is the cause of prior failures. All runner handles terminal. Physical continuation depends on readiness; independent source/evidence work remains authorized. Full goal active, not complete.

Newest checkpoint: session24610/runtime030119438770Z exit1 at startup-settling (decoded2), while own pressure animation recorded800ticks/800paints/visibletrue/minimizedfalse. Keeping display awake did not resolve missing media progress. Added bounded same-own-window SC_MONITORPOWER wake on pressure OnShown (same operation as existing physical fixture, no activation/lock/power-plan change). Short policy1 smoke97531/runtime030247127789Z then failed coalesced-refresh-burst (decoded6), despite continued animation. Both failures and full progress saved in host-stream-exit-motion-health-files64-loss5-summary.json and host-stream-exit-motion-wake-smoke-summary.json. Neither proves a transport root cause or acceptance. Pressure script's click-through style makes WindowFromPoint center ownership ambiguous: standalone15s probe recorded false; removed that ambiguous metric and retained evidence. No external pixels sampled.

Current physical lifecycle diagnostic session40884 is running (host-stream-exit-physical-lifecycle-input-files.log), original144FPS/142floor/0-5%50inputs/64MiB/min10overlap unchanged, policy0. It uses the newly bounded own-browser close/crash/disconnect metadata to diagnose prior source-page closure. No concurrent pressure runner. All prior runner handles terminal. Next inspect this run before further repeats.

Latest: full-file session42593/runtime025403137693Z ended exit1 at continuity-and-budget, not media closure. Concurrency162364.2ms observed only13frames/16539media bytes, below unchanged evidence gates; primary download verified/upload completed, but no complete parallel-upload readback acceptance.317 controls/max2928.4ms, original business/media retained/no fallback/decode/chunk error. Host receive/receive exit elapsed244737ms was cleanup after assertion, not root cause. Random drops17563/queue drops0; cleanup2/0/scratch0. Summary artifacts/host-stream-exit-files64-loss5-summary.json.

Fixture follow-up: temporary SetThreadExecutionState had applied only to physical FPS. Extended same temporary request to explicit pressure-motion smoke; finally restores, no saved plan/lock/auth changes. motion.ps1 records at most128 progress rows every100 existing50ms ticks (numeric frame/paints/time, visible/minimized booleans), only to runner-owned runtime/motion-progress.jsonl via explicit child env path. First8s console helper timed out (child terminated);15s console helper found0rows and failed assertion. Hidden-process Console output proved unsuitable. Corrected15s explicit-file health probe passed: frames100/200,paints100/200,visibletrue/minimizedfalse. Short fixture diagnostics are not product acceptance. Python compile passed. Display sleep remains a hypothesis.

Same original policy1/64MiB/5%seed17/per-direction1MiB/s/512KiB paired diagnostic with awake+motion-health started session24610, log host-stream-exit-motion-health-files64-loss5.log; live. Components and gates unchanged. Next compare animation progress/media progress and inspect exact exit; physical lifecycle/FPS recheck still required.

Added bounded, opt-in Host `media_v2_exit` diagnostics: typed normal termination and phase, future-drop/panic distinction, unchanged 10-second WebSocket write deadline with deadline/transport classification, and fixed admission rejection categories. No raw error bodies, identities or payloads logged. Preimages: artifacts/host-stream-exit-before. Production plugin suite 204 passed/10 ignored; release build succeeded. The subsequent test-only lifecycle enhancement verifies actual async cancellation, completed exit and panic unwind (1 passed/213 filtered); production DLL was not rebuilt after that test-only change.

Explicit diagnostic DLL artifacts/media-p3/host-stream-exit-desk.dll SHA256 29489b218fb47e949a40c3ca5e6d35b201e2114f568511c85a3ec6359e9bc06a, paired with diagnostic lab Native153124b4, Host6e073 and reset-fence Gateway. No transport repair or acceptance inferred from instrumentation.

Smoke attempts runtime-20261130T023809155723Z and runtime-20261130T024019854426Z both failed startup-settling under the original deadline: one decoded AV1 picture, media present, no admission/ACK/discard rejection. Exit receive/receive occurred during fixture teardown, not an established unexpected-close root cause. Normal motion Add-Type warning is not proof of failure cause. Both failures retained.

Physical attempt runtime-20261130T024200511965Z failed before connection: fixture center owned by Windows.UI.Core.CoreWindow, fixture foreground false, sampled RGB null. No FPS, input or file result. User subsequently confirmed the system interface was handled. Authorized recheck runtime-20261130T024557441716Z/session61544 ended exit1. Ownership passed (foreground/topmost/ownedByFixture true). Source144.006FPS, decoded141.91255FPS below unchanged142 floor: FPS gate NOT passed. During original per-direction1MiB/s/512KiB queue, 0% and5% loss phases each completed50 real F4 samples, all50 in each phase fully overlapped both file transfers (minimum10). Actual5% phase loss4.9646%; both directions recorded random drops. Both64MiB complete readbacks byte-exact; original business/media preserved, no fallback/decode/chunk errors. File subprobe passed,223 controls/max2089.9ms, concurrent122243.1ms, observed86242922bytes below128552279 bound. Cleanup2/0 and scratch0. Input draw median/p95/max: 0%320.5/729.6/795.9ms,5%650.15/1676.1/2695.4ms; correctness only, no experience acceptance.

Overall physical run FAILED later at pixelChecks (empty), page.evaluate target page/context/browser closed. Failure viewer snapshot remained mediaLane true, fallback0/errors0, decoded16996. Host exit receive/receive at Unix1796007095654 followed the fixture failure; no proof of original media-channel closure root cause. Which fixture page/browser closed remains unproven. Do not round141.91255 to142 or count this as complete physical acceptance. Sanitized full report/component manifest/exit row: artifacts/host-stream-exit-physical-input-files-recheck-summary.json. Source/test/build/preimage evidence: artifacts/host-stream-exit-snapshot/manifest.json.

After desktop readiness, policy0/v2/AV1/STUN30FPS diagnostic smoke session33836/runtime025243939618Z exit0 PASSED. New29489 DLL produced end=discard/phase=discard at intentional forged receipt, validating actual Host termination logging; no unexpected-closure repair inferred. Summary artifacts/host-stream-exit-ready-smoke-summary.json. Then original policy1/64MiB/5%seed17/per-direction1MiB/s/512KiB file diagnostic started session42593/runtime025403137693Z; still live. Explicit components unchanged. Do not run physical acceptance concurrently.

Fixture-only media_fps.mjs now logs at most64 fixed own source/viewer page close/crash and browser disconnect events with numeric time, role and test stage; catch records own closed/connected booleans before cleanup. No external window access. node --check passed. This instrumentation was added after physical024557 and cannot retrospectively establish its closed-page cause; next physical run must bind its new runner hash.

Full P1–P6 remains active/incomplete. No deployment, push, installed-service changes or E:/YooDesk writes.
