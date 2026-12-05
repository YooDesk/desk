# 2026-12-02 新协议接入切换验收

最终四路真实桌面持续压测均超过 1800 秒，通过。这是当前分仓本地构建的结果，未发布或部署新安装包。

## 行为和接口

默认 Desk 使用 `carrier-lanes.switch.v1`：先绑定 WSS，业务可以立即取首帧；后台探测 STUN，失败再按授权尝试 TURN。交互和文件各自保留 YCR1/yamux 逻辑会话，切换载体不重放 HTTP 写操作、不重建桌面业务。专用媒体沿用既有 v2 依赖和重置协议。

```js
const transport = await window[document.documentElement.dataset.productId + '-transport-ready'];
await transport.background;
await transport.switchTransport('websocket'); // 也接受 ws / wss
await transport.switchTransport('stun');
await transport.switchTransport('turn');
console.log(await transport.getTransportState());
```

并发切换有界并返回 busy，不无限排队。返回表示载体确认；本轮验收另行等待新载体真实解码输出，不把 socket OPEN 当作出画。RTC 三角色必须是独立已连接 Peer，bulk 借用 interactive 不算独立 RTC；WSS 组核验三逻辑角色的实际可靠路径。

## 本轮修复

- 网关、Native 和 SDK 增加独立 switch capability 及严格授权、RPC、代次边界；复用 YCR1 的 ACK、保留、补发、去重和 yamux，没有另造可靠传输算法。
- Native 限制每角色当前和替代 Peer 的真实生命周期，旧清理及候选不能跨代影响新角色。交互、文件、媒体按实际路径计费，共享原签名方向桶和 payload 预算。
- 新可切换模式每对 TURN 凭据预约 12 个 allocation，即 2 端乘 3 角色乘 2 代，每端 6 个。固定三角色 TURN 仍为 6、旧 resume 仍为 4、固定 STUN 仍为 0。预约、健康准入、端点准备和安装使用同一授权容量；不提高节点配置总上限，未确认撤权不归还容量。
- 桌面无流回收增加订阅代次栅栏，旧 5 秒清理任务不能关闭后续交接空档。成功升级 HTTP 后才订阅；支持 reopen 的流最多等待 500ms，让旧独占订阅和 SDK guard 真正释放，撤权立即中断，不抢占仍活跃的流。
- 媒体代次发布通知触发及时升级，旧 Peer 不能禁用新 Peer。可靠回落流先解码一帧才允许再升级；升级票据在旧画面仍播放时准备。新模式每条活动媒体流只预取一张短期恢复票据，单次消费、原业务及连接代次绑定、过期丢弃、不持久化或记录票据；401/403 立即关闭。

## 最终 30 分钟结果

| 入口/目标 | 实际秒数 | 切换次数 | 完整轮次 | 大文件双向 GiB | 最大帧间隔 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| edge-global-host | 1832.880 | 1582 | 31 | 30.273 | 827 |
| edge-host | 1800.565 | 1562 | 31 | 30.273 | 734 |
| global-edge-host | 1825.982 | 1591 | 32 | 31.250 | 785 |
| global-host | 1825.664 | 1575 | 31 | 30.273 | 786 |

累计 **6310 次切换**、大文件双向 **122.0703125 GiB**、**12500 次小文件往返**。每路每轮均双向传输 500MiB，并用四并发工作者传输 100 个 4KiB 小文件。每路上传、下载分别覆盖六种有向切换。

四路均保持原业务会话，probeTimeouts、decodeErrors、chunkErrors 为 0，文件逐字节一致。帧间隔门槛一直为 1000ms，最终最大 827ms，没有放宽。TURN 配额拒绝诊断计数为 0。观察器退出 0，无任务所属残留进程。冻结的 Gateway、Native、Desk DLL、Host、APP 输入 SHA256 在结束后逐项复核一致；详见 [数值证据](carrier-switch-30m-20261202.json)。

运行命令：`python .ci-tmp/fast-lanes-20261202/run_case.py cycles --seconds 1800`。
原始证据：`gateway/artifacts/desk-local-20261202T035706455112Z`；运行目录：`gateway/scripts/desk_acceptance/runtime-20261202T035634756834Z`。原始目录包含隔离测试身份，不提交其凭据、数据库或画面。

最新构建随后再次通过 WSS 延迟探测首屏与 RTC 阻断首屏检查，业务保持不变；它们是独立定向检查，不计入 30 分钟时长。

## 失败记录与验证边界

较早轮次真实出现过业务会话关闭、1001 至 1056ms 停帧、媒体刚打开就关闭，以及独立 bulk TURN 握手超时；保留在本地归档，不能当作通过。修复过程中未达到门槛的轮次全部作废，重新计时。源码改变后主动中断的轮次也不计入时长。

本次只证明 Windows x64、受控本地网络与真实桌面下的新模式切换、文件及画面结果，不等同于公网 NAT、所有弱网模型或所有平台发布验收。Native 使用显式 lab-capacity 构建和隔离 DPAPI 测试凭据；标准 connector-http 凭据持久化用例仍有 Windows Credential Manager error 8，本任务未修复它。不能隐藏这个环境差异，也不能声称整条标准 `cargo test --tests` 已通过。未执行的新旧二进制组合不计作真实兼容验收。

Native 库 137 项及严格 Clippy 通过；Desk 引擎库 214 通过、10 项原有条件忽略；宿主真实 DLL 代理回归通过。Go 普通全套及 vet 通过。首次全套 race 中 auth 整包触及默认 10 分钟总时限，其余包通过；auth 以 30 分钟命令时限完整重跑通过，约 1231 秒，没有修改产品超时。后续容量、端点、真实 Allocate 及撤权的定向 race 也通过。跳过和失败项未计作通过。

历史 v1 资产未改；新增能力、RPC 包装、严格 bulk header 与正反向向量单独提供。分仓与单体适配分别保留来源和验证记录。
