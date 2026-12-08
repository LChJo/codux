# T2.7 ConPTY / resize 专项回归

日期：2026-12-07（UTC 12-06）。**Windows x86_64 vendored ConPTY 与 PowerShell 实测通过。** Vim、tmux、老 Win10 内置 ConPTY、Linux/macOS 待测试。Alacritty 仍是默认 VT 后端，Ghostty 仍为实验后端，feature 默认关闭。

依据：[tasks.md T2.7](tasks.md)、[design.md §4、U9](design.md)、[核心](phase2-engine-core.md)、[应答](phase2-responder-events.md)、[恢复](phase2-keyframe-recovery.md)、[拦截](phase2-interception.md)。本次只验收具备条件的 Windows 路径，不关闭其他平台实测缺口，不构成发布授权。

## 1. 测试入口和运行方式

新增 `crates/codux-terminal-pty/src/windows_job/resize_tests.rs`，由 Windows x64 的 PTY 单元测试入口调用。

- 复用 `spawn_local_pty` 创建真实 OS PTY 与 Job。启动无 profile 的 Windows PowerShell 5.1，输出合成哨兵，不读取用户终端历史。
- 每次测试复制当前测试 exe 和仓内 `conpty.dll`、`OpenConsole.exe` 到独立 UUID 目录。开启 feature 时再复制固定 Ghostty DLL。通过 `GetModuleHandleW` / `GetModuleFileNameW` 核对实际加载的 ConPTY DLL 路径；通过正式 `HeadlessTerminalScreen::new_with_backend` 断言实际引擎等于请求引擎，禁止将回退视作 Ghostty 通过。
- 复用 `LocalPtyProcessHandle::resize` 调整 OS PTY，再调用 screen 的网格 resize，与 runtime-live 的 resize 顺序一致。reader 持续读取 ConPTY 输出，转交 screen 的 live process；查询应答从原 writer 回写 PTY。突发期间也处理已到达的输出。
- PowerShell 通过独立目录中的 step 文件接收阶段信号，打印实际 `[Console]::WindowWidth` 和 `WindowHeight`。检查快照中的尺寸哨兵、网格范围、光标相对位置、软换行、历史内容和稳定性。
- 脚本有 60 秒到期保护。写 stop 哨兵后，使用 test-only `QueryInformationJobObject` 轮询 active process 数，确认关闭前 active=0 且 shell exit=0；不调用 kill 或会终止 Job 的 `wait_exit_code`。失败时释放本夹具，超时触发 Job 关闭保护，不计自然清理通过。

仅新增 PTY crate 的 `ghostty-vt = ["codux-terminal-core/ghostty-vt"]` feature 透传、测试和 test-only Job 查询。未改生产 PTY 路径、引擎代码、Cargo.lock、依赖版本、协议 DTO 或设置键。没有提交、推送、发布，没有下载或重建 native，没有启动 WSL。

## 2. 环境与固定材料

Windows 25H2（build 26200.7462），Rust/Cargo 1.97.0，host `x86_64-pc-windows-msvc`，PowerShell 5.1.26100.7462。所有 Cargo 命令均在仓库根执行，含 `--locked --offline`。

| 材料 | SHA-256 |
|---|---|
| 固定 `bin/ghostty-vt.dll` | `ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6` |
| 固定 `lib/ghostty-vt.lib` | `718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227` |
| 仓内 x64 `conpty.dll` | `c46dcd04f52b97f6a8cf53e8f547c85a821660bed18de2b3344afcd4a8389ad6` |
| 仓内 x64 `OpenConsole.exe` | `47828c3fe080212f69dfdb39ab3673170fcc7445924c76fe003cefd18247dd5d` |

固定 DLL、import library 哈希同 T2.2。环境记录见 `environment.log`。测试不修改系统设置或桌面，无全局键鼠输入。

```powershell
$native = (Resolve-Path "docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install").Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
```

本机 Cargo 不在 PATH，实际使用 `$env:USERPROFILE/.cargo/bin/cargo.exe`。下表使用等价的 `cargo` 表示。

## 3. 命令和结果

日志和同名前缀的退出码保存在 `target/t27-conpty-20261206/`，文件后缀分别为 `.log` 和 `.exit`。

| 前缀 | 命令 | Exit | Passed / failed / ignored |
|---|---|---:|---|
| pty-off-final | `cargo test -p codux-terminal-pty --locked --offline -- --nocapture` | 0 | 5 / 0 / 0 |
| pty-on-final | `cargo test -p codux-terminal-pty --locked --offline --features ghostty-vt -- --nocapture` | 0 | 5 / 0 / 0 |
| check-off | `cargo check -p codux-terminal-core --locked --offline` | 0 | 不适用 |
| check-on | `cargo check -p codux-terminal-core --locked --offline --features ghostty-vt` | 0 | 不适用 |
| core-off | `cargo test -p codux-terminal-core --locked --offline` | 0 | 152 / 0 / 0 |
| core-on | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt -- --include-ignored` | 0 | 223 / 0 / 0 |
| final-grid | `cargo test -p codux-terminal-pty --locked --offline --features ghostty-vt powershell_conpty_resize -- --nocapture` | 0 | 1 / 0 / 0 |

PTY 两套全量均包含原 `closing_pty_terminates_shell_and_detached_descendants` 和 process-tree fixture，另含新 resize 夹具。原进程树测试的主动终止是其专门验收项，不属于 resize 夹具的自然清理。PTY 子进程重复执行单个 resize 测试的汇报不重复计数；两套 PTY 和两套 core 的 doc-tests 均为 0 项、exit 0。

Core 默认 152 项同 T2.5 基线，feature-on 223 项同基线。包含 `ghostty_core_native_config_and_dimensions` 及两引擎的 resize burst、resize state、alt-screen resize 原夹具。Windows native 专项直接覆盖扩大 active area 不拉回 scrollback 的语义。PowerShell 真机夹具补充 OS PTY 与 VT 网格联动验证。

### 3.1 RED → GREEN

测试先写，保留原始结果。新增 Job 观测方法只在测试编译时存在。

| 前缀 | Exit | 结果 |
|---|---:|---|
| red | 101 | 默认定向测试 E0599：缺少 `active_processes`；未执行测试 |
| green-off1 | 0 | 同命令补最小 test-only 查询后，Alacritty 真实 resize 1 passed |
| feature-first | 0 | 新增 feature 透传后，同一夹具实际启用 Ghostty；两引擎通过 |
| content-first | 0 | 新增 40 条哨兵精确顺序、长行内容断言，已有行为通过 |
| reflow-first | 0 | 加强软换行拼接、实际 Job active、原始流记录及 resize 间读取，已有行为通过 |
| pty-off / pty-on | 0 / 0 | 加强扩高前后完整历史相等、marker 尾光标位置，均 5 passed |
| final-grid | 0 | 加强末尾八行精确相等及软换行归一，两引擎通过 |
| pty-off-final / pty-on-final | 0 / 0 | 最终全量复验，均 5 passed |

RED 与第一次 GREEN 命令均为 `cargo test -p codux-terminal-pty --locked --offline powershell_conpty_resize -- --nocapture`。中间的 feature 定向测试与 final-grid 命令相同。新增行为断言已先于任何引擎修正执行；未发现本语料下的 resize 合同违反，无需修改生产代码。未人为制造产品失败。

## 4. 真实 resize 场景矩阵

每个引擎从 80×8 启动。PowerShell 写 40 条 `history-00` 至 `history-39`、一条 73 字符长行及 `initial-ready`。每轮 resize 完成后检查 OS 回报的真实尺寸。快照取样在输出稳定后执行，并等待另一轮无新输出窗口，再逐字段比较完整快照。

以下为 `pty-on-final.log` 中两引擎同语料的结果。历史列是位于 scrollback 的编号哨兵数，不含其他行；光标行为从 0 计数。

| 场景 | Resize 调用 | Alacritty 历史哨兵 / 光标行 | Ghostty 历史哨兵 / 光标行 | 结果 |
|---|---:|---:|---:|---|
| 初始 80×8 | — | 35 / — | 35 / — | PASS，全部 40 条存在于历史 + 网格 |
| 80×8 → 80×16 | 1 | 28 / 15 | 35 / 8 | PASS，Ghostty 扩高前后完整历史相等 |
| 80×16 → 40×8 | 1 | 38 / 7 | 38 / 7 | PASS，长行按 wrapped metadata 拼接后完全一致 |
| 40×8 → 100×20 | 1 | 26 / 19 | 38 / 7 | PASS，宽度/高度恢复，令牌无丢失 |
| 模拟拖动：40–58 列、8–14 行快速切换 32 次，停在 80×12 | 33 | 35 / 11 | 38 / 8 | PASS，真实 OS 尺寸与网格一致，完整快照稳定 |
| 80×12 → 80×8 | 1 | 40 / 7 | 40 / 7 | PASS，回到同一最终内容 |

每个引擎共 37 次 resize。各阶段的尺寸哨兵均从第 0 列开始并连续显示，光标落在紧接哨兵的下一行第 0 列；cell 坐标和光标都在当时的网格范围内。全部 40 条编号哨兵在历史 + 活动网格中恰好出现一次，严格按编号排列。长行通过软换行标志重建为原文本。

扩大活动区的关键对照：Ghostty 在 80×8 → 80×16 resize 后、下一次 PowerShell 输出前，完整 `primary_history()`（含行数据、换行、offset）和 `total_lines - rows` 均保持相等，未将历史拉回。Alacritty 保留原 pull/reflow 行为，不把两引擎中间历史/光标行数不同视为丢失。

最终 80×8 的可见八行从上到下严格等于长行、initial-ready、五条阶段尺寸哨兵、空行。所有 wrapped flags 为 false，40 条编号哨兵均保留在历史中。两引擎的最终文本位置一致。没有要求中间阶段所有快照逐字段跨引擎相等。突发期间输出到达时序可能影响中间光标和历史分布，但每次都满足内容、位置和最终收敛断言。

本次未覆盖超过 scrollback 预算的整页裁剪；该差异留待 T2.6 分类。

## 5. 隔离与自然清理证据

每次测试独立部署，普通 Cargo deps 目录未放入 Ghostty DLL。最终 feature-on 运行目录：`target/t27-conpty-20261206/7271197b-ce83-48a8-b4f7-ead2b1943cbb/`。其中 `alacritty/stream.ans` 和 `ghostty/stream.ans` 为真实 ConPTY 原始输出；各自的 `fixture.ps1` 和 step/stop 文件为合成夹具证据。日志明确记录实际加载的同目录 vendored ConPTY 路径。测试断言 Ghostty 实际选中，不接受 fallback。

最终两份原始流均为 703 字节，SHA-256 同为 `291a8c458ed7779ee57f630922e7fcba882477d164bc58e12e55b9314a087913`。部署目录的三个 DLL/EXE 文件哈希均与 §2 中对应源文件相同，见 `final-deployment-hashes.log/.exit`。

最终 feature-off 目录：`target/t27-conpty-20261206/bef2f82a-420a-42d2-9896-8baaebff75f6/`。两套全量的 3 次 PowerShell 运行均输出 `natural cleanup: Job active=0, shell exit=0, no kill`。Job 初始 active>0，关闭前确认为 0，未使用强杀。此前的定向复验也通过自然清理。

## 6. 待测试

| 项目 | 状态与具体原因 |
|---|---|
| Vim 实际窗口 resize | 待测试。PATH 无 Vim；发现 Git 自带 `C:/Program Files/Git/usr/bin/vim.exe`，但 `--version` 失败，exit -1073741502，报 `couldn't create signal pipe, Win32 error 5`。本次不绕过宿主限制。见 `vim-version.log/.exit`。 |
| tmux resize | 待测试。本机 PATH 未找到 tmux，不启动 WSL、不安装工具。 |
| 老 Windows 10 内置 ConPTY fallback | 待测试。当前是 build 26200，实测仅证明 vendored 路径；不能替代旧 Win10 原生 ConPTY。 |
| Linux/macOS resize 对照 | 待测试。未执行这些平台的 Cargo/native 命令；macOS 双架构和 Debian 10 完整链接等既有缺口继续保留。 |
| GUI 实际窗口拖动及其他应用/平台 | 本轮验证程序化拖动式 resize 对真实 ConPTY 和 screen 的联动与收敛，不声称进行真实桌面拖动、跨设备互操作或 WSL 验收。 |

按用户 v16 决策，上述环境缺口在具备条件后重启测试，不计为通过。T2.7 仅勾选本机 Windows vendored PowerShell 范围；G8、G9、其他阶段门槛及实际发布独立确认仍开放。关闭 feature 即回到默认 Alacritty，不改变系统 PTY。
