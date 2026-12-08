# T4.2 Windows 真实负载与 AI CLI 回归

> **2026-12-08 层85补充收口（当前增量，completed-with-gaps）**：[交互补充报告](phase4-t42-windows-interactive-supplement.md)，证据 `target/t42-windows-interactive-supplement/final-status.json`。当前12场景为 **2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**，§3已同步；9项仍未完整通过，不以局部进展计通过。T4.2/T4.4未勾选，G9/G10开放，T5.1条件未达，未发布；T4.3/v25 U10=A不变。下文§1与原批次命令计数是2026-12-07历史结果，当前T4.2以本增量和§3为准。

日期：2026-12-07。范围：Windows x64，固定 Ghostty 1.0.2，与 feature-off Alacritty 对照。

## 1. 结论

本轮重跑了 T4.2 清单对应的现有夹具、录制语料及可离线执行的真实负载。按 12 项完整场景计数：**pass 1 项、difference 1 项、待测试 10 项**。夹具通过不等于真实交互通过。已测范围内，新增合同违反为 0；v20 六条严格几何 RED 仍开放，不计通过。

真实 Claude Code 和 Codex 在两种 VT 宿主下均成功执行本机 `--help`。feature-on 双后端共 4 次，另有 feature-off 对照 2 次，子进程均 exit 0。离线启动不能证明 Claude Code alt-screen 移交、Codex turn spinner 或模型会话。租约到期后的真实 Windows PTY 移交通过。没有发起模型请求、下载或连接外部服务。

本轮不勾选 T4.2，不关闭 Phase 4/G10。T4.1 的 v23 安全拒绝仍是开放恢复限制。U10/T4.3 的性能接受、T5.1 及其他环境待测试门槛均不变。

## 2. 范围与判据

清单取自 [tasks.md T4.2](tasks.md)（引用源码调研报告 §10）和 [design.md U14](design.md)。A3 真实交互补充检查见 [phase2-emoji-a3-evidence.md](phase2-emoji-a3-evidence.md) §“T4.2 手动回归”。前置条件为 [T4.1 v23 收口](phase4-t41-settlement.md)，T4.1 已勾选，T4.2/T4.3 解锁。

计数口径：

- pass：清单中完整的目标行为在此次 Windows 实测范围内成立。
- difference：实测出现已批准的文档化差异或已知开放缺口。未验证的子场景仍待测试。
- 待测试：只获得部分夹具或启动证据，尚未验证所要求的完整应用场景。不按通过计数。

Core 固定 native 句柄测试通过显式 DLL 路径加载；真实宿主测试则将同一 DLL 临时置于测试 exe 同目录，要求实际后端为 Ghostty，不接受回退。feature-off 对照不部署 DLL。Desktop 测试包含共享模型逻辑，不能把 feature-on 编译或默认构造器的测试算作 Ghostty 原生宿主测试。

## 3. 逐项清单

**2026-12-08 层88（当前根因补查，completed-with-gaps）**：[补充报告§8](phase4-t42-windows-interactive-supplement.md#8-层88剪贴板只读安全诊断与143帧全量候选区判读)，证据 `target/t42-windows-interactive-supplement/clipboard-rootcause-r3.json`、`notification-fullframe-r3.json`。根因UNDETERMINED：观察者/Codux无job，PowerShell/helper UI限制0，各进程与交互shell SID/IL/logon/session一致、WinSta0 DACL允许；未证旧error5限制来源。两回读DRIVER_LIMITATION不变，需正常获准通道实际合成marker回读或用户可核验回读。全部143帧扫描、141标记帧/138组候选实际读图无toast；捕获为Codux HWND角区、非屏幕角区，系统toast及历史前台owner仍缺，通知NOT_PROVEN，BEL无音频NOT_RUN；未重发。12场景仍 **2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**。本轮正常关闭真实exit0，无Codux进程；541release/DLL不变、无邻接Data、594用户Data仅元数据差异0。T4.2/T4.4未勾选、G9/G10开放、T5.1条件未达、不发布；A3六条RED、origin及其他环境待测试不变。以下旧批次原文不倒写。

**2026-12-08 层87（当前增量，completed-with-gaps）**：[补充报告§7](phase4-t42-windows-interactive-supplement.md)，`target/t42-windows-interactive-supplement/effects-observation-r2.json`。12场景 **2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**；仅GUI共享字节预算子项新增PASS，场景5/8/9状态不变。观察者/PTY helper均session1/WinSta0/Default，session0假设不成立；OSC52/复制回读在交互子进程仍error5、未取得文本。6.5秒及时WGC通知采样未证，BEL无音频通道NOT_RUN。应用正常退出0、无进程、541release/DLL不变、594用户Data元数据差异0。T4.2/T4.4未勾选，G9/G10开放，T5.1条件未达，未发布；A3六条RED/origin和其他环境门不变。以下原批次事实保留，并在相关行追加当前结果。

2026-12-08增量状态：PASS表示Windows范围完整目标已证；部分/PARTIAL表示列明的子项已执行但目标尚不完整；NOT_RUN不否认历史夹具通过；difference仍含未验证子项及既有六条严格RED。补充证据根为`target/t42-windows-interactive-supplement/`，全部引用及退出码见[补充报告](phase4-t42-windows-interactive-supplement.md)和该目录`final-status.json`。

| # | 清单 | 结果 | 本轮证据与剩余验证 |
|---:|---|---|---|
| 1 | Claude Code alt-screen handoff | 待测试 | 本机 Claude `--help` 在 Alacritty/Ghostty 真实 ConPTY 宿主均 exit 0（`workload-off/on`）；Core 的 `ghostty_corpus_unicode_styles_and_alt_screen`、`ghostty_recovery_alt_screen_keyframe_reconstructs_into_fresh_screen`、`ghostty_core_alt_screen_content_survives_resize_roundtrip` 通过。T41 真实宿主 live 和 viewport handoff 通过，但 Ghostty origin 未证时拒绝历史恢复。仍需真实 Claude 交互、alt-screen、远端移交和退出后主屏恢复；不能把 v23 拒绝计为 Claude 恢复成功。 |
| 2 | Codex 标题 spinner / OSC 9;4 | 待测试 | 本机 Codex `--help` 两种宿主 exit 0。runtime 的 `terminal_title_spinner_drives_turn_level_status`、`terminal_progress_osc_emits_working_status_without_session_mutation`、`terminal_progress_osc_emits_completed_status`、分片和退出清理测试通过。没有真实 turn、标题变化和模型进度输出。 |
| 3 | OSC 133 跳转 | PASS（Windows Desktop） | 复用层85真实PowerShell/PTY/Desktop：`marks-long-output.*`、`marks-long-up1..up6-frame.png`顶部MARK_06→05→04→03→02→01，`marks-long-down1-frame.png`返回02；`marks-queued-up1/up2-frame.png`为06→05，`marks-bottom.png`末尾DONE/prompt。driver/截图/runtime配对exit0。七块共182行另有DONE，无重新发marks；不延伸为真实AI/TUI或跨平台通过。原native夹具保持。 |
| 4 | DEC 2026 / 2031 | 待测试 | `ghostty_responder_replay_sync_does_not_escape_on_live_end` 和查询矩阵通过；Desktop 两次 141 项回归均通过，含同步输出分片、嵌套、帧提交光标，色彩订阅/查询/通知（`tracks_synchronized_output_across_chunks`、`synchronized_frame_commit_publishes_snapshot_cursor`、`color_scheme_protocol_tracks_subscription_and_queries_across_chunks`）。尚未观察真实 TUI 在同步帧及主题切换下的呈现。 |
| 5 | OSC 52 / BEL / 通知 | 部分（PARTIAL，效果未证） | 复用`effects-output/effects-active-output.*`及两张frame：真实发送和prompt可见，exit0，不计三种效果通过。原`osc52-clipboard`失败保留；`osc52-clipboard-retry.json`10次退避均OpenClipboard error5，观察驱动限制，非产品RED。BEL无音频观测，截图未捕获通知且不足以判定从未显示；系统剪贴板/BEL/通知继续未证。原协议夹具不变。追加：`clipboard-effects-r2.json`确认交互PTY helper仍10次error5；`notification-timing-r2.json`6.5秒WGC覆盖发送但未见toast，NOT_PROVEN（前台激活失败保留）；BEL无音频观测NOT_RUN，不判产品RED。 |
| 6 | kitty 应用（nvim / helix） | 待测试 | `ghostty_core_kitty_keyboard_flags_surface_in_input_mode_and_keyframe`、`kitty_disambiguate_mode_encodes_csi_u_sequences` 通过。PATH 中无 nvim、hx 或 helix，未安装新工具。真实编辑器的键入、修饰键、退出模式恢复待测试。 |
| 7 | IME | 待测试 | `terminal_text_input_normalizes_committed_ime_text`、Desktop `committed_ime_text_drops_navigation_escape_sequences`、`ime_*`（光标矩形、标记范围等）通过。未调用真实 Windows IME 中/英文候选窗及提交链路；不计真实输入通过。 |
| 8 | 宽字符 / Nerd Font | difference（局部补齐，不改几何判定） | `supplement-font-frame.png`中文和U+F120/U+E0B0/U+F015可辨无tofu；操作符分字呈现符合renderer既有disable_ligatures策略。`supplement-font-selection.png`整行高亮通过，复制键已投递但`font-clipboard-readback.json`10次error5，内容回读未证。追加`clipboard-selection-r2.json`：交互PTY子进程仍10次error5，opened=false，不读取/归档无关文本。本机已有SarasaTermSCNerd.ttc，未跟踪具体fallback face。复杂TUI连续编辑/reflow仍待测试；原A3严格0/6/0、exit1六项RED未重跑、不改判，A3.3仍限v19例外，精确几何用Alacritty。 |
| 9 | 内联图片 | 部分（PARTIAL） | `supplement-image-frame/scrolled/anchor.png`证明本地图像显示、32行输出后回看锚定；`supplement-budget-first-four/boundary/tail.png`显示35张中01–03驱逐、04–35共32张可见，确定性像素检查见`pixel-readback.json`。原批次远端渲染NOT_RUN、Desktop总64MiB字节阈值未压测的事实保留；追加`gui-byte-threshold-r2.json`证明GUI共享OSC1337字节预算PASS：未改payload，35×3MiB合法PNG输入=105MiB，01–14驱逐，15–35共21图/63MiB保留，WGC及限定矩形2/11/15蓝段通过。与32数量上限分离，不是native Kitty或RSS证据。远端仍NOT_RUN，场景仍PARTIAL。 |
| 10 | 租约过期移交 | pass | 新增 `t42_windows_lease_expiry_preserves_live_host`：真实 cmd ConPTY，先 remote claim，驱动既有过期测试入口，回到 desktop，下一 owner 接管，确认 generation 递增。实际输出标志进入当前宿主 cells；后端未变、无回退。feature-off 和部署 feature-on 均通过。另有 T41 真实宿主 wire/live/resize/release 对照通过。真实跨设备网络场景仍依 v16 待测试，不由本条代替。 |
| 11 | WSL / SSH / agent 终端 | 待测试 | 本机 WSL 可执行文件存在，但 `wsl --list --quiet` 返回 `Wsl/EnumerateDistros/Service/E_ACCESSDENIED`（exit -1）。SSH `-V` exit 0，未提供离线远端目标，不连接。Agent 本机默认 PTY smoke 1/0/0、exit 0，仅对照，不证明 Ghostty agent 宿主及真实远端互通。 |
| 12 | `TERM_PROGRAM=ghostty` wrapper（U14） | 待测试 | 核读 `tool-wrapper.sh:991`，实际为 Kimi/Kimi-Code 分支；Windows 对应 `tool-wrapper.ps1:865–868`。增强既有 PowerShell full wrapper 夹具：假 Kimi 收到 `ghostty` 且原 argv 不变，Claude/CodeWhale 假 launcher 保留传入的身份，现有参数断言不变。PowerShell 在默认和 feature-on 选择构建中各 5 项通过；真实 Claude/Codex 在显式该环境变量下本地帮助通过。Kimi/Kimi-Code 和 zsh 不在 PATH，未验证真实 Kimi 或 POSIX wrapper 启动及 AI session 行为。U14 不关闭。 |

### 3.1 真正的宿主负载

新测试通过 `TerminalManager::attach_or_create_with_context` 创建真实系统 PTY，检查 requested/actual backend 一致，不用模拟 native。CLI path 由本机已安装程序解析。帮助文本经过 ConPTY、宿主读取及 VT 解析，断言 raw stream 和 VT cells 均含 `Usage:`，并检查 `TerminalEvent::Exit` 为 0。测试只输出通过标志，不将 CLI 文本新增为历史落盘。

| 子场景 | feature-off Alacritty | feature-on Alacritty | feature-on Ghostty |
|---|---|---|---|
| Claude `--help` | PASS，exit 0 | PASS，exit 0 | PASS，exit 0 |
| Codex `--help` | PASS，exit 0 | PASS，exit 0 | PASS，exit 0 |
| 租约过期后真实 cmd 输出 | PASS | PASS | PASS |

两次 `workload-*` 命令各 2 个 Rust 测试，显式执行需要本机 CLI 路径的 opt-in 测试。每轮双构建共 6 次 CLI 子进程、3 次租约子场景；其中 4 次 CLI 是 feature-on 双后端对比，另 2 次为 feature-off 对照。测试代码格式化后以 `workload-*-formatted` 再跑一轮，结果不变。同一子场景不重复计入 12 项清单。

## 4. 差异分类与合同违反处置

### 4.1 v19 八项限于实验后端的已批准例外

沿用 [原文→修订对照](phase2-contract-revision-option-a.md)，不改判据。本轮 `core-on-isolated.log`（257/0/0）和 `a3-strict-source.log`（21/0/0）重新验证这些夹具。

| 例外 | 本轮实测及边界 |
|---|---|
| A1.1 native page cap | 完整 page 573 行，500 档实留 24 行，2,000 档实留 1,451 行；原限制不变。 |
| A1.2 corpus page retention | 同一 600 行、80×4 语料 Alacritty 实留 500 行、Ghostty 实留 24 行；共同尾部与快照判据通过。 |
| A1.3 capped history / zero | 既有 `ghostty_core_capped_history_and_zero_limit` 通过。offset 钳制到实留范围；不虚构历史；零档语义不变。 |
| V2.1 裁剪后 wrap reflow | `ghostty_corpus_clipped_wrap_reflow` 通过，已知 OLD 前缀仅按批准的具体样本与次数接受。 |
| V2.2 用户档缩小/升档后 wrap reflow | `ghostty_corpus_user_cap_wrap_reflow` 通过，已知差异仍限原样本。 |
| A3.3 native keycap VS16 | 定向 keycap 几何及还原夹具通过修订判据；仅承认已测 native VS16 缺失。 |
| A3.10 keyframe bytes envelope | `ghostty_corpus_a3_tight_keyframe_wrap` 重现 soft/hard flags 不同但 same_data=true；不声明远端扩展恢复。 |
| A3.12 baseline 来源分界 | `ghostty_corpus_a3_tight_baseline_text` 重新输出四方向原语对照；不声明远端完整历史源分界。 |

需要严格留存、字符或恢复时，新建 Alacritty 终端。历史候选不能证明一致时，保留现有安全拒绝；不补造 cell、字符或历史行，不改写 TUI bytes。上述通过是修订后夹具通过，不表示实验端与默认端完全等价。

### 4.2 v20 六条 STRICT RED

复用旧 `strict_geometry.py`，输入本轮 fresh A3 stdout（不采用旧结果替代）。每项仍 RED，exit 1：

| 项目 | Alacritty / Ghostty 本轮读回 | 状态 |
|---|---|---|
| A3.2 国旗 RI | R 列 5/9，光标列 6/10 | 开放 |
| A3.4 绝对列编辑 | before、ICH、DCH、overwrite 锚点列均 5/9 | 开放 |
| A3.5 右边框 | 第 2 行右界列 7/9 | 开放 |
| A3.6 reflow | 12→24→9→12 列的总行数、光标和 wrap 不同，详见严格日志 | 开放 |
| A3.8 keyframe | C 列 6/10，光标列 7/6 | 开放 |
| A3.11 baseline | Q 列 7/9 | 开放 |

用户 v20 全选 c，六项保留原合同，不新增例外，不修复、不跳过严格判据。对照见 [v20 收口](phase2-v20-settlement.md)。

### 4.3 v23 实验宿主 origin 限制

`host-on.log` 真实 wire 输出：Alacritty `origin=true failed=null`；Ghostty `origin=false failed=true`。两者 live 均 PASS（outputSeq=1，bufferEnd=660），viewport generation 0→1→2→3，Ghostty 拒绝恢复但不算恢复通过。v23 不属于 v19 八项扩充，按 [单独批准的合同](phase4-origin-contract-revision.md) 保留。

### 4.4 初始 RED 与处置

| 初始观察 | 归因与定向复验 |
|---|---|
| `core-on` 253/2/2，exit 101 | DLL 在 exe 同目录时，两个测试仍假定缺库：`ghostty_core_deployed_windows_facade` 默认 expect deployed=false；`unavailable_ghostty_falls_back_before_processing_without_rewriting_preference` 期望 Alacritty。真实 Ghostty 返回正确。拆分验证：不部署 DLL、显式 native path 的 `core-on-isolated` 257/0/0；部署后 `CODUX_T22_EXPECT_DEPLOYED=1` 定向 `core-deployed` 1/0/0。原断言不改。 |
| `runtime-live-on` 59/1/0，exit 101；`runtime-on-no-dll` 60/1/1，exit 101 | `vt_backend_creation_and_identity_reuse` 原 fixture 固定 feature-off 预期。部署时实际 Ghostty；feature-on 缺库时实际 Alacritty + `ghostty-init-failed: native library unavailable`，均符合合同。仅修订测试预期为显式部署/缺库/关 feature 三种环境；仍逐项 assert actual backend 和精确原因。三个环境的最终 runtime 测试各 61/0/1、exit 0。未改生产路径。 |
| `wrapper-on-final` exit 101 | Cargo 选择错误，wrapper-helper 不直接依赖 terminal-core feature，不是运行时失败。保留此命令日志，选择 core 与 wrapper 两个 package 重试；`wrapper-on-selected` 5/0/0、exit 0。 |

新增合同违反数为 0；上述 RED 是环境或命令前提问题，非新的产品语义差异。既有 6 条严格几何 RED 与 origin 未证缺口独立保留。没有修改生产 VT、PTY、wrapper 或历史策略。

## 5. 回归执行与复现

日志目录：仓库根 `target/t42-workload-20261207-180201/`，每个 Cargo 入口保存 `.command`、`.log`、`.exit`。所有 Cargo 运行均使用 `--locked --offline`，设置 `CARGO_NET_OFFLINE=true`、`RUST_TEST_THREADS=1`，未下载或重建 native。第一次 shell 未将 Cargo 加入 PATH，未实际启动 Cargo；加入现有 `%USERPROFILE%\.cargo\bin` 后在本目录重新开始，不计测试。

固定产物（相对于本报告目录）：

`poc-windows/reproduction-20261206/install/bin/ghostty-vt.dll`

预期 SHA-256：

```text
AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6
```

测前、临时部署、各轮测后均按 `Get-FileHash -Algorithm SHA256` 读回，`dll-before.sha256`、`dll-deployed.sha256`、`dll-after.sha256`、`dll-final.sha256`、`dll-final2.sha256`、`dll-final3.sha256`、`dll-final4.sha256` 相同。临时部署副本已清理，固定原件未改变。

### 5.1 命令表

下表省略每个命令共同的前缀 `cargo test`。所有行均带 `--locked --offline`；详细逐条命令见对应归档。统计为该入口实际运行的 Rust 测试；0 项的 doc-tests/其他 target 不算通过。

| 日志前缀 | Cargo 参数（共同锁定/离线参数见上） | passed / failed / ignored | exit |
|---|---|---:|---:|
| core-off | `-p codux-terminal-core -- --test-threads=1` | 152/0/0 | 0 |
| core-on | `-p codux-terminal-core --features ghostty-vt -- --test-threads=1` | 253/2/2 | 101 |
| core-on-isolated | `-p codux-terminal-core --features ghostty-vt -- --include-ignored --nocapture --test-threads=1` | 257/0/0 | 0 |
| core-deployed | `-p codux-terminal-core --features ghostty-vt ghostty_core_deployed_windows_facade -- --nocapture --test-threads=1` | 1/0/0 | 0 |
| a3-strict-source | `-p codux-terminal-core --features ghostty-vt ghostty_corpus_a3 -- --nocapture --test-threads=1` | 21/0/0 | 0 |
| a3-strict | 非 Cargo，见下 | 0/6/0 | 1 |
| runtime-live-off | `-p codux-runtime-live terminal_pty::tests -- --test-threads=1` | 60/0/0 | 0 |
| runtime-live-on | `-p codux-runtime-live --features codux-terminal-core/ghostty-vt terminal_pty::tests -- --test-threads=1` | 59/1/0 | 101 |
| runtime-on-no-dll | 同上，缺 DLL 初轮 | 60/1/1 | 101 |
| runtime-off-final | 同 runtime-live-off，fixture 调整后 | 61/0/1 | 0 |
| runtime-on-missing-final | 同 runtime-live-on，缺 DLL、显式测试预期 | 61/0/1 | 0 |
| runtime-on-deployed-final | 同 runtime-live-on，部署 DLL、显式测试预期 | 61/0/1 | 0 |
| desktop-off | `-p codux --bin codux terminal::tests -- --test-threads=1` | 141/0/0 | 0 |
| desktop-on | `-p codux --bin codux --features codux-terminal-core/ghostty-vt terminal::tests -- --test-threads=1` | 141/0/0 | 0 |
| host-on | `-p codux-runtime --features codux-terminal-core/ghostty-vt t41_host_baseline_and_viewport_handoff -- --nocapture --test-threads=1` | 1/0/0 | 0 |
| workload-off | `-p codux-runtime-live t42_windows_ -- --include-ignored --nocapture --test-threads=1` | 2/0/0 | 0 |
| workload-on | `-p codux-runtime-live --features codux-terminal-core/ghostty-vt t42_windows_ -- --include-ignored --nocapture --test-threads=1` | 2/0/0 | 0 |
| workload-off-formatted | 同 workload-off，格式化后复验 | 2/0/0 | 0 |
| workload-on-formatted | 同 workload-on，格式化后复验 | 2/0/0 | 0 |
| wrapper-windows | `-p codux-wrapper-helper --test managed_instructions powershell -- --test-threads=1` | 5/0/0 | 0 |
| wrapper-on-final | `-p codux-wrapper-helper --features codux-terminal-core/ghostty-vt --test managed_instructions powershell -- --test-threads=1` | 未运行 | 101 |
| wrapper-on-selected | `-p codux-wrapper-helper -p codux-terminal-core --features codux-terminal-core/ghostty-vt --test managed_instructions powershell -- --test-threads=1` | 5/0/0 | 0 |
| agent-pty-smoke-off | `-p codux-agent pty_smoke_observes_command_output -- --nocapture --test-threads=1` | 1/0/0 | 0 |

环境探测：`Get-Command`（`environment.log`）、`wsl.exe --list --quiet`（`wsl-list.exit=-1`）、`ssh.exe -V`（`ssh-version.exit=0`）。这些命令不连接远端。

严格几何对照命令：

```powershell
$env:PYTHONUTF8 = '1'
python target/t26-a3-geometry/strict_geometry.py target/t42-workload-20261207-180201/a3-strict-source.log
# exit 1, 0 passed / 6 failed，符合 v20 的开放缺口记录。
```

### 5.2 环境切换

从仓库根运行以下设置。先跑 feature-off；再跑显式 native 路径的 Core 夹具和缺库回退；最后部署固定 DLL。

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:CARGO_NET_OFFLINE = 'true'
$env:RUST_TEST_THREADS = '1'
$native = (Resolve-Path 'docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install').Path
$src = "$native/bin/ghostty-vt.dll"
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = $src
$env:CODUX_T21_EXPECT_REASON = 'ghostty-init-failed: native library unavailable'
$env:CODUX_T42_CLAUDE_EXE = Join-Path (Split-Path (Get-Command claude).Source) 'node_modules/@anthropic-ai/claude-code/bin/claude.exe'
$env:CODUX_T42_CODEX_EXE = (Get-ChildItem (Join-Path (Split-Path (Get-Command codex).Source) 'node_modules/@openai/codex') -Recurse -Filter codex.exe | Select-Object -First 1).FullName
$dll = 'target/debug/deps/ghostty-vt.dll'
if (Test-Path $dll) { throw 'Do not overwrite an existing DLL' }
if ((Get-FileHash $src -Algorithm SHA256).Hash -ne 'AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6') { throw 'DLL hash mismatch' }
cargo test -p codux-runtime-live --locked --offline t42_windows_ -- --include-ignored --nocapture --test-threads=1
cargo test -p codux-terminal-core --locked --offline --features ghostty-vt -- --include-ignored --nocapture --test-threads=1
$env:CODUX_T42_EXPECT_MISSING_DLL = '1'
cargo test -p codux-runtime-live --locked --offline --features codux-terminal-core/ghostty-vt terminal_pty::tests -- --test-threads=1
Remove-Item Env:CODUX_T42_EXPECT_MISSING_DLL
$env:CODUX_T26_EXPECT_GHOSTTY = '1'
$env:CODUX_T22_EXPECT_DEPLOYED = '1'
Copy-Item $src $dll -ErrorAction Stop
try {
    cargo test -p codux-runtime-live --locked --offline --features codux-terminal-core/ghostty-vt t42_windows_ -- --include-ignored --nocapture --test-threads=1
    cargo test -p codux-runtime-live --locked --offline --features codux-terminal-core/ghostty-vt terminal_pty::tests -- --test-threads=1
    cargo test -p codux-terminal-core --locked --offline --features ghostty-vt ghostty_core_deployed_windows_facade -- --nocapture --test-threads=1
} finally {
    Get-FileHash $src -Algorithm SHA256
    Remove-Item -LiteralPath $dll
}
```

## 6. 待测试与后续门槛

- 当前已补齐Windows OSC133键盘跳转及本地图像/滚动/32图数量预算、静态字形和选区高亮；仍保留真实AI/编辑器/IME/DEC/OSC9;4、复制回读/BEL/通知、复杂TUI/reflow、图片远端与GUI总字节阈值检查，精确前提见[补充报告](phase4-t42-windows-interactive-supplement.md)。离线帮助与局部子项不替代完整场景。
- WSL 枚举在当前权限下失败，SSH 无离线目标，真实 agent 及新新/新旧设备互操作、适用 WSL/平台、Debian 10/Linux 完整 agent 链接、macOS 双架构原生运行和可信 XCFramework 均待测试。按 v16 后续由用户安排环境。
- 默认 Alacritty 及原精确留存保证、系统 PTY、500/2000/200k 策略、固定 1.0.2 及无新增输入/输出历史落盘不变。v19 八项例外、v20 六条严格 RED、v23 单独的恢复限制均不扩大。
- T4.2 未勾选。U10 性能接受待用户单独决策，T4.3 保持未放行；Phase 4/G10、T3.6/G9/Phase 3 仍开放。Windows 测试完成后的条件性发布决定及 T5.1 实际发布独立确认不变，本报告不构成发布授权或签署。
