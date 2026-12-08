# Phase 1 / T1.3 B2：Windows agent 普通 PTY 冒烟诊断与复验

> 日期：2026-12-04；工作区 `I:/AI/codux`；基准 HEAD `fe7606f8fdab7b5a305e01438d516b763337339b`。
>
> **结论：Windows B2 本地通过，可关闭该子缺口；T1.3/G7 仍开放（macOS B3 未执行）。** 仅修复 hidden smoke 入口/夹具，不改生产 PTY、协议、VT worker、依赖、设置或集成路线。非 Ghostty 产品或发布批准。（2026-12-05 更新：按 Windows-only 新标准 T1.3/G7 已通过，见 §9；本行为当时判定。）

## 1. 范围与前置证据

- [独立回归报告](phase1-regression.md) W1–W6、§6：三库 472 项、桌面 binary 319 项已通过，1 项既有 ignored；W2 原桌面 lib 入口失败（101）、B1 技术勘误已完成；W3/W5 原 agent smoke 两次失败（1）。本轮保留全部历史，不重复 B1 修正。
- [实施记录](phase1-implementation.md) T1.1/T1.2 及 [tasks.md](tasks.md) T1.3 要求原三组回归全部通过、无新增 ignore/skip、Windows 与 macOS 各一轮。用户批准纯 Alacritty Phase 1 独立先行，不放行 T0.6，也不提前开始 Phase 2/3。
- 初始 git status 只有三份前序 core 文件改动、未跟踪表征夹具和 Spec 目录；smoke 与 PTY 源文件初始 Git diff 为 0。Cargo.lock、三份前序 core 文件及夹具的原始 SHA256 与前序报告 §2 一致。原 smoke SHA256：`daefb4b68768f54123c7ec69e9ca706a6eaa8d59bcb3bb659813745c22a28aa5`。

## 2. 可信本地环境与普通命令核查

| 项 | 实测/检查 |
|---|---|
| 系统 | Microsoft Windows NT 10.0.26200.0，64 位；Rust host x86_64-pc-windows-msvc |
| 工具链 | 既有 `C:/Users/Bry/.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin`；rustc 1.97.0 (2d8144b78 2026-07-07)，LLVM 22.1.6；cargo 1.97.0 (c980f4866 2026-06-30)；仅当前进程 PATH 增加目录及 CARGO_NET_OFFLINE=true。既有 MSVC/SDK 可用，实际构建成功 |
| shell | 系统 cmd.exe 10.0.26100.1、Windows PowerShell 10.0.26100.5074；本机未发现 pwsh.exe 命令。cmd 的 HKCU/HKLM Command Processor AutoRun 项查询未观察到值；不读取 shell profile 内容或更改系统配置 |
| 正常文本（非 PTY 对照） | 系统 `cmd.exe /d /c "echo codux-agent-pty-ok"` 输出 `codux-agent-pty-ok`，退出 0；系统 `powershell.exe -NoProfile -NonInteractive -Command "Get-Command printf ..."`（找不到时 exit 1）未找到 printf、退出 1；`powershell.exe -NoProfile -NonInteractive /C "Write-Output codux-agent-pty-ok"` 输出目标文本、退出 0。仅证明当前无 profile 的命令解析与 shell 普通输出能力，不外推实际 profile |
| ConPTY 本地材料 | target/debug 与 target/debug/deps 的 conpty.dll SHA256 均为 `c46dcd04f52b97f6a8cf53e8f547c85a821660bed18de2b3344afcd4a8389ad6`，OpenConsole.exe 均为 `47828c3fe080212f69dfdb39ab3673170fcc7445924c76fe003cefd18247dd5d`（与前轮及隔离 HEAD vendored 文件一致）。只确认相邻文件一致，不宣称实际加载路径已动态跟踪 |

所有 Cargo 命令均带 `--locked --offline`，未下载、安装、启动 WSL/其他平台或外部 CI；仅本机普通命令输出与已有规定测试。

## 3. 调用链、假设与定向实测

**静态核查（与动态事实分开）**：

1. [main.rs](../../../../apps/agent/src/main.rs) 的 hidden Smoke 分发至 [smoke.rs](../../../../apps/agent/src/smoke.rs)；原 `run_pty_smoke` 以 `LocalPtyDriver::create` 运行 `printf codux-agent-pty-ok`，事件 sink 为 no-op；每 20 ms 轮询 RingHistory，3 s 内没有目标文本则失败并尝试 kill。CLI 成功 println / 失败 exit 1，不经过新增 VtEngine。
2. [PTY lib.rs](../../../../crates/codux-terminal-pty/src/lib.rs)：Default mode Windows shell 默认 powershell.exe；command 使用 /C，Unix 使用 -lc。真实 portable-pty 创建子进程、Windows Job attach；reader 将实际读出的字节转成文本放 RingHistory 后发布 Output 事件；snapshot 从 RingHistory 原样取回；waiter 等待 child 并发送 Exit；kill 为实际 Job terminate，不是模拟。
3. 本地 locked portable-pty 0.9.0 源码 `src/win/psuedocon.rs` 的 CreatePseudoConsole 使用 INHERIT_CURSOR 等正常启动标志。既有 [windows_job.rs](../../../../crates/codux-terminal-pty/src/windows_job.rs) 真实进程树夹具以 HeadlessTerminalScreen 和 responder 处理正常 ConPTY 启动查询。原 smoke 没有终端消费者来回答这些查询；W3/W5 原始 snapshot 包含普通启动/查询控制序列与光标位置查询，未显示子进程文本。假设 H1：缺少正常消费者应答使启动/输出停滞；H2：POSIX printf 与默认 Windows shell 的选择不适配。二者都属于 smoke 夹具边界，是否为本轮实际原因须比较验证。

**动态 red → green（测试先于修复）**：从工作区根新增 `smoke::tests::pty_smoke_observes_command_output`，真实调用同一 smoke 函数；每个变体执行的命令均为：

```powershell
cargo test --locked --offline -p codux-agent --bin codux-agent smoke::tests::pty_smoke_observes_command_output -- --exact --nocapture
```

| 次序 | 变体 | 实际结果 |
|---|---|---|
| D1 red | **仅新增回归测试，原 smoke 不变** | 退出 101；0 passed / 1 failed / 0 ignored / 31 filtered out，3.04 s；`PTY smoke output not observed`，raw snapshot 与 W3/W5 相同，仅启动/查询序列 |
| D2 隔离变量 | 仅选择 Windows 原生 cmd.exe + echo，仍无消费者 responder | 退出 101；0 passed / 1 failed / 0 ignored / 31 filtered out，3.03 s；raw snapshot 与 D1 完全相同。合法 Windows 命令本身不足以使 PTY 显示输出 |
| D3 green | 保留原生命令；仅给 smoke 事件输出连接已有 Alacritty 屏幕 responder | 退出 0；1 passed / 0 failed / 0 ignored / 31 filtered out，0.05 s |
| D4 最终形态 | 应答分支限定 Windows，Unix 仍用原 printf 与轮询；成功路径校验实际 kill，测试核对 snapshot 中真实目标文本、非空 terminal ID | 退出 0；1 passed / 0 failed / 0 ignored / 31 filtered out，0.04 s；rustfmt 定向检查退出 0 |

D1/D2 的错误原文核心（Rust debug 转义）：

```text
PTY smoke output not observed: "\u{1b}[1t\u{1b}[6n\u{1b}[c\u{1b}[?1004h\u{1b}[?9001h"
```

**根因置信度**：H1 高（同一合法普通命令，唯一功能差异为 smoke 接入已有 responder，失败→通过；活跃 PTY 输出仍走原 RingHistory；原始启动查询、依赖源码和既有 fixture 三者一致）。其中具体单个查询是唯一阻塞点仍未逐项拆分，不宣称证明了 ConPTY 内部实现细节。H2 高置信度为命令可移植性缺陷（无 profile 的 PowerShell 找不到 printf，Windows cmd echo 实测正确）；不能断言原实际 PowerShell profile 一定没有自定义 printf，也不能将未应答前的直接阻塞归为 shell 命令错误。未触碰生产路径，无迹象需要在本 Work 修改生产 PTY 行为。

## 4. 独立未重构 HEAD 基线（真实运行）

本机具备可信 HEAD 源码与离线依赖，因此实际补做独立基线，不把静态 diff 或历史测试计数冒充旧 agent 运行。使用 `git archive --format=zip HEAD` 导出完整跟踪源码，解到工作区忽略目录 `target/tmp/phase1-pty-baseline-fe7606f8-74aa477a/source`，设置该子进程独立 `CARGO_TARGET_DIR=.../build`，不切换分支、不创建 Git worktree、不修改 HEAD 或主工作树，不使用历史未核验二进制。将 HEAD vendored conpty.dll / OpenConsole.exe 复制到该隔离 build/debug，相邻材料哈希见 §2。

- 导出 commit：`fe7606f8fdab7b5a305e01438d516b763337339b`。工作区当前 Cargo.lock 与隔离版换行归一化后完全一致；隔离版 Cargo.lock、smoke.rs、旧 core headless_screen.rs/lib.rs、PTY lib.rs/windows_job.rs 分别与 HEAD blob 归一化换行后完全相同（导出/工作区换行导致原始字节哈希差异，不是逻辑或依赖差异）；旧 core 的 headless_screen.rs SHA256 `90e5da18777e2604d5b739066c3af5f0d018cc6c73c6710a2c4447412785f26d`；原 smoke SHA256 与 §1 初始源码相同。
- 在隔离 source 根实际执行 `cargo run --locked --offline -p codux-agent -- smoke pty`，使用相同 Windows/Rust/本地依赖，独立编译成功（5m 29s），总用时 333.35 s；**执行退出 1**，不是构建失败。旧 agent exe SHA256 `c7d38bf4fd2aca48f44a47765caec783e02ccae1dd4746486727350236f6db65`。
- 实际原始失败行：
```text
error: PTY smoke output not observed: "\u{1b}[1t\u{1b}[6n\u{1b}[c\u{1b}[?1004h\u{1b}[?9001h"
```
- 原始命令日志：[cargo-smoke.log](../../../../target/tmp/phase1-pty-baseline-fe7606f8-74aa477a/cargo-smoke.log)，SHA256 `d41fd512808bf56744b650b41b0bb596c2e7e229b35d387eb236a4914c6ffedc`。完成后未见 cargo/rustc/codux-agent 仍运行；仅尝试清理本轮唯一隔离目录下新建 source/build/zip，宿主策略拒绝该删除命令，未执行删除、未绕过；隔离产物与日志仍在忽略目录，主工作树不受影响。基线运行未另行采样短寿命子进程。

**结论**：实际未重构基线与 W3/W5/D1 的失败现象完全一致。结合原 smoke/生产 PTY 链无新 VT 引擎，证据支持问题是已存在的 smoke 夹具问题，不是 Phase 1 抽象直接引入的行为退化。此对照限本机普通启动/文本场景，不替代全部跨平台行为等价验证。

## 5. 最小实现与真实输出判据

唯一代码改动 [apps/agent/src/smoke.rs](../../../../apps/agent/src/smoke.rs)：

- Windows smoke 显式选择 cmd.exe 与正常内建 `echo codux-agent-pty-ok`，适配现有 /C；非 Windows 默认 shell/printf 路径保持。
- Windows smoke 在 create 前建立 Output 事件队列，避免漏掉快速启动输出；session 创建后使用实际尺寸建立现有 `HeadlessTerminalScreen::new_with_responder`（默认 Alacritty，scrollback 0）。只把真实的 Output 字节 feed 给 screen；其正常终端查询 reply 通过同一 session.write 写回。不存在手工注入目标标记、人工伪造历史、模拟 shell 或替换 driver 的路径。
- **通过条件没有放宽**：仍只看真实 PTY 的 `session.snapshot()`（RingHistory）中的目标文本，保留 3 s deadline；20 ms 等待输出事件/轮询，成功路径检查 `session.kill()` 返回值并保留 terminal ID。超时仍返回失败并尝试 terminate。测试直接调用同一入口，断言返回 snapshot 含目标文本及非空 ID。测试未标记 skip/ignore，不修改现有任何测试。

`run_transport_smoke`、`run_serve_smoke`、生产 LocalPtyDriver/ConPTY/Job、VT worker/Alacritty/Ghostty、协议及依赖未修改。引擎仅作为 smoke 中正常终端消费者，不将系统 PTY 替换为仿真层。

## 6. 最终实际命令、结果、清理

| 项 | 实际命令 | 结果 |
|---|---|---|
| F1 | D4 定向 agent 测试 | 退出 0，1 passed / 0 failed / 0 ignored / 31 filtered out（明确的单测试定向验证；既有测试未改/未新增 ignore） |
| F2 | `cargo run --locked --offline -p codux-agent -- smoke pty` | 退出 0，显示目标文本与 terminal ID；构建 9.75 s；本次 PowerShell 5 输出展示转义处理不准确，F3 以原始字节回读消除歧义 |
| F3 | 同一原命令（Python subprocess 原字节捕获与只读进程观察；不写入任何测试输入） | 退出 0，明确观察真实目标文本，缓存构建 1.75 s。见下方原始字节 |
| F4 | `cargo test --locked --offline -p codux-terminal-core -p codux-terminal-pty -p codux-runtime-live --lib` | 退出 0；core 142/0/0 (0.03 s)，pty 4/0/0 (0.07 s)，runtime-live 326/0/1 (2.67 s)，合计 **472 passed / 0 failed / 1 既有 ignored / 0 filtered out**。原 Job 真实子进程树清理测试、core responder/固定夹具、runtime 测试均通过 |
| F5 | `rustfmt --edition 2024 --config skip_children=true --check apps/agent/src/smoke.rs`；`git --no-optional-locks diff --check` | 退出 0 / 0，仅既有 core LF→CRLF 提示 |
| F6 | 前轮 `cargo test --locked --offline -p codux --bin codux`（B1 已确认入口） | **前轮实测** 319 passed / 0 failed / 0 ignored / 0 filtered out，退出 0。本轮没改共享库或桌面路径，仅 agent smoke，未重复 B1 验证；不伪造本轮桌面运行 |
| F7 | macOS 三组规定回归 | **未执行**，无退出码或测试计数、无获准原生环境（B3）。非失败后忽略；仍是独立完整验收缺口 |

F3 原始 stdout（Python bytes repr，转义仅表述正常启动控制序列）：

```text
b'\x1b[1t\x1b[6n\x1b[c\x1b[?1004h\x1b[?9001h\x1b[1;1H\x1b[?7l\x1b[?7hcodux-agent-pty-ok\r\n\nterminal=ed835d23-1b10-4217-bb47-b7cf0ae29c3c\n'
EXIT: 0
OBSERVED_DESCENDANTS: {26296: ('codux-agent.exe', 106452, 1796379564.1995933)}
OBSERVED_STILL_ALIVE: []
```

- F2 前后按进程名/PID 差集观察到 4 个候选：两 conhost 后续已退出；剩余 OpenConsole 108820 与 powershell 116800 经 psutil 只读父进程核对均属既运行的 Codux.exe PID 70852，非本次 agent，未干预。
- F3 以 Python psutil 对实际 Cargo 进程树采样，观测到 agent PID 26296；命令退出后该观测对象不再存活，0.7 s 后候选进程差集无输出；短寿命 shell/console 未必能被轮询捕捉。成功路径实际 kill 返回 Ok，Job 清理单测通过；未单独记录自然 child exit code（不能把 smoke CLI 退出 0 冒充独立 child exit code）。三库结束后按候选 agent/test binary 名检查未见本轮 agent 或 PTY 测试进程仍运行。未清理无关进程。
- 构建输出仅正常 MSVC linker 提示及既有 unused/dead code 警告，无实际失败。F4 与前轮 W1 数量相同，不重复累加；本机规定集有 791 项通过证据（472 三库复验 + 319 前轮桌面），另新增 1 项定向 smoke 单测及原真实 CLI smoke 通过；1 个既有 ignored（owner_probe_child），无新增 skip/ignore。

## 7. 交付边界与阶段结论

- 新增本报告；仅更新 [implementation-gaps.md](implementation-gaps.md) G7、当前摘要和变更记录，[tasks.md](tasks.md) T1.3 状态及 [phase1-regression.md](phase1-regression.md) 后续注记。保留 B1 原 101 与补验 319 证据、W3/W5 原退出 1、完整原验收门槛、G1–G15 及原任务框，仅 T1.1/T1.2 已勾选。
- B2 本机真实验证闭合；B1 已由主控勘误并关闭；B3 仍缺 macOS 原生运行。需要用户提供/授权可用的 macOS 原生环境、可信现存依赖与 Rust/SDK/linker 后执行 T1.3 的三组回归（含桌面 binary 与修正后真实 PTY smoke）。本 Work 不需扩大生产代码变更范围的决策。
- **T1.3/G7 不关闭、不勾选**；完整要求仍为原覆盖、全部通过、无新增 ignore/skip、双平台真实记录。Windows 成功不替代 macOS。G3 Debian 10、G4 Windows Ghostty 生产构建路线、G5 macOS Ghostty 双架构及签名公证、G6/T0.6 不受影响；Phase 2/3 未开始、发布仍按 Spec 另行用户确认。Alacritty 默认、系统 PTY 保留、Ghostty 实验及设置集成未开始。（2026-12-05 已按 Windows-only 标准修订为通过，见 §9；本条为 B2 当时的判定。）

## 8. 回读与变更边界核验

- 文档写入后逐字回读：tasks.md 除标题状态与 T1.3 执行状态两行外完全一致；29 个任务框仍仅 T1.1/T1.2 勾选，T1.3 验收/依赖/内容/回滚原文不变。G1–G15 顺序完整，G7 以外各 GAP 段字节不变，G7 原放行条件不变；原独立回归报告全文作为前缀保留（含 B1 技术勘误、W2/W3/W5 历史）。
- SHA256 回读核对 12 个原始文件（含 Cargo.lock、前序 core 三文件及夹具、生产 PTY/Job、原实施报告/design/proposal/spec）不变；新 smoke.rs SHA256 `1805cee45d2878a3841607eec182b246feabed418086dc61994f6001f732869f`。Git 已跟踪差异仅前序三份 core 与本轮 smoke.rs；未跟踪仍为原 core fixture/Spec 目录。新增报告及三个状态文档的相对链接分别 12/25/6/28 个均可解析（按报告/台账/tasks/原回归报告顺序）。
- 本轮本地程序化核对 `DOC_WRITE_AND_READBACK=0`、`TASK_CONTRACT_UNCHANGED=0`、`FINAL_SCOPE_VERIFY=0`，仅表示实际交付物、状态与边界检查通过，不代表完整 T1.3 或外部验收通过。

## 9. 最新状态注记（2026-12-05）

- B2 诊断与修复事实不变：原 smoke 失败、D1–D4 对照、隔离未重构 HEAD 基线退出 1、修复后 F2/F3 退出 0 及 F4 复验均保留为原始记录。
- 2026-12-05 用户明确修订 Phase 1/T1.3 平台验收范围为仅 Windows（Windows 规定回归通过即视为通过，不验证其他平台）。据此 T1.3/G7 在 Windows-only 范围通过并勾选；B3 macOS 原生回归记为未执行并已从本阶段必需验收范围移除，不视为通过。
- 本注记不改变 B2 的技术结论，也不适用于 Ghostty native PoC、T0.6 技术路线或后续发布；T0.6 与 G3/G4/G5/G6 仍未放行，Phase 2/3 未启动。
