# 三角色交互续传候选契约

状态：实验候选，默认关闭；2026-11-30。本文记录当前接线，不宣称协议冻结或所有 SDK 已同步。

## 授权和能力

仅在原会话已获 `allow_wss=true`、Native启用lab-capacity及三角色实验开关、并设置 `YOODESK_LAB_CARRIER_RESUME=1` 时，Native才在 `carrier-lanes.v1` 之外声明 `carrier-lanes.resume.v1`。声明能力不授予新的路径权限。

Gateway只采信当前实际绑定Native的能力，且同时核对原会话WSS权限。旧单PC的resume标记不因此开启。固定STUN授权 `allow_wss=false` 保持不变。未声明附加能力的三角色连接继续原行为；禁止浏览器自行宣称能力或把未授权路径作为恢复退路。

## 字节流和载体

WSS首先建立原SID与原协商代次的ResumeRegistry逻辑会话，随后交互RTC接入同一逻辑流。初始请求TURN时，必须实际完成TURN接入才算启动成功；连接失败必须保留原错误，不能把启动WSS或未获批准的mixed路径记为成功。

每个角色先使用精确bootstrap label `raccess.carrier-lanes.v1:<role>`、protocol `raccess.carrier-lanes.v1` 完成角色绑定。只有已协商恢复能力的interactive角色接受label和protocol均为 `raccess.resume.v1` 的恢复通道；bulk和media不接受该入口。

逻辑流沿用字节偏移确认、保留和去重。换载体只重传未确认字节，不重新发起HTTP操作，不创建新的桌面业务会话。返回原bind确认的leaseVersion。WSS/data-pipe持有逻辑业务生命周期，关闭交互Peer只结束该载体bridge；原授权撤销仍应关闭逻辑会话及其资源。

## 状态和验收

切换后的交互路径从 `lanes.interactive.path` 读取；外层初始path不能证明当前载体。bulk和media维持各自连接。

实际切断验收要求五秒总界限内：原业务查询200且业务ID一致、交互路径为websocket、解码帧数新增超过5、独立媒体保留、fallback0、decode/chunk错误0。不得用async浏览器谓词返回的Promise作为条件已满足的证据；最终报告必须有实际帧数差。

有效实测：runtime-20261130T131903065325Z，decoded58→64，317.5ms；仅覆盖一次主动交互PC切断。此前runtime-20261130T131652132728Z是假通过并已排除。

仍待验收：真实ACK停滞、600秒10%丢包、恢复时在途业务操作和文件/输入、撤销与清理、Edge入口及其他SDK。库测试和一次主动切断不替代这些结果。
