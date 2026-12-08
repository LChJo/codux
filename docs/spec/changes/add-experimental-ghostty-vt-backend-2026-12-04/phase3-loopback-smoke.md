# T3.6 — Windows smoke-only 严格 loopback transport / serve

日期：2026-12-06（Windows 本机时间）；HEAD `fe7606f8fdab7b5a305e01438d516b763337339b`。使用现存 x86_64-pc-windows-msvc Rust 1.97.0、iroh 1.0.2、iroh-blobs 0.103.0，全部 Cargo 命令 `--locked --offline`。

**结论：最终代码的两个显式隔离 smoke 均实际退出 0，原协议断言全部到达并通过。初版网络观测违反严格隔离，已停止、定位并显式禁用 portmapper 后通过复验。T3.6 仍未勾选，G9 / Phase 3 保持开放。** 默认 N0 联网的两个原命令没有运行；本机直连不等于跨设备、桌面真实远端 pane、重连、跨平台或跨引擎验收。

## 1. 静态预检与隔离合同

已回读 [tasks T3.6](tasks.md)、[design D5/D6](design.md#d5-作用范围与宿主权威)、[生命周期报告](phase3-lifecycle-regression.md)、[G9](implementation-gaps.md#g9--phase-3设置持久化与创建路径接线backend-setting-需求落地点) 及前序只读证据 `work_result:partner_run:action_dab2111c-ba68-4d45-934f-fe66a1491f49:COMPLETED`。启动前确认默认 N0 + relay/DNS + online() 和 Unix 夹具仍存在，已有工作树变更保留。

| 隔离面 | 最终实现及有效检查 |
|---|---|
| 明确 opt-in | agent 转发非默认 `smoke-loopback` feature；仅隐藏 smoke 命令的辅助工厂使用 `connect_host_smoke_loopback` / `connect_controller_smoke_loopback`，常规 `run_host` 显式传 false；普通工厂和公开生产 connect 同样传 false，编译 feature 本身不改变普通调用。 |
| endpoint builder | `presets::Minimal`（不是 N0）、`RelayMode::Disabled`、`clear_address_lookup()`、`clear_ip_transports()`、仅 `bind_addr((Ipv4Addr::LOCALHOST,0))`；显式 `PortmapperConfig::Disabled` 及 `NetReportConfig::minimal()`。无 DNS/pkarr/其他发现服务，跳过 `enable_local_discovery`、relay `online()`、宿主 relay URL 必填。 |
| 有效配置 | `verify_smoke_endpoint` 要求恰一个非零端口的 127.0.0.1 socket、零 lookup 服务、空 home relay status，广告地址与实际绑定严格相等。逐端输出检查结果；不是只凭未出现外联日志。 |
| 候选/连接 | 真实 host EndpointTicket 解析后在拨号前拒绝空地址、relay、非 127.0.0.1、零端口及自定义地址；候选 relay URL 必须为空。EndpointHooks 检查每次显式拨号以及双方已建立连接的实际 remote path；出现非 loopback 拒绝并记录。 |
| blob/辅助端点 | host Router 与 controller Router 复用相同的已检查 Endpoint，不额外调用默认 factory；blob 显式 ticket 拨号有同一 hook，之后 downloader 以已获知 endpoint ID 连接（日志 addresses={}），无 discovery 而且实际 handshake 均为相同 loopback 端口。controller 测试池与生产池独立。未调用普通 daemon web-test listener 或 web tunnel 外部目标。 |
| Windows 夹具 | 隔离 TEMP 下预建 agent 数据目录、真实项目目录及 AI 项目目录；原生 cmd.exe /D /Q + CR 输入，`echo codux-terminal-^ok`，输入及启动命令不含连续 marker，避免原样回显误判；宿主已有 TerminalManager 的 Alacritty responder，不改 PTY。保留整份 envelope，校验 terminal.created 的顶层 sessionId 与 payload.id 一致，匹配同一 session 的输出和 closed；8 秒整体 deadline。临时 git 仓库自带纯测试 user.name/email，不依赖真实用户配置。 |
| 生产边界 | N0 endpoint_builder、relay 配置及 online() 分支继续原行为；默认 feature-off 实际编译/transport 单测通过，未联网运行普通入口。未增加依赖、未改 Cargo.lock、未改 PTY/wire DTO/session identity/backend 设置/输出落盘、未引入 Ghostty native/FFI/ghostty-vt。 |

本轮 host 真实 pairing 握手按原合同旋转/记录隔离测试凭据、校验 hostId/deviceId/token 并激活；不把首连 ticket 及同进程的配对成功解释为配对 QR、重连 candidate 或跨设备测试。所有显式执行的连接使用真实纯 IP EndpointTicket/BlobTicket；未新增生产配对合同。

额外核查：iroh `socket.rs` 中 net_report run 遇空 relay map 即返回（约 799 行），但初始 bind 后会调用 `port_mapper.update_local_port`（约 948–961 行）。portmapper 0.19.1 `lib.rs` 的 `update_local_port`（约 593–625 行）会启动 mapping task，而不是仅记录端口。因此只配置禁 relay 并不充分，必须显式禁 portmapper。最终 `iroh/src/portmapper.rs` Disabled 分支不创建真实 portmapper client；net_report 禁可选 HTTPS/captive portal probes，空 relay map 不启动报告探测。

## 2. 实测命令与环境

仓库根运行，真实 agent binary（不是 stdio/manager 替代）。以下两条命令原样执行：

```powershell
cargo run --locked --offline -p codux-agent --features smoke-loopback -- smoke transport
cargo run --locked --offline -p codux-agent --features smoke-loopback -- smoke serve
```

由 [进程观测驱动](../../../../target/t36-loopback-observe.py) 启动（`python target/t36-loopback-observe.py transport final`、`python target/t36-loopback-observe.py serve final`），分别创建工作区 `target/t36-loopback-{transport|serve}-final-sandbox` 内独立 TEMP/TMP、HOME/USERPROFILE、APPDATA/LOCALAPPDATA。PATH 前置现有 MSVC toolchain bin，CARGO_HOME/RUSTUP_HOME 使用现有缓存，`CODUX_IROH_DISABLE_LAN_MDNS=1` 双保险，`GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_GLOBAL=NUL`。测试协议内 token 均为一次性/合成测试值，无真实帐户凭据；memory 提取 config={}、空隔离索引，不调用外部 provider。本机进程运行期间按 agent PID 反复 `netstat -ano`，任一非 loopback 本地地址、非 loopback TCP 对端、隔离违规日志即停止。UDP 的 netstat foreign 列为 *:*，对端由实际 QUIC 路径 hook 与明确 ticket 校验提供证据；该观测是进程 socket 采样，**不是全机包捕获或企业级防火墙证明**。

| 最终实测 | 状态与实际地址 | 完整记录 |
|---|---|---|
| transport | exit **0**；PID 75968；host 127.0.0.1:52085/controller 127.0.0.1:52088；3 次采样，unsafe=False；双端实际路径均 loopback；真实收到 host.info payload 的 marker `codux-agent-transport-ok`。 | [stdout](../../../../target/t36-loopback-transport-final.stdout.log) · [stderr](../../../../target/t36-loopback-transport-final.stderr.log) · [网络/环境/退出码](../../../../target/t36-loopback-transport-final.network.log) |
| serve | exit **0**；PID 2728；host 127.0.0.1:64786/controller 127.0.0.1:64789；42 次采样，unsafe=False；控制及 blob ALPN 的所有实际握手均对应这两个 loopback 地址；真实 PTY marker `codux-terminal-ok`，最终 `codux-agent-serve-ok`。 | [stdout](../../../../target/t36-loopback-serve-final.stdout.log) · [stderr](../../../../target/t36-loopback-serve-final.stderr.log) · [网络/环境/退出码](../../../../target/t36-loopback-serve-final.network.log) |

## 3. Serve 原断言对应表（最终 stderr 的逐域完成标记）

| 原行为 | 实测判据 |
|---|---|
| pairing + host.metrics | matching hostId/deviceId、非缺失 token 并成功激活；metrics 有 sampledAtMillis。 |
| file list/mkdir/write/read/delete | entries 存在，mkdir 后真实目录存在，write/read 内容 codux-agent，delete 后目录消失。 |
| blob read/write | host 发布 ticket，controller 下载 bytes = codux-agent；controller 发布 blob-write，宿主下载并写实际文件、协议读回内容一致；两个方向显式 ticket/ID-only downloader QUIC 路径均通过 hook。 |
| project add/remove | 真正临时目录注册到 project.list，匹配路径和 ID；删除后列表消失。 |
| terminal create → input → output → close | 真实 reply 顶层 sessionId 和 payload.id 匹配；输入中不含完整 marker，匹配同 session 的流式输出累积得到 codux-terminal-ok；closed 返回同 ID。使用现有 host VT responder，非本地代替测试。 |
| git status/invoke/read/worktree | 临时仓库 isRepository、untracked≥1、stage≥1、commit 后 staged=0、branch=feature、diff result 字符串存在、worktree.list 非空并 create 后计数增长。真实 commit 仅在本次临时夹具仓库，未提交 Codux 工作树。 |
| ai.stats / ai.state | projectId 对应，sessions 数组存在；state 返回正确 projectId。 |
| memory.read / extract | read summary op 和 result 存在，空 provider/索引下 extract op 匹配。 |
| ai.session | unknown session detail 返回原要求 Session not found. 错误。 |

所有原 asserted domain 已完成；无新增 ignore/skip，无断言降级。对 terminal identity/marker 做了更严格检查。

## 4. RED、停止与复验记录（不覆盖失败）

| 轮次 | 结果/处理 | 证据 |
|---|---|---|
| transport TDD RED | exit 101，先写地址拒绝及有效端点测试，缺少 helper 编译失败。 | [RED](../../../../target/t36-loopback-red.log) |
| preflight 实现迭代 | 前两次 exit 101（host if 分支变量/返回值及 controller relay_url 局部绑定编译错误）；第三次 exit 0，2 passed。 | [1](../../../../target/t36-loopback-preflight.log) · [2](../../../../target/t36-loopback-preflight-2.log) · [3](../../../../target/t36-loopback-preflight-3.log) |
| agent TDD RED/GREEN | 先写 Windows 防回显夹具测试：exit 101 缺 serve_terminal_fixture；实现后 exit 0，1 passed。 | [RED](../../../../target/t36-loopback-agent-red.log) · [GREEN](../../../../target/t36-loopback-agent-green.log) |
| transport run1 **隔离 RED** | 虽然收到真实 marker、两 Iroh 端点直连，但 OS 采样另见 PID 123712 的 `0.0.0.0:65161`、`0.0.0.0:65167`，立即触发 STOP；PowerShell 进程句柄未可靠取到退出码（空值，不能追认为 0）。UDP wildcard 不证明实际外部目的地址，亦不能证明没有尝试网关探测；故整轮不采信为隔离通过。追查发现 portmapper bind 时 update_local_port 可启动映射任务；显式禁用 portmapper/可选报告探测。 | [stdout](../../../../target/t36-loopback-transport-run1.stdout.log) · [stderr](../../../../target/t36-loopback-transport-run1.stderr.log) · [STOP 网络记录](../../../../target/t36-loopback-transport-run1.network.log) |
| 禁 portmapper 后预检 | 首次附加 net_report API 检查发现该 API 不在现有 feature 下公开，exit 101；保留明确 builder 配置与有效绑定/lookup/relay 检查，复验 exit 0、19 passed。未启用新依赖或额外 iroh feature。 | [编译失败](../../../../target/t36-loopback-transport-tests-final.log) · [最终预检](../../../../target/t36-loopback-transport-tests-final2.log) |
| transport run2 | Python observer 启动 cargo 裸命令未找到 exe（WinError 2，未运行 agent）；改为现有工具链绝对路径。 | [环境记录](../../../../target/t36-loopback-transport-run2.network.log) |
| transport run3 | exit 0，PID 118424，49749/49752，3 samples，unsafe=False；只见 127.0.0.1。 | [stdout](../../../../target/t36-loopback-transport-run3.stdout.log) · [stderr](../../../../target/t36-loopback-transport-run3.stderr.log) · [network](../../../../target/t36-loopback-transport-run3.network.log) |
| serve run1 | exit 1，pairing ticket 写入失败（OS 3，隔离 data_dir 尚未建）；61070/61073 均 loopback，95 samples unsafe=False。检查正式 daemon 会先 ensure_data_dir；smoke 预建目录。 | [stdout](../../../../target/t36-loopback-serve-run1.stdout.log) · [stderr](../../../../target/t36-loopback-serve-run1.stderr.log) · [network](../../../../target/t36-loopback-serve-run1.network.log) |
| serve run2 | exit 1，pairing/metrics/file/blob/project 已过，terminal.created 的 sessionId 位于 envelope 顶层，而 smoke 丢弃 envelope；61009/61012，26 samples unsafe=False。修复仅 smoke 接收夹具，校验顶层 ID 与 payload.id、同 ID output/closed，不改 wire。 | [stdout](../../../../target/t36-loopback-serve-run2.stdout.log) · [stderr](../../../../target/t36-loopback-serve-run2.stderr.log) · [network](../../../../target/t36-loopback-serve-run2.network.log) |
| serve run3 | exit 0，全域验证和 terminal marker；62539/62542，62 samples unsafe=False；最终双命令再复验见 §2。 | [stdout](../../../../target/t36-loopback-serve-run3.stdout.log) · [stderr](../../../../target/t36-loopback-serve-run3.stderr.log) · [network](../../../../target/t36-loopback-serve-run3.network.log) |

## 5. 直接受影响的局部回归及变更文件

| 命令 | 实际结果 |
|---|---|
| `cargo test --locked --offline -p codux-remote-transport --features smoke-loopback --lib -- --nocapture` | exit 0；19 passed / 0 failed / 0 ignored [log](../../../../target/t36-loopback-transport-tests-final2.log) |
| `cargo test --locked --offline -p codux-agent --bin codux-agent --features smoke-loopback host::tests -- --test-threads=1` | exit 0；5 passed / 0 failed / 0 ignored（28 filtered） [log](../../../../target/t36-loopback-agent-host-tests-final.log) |
| `cargo test --locked --offline -p codux-agent --bin codux-agent --features smoke-loopback smoke::tests -- --test-threads=1` | exit 0；1 passed / 0 failed / 0 ignored（32 filtered） [log](../../../../target/t36-loopback-agent-smoke-tests-final.log) |
| `cargo check --locked --offline -p codux-agent --no-default-features` | exit 0；默认功能关闭构建 [log](../../../../target/t36-loopback-default-check-final.log) |
| `cargo build --locked --offline -p codux-agent --no-default-features` | exit 0；默认功能关闭真实链接构建（只构建、未启动） [log](../../../../target/t36-loopback-default-build-final.log) |
| `cargo test --locked --offline -p codux-remote-transport --no-default-features --lib` | exit 0；19 passed / 0 failed / 0 ignored [log](../../../../target/t36-loopback-default-transport-tests-final.log) |

局部测试 TEMP/TMP 为工作区 `target/t36-loopback-build-temp`。前一 PowerShell 命令包装函数误把自动变量 args 当参数，实际只有 cargo usage，虽退出 0 不计为测试；正确命令均另存 -final.log。未重复整套 desktop 或之前的生命周期用例。Cargo.lock git diff 为空，受影响代码 git diff --check 退出 0。

- `crates/codux-remote-transport/src/iroh_link.rs`：显式模式分支、隔离 endpoint/pool、有效配置/地址/握手检查及 2 个新增定向单测。
- `crates/codux-remote-transport/src/lib.rs`：非默认 feature 下显式 smoke 工厂，普通工厂保持原调用。
- `crates/codux-remote-transport/Cargo.toml`、`apps/agent/Cargo.toml`：非默认 feature 声明/转发。
- `apps/agent/src/smoke.rs`：专用工厂入口、实际收到 marker 检查及 PID 观测；保留之前 PTY responder 修复。
- `apps/agent/src/host.rs`：普通 daemon 与 smoke 构造分流、隔离 Windows 夹具、协议 envelope 严格匹配、逐域完成标记、1 个新增定向测试，生产 handler/wire 不变。
- 本报告、[原生命周期报告](phase3-lifecycle-regression.md)、[缺口台账](implementation-gaps.md)、[任务表](tasks.md)；工作区 target 下本次新日志与测试夹具。保留先前全部证据与工作树改动。

## 6. 残余范围与门槛

- 只闭合 **Windows 本机 feature-on transport/serve smoke 支线**。原无 feature 的 N0 联网 smoke 仍未执行（禁止外部服务）；没有把其写为通过。
- 正式桌面远端 pane、真实断线/重连/reattach、移动端、WSL、其他适用平台、跨引擎互通、native init-failed 与完整产品入口仍非本轮验证。
- 磁盘 output_tail 严格双进程 RED（marker=0 vs 1）原样保留；独立 READ 合同分析已有证据（无已批准生产跨进程尾部持久化合同），本轮未扩大为输出持久化，不覆盖其结论。
- T3.5 仍依赖 T2.1；T3.6、G9 / Phase 3 不关闭，G3–G6/T0.6/Phase 2/4/5 原门槛及发布用户确认不变。未下载/安装、启动 WSL、使用真实凭据、提交/推送/发布 Codux、改变权限或工作区绑定。初轮 wildcard 风险和实际停止记录严格保留，不宣称所有历史运行均满足隔离。


## 7. 后继当前历史 proof 网络补证（2026-12-06）
原 §1–6 的 transport/serve 全域 smoke、旧 RED 与 feature-off 回归原样保留，未重跑/放宽普通 smoke。本次 [phase3-history-proof-loopback.md](phase3-history-proof-loopback.md) 使用全新合成 target 根及正式 serve 配对授权（不使用恒 true），真实 host.info V1 和关联 terminal.buffer 经原 127.0.0.1 显式 smoke 工厂、共享 dispatcher 生成真实短 PTY 原子完整 V1，经过真实 Iroh 到生产 Rust headless 安装；明确拒绝未配对请求已存在历史、无版本/不支持版本。三个定向测试实际各1 PASS / exit0，应用进程/PTY Job 自然关闭，双端有效路径和 PID socket 采样见 [结构化读回](../../../../target/t36-history-proof-loopback-20261206/verification.json)。非全机包捕获，未启动 product main 或默认 N0；真实 controller 的网络同次 ack/held-live 和完整消费者负例仍待补验（offline current runtime 构建180s超时）。真实新旧设备、G9/T3.6/Phase3及原平台/发布门槛不关闭。


## 8. 后继 desktop controller 实际网络恢复提交（2026-12-06，本机子范围 PASS）
当前 controller 同次严格本机网络补证见 [历史证明专项 §5](phase3-history-proof-loopback.md#5-后继当前-desktop-controller-同次严格本机网络安装及安全拒绝2026-12-06本子范围-pass) 与 [verification.json](../../../../target/t36-controller-loopback-20261206/verification.json)。当前 runtime smoke-loopback offline locked exit0（100.13s，构建 Job 另有收尾）；最终同次真实短 PTY、V1 按实际 controller 关联请求经正式授权 dispatcher、wire live 先到未交付、生产 headless 实际安装于 recovery_ack.apply 内、controller poll 成功再唯一释放；两 marker 各一次，mark/ack 效果各1。5类受控响应差异×旧/新 headless=10场均明确拒绝，前后画面相同、无成功 ack/mark、各2次有界失败；非真实旧端、非 GPUI loading/显示验收。最终 libtest 1 PASS/0 FAIL/exit0，observer exit0；42个自有 socket 样本及实际双向127.0.0.1路径，shell/wrapper/terminal.closed 0、Job total6 active0 terminated0、6身份消失。首轮 functional 1 PASS 但 conhost active1、observer RED 及二轮 preflight RED 原样保留。无生产代码/依赖/FFI/留存变化、不重跑旧矩阵；只释放本机 controller/headless 子项，真实设备、像素几何、平台与阶段门槛独立保留，T3.6/G9/Phase3 不关闭。
