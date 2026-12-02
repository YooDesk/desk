Historical baseline before carrier-lanes.switch.v1. The current whole-group switching implementation and 30-minute acceptance are recorded in [the switchable carrier report](switchable-carrier-validation-20261202.md).

# Desk 新协议默认选择修复与定向验收

已修复品牌ID与业务类型混淆导致的默认选择错误，并完成下列实际运行检查。**新协议整组在STUN/TURN/WSS之间频繁同会话互切不受当前实现支持，不能验收通过；本报告不把单次交互恢复当作该项通过。**

## 修复

- SDK按 `/<productID>/webclient/desk/` 识别Desk业务；yoodesk/custom-host等品牌均默认选择carrier-lanes.v1和dependency2-expiry2000，其他业务保留原默认。
- 书签规范化保留单个carrier_lanes=0及1，保留明确旧模式选择。非法/重复值和授权边界不放宽。
- 新角色启动的内层续传不再自行尝试未经该阶段批准的mixed ICE；原连接错误交给外层有界STUN/TURN/WSS选择器处理。旧resume默认行为保留。
- 验收工具核对三个独立已连接Peer、实际角色选路、真实v2过期媒体通道及每轮持续状态；无carrier_lanes/media_profile强制参数才能算默认开启的证据。

## 5分钟持续负载

用户将持续测试从30分钟改为5分钟。每路传输500MiB双向大文件及并行小文件，完成最后一整轮后结束，因而有效时长超过300秒。视频帧间隔门槛仍1000ms，未降低数据/会话/错误断言。

| 路由 | 实际秒数 | 完整文件轮数 | 最大实际帧间隔ms | 解码/数据错误 |
| --- | ---: | ---: | ---: | --- |
| viewer-edge-global-host-lanes | 384.0 | 3 | 512 | 0 / 0 |
| viewer-edge-host-lanes | 384.5 | 3 | 533 | 0 / 0 |
| viewer-global-edge-host-lanes | 379.8 | 3 | 104 | 0 / 0 |
| viewer-global-host-lanes | 378.6 | 3 | 179 | 0 / 0 |

四路全部实际使用三个独立角色和v2媒体；两路直连、两路TURN，期间保持各自选路。共逐字节校验大文件 12,582,912,000 字节，小文件往返 1,200 次。它不是频繁切换测试。

## 故障与弱网

- RTC启动不可达：真实浏览器移除可用ICE候选，经过STUN/TURN两个有界阶段、共6个角色Peer尝试，在 13545.4ms 后实际进入WSS；视频继续、原业务保留，随后10秒无新RTC。未使用transport=wss强制参数。
- 交互黑洞：在获准TURN/WSS角色会话中只丢交互UDP，不主动调用pc.close；3226.0ms 内回到WSS，原业务/独立媒体继续、解码与分片错误0；再观察10秒没有新交互RTC。其他角色未被强制丢弃。此结果不能泛化到禁止WSS的固定STUN授权。
- 10%随机双向UDP丢包：实际 300.025 秒，11,366 次真实丢弃，114 次同业务查询全部成功，最大 1198.1ms。独立媒体保持、没有媒体回退/解码/数据错误，撤除丢包后 304.1ms 推进。滚动解码输出样本记录最大间隔 1077.7ms，不能称完全无停顿，也不把该有界样本最大值当全程逐帧峰值。
- 本轮观察到的任务进程全部清理，Native关闭计数验证通过。Gateway/Connector容量代码未变，未重复两项容量压测。

## 频繁互切检查：不支持，未通过

四路实际新模式客户端均报告sameSessionRotationAvailable=false。SDK仅在旧resume模式导出switchTransport；新组没有对应入口，Gateway已有角色的第二份offer也仅允许精确缓存重放、拒绝新的替代offer。因此尝试切换次数为0，无法在当前实现上执行整组频繁互切的可靠传输验收，**没有证明频繁切换中不丢失、不重复或文件不断传**。

后续若要满足此要求，必须先补齐同会话角色替换、对应授权/代次及文件字节续传的实现，再进行真正的在途切换验收；不能用重建业务会话或重复HTTP写入伪装成功。

## 证据与限制

本地汇总 `.ci-tmp/new-protocol-20261202/final-report.json`，逐案例输入SHA256、采样和结果在同目录；原始运行报告为各launcher日志末行指向的隔离runtime。测试的是修复后的本地Gateway构建，Native/Host/Desk业务二进制沿用此前已核验的发布源码/载荷。Native只为当前环境使用同源DPAPI凭据夹具，未修复或更改正式WinCred默认。

此前30分钟候选在约13分钟因四路同秒Desktop changed/拒绝访问而失败，已保留。用户确认解锁后，本轮重新执行5分钟检查，不截取失败轮的前段作通过结果。早期启动探针缺少初始帧基线的工具错误也保留，修正后重新通过。已有真实旧resume频繁切换结果不转记成新模式结果。本轮未重新发版或部署。
