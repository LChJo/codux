# T3.6 — Windows 桌面 hosted pane 严格本机重连

> **重启合同交叉引用（2026-12-06）**：旧磁盘 RED（0 vs 1）保留，现合同不要求跨进程输出历史；布局/身份恢复及独立内存 replay 已定向通过，见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)。本报告中的磁盘二选一/待决文字为历史状态；不改变本专项的历史证据及其他门槛。

> **本轮最新（2026-12-06，Windows）**：D5/D8 现有宿主 baseline/keyframe 事务已接通旧 pane；原严格 GAP/BOUNDARY 两项 RED 转绿。最新同一构建产物连续两轮严格父驱动 0（20/20 true），含旧 normal/alt、已有 scrollback 和阅读锚点、历史不应答、全缓冲区 marker 唯一及进程树清理。保留窗口不足或不可信时显式失败，不破坏原 screen。T3.6/G9/Phase 3 不整体勾选；独立磁盘 RED 与其他平台/发布门槛不变。详见末节「既有宿主基线恢复事务」。以下早期 RED 与 raw 增量提案均为历史证据，不构成当前恢复方法审批门槛。


> **上一轮历史结论（2026-12-06）**：历史/live 分流已修复，真实 PTY alt-screen reattach 与历史查询不写 PTY 通过；既存 screen 缺帧和重连边界均仍 RED。最终严格驱动 exit 101（15 项中 13 true/2 false）。现有 raw 历史分页缺少原子绝对水位，normal tail 又是压缩 ANSI；历史增量恢复提案见下方「后继实施」；D5/D8 允许现有 baseline/keyframe 恢复，该次记录时尚未验证，后继本轮已实测（见末节）。下文原记录保留为历史证据，T3.6/G9/Phase 3 不关闭。

日期：2026-12-06（Windows）。**实际 Windows 原生窗口、严格本机 QUIC、desktop host/controller/PTY 联调部分通过。最终严格驱动 exit 101：12 项延迟断言中 11 项为真，唯一 RED 为旧 pane rebind 后断链期间 GAP=0（期望 1）。** 已补齐同会话重连 live、重新 attach 的新 screen baseline/live 和宿主权威证据，但未补齐既存 screen 离线缺帧恢复；不关闭 T3.6、G9 或 Phase 3，Ghostty 尚未实际接入。

## 范围与既有证据

- [本机 transport/serve](phase3-loopback-smoke.md) 已实测通过；不重复对应完整烟测。
- [生命周期回归及独立历史合同核查](phase3-lifecycle-regression.md#6-独立历史合同核查) 保留磁盘 replay 0 vs 1 的严格 RED。该 HITL 与本机重连独立。
- 此处仅使用真实 desktop pane、真实 controller、同机 desktop host runtime 与真实 Windows PTY。完整产品启动、远端设备、移动端、WSL、其他平台、真正 Ghostty 均不在此夹具范围。

## 夹具与运行前隔离

- [桌面测试入口](../../../../apps/desktop/src/app/vt_hosted_loopback.rs) 使用正式 `TerminalPane::pending_with_pty_config`、`attach_pending_session_hosted` 和 `rebind_hosted_controller`，以 GPUI 窗口呈现 pane；不启动 CoduxApp 完整产品入口。
- Desktop/runtime 新增非默认 `smoke-loopback` feature 转发现有 transport feature。显式构造 host/controller 才走 strict factory；host 构造时固定模式，所有 transport restart 仍沿用该模式。默认调用保持生产路径。
- 复用 transport 中 `presets::Minimal`、禁 relay/IP discovery/portmapper/net probes、绑定及广告限制为单个 127.0.0.1 socket；纯 IP ticket 检查和 QUIC hooks 拒绝非 loopback；详见既有 smoke 报告。host register/refresh 为本地配置写入，未调用外部服务。AI history indexer 是本地 worker，未请求 provider；host 终端 manager 无 AI runtime bridge；无 update/WSL/daemon/webview 等产品后台入口。
- [进程观察驱动](../../../../tools/t36-hosted-loopback-observe.py) 启动前检查 cmd AutoRun 不存在，清空继承环境，所有 support/home/temp/project/pairing 数据放在唯一 target 夹具目录。host 仅在显式 smoke mode 使用该 COMSPEC；实际终端仍由生产 PTY 路径创建。配对记录为合成夹具数据并通过真实 host authorization，无真实凭据。网络观测通过 `netstat -ano` 采样测试进程，非 loopback 或观察失败即停止其自有进程树。不是全机抓包。

## 测试判据

首次 attach 记录会话 ID、screen 地址、宿主 created_at/实际引擎及真实输出 BASE；仅关闭旧 controller，直接由宿主 PTY 产生离线 GAP，切换 client 设置 Ghostty 后以新 controller 正式 rebind，验证旧 screen 与 host session 不变、GAP 恰一次，随后 LIVE 和进程内 nonce；再以创建时 Ghostty 偏好构造新的 pane，同 session 真实 reattach，BASE/GAP 恰一次及 AFTER live/nonce，实际客户端 Alacritty/backend-unavailable、宿主 Alacritty 不受影响、设置文件回读 ghostty。完整目标 marker 不出现在输入命令中。清理仅本夹具终端和 transport。所有结果以实际运行日志为准。

## 命令、RED 与复验

仓库根，现存 Windows x86_64 MSVC 工具链（PATH 前置 `C:\Users\Bry\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin`）。没有下载依赖或修改 Cargo.lock。

```powershell
cargo check --locked --offline -p codux --tests --features smoke-loopback
cargo test --locked --offline -p codux --bin codux --features smoke-loopback --no-run
python tools/t36-hosted-loopback-observe.py target/debug/deps/codux-0f92735819769e49.exe
cargo check --locked --offline -p codux --bin codux
```

构建输出给出测试 exe 路径；观察驱动必须使用本轮实际构建产物，不通过默认联网入口启动，也不使用裸 cargo test 执行该隔离用例。Python 以 clean env 启动 `--exact app::vt_hosted_loopback::hosted_loopback_reconnect --nocapture`；最终以 child 退出码、网络观察与完整断言记录共同决定父驱动退出码。

| 实际轮次 | 结果及证据 |
|---|---|
| TDD RED | 先写 test 再 check，初始 PATH 无 cargo（未执行构建）；使用现有绝对 toolchain PATH 后 exit 101，desktop 未定义 smoke-loopback feature（[RED](../../../../target/t36-hosted-red.log)）。 |
| 显式注入后检查、构建 | exit 0，4m42s [feature-on check](../../../../target/t36-hosted-check.log)；exit 0，1m25s [build1](../../../../target/t36-hosted-build.log)。 |
| run1 | PID 115464，host/controller 127.0.0.1:56718/56721、97 次采样/192 socket rows，unsafe=False；实际 BASE=1，旧 rebind GAP=0、新 reattach BASE/GAP/LIVE=1，live marker 出现，nonce 组合判据未通过；先关闭 PTY 再断言时原生回调 panic，child 0xC0000409（3221226505；shell 显示 -1073740791）。保留 [run1](../../../../target/t36-hosted-run1.log)、[网络](../../../../target/t36-hosted-abc58e0f-bcdd-439f-8eca-875ff5f27d03/network.log)。 |
| feature-off | exit 0，22.16s [默认桌面 check](../../../../target/t36-hosted-feature-off.log)，未执行联网产品入口；既有编译 warnings 保留。后续只改测试/观察器，不影响 feature-off。 |
| run2 | 夹具改用每次随机 8 字符 nonce，完整无空白 marker-nonce 组合，避免稀疏 cell 拼接空格歧义；新增第二真实 PTY demux 与 viewport owner 检查。[build2](../../../../target/t36-hosted-build2.log) exit 0。PID 120308，63556/63559，101 samples/195 rows，unsafe=False。nonce 两端通过，GAP 仍 0；GPUI quit 直接结束进程，child exit 0 导致 quit 后断言未执行，**不作为严格通过**。[run2](../../../../target/t36-hosted-run2.log)、[网络](../../../../target/t36-hosted-e5375d21-d84b-408a-b14b-343a08106621/network.log)。 |
| 最终 run3 | 修正夹具结果交接：受控关闭后、quit 前写完整 12 项 assertion manifest 并逐项打印；父驱动拒绝缺失记录或任何 false，同时拒绝网络违规。新增新 screen 首个 live 后 baseline 仍唯一断言。[build3](../../../../target/t36-hosted-build3.log) exit 0，19.97s。child exit 0（GPUI 退出），**观察驱动 exit 101，11 true + 1 false**，准确保留原 rebind RED。详见 [完整输出](../../../../target/t36-hosted-run3.log)、[断言记录](../../../../target/t36-hosted-307b12cf-a4c0-43f1-af30-aabf7b3c852a/checks.json)。 |

## 最终实际证据

夹具 PID 96916，Win32 HWND 0x11a04e8；使用同一真实 host runtime 及真实客户端 controller，第一次 attach 为 fresh create，后一次 pane attach 为 same-session reattach。日志：
[run.log](../../../../target/t36-hosted-307b12cf-a4c0-43f1-af30-aabf7b3c852a/run.log) ·
[network.log](../../../../target/t36-hosted-307b12cf-a4c0-43f1-af30-aabf7b3c852a/network.log) ·
[host/controller runtime-rust.log](../../../../target/t36-hosted-307b12cf-a4c0-43f1-af30-aabf7b3c852a/appdata/Codux%20Dev/runtime-rust.log)。

| 验证 | 实际结果 |
|---|---|
| 首次真实 attach | session `t36-hosted-session`，created_at `2026-12-05T18:18:08.789250600+00:00`，screen 0x1b7548c4ac0，BASE=1；client/host 实为 Alacritty 无 fallback。 |
| 受控断链 | A shutdown，host 记录 peer closed，等待 host offline；仅 host PTY 写入 GAP，实际宿主 snapshot 已含 GAP，旧 pane 未见 GAP。未关 host/PTY；B 使用同一 synthetic device/host ticket，QUIC 重新握手，controller endpoint 复用不等于连接复用。 |
| 原 pane 重连 | 旧 screen 地址不变 0x1b7548c4ac0、仍 Alacritty/fallback none；BASE=1，无重复 seed；GAP=0（RED），LIVE=1 且进程内 nonce、host raw snapshot 均匹配。 |
| 新 pane 正式 reattach | client 创建偏好 Ghostty，实际 Alacritty/backend-unavailable；新 screen 0x1b7548f96c0；同 session id/host created_at/id/运行状态/实际引擎不变。BASE/GAP/LIVE 各 1；AFTER=1、进程内 nonce 连续，live 后旧 3 个 marker 仍各 1。 |
| baseline/keyframe 边界 | runtime trace 02:18:17.272 reattaching=true；02:18:17.276 host baseline chars=673 tail=true screen=true；02:18:17.277 controller buffer=true delivered=true bytes=673。只有一次宿主 baseline、没有另发 `terminal.buffer`，随后 02:18:17.332 新 input；验证实际 raw baseline → 本地仿真 → live 路径。screen=true 表明 host keyframe 随基线生成，**不表示 desktop 应用 screenData keyframe**（该 renderer 刻意忽略独立 screenData）。 |
| viewport / 会话隔离 | 初次、重连、新 attach owner=remote:t36-device、127x23、generation=1；第二真实 session `t36-hosted-other` 收到 OTHER，两个主 pane 未泄漏 OTHER；宿主会话及引擎报告检查先于第二 PTY 创建。 |
| 设置与清理 | 保存文件读回 terminalVtBackend=ghostty，未回写实际 Alacritty；第二 PTY 和主 PTY 经真正 terminal.close 关闭，manager 无运行中 PTY；controller shutdown、host shutdown、GPUI quit；事后检查 PID 96916 已不存在。 |
| 网络 | host 127.0.0.1:62293/controller 127.0.0.1:62296，绑定=广告、discovery=0、relay=disabled；两轮 ticket 与双向实际 QUIC handshake 对端均是这两个端口。99 次 netstat 采样、196 该进程 socket rows，全部 UDP 127.0.0.1，unsafe=False。UDP foreign=*:* 无法由 netstat 证明对端，使用 QUIC hook 补证；只观察夹具进程，不是全机抓包。 |

## 剩余产品行为 RED 与边界

复现一致：旧画面 rebind 在断线期间错过 GAP；恢复 live 并不等于恢复完整画面。静态定位 [pane.rs](../../../../apps/desktop/src/terminal/pane.rs) 的 `restore_hosted_session`：list 找到现有 session 时直接返回 ID，之后仅更新 controller/forwarder 并 resize；本轮实际 trace 只有 terminal.list/viewport.resize，没有 reattach/create 或 baseline 请求。新 pane 的 `attach_pending_session_hosted` 则预注册，再走真正 terminal.create，host 对 reattaching=true 发送唯一 baseline，故能恢复 GAP。

[controller.rs](../../../../apps/desktop/runtime/src/remote/controller.rs) 当前故意只将 payload.data 送入 desktop emulator，忽略 screenData 防止每次 resize keyframe 重复回放。旧 screen 已有 BASE，直接再次 open 或请求完整 tail 会把已显示内容拼接，违反 seed 单一权威与无重复约束。仅重发 resize 也不恢复缺失历史。需单独确定并验证重连的缺帧恢复语义（基线/增量边界、已有 scrollback 与同 screen identity、normal/alt screen、viewport 和 replay 不应答）；可先评估复用现有协议 seq/baseline，不宣称必须扩展 wire。当前不改正式 rebind/renderer/PTY/wire 合同，不以人为注入 baseline 通过。下一步为独立产品接线/恢复设计与严格 RED→GREEN；没有额外环境/签署要求才能重现本机 RED。

既有 [生命周期报告 §2](phase3-lifecycle-regression.md) 的 core baseline 26/replay 4 以及恢复/viewport 测试为同一核心代码证据，未重复；它们证明 `process_replay` 不应答，但本次 hosted baseline 原始字节进入 live 转发，不应把 core replay 通过推广为 hosted 历史查询不应答。此次 cmd 普通屏幕 marker 无 DSR/DA、未覆盖 alt screen，hosted replay 对查询和 alt screen 的安全恢复仍需针对实际路径补验。无跨设备、跨引擎、完整产品启动或跨平台证据。

## 保留缺口

G9/T3.6：独立磁盘历史 HITL（不得注入历史或新增未批准生产落盘），真实重连证据须以运行确认，其他平台/WSL/移动端及完整产品入口未覆盖；T3.5 仍依赖 T2.1；T0.6 和 G3–G6、Phase 2/4/5 与发布确认门槛不变。见 [缺口台账](implementation-gaps.md)。

## 后继实施：历史回放安全修复与既存 screen 增量合同阻塞（2026-12-06）

### 已实施的最小安全部分

- [runtime_terminal.rs](../../../../apps/desktop/runtime/src/runtime_terminal.rs)、[controller.rs](../../../../apps/desktop/runtime/src/remote/controller.rs)：新增内部带 replay 标记的 output frame，沿用既有 `buffer:true` 判别；兼容旧字节回调及 WSL 接口，不增 wire 字段。继续忽略独立 `screenData`，不得叠加 resize keyframe。
- [terminal.rs](../../../../apps/desktop/src/terminal.rs)、[pane.rs](../../../../apps/desktop/src/terminal/pane.rs)、[view.rs](../../../../apps/desktop/src/terminal/view.rs)、[model.rs](../../../../apps/desktop/src/terminal/model.rs)：真实 hosted forwarder 将 frame 送同一有序 model 队列，相邻同类帧才合并，分块保留标记；本地/原 WSL 字节仍 live。历史走 `process_replay`，绕过 UI 层颜色查询应答、通知与实时扫描器；live 仍走原响应路径。没有重建既存 screen、改宿主、清除既存 scrollback、替换 PTY/identity 或新增落盘。
- [model 测试](../../../../apps/desktop/src/terminal/tests/output_protocol.rs)：队列历史/live 边界，normal→alt→normal 模型状态，BASE/GAP/LIVE 各一次，历史 CSI ?996n、DSR/DA 不写测试 writer，live 颜色查询仍写一次。此为 model 级证据，**不限于 core 测试**。
- [原生夹具](../../../../apps/desktop/src/app/vt_hosted_loopback.rs) 和 [严格观察器](../../../../tools/t36-hosted-loopback-observe.py)：原 12 条保持，新增重连期间真实 PTY BOUNDARY、独立第二 PTY 的真实 alt-screen 重新挂载、实际历史颜色查询无输入三条；核对 viewport owner/cols/rows/generation，观察器校验 15 条精确名称而非仅数量。夹具 cmd 执行隔离目录自建批处理实际输出 VT，宿主 raw 观察到查询，非向 pane/协议注入历史。

### 执行记录

从现有 stable MSVC 工具链运行，所有 Cargo 调用 `--locked --offline`；不执行默认联网入口、无下载、无 lock/native/FFI/生产 wire 修改。

| 命令（仓库根，按实际先后） | 结果/完整日志 |
|---|---|
| `cargo check --locked --offline -p codux --tests --features smoke-loopback`（先写测试） | exit 101，新增 model frame/queue 方法未实现（[RED](../../../../target/t36-replay-red.log)）。原 12 条严格运行 RED 保留在上文。 |
| `cargo test --locked --offline -p codux-runtime --lib remote::controller::tests::terminal_output -- --test-threads=1` | exit 0，3 passed（新增类型路由、同 session demux、独立 screenData 仍忽略），[日志](../../../../target/t36-replay-controller.log)。 |
| `cargo test --locked --offline -p codux --bin codux --features smoke-loopback --no-run` | 首轮 exit 0，[构建](../../../../target/t36-replay-build.log)，实际 exe 为 `target/debug/deps/codux-0f92735819769e49.exe`。 |
| `cargo test --locked --offline -p codux --bin codux --features smoke-loopback terminal::tests::output_protocol -- --test-threads=1` | exit 0，12 passed，[model 日志](../../../../target/t36-replay-model.log)。 |
| `python tools/t36-hosted-loopback-observe.py target/debug/deps/codux-0f92735819769e49.exe`（首轮修复后） | exit 101，child 0，11/12 true，只有旧 GAP RED；[日志](../../../../target/t36-replay-native.log)、[manifest](../../../../target/t36-hosted-e7856e88-637a-4a66-80ec-75f3b05bfc82/checks.json)、[网络](../../../../target/t36-hosted-e7856e88-637a-4a66-80ec-75f3b05bfc82/network.log)，PID 115060，69 samples/131 rows，unsafe=False。 |
| 同构建/观察命令（扩大直接 fixture 判据后） | [build2](../../../../target/t36-replay-build2.log) 0；[run2](../../../../target/t36-replay-native2.log) 101，13/15 true，旧 GAP 与 BOUNDARY false；[manifest](../../../../target/t36-hosted-45cef3b8-3d9b-4b5c-892c-738a677932a6/checks.json)、[网络](../../../../target/t36-hosted-45cef3b8-3d9b-4b5c-892c-738a677932a6/network.log)，PID 80644，104/201 rows，unsafe=False。BOUNDARY 宿主 raw stream 重绘累计两次，故改用宿主屏幕 count 作为权威，不降低旧 screen 恰一次断言。 |
| `cargo check --locked --offline -p codux --bin codux` | feature-off exit 0（实际代码），[日志](../../../../target/t36-replay-feature-off.log)。 |
| 同构建/观察命令（最终 oracle） | [build3](../../../../target/t36-replay-build3.log) 0；[run3](../../../../target/t36-replay-native3.log) **101**，child 0，13 true/2 false。 |
| 同 desktop cargo test 参数，将 filter 分别换为 `terminal::tests::pty_binding`、`terminal::tests::render_snapshot`、`terminal::tests::viewport` | 皆 exit 0，7/10/13 passed，[binding](../../../../target/t36-replay-pty_binding.log)、[render](../../../../target/t36-replay-render_snapshot.log)、[viewport](../../../../target/t36-replay-viewport.log)。 |
| 同 runtime cargo test 参数，将 filter 换成 `remote::controller::tests::unregister_terminal_output_stops_forwarding_session_bytes` | exit 0，1 passed，[日志](../../../../target/t36-replay-unregister.log)。 |

### 最终严格结果

[完整 assertion manifest](../../../../target/t36-hosted-8c57b64d-fa7b-481e-b965-5b5c8c0a14cb/checks.json) · [child 日志](../../../../target/t36-hosted-8c57b64d-fa7b-481e-b965-5b5c8c0a14cb/run.log) · [网络观测](../../../../target/t36-hosted-8c57b64d-fa7b-481e-b965-5b5c8c0a14cb/network.log) · [宿主/controller trace](../../../../target/t36-hosted-8c57b64d-fa7b-481e-b965-5b5c8c0a14cb/appdata/Codux%20Dev/runtime-rust.log)。

- 旧 pane 同 screen 0x207138dbca0，BASE=1、GAP=0、LIVE=1；重连开始后宿主实际 PTY 产生 BOUNDARY，宿主 screen=1 而旧 screen=0。未把完整 tail 追加到旧历史，原 RED 未关闭。主会话 created_at `2026-12-05T18:45:46.487382200+00:00`、live nonce、创建时 Alacritty、viewport 127×23 / generation 1 / remote:t36-device 连续。
- 新 pane 同宿主 session 正式 reattach：BASE/GAP/LIVE 各一次，AFTER 一次及 nonce 连续，baseline 792 chars、一次真实 `buffer:true delivered=true`；没有重复 seed；创建时 Ghostty 偏好回退 Alacritty 且设置文件仍为 ghostty。
- 第二真实 PTY 的 OTHER 不串入主 pane。cmd 在真实 PTY 内运行批处理，宿主 alt mode=true、raw query CSI ?996n 存在；使用同 session 正式 reattach 后客户端 alt=true、ALT marker 恰一次（raw tail 559 chars、一次真实 buffer 投递），等候 300ms 后 `TerminalManager::input_snapshot.bytes` 35→35。断言通过，是真实 hosted 历史查询未导致 PTY 输入的证据；不是宣称既有 screen alt 重连或真实 PTY 全部 DSR/DA 均已覆盖。
- 隔离网络：PID 19824，host 127.0.0.1:52787/controller 127.0.0.1:52790，绑定/广告/ticket/握手对端均严格 loopback，relay/discovery 禁用，103 netstat samples/201 rows，unsafe=False。只观察本夹具 PID，不是全机抓包。两会话关闭、manager 无 running PTY、controller/host shutdown、GPUI quit；事后 Get-Process 确认三轮 child PID 均不存在。CIM 子进程树读取被系统拒绝，改用只读 Win32 Toolhelp32Snapshot/Process32FirstW/Process32NextW 检索三轮 PID 及现存父 PID 链，结果无匹配进程（[清理核查](../../../../target/t36-replay-cleanup.log)，exit 0）；没有对用户进程执行杀停操作。

### 既存 screen 安全恢复的最小阻塞与变更提案（未实施）

不是缺少一次 open/resize 调用。正式 [protocol.md](../../../protocol.md#baseline-output) 定义：tail normal-screen data 为压缩 parsed history，tail 的 `bufferEnd` 为原始 PTY 字符绝对水位，而 `offset/bufferLength` 属于传输表示；alt tail 才保留 raw replay。历史 offset 分页明确省略绝对 `bufferEnd`。[terminal_buffer.rs](../../../../apps/desktop/runtime/src/remote/host/terminal_buffer.rs) 非 tail frozen page 仅保存 retained raw text/相对字符长度和非原子的 flush seq；[session.rs](../../../../crates/codux-runtime-live/src/terminal_pty/session.rs) tail 原子取 watermark 后 normal screen 会换成 parsed history；[terminal_state.rs](../../../../apps/desktop/runtime/src/remote/host/terminal_state.rs) 无 viewer 的输出不进入 batch，`outputSeq` 不是离线字节游标，ack 清除更不能恢复其数据。原 raw history ring 会淘汰旧 chunk。

因此无法用当前 wire 同时证明：(a) 旧 screen 已处理的绝对字符位置与 raw 页起止属于同一原子快照；(b) retained 下界未越过该位置；(c) 并发 live 重叠范围精确可裁剪。即使尝试先读 tail 水位再读 raw 页，期间 PTY 可输出或 ring 淘汰（重复字符不可用于可靠对齐），颠倒顺序也一样。normal compact tail 不能按 raw 字符水位切片；整 tail 重放/重建、忽略 screenData 保护的反转、按内容猜 suffix 或在本机夹具注入历史均不满足合同。本项按风险控制保留 RED。

**推荐待确认的最小正式恢复合同**：在现有 `terminal.buffer` 增量模式中，明确同一 session 生命周期的绝对 raw resume 游标（旧协议相对 offset 行为保持），宿主一次原子冻结原始字符区间及 retained 下界/end，返回可校验的原始增量范围（优先复用 `bufferEnd`、`requestId` 和现有失败语义；具体兼容字段需按正式变更批准）。客户端保留已进入同 screen 有序队列的 raw cursor，先注册并暂存实时帧，按原子区间 replay 缺失字符，再按 live frame 的 `bufferEnd` 与字符计数裁剪重叠、按序释放；遇已淘汰、跨 PTY generation 或不连续则显式失败/重试，不清空已有历史或盲回放。正常/alt 原始 VT 状态、批次重叠、重复字符、Unicode、ring 淘汰、历史查询与真实边界都需新增严格 RED→GREEN。该提案不是永久禁止 wire 演进，不需要真实凭据或新测试环境；需用户确认该正式恢复合同再实施。磁盘 output_tail 合同仍是独立 HITL，不新增生产落盘。其他平台、完整产品、WSL、移动端及所有阶段原门槛不变。

## 既有宿主基线恢复事务（2026-12-06）

### 合同、实现与边界

- D5 允许断线重连时按宿主基线重建客户端渲染状态；D8 规定现有 Codux compact ANSI/keyframe 是权威。上一轮 absolute raw resume 是旧 screen **增量附加**的备选设计，并非本轮审批前置，也不是已验证实现。本轮未扩 wire，未改 RingHistory/CaptureReader、生产持久化、宿主引擎选择、依赖或 Cargo.lock。
- [协议 baseline](../../../protocol.md#baseline-output)、[host buffer handler](../../../../apps/desktop/runtime/src/remote/host/terminal_buffer.rs)、[宿主原子 snapshot](../../../../crates/codux-runtime-live/src/terminal_pty/session.rs)：tail 请求先注册 viewer，再取 flush sequence，然后在 output_commit 锁内同时获取 raw history 的 end 和屏幕快照请求。RingHistory 在 [capture.rs](../../../../crates/codux-runtime-live/src/terminal_pty/capture.rs) 以 Unicode scalar 的 chars().count() 累积 total_chars，非 UTF-8 字节数、非 cell 宽度；outputSeq 为每 session 的 flush counter，采样早于 snapshot。正常 tail 的 offset/length 属于压缩表示，alt tail 保留 raw。只将原子 bufferEnd 用于 live 字符区间去重，不拿 compact ANSI 长度当 raw cursor；保留文字完全相同但区间不同的输出。
- [controller.rs](../../../../apps/desktop/runtime/src/remote/controller.rs)：既存 session 恢复注册同 session forwarder 时先设置唯一 requestId 的事务，再向 host 发 terminal.buffer tail（chunkChars=16384）。仅同 requestId/tail 的回复进入共享 TerminalBufferAssembler；分块全部到齐之前不创建渲染帧。按 seq 持有 live，先发送单一 baseline，再按 seq 释放，按 bufferEnd 与 live chars 裁剪已覆盖前缀；重复/过期 reply、重复块及空 data 的独立 resize keyframe 不应用。live 已覆盖则丢弃，向前越过水位、无元数据、序号矛盾、超限或 baseline 失败/10s 未完成均显式报错，封闭失败事务；不自动猜测缺帧。正常 attach/live 历史路径仍保持独立 screenData 防重复保护。
- [runtime_terminal.rs](../../../../apps/desktop/runtime/src/runtime_terminal.rs) 新增内部 baseline frame/恢复注册接口（非 wire）；[pane.rs](../../../../apps/desktop/src/terminal/pane.rs) 仅既存 hosted session rebind 调用，沿用原 session/PTY/viewport/同 pane 与 screen。模型 [model.rs](../../../../apps/desktop/src/terminal/model.rs) 同一有序队列不合并或切分 baseline；锁内先用同实际后端的临时无 responder 候选重建，再比较旧 history 行的位置/cell/wrap 前缀，验证后调用 [headless_screen.rs](../../../../crates/codux-terminal-core/src/headless_screen.rs) 的 replay + replace_visible_with_keyframe + wrapped rows，在现存 screen 上重建。保持旧阅读锚点的绝对保留行坐标（相对 bottom offset 加新增 history 行数），不按文字删重。历史不进入实时查询、通知扫描；replay 不触发 clipboard/BEL。设置变更未热切换既存引擎。
- 保留边界：现有 normal compact tail 受 200,000 字符预算和宿主 remote screen 2,000 行上限；旧历史较长或候选历史前缀不一致时拒绝应用，旧屏幕/阅读位置保留并报告错误。alt 仅在现有 raw tail 从起点完整覆盖 bufferEnd 时重建（不能用 raw 后缀猜测隐藏 primary）。旧 alt → normal 的隐藏 primary 无可校验接口，现实现显式拒绝该情况；保留窗口耗尽后，完全重复行也不能提供跨窗口的绝对逻辑行身份。继续补齐这些边界应优先提供内部可验证 primary snapshot/保留行边界并制定安全重试；真正超宿主保留窗口时需要能保留本地旧历史并校验衔接的正式合同，不将旧 raw 提案当当前普通恢复的前置。当前失败后保留旧渲染、暂停 live（再次重新连接才启动新事务）；未声明任意截断或跨 alt→normal 转换通过。

### 本轮指令与 TDD 证据

全部 Cargo 命令仅 Windows 缓存工具链，`--locked --offline`；未重跑未改的 transport/serve。命令所在仓库根 I:/AI/codux。

| 验证 | 实际结果 |
|---|---|
| `cargo test --locked --offline -p codux-runtime --lib remote::controller::tests::terminal_output_recovery_transaction -- --test-threads=1` | 首轮 RED 101：缺事务方法/内部 frame，[日志](../../../../target/t36-baseline-red.log)；另加矛盾 sequence 断言 RED 101，[日志](../../../../target/t36-baseline-order-red.log) |
| `cargo check --locked --offline -p codux --tests --features smoke-loopback` | 首轮 RED 101：缺模型 baseline 应用方法，[日志](../../../../target/t36-baseline-model-red.log) |
| `cargo test --locked --offline -p codux-runtime --lib remote::controller::tests::terminal_output -- --test-threads=1` | 0，4 passed（分块乱序/重复、过期 id、Unicode/宽字符、相同文本不同区间、并发 live 重叠、矛盾 seq 以及独立 screenData 保护），[日志](../../../../target/t36-baseline-controller-final.log) |
| `cargo test --locked --offline -p codux-terminal-core --lib baseline_rebuild_does_not_emit_historical_transient_events -- --test-threads=1` | 0，1 passed（历史 clipboard/BEL 抑制，live BEL 仍能送出），[日志](../../../../target/t36-baseline-core.log) |
| `cargo test --locked --offline -p codux --bin codux --features smoke-loopback --no-run` | 0，[最后构建](../../../../target/t36-baseline-build-20.log)，实际 exe `target/debug/deps/codux-0f92735819769e49.exe` |
| 上述 exe `terminal::tests::output_protocol --test-threads=1` | 0，15 passed（含正常重建/阅读锚点、保留不足及 alt raw 不足拒绝且原 screen 不变、历史 query 无输入），[最终日志](../../../../target/t36-baseline-output-final2.log) |
| `cargo test --locked --offline -p codux --bin codux --features smoke-loopback terminal::tests::pty_binding -- --test-threads=1` | 0，8 passed，[最终构建及日志](../../../../target/t36-baseline-status-green.log)；新增失败恢复状态不被 Reconnected 清除的 RED 101 [日志](../../../../target/t36-baseline-status-red.log)，出错标题经现有 osc_title 传播，成功新事务才清理失败状态 |
| `cargo check --locked --offline -p codux --bin codux` | feature-off 0，[最终日志](../../../../target/t36-baseline-feature-off-final.log) |

### Windows 原生严格恢复证据

- 历史 RED 仍保留：[原 13/15，父 101](../../../../target/t36-replay-native3.log)。本轮首轮沿用原 15 断言全部 true，[父 0](../../../../target/t36-baseline-native1.log)，GAP=1、BOUNDARY=1。扩展真实 70 行滚动历史与 alt rebind 后，[中间运行](../../../../target/t36-baseline-native2.log) 因关闭 normal PTY 的 fire-and-forget 尚未完成时断开，host 未在期限内观察到 disconnect，child 非零；等待正式 close 完成再断链后 [19/19 父 0](../../../../target/t36-baseline-native3.log)。另轮 [父 101](../../../../target/t36-baseline-native-final.log) 的可见 viewport-only 计数在历史增加后失效；改为逐保留行无交叠读取整个真实渲染缓冲区（更强，不删除断言），[19/19 父 0](../../../../target/t36-baseline-native-checked.log)。
- 最后增设旧 full-buffer 四 marker 各一次断言。一次 [20 true 但观察器 exit 1](../../../../target/t36-baseline-native-20a.log)，原因 Windows 复用 PID 的存量孤儿 parent link 被误计为夹具后代；不结束这些非夹具进程。启动前记录进程快照，排除已存在 parent/name 链；模拟陈旧父 PID 断言通过，继续观察真实自有 cmd/OpenConsole。此前 [20b](../../../../target/t36-baseline-native-20b.log) 也已父 0。
- 最终严格命令：`python tools/t36-hosted-loopback-observe.py target/debug/deps/codux-0f92735819769e49.exe`，两次独立隔离 root，child 仅 `--exact app::vt_hosted_loopback::hosted_loopback_reconnect --nocapture`，真实 Windows PTY、GPUI window；两次 child 0、父 0，**20/20 true**（不接受仅 child 0）。[运行 C](../../../../target/t36-baseline-native-20c.log)：[manifest](../../../../target/t36-hosted-07df5762-5b9b-4f59-9d71-e0692c7a072e/checks.json)、[网络与清理](../../../../target/t36-hosted-07df5762-5b9b-4f59-9d71-e0692c7a072e/network.log)；[运行 D](../../../../target/t36-baseline-native-20d.log)：[manifest](../../../../target/t36-hosted-a7ea9127-3755-43c4-82f7-bd912cf654b3/checks.json)、[网络与清理](../../../../target/t36-hosted-a7ea9127-3755-43c4-82f7-bd912cf654b3/network.log)。
- 最后补齐失败恢复状态不会被异步 Reconnected 擦掉的 RED→GREEN（标题走既有 osc_title）；使用最后实际编译的同名 exe，再连续两轮严格复验 E/F，仍 20/20、child/父 0，24/23 samples、45/43 rows，unsafe=False、remaining={}，历史 58→64 和 query 35→35/36→36 不变。[E 运行](../../../../target/t36-baseline-native-20e.log) · [manifest](../../../../target/t36-hosted-f0f60496-3f97-48c2-ace0-392a5353e842/checks.json) · [网络/清理](../../../../target/t36-hosted-f0f60496-3f97-48c2-ace0-392a5353e842/network.log)；[F 运行](../../../../target/t36-baseline-native-20f.log) · [manifest](../../../../target/t36-hosted-35b35fd4-b165-40cd-af45-42d7880af6bf/checks.json) · [网络/清理](../../../../target/t36-hosted-35b35fd4-b165-40cd-af45-42d7880af6bf/network.log)。以上 E/F 为最终产品代码证据，C/D 仍保存。
- 两轮旧 BASE/GAP/LIVE/BOUNDARY 各 1，宿主 BOUNDARY=1，旧 screen identity / 创建 Alacritty / session created_at / 一致 shell nonce / owner、cols、rows 与 generation / 第二 PTY 隔离 / 持久 Ghostty 偏好不变。新 pane Ghostty 请求回退 Alacritty，重新 attach 后 BASE/GAP/LIVE 各 1 且 AFTER 实际输出正常。原有历史 58 行 → 64 行，最早 viewport cells 完全一致，阅读锚点 offset 58 → 64、cells 完全一致。真实新 alt reattach query 输入字节 35→35，旧 alt rebind GAP 与旧 marker 各 1、同 screen/engine/session，输入 36→36。
- 严格隔离：观察器 clean env、独立 project/support/home/temp/pairing、cmd AutoRun 不存在的预检；宿主绑定/广告、ticket 候选、dial 和 QUIC 双端地址全部 127.0.0.1，discovery=0、relay=disabled；C/D 各 24/23 次 netstat 采样、45/43 条 socket 行（仅 loopback 本地绑定，UDP 对端由 QUIC trace 验证），无 unsafe；不是全机抓包。两轮自己的 controller、host、真实 PTY 和窗口受控关闭；进程快照记录 root + 两个 cmd.exe + 两个 OpenConsole.exe，最终 remaining={}，无 user 进程被停止。

### 不关闭整阶段

普通可保留窗口内的 Windows 旧 pane 恢复子场景通过；超留存/隐藏 primary 转换、安全重试的未覆盖边界见上。独立磁盘 output_tail 严格 RED 0 vs 1 仍待用户决定收敛重启范围或另批受限持久化，不注入历史/不新增落盘。本轮未覆盖完整产品入口、跨设备、WSL、移动端、其他适用平台、Ghostty native/跨引擎。T3.5←T2.1、G3–G6/T0.6、Phase2/4/5 与发布用户确认不变。T3.6/G9/Phase 3 保持开放，详见 [缺口台账](implementation-gaps.md) 和 [生命周期报告](phase3-lifecycle-regression.md)。

### 文档/模型同步

本轮的 desktop、runtime、terminal_core 现有 Harness model 描述和对应源码证据增量更新，不改模块/关系身份；[model validate](../../../../target/t36-baseline-harness-model-validate.json) exit 0。限定 10s sync status 等待返回 REQUEST_TIMEOUT（[原请求](../../../../target/t36-baseline-harness-sync-status.json)），原 requestId e49c2bd5-b689-4415-9c08-b3e38a77a1b7 [查询](../../../../target/t36-baseline-harness-request-status.json) 显示 scanning-source 1472/47424，未取得可用新 epoch/scoped sync 回执。仅记录本轮范围，未重启全局审查/更改环境或声称同步成功；辅助同步保持 pending，后续在已有扫描完成后按本轮范围提交 scoped verify，不阻断实际测试证据。

## 隐藏 primary 恢复与同会话有界重试（2026-12-06）

**本 Work 在完整宿主保留窗口内的两项缺口已完成 Windows 严格验收；不是整个 T3.6/G9/Phase 3 通过。** 上一节 E/F（20/20、父/子 0）及更早 GAP/BOUNDARY RED（11/12、13/15，父 101）均为历史实测，保留不覆盖。权威前一结果：`work_result:partner_run:action_f7b853dd-d3f5-4dbf-94c3-7d36de28183b:COMPLETED`。本轮只实施 D5/D8 已确认的恢复链；未重跑未变更的 transport/serve、未改正式 wire、未新增依赖/Cargo.lock/生产持久化、未接 Ghostty native/FFI。

### 一、实现及安全边界

- [core worker/engine](../../../../crates/codux-terminal-core/src/headless_screen.rs)：缓存的 Alacritty 0.26.0 `Term::inactive_grid` 私有，公开 `grid()` 仅返回活动网格，`swap_alt()` 会改变保存光标、keyboard mode stack、selection 与 damage，不能借临时切屏读取。由现有真实 VTE Handler 的 DEC 1049 进入分支（包括分块和 synchronized update）复制实际 primary Grid（含阅读 offset）；在 alt 内跟随 Alacritty 的 inactive-grid resize/reflow/history cap；正常退出/重置清理。直接 keyframe 切屏路径同样维护副本。worker 顺序命令 `primary_history()` 只返回 primary 历史的顺序行（每行规范化 cell 样式/Unicode/软换行编码）与 display offset，不调用切屏/滚动/PTY responder，不产生 clipboard、BEL、通知或查询应答。副本只在 alt 生命周期内存在；不作 native snapshot 持久化或 wire 表示。
- [model](../../../../apps/desktop/src/terminal/model.rs)：旧 alt→候选 normal 时，锁内对比旧隐藏 primary 与临时 normal 候选的保留历史行前缀（逐位置比较带样式行和 wrap flag，而非 suffix 或按重复文字去重）；候选缺历史/内容不同/无法读取则拒绝。验证通过才重建现存 screen，offset 非零时加新增历史行数，保持阅读锚点。普通 normal/alt 原保护保留，alt raw 未完整覆盖原子 end 仍拒绝。历史 replay 不走实时查询/通知。
- [内部确认 gate](../../../../apps/desktop/runtime/src/runtime_terminal.rs)、[controller](../../../../apps/desktop/runtime/src/remote/controller.rs)、[pane](../../../../apps/desktop/src/terminal/pane.rs)、[view](../../../../apps/desktop/src/terminal/view.rs)：requestId/代次独立，完整组装只发送带 in-process acceptance gate 的候选，不提前释放 held/live；model 验证并应用成功才确认。互斥 gate 将候选应用与取消串行化，替换/超时/失败后的迟到候选不能再安装。controller 确认后检查整批 held 的 watermark/sequence/连续区间再释放；矛盾 batch 不释放部分前缀。已覆盖/过期 live 由原子 raw end 及 seq 协调（Unicode scalar，不用 compact 长度或文本猜测）。失败清空该代 held/assembler，保留最后已校验的 screen/history，model 显示 recovery 错误、停 live；同 session 首次失败后 250ms 发起一次新 requestId 的 tail 事务，每次最多 10s 等待，包括模型确认。成功才恢复 live；两次失败终止，不无限重试，不重新 open/close shell，不改变 identity、偏好或 viewport。旧 forwarder 先注销再安装新恢复注册，旧 timer 只能作用于所属代次。此预算针对重连恢复事务；已正常恢复后的后续独立实时流错误仍安全停机，不承诺无限自愈。
- 严格夹具 [vt_hosted_loopback.rs](../../../../apps/desktop/src/app/vt_hosted_loopback.rs) 与 [父观察驱动](../../../../tools/t36-hosted-loopback-observe.py)：保留原 20 条，追加 8 条。真实已有 alt pane 先在线回 normal，生成 70 行历史、BASE 与 shell 环境 nonce，滚到历史锚点，再进入第二个 alt；断线后真实 cmd 脚本返回 normal 并输出 GAP；设置仅测试、仅显式 smoke-loopback 的一次性截短候选历史，使真实 model 前缀拒绝，不伪造宿主历史、不改正式 wire；BOUNDARY 在重连窗口输出，新事务真实通过，LIVE 验证原 cmd 环境 nonce，新 pane 走正式 attach 同会话。失败标题与旧 alt 快照一致性独立断言；成功必须恢复 normal、锚点、BASE/GAP/BOUNDARY/LIVE 各一次、session/创建时间/真实 shell/原 screen/创建时引擎/viewport、设置偏好与新 pane。父驱动检查 manifest 完整名称集合及每项严格 true，child 0 单独不算通过。

### 二、RED→GREEN 与复现命令

全部使用 Windows 现存工具链（PATH 补现有 `%USERPROFILE%\.cargo\bin`），Cargo `--locked --offline`，未下载或安装。下列日志保留实际失败与复验。

| 命令 / 测试 | 实际结果及证据 |
| --- | --- |
| `cargo test --locked --offline -p codux --bin codux --features smoke-loopback hosted_baseline_restores_hidden_primary_history_and_anchor -- --test-threads=1` | RED 101，完整候选仍被 alt→normal guard 拒绝，[RED](../../../../target/t36-hidden-model-red.log)；GREEN 0，1 passed，[日志](../../../../target/t36-hidden-model-green.log)。 |
| `cargo test --locked --offline -p codux-terminal-core --lib hidden_primary_observation_is_read_only -- --test-threads=1` | RED 101 缺观测接口，[RED](../../../../target/t36-hidden-core-red.log)；GREEN 0，[日志](../../../../target/t36-hidden-core-green.log)。扩展覆盖 split CSI、synchronized batch、resize/reflow/cap、历史 query/OSC52/BEL 无副作用。 |
| `cargo test --locked --offline -p codux-runtime --lib terminal_output_recovery_transaction -- --test-threads=1` | RED 101，缺应用确认 gate 和 poll，[RED](../../../../target/t36-retry-controller-red.log)；后续通过。 |
| `cargo test --locked --offline -p codux-runtime --lib terminal_output_recovery_rejects_entire_inconsistent_held_batch -- --test-threads=1` | RED 101，held 前缀提前释放，[RED](../../../../target/t36-held-batch-red.log)；整批验证后通过。 |
| `cargo test --locked --offline -p codux-runtime --lib remote::controller::tests::terminal_output -- --test-threads=1` | 0，9 passed/0 failed/0 ignored，[最终日志](../../../../target/t36-retry-final-controller2.log)。同会话拒绝→重试成功、迟到 request/held-live、旧 gate cancel、跨原 10s timer、失败两次停止、整批不连续拒绝及正常分块/Unicode/重叠。 |
| `cargo test --locked --offline -p codux-terminal-core --lib -- --test-threads=1` | 0，144 passed/0 failed/0 ignored，[最终日志](../../../../target/t36-hidden-final-core.log)。真实解析器 Handler 直接受影响，覆盖既有 parser/replay/snapshot 合同。 |
| `cargo test --locked --offline -p codux --bin codux --features smoke-loopback terminal::tests::output_protocol -- --test-threads=1` | 0，16 passed/0 failed，[最终日志](../../../../target/t36-hidden-final-output.log)，含重复 Unicode/软换行、不同历史拒绝保留旧 alt、正确恢复 anchor、历史无 PTY 查询。 |
| `cargo test --locked --offline -p codux --bin codux --features smoke-loopback terminal::tests::pty_binding -- --test-threads=1` | 0，8 passed/0 failed，[最终日志](../../../../target/t36-hidden-final-binding.log)。 |
| `cargo check --locked --offline -p codux --bin codux` | 默认 feature-off 0，[日志](../../../../target/t36-hidden-final-feature-off.log)。 |
| `cargo test --locked --offline -p codux --bin codux --features smoke-loopback --no-run` | 0，[最终构建](../../../../target/t36-hidden-final-build.log)，本轮实际 exe `target/debug/deps/codux-0f92735819769e49.exe`。 |
| `git diff --check` | 0，[日志](../../../../target/t36-hidden-diff-check.log)。 |

### 三、严格 Windows 原生真实 PTY 复验

命令（两次独立 root / 同本轮最终 exe）：

```powershell
python tools/t36-hosted-loopback-observe.py target/debug/deps/codux-0f92735819769e49.exe
```

| 轮次 | 父/子退出与完整断言 | 实际网络采样与清理 |
| --- | --- | --- |
| C | 0/0，**28/28 true**，[运行](../../../../target/t36-hidden-native-final-c.log) · [断言](../../../../target/t36-hosted-1110da8a-f6fd-4889-85a1-fd3b0ded209a/checks.json) | 32 samples / 60 socket rows，unsafe=False，remaining={}，[网络](../../../../target/t36-hosted-1110da8a-f6fd-4889-85a1-fd3b0ded209a/network.log) |
| D | 0/0，**28/28 true**，[运行](../../../../target/t36-hidden-native-final-d.log) · [断言](../../../../target/t36-hosted-579de283-9ad3-48ee-bb0e-8d895d8197a3/checks.json) | 31 samples / 59 socket rows，unsafe=False，remaining={}，[网络](../../../../target/t36-hosted-579de283-9ad3-48ee-bb0e-8d895d8197a3/network.log) |

过程 26/26 扩展运行（尚未加入最终 reattach/偏好两项）：[首次](../../../../target/t36-hidden-native-first.log)、[A](../../../../target/t36-hidden-native-final-a.log)、[B](../../../../target/t36-hidden-native-final-b.log) 均严格 0；最终 C/D 才作为 28 项验收证据。两轮 C/D 原普通 normal history 58→64、anchor cells 相同，旧 alt 恢复 input 36→36、新 alt 历史查询 35→35。新 alt→normal 场景原 primary **总行数 87→93**，anchor cells 与 wrapped rows 相同且 offset 加新增行数；首次失败可见且旧 alt snapshot 完全相同；恢复及新 pane 四 marker 各一次、原 session created_at、shell nonce、原 screen 与 Alacritty fallback report、viewport 一致，Ghostty 偏好保存读回仍为 ghostty。真实 PTY 输入 155→181（仅主动 BOUNDARY 命令 26 字节）；后续 LIVE 命令字节数外，新 pane 历史 replay 无额外写入。第二会话隔离及原正常 reattach 的 20 项全部保留。

显式 `smoke-loopback`；观察驱动 preflight 验证 cmd AutoRun 缺失、独立 support/home/temp/project/pairing，live 期间仅采自有新进程树 socket，检查实际绑定、广告候选/ticket、QUIC 对端均 127.0.0.1，禁 relay/discovery/portmapper；不等同全机抓包。wildcard/非 loopback/观测异常立即停止自有树。C/D 受控 close PTY（manager 无 running）、shutdown controller/host、GPUI quit，观察树 remaining={}，未结束用户进程。未执行默认联网产品入口，不重跑 transport/serve。

### 四、剩余边界及最小后继

- 完整窗口内本次两项已验证；超留存不能用重复文字判断绝对身份。2026-12-06 已用三组既存运行实际核验：line 组重复行 + 2k 行窗口截断被错误接受（`accepted-truncated`，旧 BASE 消失、旧历史行身份被同形新行替代，父 101）；unicode/alt 组安全拒绝（父 0），但 unicode 缺当前 reflow 证据、alt raw 不完整。三组 28/28 不含 retention，且运行早于当前 reflow/ack/attempts 源码与驱动；详见 [超留存专项报告](phase3-retention-boundary.md)。源码链：[parsed_history_data](../../../../crates/codux-terminal-core/src/headless_screen.rs#L1246) 的行窗口、[terminal_buffer_window](../../../../apps/desktop/runtime/src/remote/host/terminal_buffer.rs#L157) 的 `has_previous=offset>0`/`truncated=false`、[apply_hosted_baseline](../../../../apps/desktop/src/terminal/model.rs#L302) 的位置比较。现有字段不能证明第一条保留行的绝对身份；不能把结果概括为“超限一律安全拒绝”。若缺旧前缀或 alt 原始尾部不完整，当前仍安全拒绝并保留旧画面；但重复行 + 行窗口截断会绕过位置比较。后继最小方向：先把 line 转为安全拒绝并补模型测试，再让宿主 tail 元数据如实反映行/字符截断；真正恢复超留存时再确认绝对行身份/reflow/alt raw 合同。本 Work 不扩 wire，不索取泛化授权。
- 独立磁盘 output_tail 严格 RED 0 vs 1 仍待用户选择（不新增落盘并收敛重启验收，或另批受限输出持久化合同）；未注入历史、未持久化含 input_history 的 DTO。此 HITL 不阻断本项。
- 完整产品入口、真实跨设备、WSL、移动端、其他平台、跨引擎及 Phase 4 性能/内存验收未覆盖，特别是 alt 持有 Grid 副本的开销待原性能矩阵。Phase 1 Windows-only 不推广；G3–G6/T0.6、T2.1/T3.5、Phase 2/4/5 与发布用户确认保持。T3.6/G9/Phase 3 不勾选。无新决策要求适用于本项已完成的安全层。

### 五、超留存既存产物核验（2026-12-06）

[超留存专项报告](phase3-retention-boundary.md) 已对三组既存运行做只读对账：

| case | 结果 | 子/父 | 关键证据 |
|---|---|---|---|
| line | `accepted-truncated`、`safe=false` | 0 / **101** | 旧 `BASE` 1→0，总行数 523→2000（历史 500→1977）、anchor 500→1977；wire `hasPrevious=false`、`truncated=false`，候选 1,994 行 `RPT`；28/28 不含 retention |
| unicode | `rejected-unchanged`、`safe=true` | 0 / 0 | 200k 字符上限绑定，capped 199,274 chars 无 `BASE`；当前 reflow 字段/文件缺失，不能证明当前 oracle 通过 |
| alt | `rejected-unchanged`、`safe=true` | 0 / 0 | raw tail `startOffset=54`、`hasPrevious=true`，`BASE` 0；安全拒绝，无恢复 |

三组运行都早于当前 reflow/ack/attempts 源码与驱动；当前二进制已被 build4 覆盖，build5 无成功记录。模型级 `hosted_repeated_retention_boundary_requires_row_identity` 在当前代码上仍 FAILED 101。T3.6/G9/Phase 3 保持未勾选；下一有界 AFK 为完成 build5、用当前二进制/驱动重跑三组，并先把 line 转为安全拒绝。


### 当前有界模型安全修复（2026-12-06）

[超留存报告 §11](phase3-retention-boundary.md#11-2026-12-06-有界模型安全修复当前-work) 已完成原 2k 行重复行模型 RED→GREEN、完整 primary history/anchor/隐藏 primary 的拒绝原子性及完整窗口重复行/Unicode/wrap 正例；最终 feature-off hosted 9/9、controller 6/6、重连 1/1 和 host cap 1/1。未重跑原生三组；低于上限的实际留存/字符截断的行身份不可区分有实证，不能宣称超留存全部安全或恢复成功。现有 wire 不改义；原子历史起点证明及真实恢复的行身份/reflow/alt raw 合同仍待确认。磁盘、平台/设备、性能、发布门槛及 T3.6/G9/Phase 3 开放不变。

### 当前修复原生专项（2026-12-06）

[超留存报告 §12](phase3-retention-boundary.md#12-2026-12-06-当前修复原生专项复验六个全新隔离夹具) 记录两次实际构建及六个全新 Windows GPUI→pane→controller→host→PTY loopback 夹具：最终 line/unicode/alt 均原实质断言 28/28、专项 rejected-unchanged、两代独立 ack Err、父/子 0/0；完整窗口的 normal/hidden-primary 与 retry Err→Ok 正例仍可达。加强 test-only oracle 后独立回读完整 primary/hidden-primary、底部全网格、wrap 与锚点相等；Unicode 真实 reflow 127→147→127 列、1765→935→1765 行、generation 2→3→4。首轮 Unicode 部分完整窗口 LIVE=0（父101）必须保留，且 Unicode 宿主存在 U+FFFD，不能宣称端到端字符无损；两项后继局部 AFK 未解决。全部自有进程树清理与 loopback 通过。旧 line 2k 历史 RED 现已有原生拒绝证据，但低于2k不可区分反例、真实恢复合同、独立磁盘 RED、其余平台/设备/产品及所有阶段发布门槛保持；T3.6/G9/Phase3 未关闭。
### LIVE 与 Unicode 定向修复（2026-12-06）

[§13 定向修复与严格证据](phase3-retention-boundary.md#13-2026-12-06-live-与-unicode-定向诊断修复) 是上段两项局部 AFK 的当前后继。实际 attach 的 compact replay 游标丢失及 hidden cursor keyframe 位置缺失均由可复现 LIVE 覆盖反例 101→0；新 hosted pane 复用关联 baseline/ack/held/live 水位，隐藏 cursor 位置与可见性分离。原 §12 首轮精确瞬时顺序不可从历史日志倒推，保留其父101。两个最新新隔离 Windows 原生父/子0、28/28，关联 end8446→live8712，宿主与 pane 底部 cells/wrap/cursor 相等，normal/hidden-primary/一次有界retry/无历史额外 PTY 输入仍通过。Unicode 原始 ingress 645 个 literal U+FFFD，隔离夹具按 Unicode 行写后完整源序列=ingress=wide，FFFD0，严格 retained 后缀与跨 read 解码通过；独立 decoder 混合非法/合法半截反例亦转绿。最终 feature-off 与模型/核心/解码相关测试全绿。原历史证据不改；不泛化其他 shell/平台或超留存真恢复。低于2k历史身份合同、独立磁盘 RED、完整产品/跨设备/WSL/移动端/跨引擎/适用平台及后续发布门槛保持；T3.6/G9/Phase3 未关闭。
