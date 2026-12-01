# Desk 弱网开发与验收交接（2026-12-01）

## 当前桌面解锁后的复验（2026-12-01）

用户随后授权提交并推送，并要求新协议默认开启。源码已改为Desk默认carrier-lanes.v1及dependency2-expiry2000、Host默认媒体V2；Native按首份显式tagged offer分派新驱动，历史offer保留旧驱动，无需lab开关。直连/TURN/WSS沿既有权限选路，保留carrier_lanes=0。共享参考编码策略仍为独立配置，不将协议默认和编码实验混同。详见七仓同步 `protocol/desk-transport-defaults.md`。上述固定EXE未因此替换，源码默认变更不转记旧二进制验收。

用户最新收窄要求：只要能远程使用，不需要这么高的FPS；停止以144/142 FPS及完整原P1–P6作为本次交付要求，不继续高帧率调优。此前原计划中未完成的项目仍保留事实状态，不宣称已实现。当前固定组合已通过以下真实恢复、600秒10%和64MiB/5%检查，可作为本机测试环境远程可用证据，不表示已部署。

物理InputFiles最终通过：`gateway/scripts/desk_acceptance/runtime-20261201T115646414292Z/media-fps.json`，源144.020/解码143.947FPS，0%与5%各50次输入全部与两项传输重叠，文件完整回读。后续Rate5Mbps整轮未通过健康基线142门槛（解码136.280/源143.753），`runtime-20261201T120505000962Z/media-fps.json`保留；限速实际4.933Mbps、限速期90.185解码FPS、撤限恢复5.030秒属于分项观测，不冒充整轮通过。用户随后明确无需高FPS，停止该优化方向。EXE名称、路径未变，未部署/推送。

固定 e8a43b5d Gateway + c1357ac9 Native + 6e073bd0 Host + 5edfefca DLL，名称及路径未变。Edge 入口→Edge 目标真实 TURN 两轮恢复通过：4780.918/4695.803ms，控制最大12.7/24.3ms，Native关闭22.126/31.248ms，窗口全程归属通过。证据 `gateway/scripts/desk_acceptance/runtime-20261201T113437038034Z/smoke-runs/`（相对工作区）。

同组合 Edge/Edge 原600秒10%长测通过本项门槛：实际600392.506ms，118控制全部成功/max642.4ms，媒体全程保持且无回退/解码错误，撤损恢复189.354ms，Native关闭84.223ms，606次窗口归属全通过。但一次stalled，采样中最大解码输出间隔2065.3ms，不能宣称完全流畅。证据 `gateway/scripts/desk_acceptance/runtime-20261201T113655135439Z/media-smoke.json`；资源汇总 `artifacts/current-edge-loss600-resources-20261201-summary.json` 确认末次进程0，不替代逐会话泄漏证明。

同组合 Edge/Edge 双向64MiB/全程5%文件通过：458793.1ms内两份完整回读，2316控制/max804.5ms，媒体保持/无解码错误，Native关闭148.550ms，464次窗口归属全通过。证据 `gateway/scripts/desk_acceptance/runtime-20261201T114818426419Z/media-smoke.json`；资源汇总 `artifacts/current-edge-files64-resources-20261201-summary.json`。当前物理InputFiles复验已启动，launcher `artifacts/fixed-recovery-20261201T1156462982533Z.log`，结果待定；临时唤醒helper仅本桌面批次使用。完整七类/P1–P6仍未完成，目标active，未部署/推送。
## 当前：Fast Recovery 的 HTNA 修正候选
P4受控关键帧参考候选已完成并撤回：LAST最近required＋GOLDEN key祖先槽，小尺寸600帧省略198帧后保留Y/U/V精确一致；1440p原六参数点40帧成本对照仍objectiveMatches=0，共享q2/16线程21347586字节、PSNR37.402385，默认q2后控制/16线程19438288／37.561364，原0.05dB不满足。比原单槽共享候选仅少12211字节（约0.057%），未解决编码代价，不开启默认、不宣称LTR。明细 `docs/av1-key-anchor-candidate-20261201.md`，原始 `artifacts/av1-anchor-reference-safety-20261201.json`、`artifacts/av1-anchor-common-quality-40-20261201/summary.json`。

固定组合仍e8＋c135＋Host6e＋DLL5edf，所有EXE／DLL未因本实验替换。SDK staging aom.rs已与改动前.src归档逐字节恢复（SHA256722961104f9fc151fcae4dbe026f61038eb3efdc83e9a960b50551f70c305905），补丁脚本候选变更撤回，2幂等／跨适配测试通过。实验工具session91728/12245等均已终态，无活动诊断进程。下一步需更实质的参考利用优化并证明槽位／依赖安全，不能参数挑点或降低等画质条件。桌面解锁仍待，原七类及完整P1–P6未完成，goal active。

P4新增600帧长序列诊断已终态：`artifacts/av1-common-quality-600-20261201/summary.json`，六组均600输入／592计量帧、1440p，容差仍0.05dB，objectiveMatches=0。共享q2省略198帧，保留Y/U/V与完整解码逐字节一致；同8线程前控制340533152字节／PSNR37.605635，共享379030243／37.248109，多约11.3%字节且低0.357525dB，等画质成本不通过。其他组实际16线程，不比较；前后线程不同，不归因单次编码时差。明细 `docs/av1-common-quality-600-20261201.md`。仅ignored诊断和运行器新增显式600帧选项，默认40／生产参数／固定组合未改，2汇总约束测试通过，SDK测试构建及6组诊断exit0，工具session11086已终态。下一步调查显式单槽参考控制代价，不得扩大容差／插值或开启默认策略。

平台只读盘点：本机无已注册WSL发行版、未找到Docker入口，不能声称规定Ubuntu18.04／glibc2.27验证完成；当前headless Edge的HEVC支持仍为false旧证据，P6实际HEVC／平台矩阵待满足环境后验证。最新固定服务／诊断测试进程检查0。仍等待再次解锁，完整当前组合桌面／弱网矩阵、七类范围及P4–P6未完成，goal active。

当前e8＋c135补真实Edge/Edge三角色租期：`runtime-20261201T105024950236Z` **手动续租接口与同RID精确重放通过**，HTTP读取／续租／重放200，同SID／同协商代次、版本+1、到期不缩短、重放grant／版本／到期完全一致，14.9ms，无新Native驱动，续租后能力200；摘要 `artifacts/edge-authority-renewal-20261201-summary.json`，不把该项当SDK自动维护。

`runtime-20261201T105259247029Z` **真实短访问租期到期通过**：20秒邀请／访问租期，观察时余18586ms，不改时钟、不提前关闭客户端，服务端截止后10ms能力403；随后独立整体SID撤销204，10.772ms资源确认、Native仍在线。摘要 `artifacts/edge-authority-access-expiry-20261201-summary.json`，是Host访问租期，不冒充整个Gateway根授权自然到期。

`runtime-20261201T105518970190Z` **生产SDK正常自动续租周期通过**：不主动调用renew、不缩短维护器计时，300682.9ms时观测到生产POST renew/200，原SID／协商代次不变、版本前进、到期不缩短、Native驱动数不变；297次观测请求成功max24.9ms。随后整体授权撤销204、9.213ms完整关闭计数、Native在线。摘要 `artifacts/edge-authority-automatic-renewal-20261201-summary.json`；该无视频探针不证明角色Peer对象从未替换，也不替代带视频／文件／渲染的长测。工具session10430已终态exit0。

Authority新增 `-AuthorityLease None|Renew|AutoRenew|AccessExpiry`，仅该无桌面场景允许；AccessExpiry须配SessionRevoke独立结束根授权。AutoRenew仅将Node探针总容器期限设480秒以覆盖原五分钟生产调度，不改业务五秒／视频／文件门槛。报告只存布尔／状态／数值，SID／grant／CSRF只在内存比较，源码语法检查通过。最新固定服务与临时唤醒进程均0，目标active，桌面解锁仍待；当前组合其他原弱网／桌面与P1–P6完整范围没有自动通过。

当前e8＋c135新增无桌面撤权验证：`runtime-20261201T104431000722Z` **整体授权会话DELETE撤权通过**，204后不主动关闭客户端，Native自行started2/finished2/confirmed2/active0、10.944ms，设备控制仍在线；摘要 `artifacts/edge-authority-session-revocation-20261201-summary.json`。使用浏览器原TLS pin／Cookie／CSRF边界请求，SID／令牌只在内存中处理，不写报告。

`runtime-20261201T104521405416Z` **Desk单项协议访问撤销通过**：管理关闭200、6.701ms后能力访问403；随后显式关闭共享传输9.034ms、完整计数，设置恢复200、Native在线；摘要 `artifacts/edge-authority-protocol-revocation-20261201-summary.json`。前轮 `runtime-20261201T103941668937Z` 访问403但共享Native连接仍active1，原探针把协议限制误当整体授权关闭，5047ms判失败保留。实际connector-local-settings-v2契约仅收紧对应Connector协议，不要求杀共享根连接；未改产品行为或五秒门槛。`AuthorityClose=Logout|ProtocolRevoke|SessionRevoke`仅Authority允许，分别记录两个撤权范围；新结果不替代真实视频／桌面撤权矩阵。首次SessionRevoke请求方式失败 `runtime-20261201T104300793942Z` 也保留。

最新只读检查Windows仍锁屏，尚未收到再次解锁回复。**临时唤醒工具session55634已发送stop加回车，active=false／exit0**；固定lab服务及keep_desktop_awake进程检查均为0。后续获知已解锁时，可重新建立有限批次唤醒请求再启动真实桌面测试，不操作系统锁屏，不重复请求已授权的管理员／固定服务权限。目标仍active，完整P1–P6／当前组合桌面及弱网复核／租期续租与其余矩阵未完成。

**当前固定组合**：Gateway `e8a43b5ddf0c7ed84e1d7175b5e7a566f07b0bb52d35292956fae5ec69cbdc69`，Native `c1357ac97e43e7938147f03c6778491d1917d3f4d47a909bb7b27fc66c236ab7`，Host6e073bd0、DLL5edfefca仍不变，所有EXE路径／名称不变。清单 `artifacts/edge-carrier-current-20261201-manifest.json`。此前Global长测／文件／物理通过属于ace523e0＋4f8d组合，不自动转记当前组合。

Edge三角色扩展已完成实际headless互通：b1阶段已正确WS101选raccess.signal.carrier-lanes.v1但仍等不到确认，补Global Edge转发准备期缓存的真实Native session_accept后，e8＋4f8d在 `runtime-20261201T101216782537Z` Edge/Edge、`runtime-20261201T101344405157Z` Global/Edge均Authority通过。没有生成ACK／假回执，不请求Desk视频业务／流。最新e8＋c135在 `runtime-20261201T103410935904Z` 三角色Edge/Edge也整轮通过：前401／登录200／后能力200／注销204后401，三个relay角色，管理员门槛404，started2/finished2/confirmed2/active0，关闭10.032ms。普通全量Go回归最终日志 `artifacts/edge-carrier-final-go-test-20261201.log` 退出0，vet及定向race通过。

全量-race首次其他包通过、auth触及默认10分钟**包总时限**失败保留；对当前Auth代码带JSON进度、30分钟包总预算完整重跑 **678项通过／0失败，893.82秒，exit0**（工具session62133已终态），日志 `artifacts/edge-carrier-auth-full-race-20261201.jsonl`（Windows PS可能UTF16 BOM）。业务五秒、文件480秒等原门槛未改；不得把该包总时限等同业务期限。验证记录 `artifacts/edge-carrier-extension-20261201-validation.json`。

Legacy对照曾因浏览器旧模式而Native强制角色实验开关未关失败；隔离实验配置后连接／登录已通过，接着暴露diag只允许角色模式、普通驱动从未confirm_closed。Native显式本机lab诊断现与角色开关解耦，管理员头／Origin仍拒绝；普通驱动仅全部撤权／协商／join／当前及退休RTC关闭确认后证明成功，保留取消操作错误，panic／未知关闭不证明，退休关闭失败仍继续关闭当前Peer。旧回归失败，新135库回归及release严格lib Clippy通过。8fa中间候选失败计数0保留。e8＋c135在 `runtime-20261201T103302209704Z` **明确旧模式**Authority整轮通过，旧raccess.signal.v2、登录／拒绝／注销401及完整计数、8.321ms关闭。该配置不证明强制新实验模式下兼容旧客户端；产品默认选择／支持发现仍未完成。

`-Scenario Authority -Runs 1` 是无桌面授权／传输／关闭探针；`-LegacyCarrier`仅用于该场景，关闭三角色实验开关，不放宽Cookie／Native证明。启动器、探针记录旧配置冲突和诊断缺失失败。新组合仍缺真实桌面恢复／600秒10%／严格文件／FPS输入等复核，及原七类完整范围／P4–P6。再次解锁回复仍待，不能操作系统锁屏；批次唤醒session55634若仍活跃，结束桌面批次／暂停／blocked前发送stop加回车，最多7200秒自动结束，禁止称它已清理。当前固定lab服务已退出，无部署／推送／防火墙／服务注册变更。

当前固定Gateway已更新到 `b1beaa7fdd2d14cccb30a3297c3e6808f2073a87f8c966be3e2d974daa8c1055`，文件名／路径不变；Native4f8d、Host6e073bd0、DLL5edfefca不变。a393仅修复入口query，真实无桌面Edge探针又确认：HTTP协商200后WS101却选旧raccess.signal.v2，新模式启动失败（`runtime-20261201T093222326805Z/role-authority.json`）。Global同探针在a393通过，故不是合成文档／SDK探针本身不可用。

已先在七仓定义 `protocol/edge-carrier-lanes-v1.md`、两个独立扩展Schema及23正反向量；历史v1 Schema不改，RBS1字节不变回归通过。扩展为受审info.edge_carrier_lanes=1后选择专用remote_negotiate_lanes_v1、同RPC原槽／截止／队列；RBS2显式v2/true模式，Global按真实mTLS来源、原Cookie/CSRF/SID及持久模式／代次复核；两端批准绑定才可转发Native session_accept，浏览器伪造及外会话拒绝。新能力绑定发现时的控制代次，RPC与数据开流均不迁移到重连后的节点；旧Global不声明时不发送新操作、不静默降级。Native／公开SDK格式未改。

源码接线、Header精确值与RTC限定、旧节点／错误scope／换代／转发方向／真实mTLS拒绝测试已通过；节点基础全量145.4秒、接线后全量go test ./...通过，go vet通过，定向-race通过。**全量-race仍在工具session31089执行**，不得据观察等待结束便重启；普通测试已终态。b1候选正在无桌面Edge/Edge Authority真实复测，日志 `artifacts/fixed-recovery-20261201T1008116071442Z.log`、工具session86749，终态待验。验证清单 `artifacts/edge-carrier-extension-20261201-validation.json`，完整P1–P6未完成。

新增Authority场景仅使用真实入口响应／Cookie和生产SDK的合成headless文档，不创建Desk视频业务／流，不读桌面；验证三角色TURN、登录前401、邀请登录与interactive/bulk能力请求、注销后拒绝、五秒关闭计数。`start.py --role-authority` 与固定wrapper `-Scenario Authority -Runs 1 -EntryRole edge -DeviceRole edge` 接入，旧重复服务／终态5测试通过；首次CLI模式冲突已修正，不放宽其他场景校验。此探针只补授权／控制互通，不能替代等待解锁的桌面恢复和全弱网矩阵。批次唤醒工具session55634仍须结束批次后发送stop加回车关闭；尚未收到再次解锁回复。

新Gateway a393＋Native4f8d的首个Edge复测 `runtime-20261201T090630895134Z` 在launch即因合成源被遮挡失败，尚未到RTC，**不能据此说参数修正无效或Edge通过**。只读类别检查确认Windows锁屏。源观察器单轮退出后不再保持唤醒，测试间隙再次锁屏；未修改任何锁屏／电源安全策略。已向用户请求再本机解锁一次，待回复；已有“继续桌面长测”授权不需重复审批。

为覆盖已授权批次与测试间隙，新增临时 `scripts/desk_acceptance/keep_desktop_awake.py`，仅线程显示／系统唤醒请求、最多7200秒；stdin收到一行或EOF即撤销并退出。实际TTY启动／stop回收测试通过。当前 **工具exec session 55634仍活跃**（非网络服务），结束桌面批次、暂停或进入blocked前必须用write_stdin向会话55634发送stop加回车，确认active=false且退出；不能把它称残留已清零。当前固定lab服务均已退出。候选清单 `artifacts/edge-entry-gateway-20261201-manifest.json` 绑定新Gateway／源码／依赖锁，runtimeAccepted=false；旧htna清单保留原ace523e0组合，不转记新哈希。

锁屏等待期间，以已生成原生合成编码数据运行当前生产解析／WebCodecs恢复探针：H264 32/32、AV1 32/32（软件恢复）实际解码，HEVC当前headless Edge支持查询false／0帧，不能称HEVC出画通过；报告 `artifacts/native-codec-browser-recovery-20261201-current.json`，不读取真实桌面，不替代P6实际链路与平台矩阵。

当前Gateway已替换为 `a3936309c362c8b2b360340394a2bee8aa3202e6fcc2e2e43a35dc5c539ff610`，原路径／EXE名不变，Native仍4f8d、Host6e073bd0、DLL5edfefca。原因：Edge入口真实首轮 `runtime-20261201T085814653299Z` 在carrier-transport-startup失败，页面跳转丢carrier_lanes，未测恢复；摘要 `artifacts/edge-entry-carrier-before-fix-20261201-summary.json`。Edge viewerQuery补与Global一致的Desk精确单值=1白名单，重复／无效／非Desk不传，身份仍丢弃；旧回归失败、修正后全量go test ./...／go vet ./...通过。新组合Edge/Edge两轮恢复日志 `artifacts/fixed-recovery-20261201T0906307802586Z.log`，终态待更新。旧ace523e0组合Global结果保留为旧哈希证据，不自动转记。

此前ace523e0＋4f8d解锁后InputFiles `runtime-20261201T084952825393Z` **整轮passed=true**：源143.9874／解码143.9907FPS，64MiB两上传／完整两回读总观测392873.1ms，0%／5%各50输入全完整重叠，控制max369.4ms、媒体无回退／错误；5%应用P95=50ms、解码绘制P95=551.4ms/max811.9ms。像素／全程归属／API清理通过，所有归属样本displayPowerRequest=true；摘要 `artifacts/htna-physical-input-files-awake-20261201-summary.json`。资源80样本／73暖机后、CPU总树约2.834核／主Native约0.108核、最终进程0，非等画质成本／泄漏证明，摘要 `artifacts/htna-physical-input-files-awake-resources-20261201-summary.json`。后续像素读取前另补即时归属断言，避免记录非自有画面读回；语法通过。

夹具stats现只公开endpoints的clock/profile/buffers，剔除实际地址／端口；原11测试新增端点字段集断言后仍全部通过。对本次11份已生成报告移除336个端点字段，保留全部数值／失败结果，并在 `artifacts/lab-endpoint-redaction-20261201.json` 记录脱敏前后SHA256；无原始地址另存。报告中的文件节范围文字已改为共享每方向夹具UDP限速，未改任何预算断言。未改防火墙／服务／部署／提交推送。

4f8d InputFiles `runtime-20261201T083846363795Z` **整轮失败保留**：两64MiB完整回读约261339.8ms、控制max325ms、媒体保持、0%／5%各50输入全部完整重叠；5%应用P95=53ms、解码绘制P95=744.9ms/max1182.4ms。基线源143.9946／解码143.9994FPS。但最后像素5秒超时且136归属样本centerOwned=false，来源分类确认windows-lock-screen，不是产品已通过；摘要 `artifacts/htna-physical-input-files-lockscreen-20261201-summary.json`。CPU资源58样本／51暖机后，实际累计计数可用，总树约2.136逻辑核、主Native约0.105逻辑核；最终进程0，采样不是等画质成本对照或会话泄漏证明，资源摘要 `artifacts/htna-physical-input-files-resources-20261201-summary.json`。

为避免显示器空闲休眠干扰，observe_motion显式新增--keep-display-awake：仅自身线程生命周期内SetThreadExecutionState显示／系统请求，退出撤销；不解锁、不修改电源计划／屏保／安全策略，原纯观察模式仍可用。每条记录只有请求已建立才写displayPowerRequest=true；两调用处启用，Python/Node语法通过。用户已明确“已解锁，可继续桌面验收”，新InputFiles在 `runtime-20261201T084952825393Z`、PID21968，日志 `artifacts/fixed-recovery-20261201T0849527125116Z.log`，资源 `artifacts/htna-physical-input-files-awake-resources-20261201.jsonl`。实际前10个归属样本displayPowerRequest=true且centerOwned=true，终态待验，goal active，无现存桌面授权问题。

4f8d物理Delay `runtime-20261201T083639213400Z` **passed=true**：每方向50ms，源144.0208／解码143.9924FPS，像素／全程归属通过，摘要 `artifacts/htna-physical-delay-20261201-summary.json`。CPU资源工具实际采到计数、终态0进程，但仅8样本／暖机后1样本，原汇总器明确拒绝insufficient resource observations after warmup；不降低门槛、不称CPU成本通过。

新4f8d物理InputFiles（含强制全程归属断言）正在 `runtime-20261201T083846363795Z`，runner PID1016，日志 `artifacts/fixed-recovery-20261201T0838462516410Z.log`，5秒间隔CPU／内存／线程／句柄资源 `artifacts/htna-physical-input-files-resources-20261201.jsonl`。当前仍未有新版输入重叠整轮结论。

固定启动器新增 `-EntryRole global|edge -DeviceRole global|edge`，协议探针分别选择入口证书／origin、目标管理端，并让后续同业务／多观众／撤权入口保持该origin；默认仍Global。物理探针不支持的非Global组合显式拒绝，避免伪造范围。Node语法与Edge/Edge verify-only（不启动第二组服务）通过；实际Edge入口待当前物理轮结束后执行。EXE未改名／改路径／新构建。

4f8d短断流物理 `runtime-20261201T083402204223Z` **passed=true**：源144.0291／解码143.8505FPS；800ms全UDP断流中发起真实同业务控制，1220ms完成；恢复链路后741.002ms取得新增30解码帧，原两个五秒门槛均通过；无媒体回退／decode／chunk错误，49归属样本全centerOwned、像素通过。摘要 `artifacts/htna-physical-outage-20261201-summary.json`。接着Delay（双向各50ms）日志 `artifacts/fixed-recovery-20261201T0836390984593Z.log`，终态待更新，不并行编译。

资源工具新增cpuMs累计计数；按匹配PID暖机后观测区间求CPU差，退出进程不从总累计直接相减，100%表示一个逻辑核；不足两点不虚构CPU百分比，缺失／倒退／非有限CPU计数拒绝。旧日志cpu.available=false而非当CPU通过。9项测试通过，属于采样资源数据，不代替等画质成本／业务泄漏证明。

4f8d物理Rate5Mbps `runtime-20261201T083110734674Z` **passed=true**：30秒基线源143.9927／解码143.9941FPS，原142floor；共享5Mbps限速实测下行4.979Mbps，上行0.361Mbps，限速期间解码99.262FPS；解除后3.0173秒连续三采样≥142FPS（156.157／146.622／143.641），无媒体回退，控制max204.3ms，像素检查通过。原脚本当轮只保存归属，已用相同summarizeOwnedSource与记录的viewer关闭UTC独立核验61样本全centerOwned、观测覆盖终态；摘要 `artifacts/htna-physical-rate5mbps-20261201-summary.json`。后续media_fps finally已直接强制归属断言，任何遮挡／观测缺失／过早退出均判失败，语法检查通过；非放宽门槛。

正在同固定组合Outage短断流 `artifacts/fixed-recovery-20261201T0834020919226Z.log`。补强既有脚本：800ms全UDP断流中发真实同业务控制，恢复链路后再等待其完成，控制≤5秒；新增30解码帧也按绝对五秒剩余预算等待，不再只用管理HTTP／15秒等待冒充原恢复门槛。不生成假输出／ACK，语法检查通过，终态待更新。

4f8d原64MiB／全程5%／480秒文件重跑 `runtime-20261201T082227973503Z` **整轮passed=true**：总文件观测442453.2ms，两上传／两份完整回读、共享预算、全程归属、API删除／Native清理均通过；2210控制max814.6ms，媒体保持fallback/decode/chunk0。最大采样输出间隔1068.1ms，保留长尾；旧438.5秒因遮挡失败不抹去。摘要 `artifacts/htna-files64-owned-20261201-summary.json`，资源 `artifacts/htna-files64-owned-rerun-resources-20261201-summary.json`，终态固定服务进程0。

同一固定组合接着运行物理Rate5Mbps（含原30秒144FPS/142floor基线、5Mbps骤降／原控制断言／恢复FPS及像素检查），日志 `artifacts/fixed-recovery-20261201T0831106128072Z.log`，终态待更新。此次不并行编译。当前仅短恢复2轮、600秒10%和严格文件整轮通过，其他完整范围仍待完成。

4f8d原600秒／10%长测 `runtime-20261201T081108137781Z` **整轮passed=true**：实际600045.3ms、24621真实丢包，117控制全成功max769.4ms，同业务／独立媒体保持、fallback/decode/chunk0，解除丢包后181.565ms恢复（原五秒内）。全程605归属样本allCenterOwned，Native清理started2/finished2/confirmed2/active0、129.8ms；资源40样本最终进程0。输出间隔审计最大2855.2ms，仍有卡顿，不能称完全流畅。摘要 `artifacts/htna-loss600-20261201-summary.json`、资源 `artifacts/htna-loss600-resources-20261201-summary.json`；清单记录此项通过，整体runtimeAccepted仍false、P1–P6未完成。

按用户明确“可以，继续桌面长测”，正在重跑原64MiB／全程5%／480秒文件整轮（含全程归属，不能仅沿用前轮分项通过）：`runtime-20261201T082227973503Z`，runner PID2328，日志 `artifacts/fixed-recovery-20261201T0822278552504Z.log`，资源 `artifacts/htna-files64-owned-rerun-resources-20261201.jsonl`，终态待更新。EXE名称／路径未变、无部署／推送／服务注册／新防火墙改动。

4f8d两轮短恢复在 `runtime-20261201T080905904654Z` 整轮均通过：原五秒恢复分别4855.175ms／4765.353ms，Native清理均通过，归属观察全程centerOwned；摘要 `artifacts/htna-decoded-recovery-20261201-summary.json`，终态固定服务进程0。owned source报告也修正为区分观察失败与实际browser关闭证明：归属失败仍使整轮失败，但若browser.close成功不再误报browser清理失败；finally写明确恒定失败原因，不写任意异常正文，语法及2项原归属正反测试通过。

用户已明确回复“可以，继续桌面长测”，窗口占用约束已解除；新4f8d原600秒／10%已启动，日志 `artifacts/fixed-recovery-20261201T0811080229945Z.log`，终态待更新。不得继承前版600秒分项结果；完整原文件整轮（含全程归属）仍须重新通过。

新4f8d真实文件轮 `runtime-20261201T075731361143Z` 已结束：**整轮passed=false**，自有源屏幕中心被终端遮挡（445样本中124次centerOwned=false，首个1796112205271），ownedSource.observationFailed=true；不能裁掉后段或放松归属断言。文件分项sharedIO.passed=true，两64MiB完整回读、原480秒内总观测438539.9ms；2226控制max676.3ms、媒体保持／fallback0／decode/chunk0、同业务单创建、共享预算通过。Native清理started2/finished2/confirmed2/active0、63.2ms；API删除两测试文件成功、scratch空。资源汇总29样本／26暖机后样本、最终进程0；不是业务级泄漏证明。摘要 `artifacts/htna-files64-source-occlusion-20261201-summary.json`、`artifacts/htna-files64-resources-20261201-summary.json`。已向用户询问后续约10分钟是否方便保持合成源窗口可见，属于桌面占用约束，不是权限审批；等待期间可继续非GUI工作，goal仍active。新Native尚无整轮文件／600秒／物理FPS验收，不继承旧e322结果。

固定启动器已加入Rate5Mbps（5000000 bit/s骤降／恢复）、Outage（既有800ms全断流）、Delay（每方向50ms）场景，沿用现有物理FPS脚本和固定路径／哈希校验，只做verify-only检查，尚未实际验收。共享FIFO限速现在直连／TURN均有双Peer实际UDP测试，共11项通过；不以每Peer限速替代总链路约束。当前清单 `artifacts/htna-recovery-candidate-20261201-manifest.json` 绑定源码／根锁／RTC夹具锁／固定产物，runtimeAccepted=false。

当前Native改为 `4f8d8f4977c5b3f0f3e6162b873b46509499a8859ec9a6cf0ab68da23bf6bf6a`，固定路径／名称不变，Gateway ace523e0、Host6e073bd0、DLL5edfefca不变。前版e322的600秒10%在 `runtime-20261201T075146145245Z` 实际约13秒后媒体回退失败，原因media decoded progress deadline exceeded，同业务1创建、decode/chunk0，末次成功控制max331.4ms；摘要 `artifacts/retransmit-priority-loss600-failure-20261201-summary.json`，服务进程已退出。此前InputFiles通过不能覆盖此失败。

新修正RFC9260 7.2.4：Fast Recovery内、累计TSN不前进时，仍以新Gap ACK的HTNA报告缺失；重复ACK和未报告尾部不计，原累计推进边界保留，不增加缩窗／计时器动作。旧回归失败，SCTP227／1原忽略、doc1、严格lib Clippy、Native133、RTC283通过。64MiB模型5% seed17 117→74.8秒、seed7823 125.8→85.6秒，10% seed7823 371.225→281.306秒，均字节一致；摘要 `artifacts/sctp-fast-recovery-htna-model-20261201-summary.json`，**不是实际验收**。新固定组合原64MiB／全程5%／480秒正在 `runtime-20261201T075731361143Z`，runner PID12444，日志 `artifacts/fixed-recovery-20261201T0757312418908Z.log`，终态待更新。

最新完成：FIFO共享限速、带启动诊断的 `runtime-20261201T074257082129Z` 物理InputFiles整轮 **passed=true**。Native仍e322289a，其余三个固定产物不变。源143.9930、解码143.9727FPS（文件负载前测量，原142下限）；64MiB两上传／两份完整回读通过，总文件观测399796.4ms，预算检查通过。0%／5%各50真实输入全部完整重叠双向传输，5%实际丢包5.0353%，应用P95=169ms/max366ms，解码绘制P95=994.8ms/max1801.4ms（保留长尾，不称完全流畅）。媒体无回退／decode／chunk错误，控制max425.9ms；像素与所有脚本断言通过；API清理2请求成功，scratch空，终态自有服务进程0。摘要 `artifacts/shared-fifo-physical-input-files-20261201-summary.json`，资源 `artifacts/shared-fifo-diagnostic-input-files-resources-20261201.jsonl`。**此项不替代原全程5%文件测试的超时失败，也不完成P1–P6。**随后继续原600秒／10%长测，不更改门槛。

续作真实验收：同一Native e322289a、固定路径组合在 `runtime-20261201T072646322362Z/media-fps.json` 通过物理STUN 144FPS（原142下限），源143.9885、解码143.8949FPS，errors空，合成窗口所有观测属于自有源；不代表弱网文件项通过。`InputFiles` 在 `runtime-20261201T072848764913Z` 失败于 aggregate file/media relay budget exceeded，非媒体连续性：各50输入已采集，5%应用P95=155ms，解码绘制P95=539.1ms/max934.3ms；两上传与首份回读完成，第二回读未开始，文件API清理2请求成功、终态服务进程0。测试前源143.9837、解码143.9875FPS。资源 `artifacts/retransmit-priority-input-files-resources-20261201.jsonl`。物理测试期间无并行编译。

定位预算失败：direct browser UDP fixture 每Peer独立8Mbps时钟，三角色没有共享链路预算。现仅在夹具将所有角色按方向共用pacingGroup时钟，晚加入Peer亦共享；不改变产品／EXE／原预算断言。新增双Peer真实UDP用例在旧逻辑失败（约516ms，速率被倍增），修正后约1117ms通过，正反方向独立；相关10测试通过。新InputFiles重跑日志 `artifacts/fixed-recovery-20261201T0735059745100Z.log`，终态待更新。

该轮 `runtime-20261201T073506093429Z` 已失败：首份上传阶段媒体回退（fallback1），并发结束两上传及首份回读完成、149.18秒控制max1508.5ms，无decode/chunk错误。首版共享时钟在flush抢占，有潜在跨Peer饥饿，不能直接归因产品。已改为数据报入队时FIFO预留共享发送时隙，同时同步TURN夹具，相关10测试通过；后续必须以FIFO版结果为准，保留上述失败及限制。

FIFO首轮 `runtime-20261201T073938101946Z` 在首图前90秒超时（decoded0、无media建立、Native bulk角色transport_failed），未进入限速／文件，不是FIFO效果证据；服务已退出。为定位启动失败，在media_fps finally补存有界channelTrace及UDP方向纯计数（无端点／载荷），语法检查通过，统计失败不阻断finally清理。新轮 `runtime-20261201T074257082129Z`、PID26196、资源 `artifacts/shared-fifo-diagnostic-input-files-resources-20261201.jsonl` 已成功进入FIFO共享限速：90.017秒首上传完成，并发回读7.84MB、media保持、fallback/decode/chunk0、控制max285.5ms；终态待更新。不能抹去此前启动失败和文件超时反例。

固定 EXE 名称／路径不变，Native 为 `e322289a71912388b2c4d89c4fb6e3ccd6c19d944996ca04570cefea258ae631`，其余三个产物沿用下节。依据 RFC9260 6.1(C)，将快速重传排在新 DATA 前；回归在原实现复现 TSN103 先于丢失 TSN100 发出，修正后 SCTP226通过／1原忽略、doc1及严格lib Clippy通过。没有修改RTO、窗口额度或验收期限；此修改尚不能证明文件吞吐改善。

此前46d10079文件测试 `runtime-20261201T030843705328Z` 原480秒超时，最后第二份回读52,296,100/67,108,864字节，失败保留。确认实验进程0后，两份完整64MiB合成文件均核验SHA256并仅删除对应文件，摘要 `artifacts/sack-growth-files64-timeout-20261201-summary.json`。

新候选真实文件测试 `runtime-20261201T032626737794Z` 已以原480秒超时失败。末次471.005秒：两上传及首份完整回读完成，第二份49,694,400/67,108,864字节；2437控制max668.6ms，media=true、fallback/decode/chunk均0。未证明吞吐改善。终态自有服务进程0，两份完整合成文件经SHA256核验后删除；摘要 `artifacts/retransmit-priority-files64-timeout-20261201-summary.json`，资源 `artifacts/retransmit-priority-files64-resources-20261201.jsonl`。未部署／提交推送／注册服务，防火墙未改。完整P1–P6及原门槛均保留，下一步应以实际文件路径和双端模型定位吞吐，不能继续仅靠小型RFC修正替代验收。

## 当前：SACK新确认字节／窗口利用率候选

固定路径／名称不变；Gateway ace523e0、Host6e073bd0、DLL5edfefca不变，Native为`46d10079c300c6ceb670fea9f04c6bdd83823366cb60a1083828ec53d8c0e5f6`。对照RFC9260 7.2.1/7.2.2，原代码只在累计TSN推进才处理窗口增长，并以“有排队数据”替代“SACK前窗口充分利用”。现新gap ACK也计真实新确认字节，重复ACK不计；增长依赖SACK前flight，慢启动L=1、应用受限累计封顶、最后payload已ACK或退休后信用清零；Fast Recovery不增。累计TSN／T3管理独立保留，没有调RTO／内存／配额。旧回归失败，新SCTP225通过／1原忽略、doc1、严格lib Clippy，RTC283、Native133通过。

f5b3f10a的第二轮64MiB/5%在`runtime-20261201T024913704594Z`仍480秒超时，最后回读54,112,420/67,108,864字节，媒体保持，2457控制max649.1ms、decode/chunk0。不是完整通过。两64MiB上传均已本地核验完整SHA256，再仅删除对应scratch下seed.bin和parallel.bin，进程树0；摘要`artifacts/profile-meter-files64-timeout-20261201-summary.json`。不通过放宽480秒来接受。

当前新Native两轮恢复正在`runtime-20261201T030715663109Z`，runner PID18868，资源`artifacts/sack-growth-recovery-resources-20261201.jsonl`；通过后原文件重跑。600秒／清理整体终态、完整文件、物理144FPS／输入及默认支持端发现／全部P1–P6仍未完成，不能complete。

## 前轮：600秒媒体段与清理证明

四个固定程序名称／路径不变，Gateway仍ace523e0（完整哈希见下文），Native当前`f5b3f10ad38db83f9b70947e9ae9c483351508ce6011fae80c60dffdb81d49a2`，Host6e073bd0、DLL5edfefca不变。没有部署／提交推送／注册服务；此前按明确授权配置的固定路径防火墙规则仍有备份。

ccc6a2b6在`runtime-20261201T021952599175Z`真实完成600031.149ms／10%丢包：独立媒体保留、无回退、无decode/chunk错误、同业务／单创建，117控制max658.6ms，解除丢包后202.683ms恢复。共有23272实际丢包，真实归属605样本全部自有窗口。**整轮passed=false**：最后native-driver-cleanup为started2/finished2/active0/cleanupConfirmed1；外层终态进程树0。视频跨窗口最大实际完整输出间隔2734ms，5秒采样虽全增长，不能称完全流畅。记录`artifacts/cwnd-overbook-loss600-{segment-20261201-summary,video-audit-20261201,resources-summary-20261201}.json`。这是分项通过，不是完整验收。

清理差异已定位：计数器同锁快照非竞态，Worker将业务运行错误与成功关闭的资源结果合在Result里，父级收尾误把普通传输错误当关闭未确认。现Completion独立传递resources_closed，保留操作错误；服务无论错误都逐一join，RTC关闭成功且所有join可证明才确认，JoinError/panic／关闭失败仍不确认，权限撤销必须成功。新增正反回归，Native133通过、严格lib Clippy通过。未修改计数器、未放松五秒清理门槛。

新Native两轮恢复在`runtime-20261201T023912657701Z`通过：4317.520／4787.443ms；清理计数2/2及4/4一致，分别18.632／22.367ms。首次新Native64MiB／5%在`runtime-20261201T024044337334Z`完成两上传、首份完整回读，约305.75秒失败于并发媒体字节证据为0（实际媒体保持，decoded1771→5877，1390控制max782.2ms）。原因是计量器仍只认旧通道标签；未进行第二份回读，整轮失败，文件清理2请求全成功。现明确兼容expiry2000标签并继续拒绝未知后缀，计量和最终回读负向监测等8项通过，未放宽证据门槛。

当前重跑64MiB／5%在`runtime-20261201T024913704594Z`，runner PID12696，资源`artifacts/profile-meter-files64-resources-20261201.jsonl`；命令`& ./desk/scripts/start_weak_network_recovery.ps1 -Run -Scenario Files -Runs 1 -MediaProfile dependency2-expiry2000`，原480秒上限。尚待终态／第二份完整回读和负载后清理。144FPS／真实输入、支持端发现和产品默认选择，以及全部P1–P6仍未完成，不能complete。

## 前轮：RFC9260单包越界规则候选

四个固定文件名／路径不变，Gateway ace523e0、Host6e073bd0、DLL5edfefca不变，Native为`ccc6a2b641355444e9296249280d7ba8981d91a94c34fc5e5e58d097e0ad73af`。对照官方RFC9260 6.1(B)，原实现要求下一DATA完全塞进剩余cwnd，在一MTU小窗丢首包后没有更多gap SACK，只能等T3。现允许未用满的cwnd越界最多一包，到达cwnd即停，rwnd仍严格，cwnd数值／RTO／内存及配额上限不变；cwnd0不发探测、非法待发片段失败关闭。旧双端回归失败，新实现丢首包在T3前快重传；SCTP222通过／1原忽略、doc1、严格lib Clippy，RTC283、Connector129通过。RFC文本留`artifacts/rfc9260-reference.txt`，https://www.rfc-editor.org/rfc/rfc9260.html#section-6.1。

Native0d082cc8的独立PR生命周期修复真实600秒10%在`runtime-20261201T020440386757Z`约471.16秒媒体回退，控制max1173.6ms；仍未通过。故障尾部Timed发送年龄已受限，Reliable PPI51文本消息曾等待约1956ms，未将所有等待归为同一原因。文件旧证据显示bulk cwnd最高8896字节、远小于64KiB缓冲，不据此盲目扩缓冲。旧候选和失败全部保留。

新Native恢复两轮正在`runtime-20261201T021810806185Z`，runner PID21784，资源`artifacts/cwnd-overbook-recovery-resources-20261201.jsonl`。命令仍原固定脚本加`-MediaProfile dependency2-expiry2000`。完整600秒／文件／物理FPS／输入、产品默认支持端发现和全部P1–P6尚未完成，不能标complete。

## 前轮：修正PR消息到期调度

四个EXE／DLL固定名称和路径不变，当前Gateway仍ace523e0（完整哈希见下一节），Native更新为`0d082cc82a3c8769b041f38549a7bc69ceaf73c252583a843e5c4093b1d73286`，Host6e073bd0／DLL5edfefca不变。

新增kind诊断Native78483c7d在`runtime-20261201T014153724212Z`约123.08秒仍失败：媒体关联Timed发送年龄3230ms、同刻Reliable年龄0。profile虽然请求2000ms，Association.poll_timeout却只看重传等计时器，造成PR退休等下次T3。已在SCTP补独立非零Timed截止，缓存O(1)查询，仅到期扫描重建；既有整消息／尾部／FWD-TSN和generation账户释放规则沿用。未发unordered整消息可到期且不占TSN；ordered初次传输、零生命周期、无Forward-TSN、可靠T3/RTO/cwnd及重试计数不变。旧回归明确失败，当前SCTP220通过／1原忽略、doc1、严格lib Clippy，RTC283、Connector129通过。

当前Native两轮真实恢复在`runtime-20261201T020256079008Z`通过：4777.916／4234.416ms。新600秒10%正在`runtime-20261201T020440386757Z`，runner PID9820，资源`artifacts/expiry-clock-loss600-resources-20261201.jsonl`，命令仍`& ./desk/scripts/start_weak_network_recovery.ps1 -Run -Scenario Loss -Runs 1 -MediaProfile dependency2-expiry2000`。这是真实待定进程，不得因观察超时重启；完整P1–P6及新组合文件／物理FPS／输入、默认支持端发现尚未完成。

## 前轮：显式协商的可过期媒体配置

四个固定文件名／路径不变：Gateway `ace523e022896ee4ffc1bdb168a682fbdc0cc779be15b56eb697f88addc0c270`，Native `95bff66b948dd90714a514b52cfc3676f40f7e4481af52949712aeb81ca762ff`，Host `6e073bd0f681522830c425e227aff78517a0bd7349d61f6bbc2de701af948ef4`，Desk DLL `5edfefcac772805d842f0948a4a715011b0196396f6369ce6f1b971b5c7edf2b`。

已在七仓先写`protocol/media-expiry-profile-v1.md`及共享向量，再同步Native／六SDK。新`dependency2-expiry2000`必须精确请求`+media2.expiry2000`，cap／critical／normal标签均带`.expiry2000`；critical为unordered／maxPacketLifeTime=2000，normal仍200。继承v2包格式，旧dependency2的critical仍完全可靠，错标签／错TTL跨配置拒绝。媒体片段过期不等于可丢画面、不生成解码ACK或QoS、不解除必需引用依赖；仍通过既有fence/key恢复。输入、文件与控制可靠性不变。Native库129通过，真实RTC通道属性／取消覆盖两种配置，严格lib Clippy通过；六SDK全量1415通过／6原跳过、六构建通过，Desk页面接线补齐后另两项回归通过。

初次新配置运行`runtime-20261201T011405106691Z`在首图阶段失败：Gateway三个入口参数白名单未收新名，参数丢失；已补Go入口及正反用例，`go test ./...`和`go vet ./...`通过。随后`runtime-20261201T012507223739Z`已见新cap标签，但Desk页面仍按旧字符串判断请求v1 Socket，首图失败；现补齐codec探测／v2 WS协议判断，21项相关测试与Desk全量通过。这两轮均未进入弱网注入，不能计媒体性能。

`runtime-20261201T013025640253Z`已经真实首图，并确认cap／critical／normal均为`.expiry2000`、critical=2000ms／normal=200ms；随后探针另一处旧通道常量断言失败，未注入弱网。该断言现按所选配置参数化，旧dependency2仍严格要求critical=null。

新配置同服务两轮恢复在`runtime-20261201T013235734631Z`全部通过：4821.669／4744.018ms，真实通道属性核验、原业务控制、十秒不重试和Native清理均通过。摘要`artifacts/expiry2000-recovery-20261201-summary.json`绑定实际属性与源码／产物。当前600秒10%正在`runtime-20261201T013507498459Z`，runner PID8920，资源`artifacts/expiry2000-loss600-resources-20261201.jsonl`；截至65.31秒媒体保持、控制max418.8ms。命令`& ./desk/scripts/start_weak_network_recovery.ps1 -Run -Scenario Loss -Runs 1 -MediaProfile dependency2-expiry2000`。观察超时不得启动替代服务。

新配置只是恢复分项通过，严格连续性／文件／物理FPS／输入尚未验收，也不是产品默认选项；支持端发现、兼容矩阵、生产默认选择及全部P1–P6仍需完成，不能把显式实验配置当完整交付。

前一2c8cb3b9／465275c1／5edfefca的纯中断恢复两轮4187.147／4782.713ms通过（`runtime-20261201T005308733235Z`）；其600秒10%在约23.26秒媒体回退失败（`runtime-20261201T005452811726Z`），媒体关联RTO最高3200ms、发送前排队3256ms、首次发送等待3024ms、最多5次发送，业务保持。未通过不能靠继续改应用等待期限冒充解决，因此转向计划中的显式可过期媒体载体。所有旧候选／失败证据保留。

## 前轮：必需片段进度与固定恢复预算

固定Gateway现为`2c8cb3b9e65bb90acbb6b55e3e457c0817141029a4012ff5bbd17eb56665db5e`；Native465275c1、Host6e073bd0、DLL5edfefca不变，四个文件名／路径不变。六SDK新增仅对当前恢复代次真实新增的必需片段传递内部进度信号；重复字节、元数据、可丢片段、旧代次不计进展。接收回调禁止重入并保持内存释放约束。

这类进展只恢复原绝对恢复预算内最多1600ms的重组余量；首次恢复事件起的3000ms绝对预算不重启，近期解码历史还有五秒停顿预算约束（原500ms栅栏最小等待保留）。无媒体数据时仍按收紧后的期限走可靠回退。片段进展不清除解码等待、不生成ACK／QoS／丢弃资格。六SDK全量1403通过／6原跳过、六构建通过；涵盖进度硬截止、旧epoch、metadata/重复片、回调重入、真正解码与旧客户端等用例。

前一Gateway c71dd8a6＋同Native／DLL的600秒10%在`runtime-20261201T003448678971Z`约319.48秒媒体回退，控制max823ms、业务保持、窗口拒绝0、实际最大解码输出间隔4308.1ms；未通过600秒。旧候选已归档gateway-c71dd8a6.bin。不能只根据运行更久或原业务控制成功判视频流畅。

当前新组合正在`runtime-20261201T005308733235Z`同服务两轮恢复，runner PID10104，资源`artifacts/required-progress-recovery-resources-20261201T005308.jsonl`，尚待终态。当前候选600秒／10%、64MiB／5%、144FPS／输入仍待真实验收，完整P1–P6未完成。

固定脚本新增`-Scenario Fps -Runs 1`与`-Scenario InputFiles -Runs 1`；使用同四产物、STUN/dependency2、144目标与既有142floor，后者启用原0/5%各50输入与文件重叠门槛。两者仅prepare校验通过，尚未实际运行。脚本也隔离恢复YOODESK_UDP_变量，测量物理FPS时不并行构建。

## 前轮：软暂停尾帧与显式媒体停顿恢复

四个固定文件名／路径不变。Gateway仍`c71dd8a64e25bb1737be0f6bad8fc60fc352d0c5891fc1d106c49a46a719ee56`；Native诊断版为`465275c1f042329e9501395135a3e2130b96a997a0a000c150a87c6ddabb5fc8`；Host仍`6e073bd0…`；Desk DLL当前为`5edfefcac772805d842f0948a4a715011b0196396f6369ce6f1b971b5c7edf2b`。脚本已固定完整哈希；所有被替代产物均保留`.bin`，没有改EXE名字、注册服务、部署或推送。

真实数值诊断已在10%场景捕获：SDK软窗口18帧暂停后，后到的已编码帧被同一软限制拒绝，进而清除引用链；当时只有151402字节、远低于既有硬限。新增回归在旧实现明确失败（期望暂停信用并接收尾部，实际拒绝），修正后SDK90通过／4原忽略。现在Window的软帧窗仍限制后续fetch额度，已编码尾部受既有MAX_FRAMES=64／MAX_BYTES=32MiB硬边界约束，不发新额度、不伪造解码ACK；非法／重复／未fetch确认仍拒绝。

只修尾帧的e4294f70中间DLL真实恢复失败（`runtime-20261201T002512737647Z`，5.033秒未触发可靠回退），揭示此前Host恢复依赖窗口误拒引出的新key。当前在已协商v2栅栏且已有真正解码ACK的Host流上，监视实际fetch而未确认的画面；三秒无真实解码进展通过既有有序reset fence恢复。过期ACK／部分discard不延期；空闲／仅retired证明／首次解码不启动该监视。原5秒栅栏／控制期限保留。Host使用原50ms tick且仅在需要时激活，无新增线程或平台分支；插件完整214通过／10原忽略。

新增SCTP诊断分别记录创建年龄、首次发送年龄、发送前队列年龄及重试次数，避免把排队一概称重传。诊断版旧窗口10%运行在`runtime-20261201T001909111062Z`约117.99秒失败，窗口误拒有记录；媒体关联已观测创建年龄4191ms、首次发送2819ms、排队3880ms、最多5次发送（各项为不同记录的最大值，不能拼成同一块的因果链）。部分基线与SDK编译交叠，不作为严格CPU/FPS或单因素性能对照。相应SDK88／插件209／SCTP诊断4测试通过；后续当前软窗口SDK90／插件214为独立重跑结果。

当前新组合恢复两轮已在`runtime-20261201T003258115033Z`通过：4782.815／4849.981ms，原业务控制max18.7／26.4ms，Native清理及十秒不重试均通过；窗口误拒0。资源`artifacts/soft-pause-watch-recovery-resources-20261201T003258.jsonl`。新600秒／10%正在`runtime-20261201T003448678971Z`，runner PID12444，资源`artifacts/soft-pause-watch-loss600-resources-20261201T003448.jsonl`，截至85.81秒媒体保留／控制max548.5ms、窗口拒绝0。以进程与实时progress为准，不当成600秒通过。当前新组合64MiB／5%、物理144FPS与输入尚未验收，完整P1–P6不完成。候选与源码绑定在`artifacts/soft-pause-watch-candidate-20261201.json`，runtimeAccepted=false，分项恢复通过单独记录。

此前c71dd8a6／5060a8c5／54f44358在10%运行约81.81秒失败（`runtime-20261201T000259143520Z`），控制max1342.6ms、媒体回退、实际输出最大间隔4418.6ms。该组合64MiB／5%在seed-upload阶段约19.02秒媒体回退，已提前停止失败用例并确认进程树0、scratch文件0；不是跑完480秒，也不是通过。记录`artifacts/window-edge-files64-early-failure-20261201-summary.json`。前轮480秒超时的两份合成文件已核验完整SHA256后精确清理，日志全部保留。

## 前轮：必需帧重传余量与发送窗口尾部确认

EXE名字／路径始终不变。固定Gateway当前为`c71dd8a64e25bb1737be0f6bad8fc60fc352d0c5891fc1d106c49a46a719ee56`，Native为`5060a8c5375f9f9f64eac9055d6079cec758b389159263d72a6868a04d7bf11e`；Host／DLL不变。旧c1a6490a／ccfc6e57已各保留`.bin`归档。

六SDK在v2必需引用片段／缺失epoch起始处等待1600ms真实重组进展，覆盖当前200/400/800ms重传序列，避免800ms就不断发新关键帧；可丢帧TTL不变、重复片不延期。总5秒控制／恢复门槛、SCTP RTO未变，解码历史预算仍见下一节。六SDK当前全量1379通过／6原跳过、六构建通过。

Native SCTP补齐发送窗口尾部：生产者最后一笔排队DATA发出后，即使队列恰好清空，只要cwnd剩余不足一个MTU，也在最后的发送副本请求RFC7053立即SACK。保留DATA策略、TSN、cwnd和RTO规则不变，健康未受限发送仍延迟ACK。双端行为回归验证及时累计确认、T3停止；完整SCTP216通过／1原忽略、doc1通过，严格lib Clippy通过；Connector库128通过。没有把单测当性能验收。

新组合已再次真实同服务两轮恢复通过：4704.887／4763.065ms，控制max16.4／40.8ms，证据`runtime-20261201T000122489551Z/smoke-runs/`。新600秒10%长测正在`runtime-20261201T000259143520Z`，runner PID25884、资源`artifacts/window-edge-loss600-resources-20261201T000259.jsonl`；终态仍待定。

前一c1a6490a／ccfc6e57组合真实64MiB／5%测试在原480秒外层期限超时：两份上传完成、首份浏览器回读完成，最后一份回读停在26,835,505/67,108,864字节；整个进度证据无新增媒体回退／解码错误，控制max739.5ms。进程末样本0。超时导致JS未完成文件清理，已逐一验证两份合成文件完整SHA256后仅删除该runtime/shared-io下的seed.bin、parallel.bin，未动其他文件；记录`artifacts/progress-budget-files64-timeout-20261201-summary.json`。这是失败，不能作为当前新组合的文件结果。新组合文件／物理FPS／输入／其余P1–P6仍未完成。

## 前一候选：按真实解码历史计算剩余恢复预算

固定Gateway已更新为`c1a6490a91cf1c71105eba482ddb650a2addfbd05179798280d2ab4e611a11f1`，文件名／路径不变，Native仍ccfc6e57，Host／DLL不变。当前六SDK在重置栅栏处按距离上次真正解码的时间计算3500ms总停顿目标内的剩余预算，夹紧为500..3000ms；无解码历史时3000ms。首key／gap仍3000ms；重复事件只允许缩短期限，不能延期。既有解码通知才清预算；没有新ACK或协议字段。

固定500ms候选517b7c9c的600秒／10%长测已失败：约38.82秒媒体回退，原业务控制仍成功；实际最大解码输出间隔约2071.8ms，不能以每5秒采样计数都增长称流畅。资源清理末样本0。证据`runtime-20261130T234231830488Z`、`artifacts/fixed-loss600-517b7c9c-{video-audit,resources}-20261201.json`。新策略旨在保留近期真实出帧时的重传余量，不把旧500ms候选的恢复通过直接移给它。

新c1a6490a已**单独实跑同服务两轮恢复通过**：4779.164／4775.656ms，控制max15.5／14.4ms，两轮Native清理通过；证据`runtime-20261130T234557525279Z/smoke-runs/`。六SDK全量1373通过／6原跳过、0失败，六构建通过。清单`artifacts/progress-budget-candidate-20261201.json`绑定六源码／测试／文档与固定二进制哈希；没有声称完整弱网验收通过。

新候选600秒／10%严格媒体长测正在`runtime-20261130T234735671227Z`，runner PID30708；资源采样`artifacts/progress-budget-loss600-resources-20261130T234735.jsonl`。Loss／Files额外开启既有SCTP和媒体分片诊断，并在脚本结束时恢复这些开关。Files尚未运行，完整P1–P6仍未完成。

## 前轮：固定文件名恢复两轮通过

用户已处理防火墙弹框并要求继续，明确要求不要修改EXE名字。后续始终沿用原Gateway／Native／Host固定路径和文件名；旧候选只另存为不执行的`.bin`证据。

- 无网络服务的自有窗口预检通过；窗口遮挡不再是当前阻塞。旧Gateway 6b604352的真实媒体UDP中断测试失败：5.044秒仍无可靠恢复，原业务控制最大16.6ms。原始失败在`runtime-20261130T233452452711Z`。
- 实际时间线显示：媒体停发约3秒后Host才发新重置栅栏，原SDK再等3秒必然超出总5秒。六SDK统一保留首key／gap的3000ms预算；收到合法重置栅栏后使用500ms，已有更早期限不延长。真正解码才清预算，静态健康图像无定时器，旧客户端保持旧行为。1000ms中间候选已保留失败：约4秒回退，但5秒内持续出帧不足，`runtime-20261130T233906831305Z`；没有放松探针的>5新增可靠帧或总5秒门槛。
- 固定Gateway现为`517b7c9cedb00b4cdbba6ff116c59af3a7abf0e2ef8bee6a6e3bd65e370a7fc6`，Native仍`ccfc6e57…`，Host／DLL不变。六SDK最终定向26项分别通过、六构建通过。1000ms阶段全量前端结果除Gateway嵌入产物过期检查失败外，其余1360通过／6原跳过；重建Gateway后该检查所在6项通过。没有将其写成最终500ms候选重新全量跑过。
- **同一套六个服务进程的两轮真实恢复全部通过**：4599.712ms／4770.274ms；原业务控制max15.7／14.5ms，十秒不重试失败媒体Peer，原会话不变，其他角色无强制丢包，Native最终active0并确认清理。自有窗口全程归属通过；两轮索引为`runtime-20261130T234056767762Z/smoke-runs/index.json`，摘要`artifacts/fixed-recovery-two-runs-20261201-summary.json`。服务终态已确认。这是可靠视频回退验收，**不是严格独立媒体／文件／FPS／输入通过**。
- 原600秒／10%三角色真实丢包正在`runtime-20261130T234231830488Z`执行，runner PID12596；命令`& ./desk/scripts/start_weak_network_recovery.ps1 -Run -Scenario Loss -Runs 1`。资源采样`artifacts/fixed-loss600-resources-20261130T234231.jsonl`。不得因观察超时重新拉起；进程和实时`fixed-loss-progress.json`为准。
- 固定脚本新增`-Scenario Recovery|Loss|Files`及`-Runs 1..5`，默认仍两轮Recovery。Loss固定600秒／10%；Files固定双向64MiB／5%、原480秒上限。默认校验三场景已通过，Files尚未真实运行。启动不会改EXE名称或安装服务。

## 续作更新：实际启动与环境修复

用户已要求继续适配和验收，并明确授权管理员操作、配置防火墙权限和注册服务。下文“没有启动授权／未修改防火墙”是交接时的历史状态，不再代表本轮；本轮未注册服务、部署或推送。

- 旧c482实际首次启动在设备授权失败，尚未进入弱网探针。核查发现该产物不含`lab-capacity`的凭据模式字符串与DPAPI功能，原脚本虽设置`YOODESK_LAB_FILE_CREDENTIALS=1`，该构建并不处理它。原系统Vault仍有Error(8)反例。
- Windows PowerShell将Native stderr转换成终止错误，导致启动器提前退出并残留六个自有服务进程；已按本轮父PID和固定EXE路径核验后清理。脚本仅在Python运行期间将ErrorActionPreference设为Continue，保留Python finally清理，随后恢复并检查退出码。后两轮失败后已确认固定服务无残留。
- 新Native显式启用`lab-capacity`、Windows x64／静态CRT，固定路径不变，SHA256为`ccfc6e57a590408f099d6bdb9a036e09ab20a1d240870329e926c02d5ad04596`；c482已保存在`artifacts/weak-network-lab/archive/connector-http-c4821b59.bin`。默认`connector/target/release/connector-http.exe`未替换。新增仅报告固定阶段／HTTP状态码的授权失败诊断，不输出错误正文或凭据。清单为`artifacts/connector-auth-diagnostic-manifest-20261201.json`，9个直接导入均系统DLL，新增crypt32.dll用于DPAPI。
- 新组合Global、Edge授权均已实际完成；两次媒体探针因自有合成窗口被`Shell_SystemDialog`遮挡而失败，一次在initial-decoder-output，一次在launch。**没有进入丢包注入，不能判媒体恢复或两轮复用通过**。证据分别在Gateway的`runtime-20261130T232559925659Z`、`runtime-20261130T232806752844Z`，首次旧候选失败为`runtime-20261130T232104007213Z`。
- 经明确授权，备份并停用固定Gateway／Native路径上四条TCP／UDP Query User入站阻止规则；新增Gateway／Native／Host各TCP／UDP六条允许规则，仅RemoteAddress=LocalSubnet。备份为`artifacts/fixed-recovery-firewall-before-20261201.json`，新规则组为`YooDesk fixed recovery lab`。没有关闭全局防火墙。当前系统弹框仍需处理；已请求用户关闭后回复，不操作外部系统窗口或保存桌面。
- Native授权相关8项回归通过；完整二进制测试19通过／4失败，仍为系统Vault Error(8)，不是全套通过。复用Python回归5通过。显式lab-capacity／静态CRT Windows x64完整Connector库回归128通过、0失败／忽略。新候选仍runtimeAccepted=false，完整P1–P6及原门槛不变。

## 接手结论（原始交接，状态以顶部续作为准）

用户现要求交接到文档。本轮不再启动程序；弱网完整目标未完成，goal 当前为 **blocked**，不是 complete 或 paused。当前实验网络与 SDK 测试进程无残留，未部署、推送或修改防火墙/安装服务。

用户约束：不要反复拉起新程序触发防火墙弹框。已准备固定程序路径和同服务重复入口；新的固定组合**从未实际运行验收**。之前关于“只启动一套固定服务、首次弹框由用户处理”的选择未获明确答复；此次交接不是启动授权，不得把自动 goal 续作消息当答复。

当前最需要的是固定组合的真实恢复、媒体、文件和物理验收，不能继续用离线小测试冒充整体进展或通过。详细历史保留于 [前次交接](weak-network-agent-handoff-20261130.md)，目标仍以 [完整计划](video-network-plan.md) 的 P1–P6 和七类缺口为准。

## 固定候选与版本身份

路径均相对于 `E:/YooDeskGroup`，使用前再次核对完整 SHA256。

| 组件 | 路径 | SHA256 |
| --- | --- | --- |
| Gateway | `desk/artifacts/media-p3/gateway-carrier-decoded-recovery.exe` | `6b6043523e98d8e72293ae1aa794e09b35e72d5dfe4fc8eac0a6050b02aa23b9` |
| Native | `desk/artifacts/weak-network-lab/bin/connector-http.exe` | `c4821b5973a29c33118b7c8126e5fd5c9c24bdfa8473b915baf706dffeb5b277` |
| Host | `desk/artifacts/media-p3/reference-policy-v1-host.exe` | `6e073bd0f681522830c425e227aff78517a0bd7349d61f6bbc2de701af948ef4` |
| Desk DLL | `desk/artifacts/media-p3/host-retired-proof-desk.dll` | `54f44358ffadd42c1e09145015a271b70ba2c053cca81cc77f96f6039ace6a4f` |

Native 是 Windows x64、静态 CRT，直接导入仅8个系统DLL。`desk/artifacts/connector-lint-clean-manifest-20261201.json` 绑定产物、源码、根锁及测试夹具锁，`launched=false`、`runtimeAccepted=false`。格式清理后重新构建产生 c482，不能把旧运行结果移给它。

旧固定候选保存于 `desk/artifacts/weak-network-lab/archive/connector-http-{d58f8667,9a32ed72}.bin`。旧 manifest 中的固定 EXE 路径已被更新，复核旧产物应取 archive。原默认 `connector/target/release/connector-http.exe` 保持 `b79f253d3a092968c94c40acc549e1c0cf4b78fa4fa852e791a5b33dc37288f6`；旧 fe95 实验版也未替换。

## 已做的开发

- 六套浏览器 SDK 的 decoded-progress 恢复预算为3000ms：重复 fence/key 不延期，只有实际解码通知解除；到期通过既有可靠退路结束失败媒体流，暂停在同一失败媒体 Peer 上继续自动打开。保留授权与其他流；**不等于严格媒体无回退通过**。Gateway 6b604352 已含此候选。
- Native vendored SCTP 修复 Gap ACK RTT 重复采样、重复 DATA 的立即确认与重复序号报告、TSN/分片回绕、16位缺口范围、SACK MTU 上限，以及快速恢复退出点/缺失范围/最早快重传的 T3 重启规则。未降低 RTO 上下限或改历史 wire。
- 实际 RTC SctpHandler 现在每份入站数据报后提取缺口/重复/最后缺口闭合的恢复 SACK；DATA、普通健康确认和仅 I 位请求仍批量发送。ACK专用接口不发送DATA、不推进发送TSN、不改cwnd/T3。无平台分叉。
- 两处证书/DTLS `format!` 括号改为等价写法，清除 RTC 严格 Clippy 告警，未改变指纹或认证。
- 文件探针最终回读期间继续验证控制/解码/无新增回退，不再提前停止监测；并发窗口与完整传输窗口统计区分记录。
- `start.py --media-smoke-runs 2` 支持同一组服务顺序重复，失败/服务退出停止，不自动替代启动。每轮探针直接写 `smoke-runs/case-XX`，不搬动服务文件；撤权状态修改用例禁止复用。服务日志和进程诊断预算跨轮共享。
- Host摘要按Global/Edge角色、探针启动字节窗口只取新完整行。不是business ID匹配；旧会话在窗口后才异步结束的归属仍需真实复用核查。
- 新增实际SDK共享QoS私有控制器回归：共享降码率/降FPS、快观众不能掩盖慢观众、慢观众退出后剩余FPS目标恢复144。仅测试变化，生产SDK QoS/ABI/DLL不变。

实现与证据细节见 [批处理与复用记录](weak-network-batching-20261201.md)。主要源码在 Connector 的 `vendor/rtc-sctp/src/association/`、`vendor/rtc-sctp/src/queue/`、`vendor/rtc/src/peer_connection/handler/sctp.rs`；Gateway 的 `scripts/desk_acceptance/`；Desk 的 `desk-engine/src/video_bridge.rs`（新增测试）。

## 验证结果及限制

| 范围 | 已有结果 | 不得推断 |
| --- | --- | --- |
| 六SDK前端 | 较早完整结果1349通过、6原跳过，六构建通过 | 不是本次重新全跑或新Native运行验收 |
| SCTP | 215通过、1原忽略，doc1通过；严格lib Clippy通过 | 包含tests的58项旧Clippy告警未处理 |
| 实际RTC源码 | 283库测试通过（含handler12）；严格lib Clippy在两处格式修正后通过 | RTC测试用独立离线夹具，不是完整发布矩阵 |
| Connector根依赖图 | Windows x64/静态CRT/release lib严格Clippy通过 | 不是全部Native集成/凭据/平台测试通过 |
| 证书/指纹 | 等价格式改动后8项现有测试通过 | 未重计此前283/215全套结果 |
| 复用/证据隔离 | 5项Python与4项Node测试、相关语法检查通过 | 真实复用仍未运行 |
| 共享QoS | 修正既有冷却期时序后1通过、91过滤 | 不是完整SDK回归、实际144FPS、码率完全恢复或资源回收证明 |

RTC原manifest的旧example webrtc开发依赖需要未缓存的dtls0.13，直接独立离线测试不能执行。`connector/scripts/prepare_rtc_handler_tests.py` 生成 ignored 夹具，只去掉源码未使用的这个开发依赖，直接编译原RTC源码，生产manifest/根Cargo.lock不变。相关夹具/锁哈希已记录。

共享QoS首次测试漏等SDK码率调节冷却期而失败；仅修正测试时序，未改生产算法。保留 `shared-qos-departure-test-20261201.log` 和 `shared-qos-departure-cooldown-test-20261201.log`，摘要 `shared-qos-departure-20261201-summary.json`。SDK构建仍有原有上游/PDB警告，不宣称全部告警消失。

关键性能证据（全是模型或旧候选，不能转移验收）：

- 同一内存模型：64MiB、双向数据报5%损失、批量64，恢复ACK关闭为207.248/203.275秒，开启为146.033/145.579秒，成功样本字节完整；0%确认数相同。10%仅seed17完整474.146秒，seed7823仍480秒超时、只收63,373,312字节。详见 `sctp-recovery-gap-only-20261201-summary.json`。
- release健康模型：同1GiB工作量，排除一对预热后八对交替，用户CPU中位数相同，总CPU中位数约+1.818%，墙钟接近；无预声明容差，不判资源/FPS门槛通过。`sctp-recovery-cpu-20261201-summary.json`。
- 旧05dae9 Gateway的600秒连续性probe虽成功，视频审计仍有长停顿；120秒定位实际最大输出间隔约12.25秒。旧64MiB/5%真实文件测试480秒超时，最后一份回读停在62,588,203/67,108,864字节。全部失败保留，新候选尚无相应真实结论。

以上 artifact 文件均在 `desk/artifacts/`；不要输出或复制原runtime中的密钥/凭据。

## 接手命令

工作目录 `E:/YooDeskGroup`，PowerShell。默认校验已执行通过，仍建议先重核：

```powershell
& ./desk/scripts/start_weak_network_recovery.ps1
```

只有收到明确人工启动选择后，才运行：

```powershell
& ./desk/scripts/start_weak_network_recovery.ps1 -Run
```

脚本固定四个完整哈希，隔离并恢复实验环境变量，启用既有VIDEO_METRICS/VIDEO_QOS_DIAGNOSTICS。首步创建一套服务，顺序两轮：只切media角色UDP、总5秒内可靠退路新增帧/原业务/十秒不重试失败Peer、Native清理。**它允许可靠视频回退，不替代严格无fallback/文件/FPS/输入门槛。**

启动后以实际Python runner PID附着资源观察，不能把session ID当OS PID；使用未存在的输出文件名：

```powershell
& ./gateway/scripts/desk_acceptance/sample_process_tree.ps1 `
  -RunnerProcessId <实际runner-PID> `
  -OutputPath E:/YooDeskGroup/desk/artifacts/<本轮唯一名称>.jsonl `
  -IntervalSeconds 5 -MaxSeconds 900
```

重复证据位于 `gateway/scripts/desk_acceptance/runtime-*/smoke-runs/`。若进程仍活着，观察超时不等于退出，继续查同一进程，不能盲目重启。失败保留并核查进程树清理，不能只看probe的passed字段判断视频流畅。

## 后续顺序与完整缺口

1. 当前固定组合两轮真实恢复、服务复用/证据归属与Native/进程清理；随后严格独立媒体连续性，不以退路probe代替。
2. 新组合600秒/10%及原延迟、短停顿、5Mbps骤降/恢复矩阵，控制/恢复五秒期限不改，持续审计真实解码输出间隔。
3. 双向64MiB、5%完整回读与清理，保留原480秒上限；0%和5%各50真实输入、至少10个完整文件重叠样本。
4. 144目标/142floor、像素/真实呈现、输入长尾及CPU/内存/线程/句柄资源门槛。
5. Edge浏览器入口、STUN/TURN/WSS、角色替换、即时撤权/租期/续租、跨路径清理完整矩阵。
6. 六SDK/协议能力、兼容与负向矩阵；不要把默认关闭实验能力当完整交付。
7. 原P4等画质成本/LTR/恢复流量、P5共享观众/切屏/多屏资源回收、P6实际HEVC/画质/平台与worker矩阵。用户已取消独立编码和快慢观众帧率隔离，不重新加入待办。

## 操作约束

多独立仓库均有大量既有未提交修改，不能reset/clean、整体覆盖、提交推送或部署。`E:/YooDesk`只读。源码修改用apply_patch；不启动子agent。相关仓库当前无.codegraph，如后续出现则按AGENTS先用CodeGraph，不自行建索引。读对应AGENTS后操作。

以用户后续明确授权为准：已授权管理员操作、按需添加防火墙权限和注册服务，以及继续固定组合网络／桌面验收；2026-12-01再次明确“可以，继续桌面长测”。无需重复请求这些授权。当前未注册服务，本轮没有再改防火墙。**不要改变EXE名称或固定路径**，旧二进制只归档为不执行的.bin；不要通过另起名称／路径绕过规则。不操作外部系统弹框，只操作自有合成窗口，不保存真实桌面内容/标题、SDP、候选地址或凭据。日志可能UTF-16 BOM，读取时检测编码。真实FPS测量时不并行构建。固定服务在运行时不得另起替代实例，先核验原进程终态。
