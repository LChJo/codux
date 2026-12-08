# Phase 1 / T1.3 独立行为等价验收与可执行回归

> 日期：2026-12-04；工作区 `I:/AI/codux`；验收对象：已实施 T1.1/T1.2 的当前工作树，基准 HEAD `fe7606f8fdab7b5a305e01438d516b763337339b`。本报告不是发布批准。
>
> **当前状态（2026-12-05 标准修订后）**：用户明确修订 Phase 1/T1.3 平台验收范围为仅 Windows——“不验证其他平台，验证 windows 平台即认为通过”。按该标准，Windows 规定回归（含 B1 勘误后的桌面 binary 入口、B2 修复后的原 agent smoke 命令）全部有通过证据，**T1.3/G7 在 Windows-only 范围通过并勾选**。macOS 原生回归记为未执行（B3），已从本阶段必需验收范围移除，不视为通过。下方 2026-12-04 判定及 §1–9 作为历史事实保留，详见 §10。本修订不适用于 Ghostty native PoC、T0.6 技术路线或后续发布。
>
> **判定：T1.1/T1.2 本地复验通过；T1.3 部分回归通过、完整验收不通过（阻塞）。** Windows 三库回归通过，桌面 binary 319 项通过，但 Spec 原桌面 `--lib` 命令无对应 target，agent PTY smoke 两次运行失败，macOS 原生回归未执行。G7 不关闭；Phase 2/3 不启动；T0.6/G3/G4/G5/G6 仍未放行。未发现本次抽象导致的实质性行为合同违反，不等于证明所有输入、所有平台已等价。（2026-12-04 历史判定；已被 2026-12-05 Windows-only 标准修订取代，见 §10。）

## 1. 验收依据与范围

- 用户需求：`objective` 的既定边界是 VT 仿真引擎而非系统 PTY；`dual-vt-spec`、`implement-spec` 要求按已确认 Spec 分阶段验收；`backend-default` 要求 Alacritty 默认稳定、Ghostty 实验；`backend-setting` 的设置 UI/持久化属于 Phase 3；`phase1-decoupled` 仅解除 T1.1 对 T0.6 的依赖，不改变其余平台、集成及发布门槛。
- 规范： [tasks.md](tasks.md) T1.1–T1.3、[design.md](design.md) D1/D2/D3/D6/D8/D9、[specs/terminal-vt-backend/spec.md](specs/terminal-vt-backend/spec.md) 的「VT 后端抽象与引擎隔离」「默认后端与编译期能力门」「初始化失败的安全回退」「跨后端终端语义合同」。T1.3 原文仍要求三条指定回归命令全部通过、无新增 ignore/skip、Windows 与 macOS 各一轮。（2026-12-05 修订：本阶段必需平台改为仅 Windows，见 §10；此处原文作为历史标准保留。）
- 输入证据：[phase1-implementation.md](phase1-implementation.md) §2–5、此前已验收的 Spec 交付与 T1.1/T1.2 Work、实际 `git diff` 和源码。旧实现 138 项全绿、旧实现生成并通过固定夹具、T1.1 139 项及 T1.2 142 项属于前序执行记录。本轮不切换工作树、不重复修改旧实现；本轮通过 HEAD 静态对比、现有夹具实跑和下游实际回归独立复验。Spec 目录尚未跟踪，不能用 Git 证明批准前初版文档逐字相同；依赖审查以已确认现版、原验收记录及明确的用户授权为准。
- 本轮仅在获准 Windows 宿主使用已有工具和可信本地依赖正常构建、回归、读源码，写验收文档。不运行 Ghostty PoC、不执行漏洞复现或攻击性输入、不启动其他环境、不修改生产代码、不下载/安装、不访问实际凭据/远端主机、不触发外部 CI、不签名/公证/发布、不提交/推送。

## 2. 环境与工作树基线

| 项 | 本轮观察 |
|---|---|
| 宿主 | `MINGW64_NT-10.0-26200`、x86_64（Windows）；不是 Linux 或 macOS |
| Rust | 已安装 `C:/Users/Bry/.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin`，`rustc 1.97.0 (2d8144b78 2026-07-07)`、host `x86_64-pc-windows-msvc`、LLVM 22.1.6；`cargo 1.97.0 (c980f4866 2026-06-30)`；`rustfmt 1.9.0-stable` |
| 启动方式 | 初始 Git Bash 默认 PATH 无 cargo/rustc（127）；仅给执行进程 PATH 增加上述已有工具链目录。`CARGO_NET_OFFLINE=true`，Cargo 命令均 `--locked --offline`。未更改机器配置 |
| MSVC | `dumpbin` 来自 VS2022 Community MSVC `14.38.33130/Hostx64/x64`，版本 `14.38.33135.0`；MSVC 实际构建链接通过 |
| macOS | 当前无获准原生 macOS 执行条件，未启动其他机器或环境、未运行任何 macOS 命令。已有 [phase0-macos-poc.md](phase0-macos-poc.md) 环境核查与本轮 Windows 身份相符；既有 CI 配置只说明矩阵，不是执行结果 |

初始 `git status --short`：仅三份已跟踪的前序改动 `crates/codux-terminal-core/src/{headless_screen,lib,tests}.rs`，以及未跟踪的 `crates/codux-terminal-core/tests/`（一份 fixture）和本 Spec 目录。`git diff --stat`：3 files changed, 831 insertions(+), 582 deletions(-)。不把前序改动算成本轮写入。源代码与夹具验收指纹（SHA-256，原始文件字节）：

| 文件（仓库相对路径） | SHA-256 |
|---|---|
| `crates/codux-terminal-core/src/headless_screen.rs` | `1b9d29b5bbecadf914d46ce075a824c282e9d3806d342bd948d54b902c0faf46` |
| `crates/codux-terminal-core/src/lib.rs` | `be8d35f8cd83627e4411e9dabf6f75b11fd57618ee91afa418e26d4bbf5a6444` |
| `crates/codux-terminal-core/src/tests.rs` | `c130f61460dff5e4a3613c6afadab9c00b9974472e90f7c948ca24fa78932a7b` |
| `crates/codux-terminal-core/tests/fixtures/phase1_legacy_screen.json` | `5d04087545191d4e136757b0df72327332c6547264b4c92613c8d6ad4f786d3d` |
| `Cargo.lock` | `288fddfebdc2f8227e9c1d75901634f7860a96428636d1ad3e644201833dd254`（同前序记录） |

## 3. T1.1 独立源码/行为合同核对

下列「通过」限 Phase 1 当前实现与现有 Alacritty 行为，不代表 Ghostty 跨引擎实现通过。源码锚点均为本轮当前版本。

| 验收项 | 源码与实测证据 | 判定 |
|---|---|---|
| 私有抽象、worker 独占 | [headless_screen.rs](../../../../crates/codux-terminal-core/src/headless_screen.rs#L497) L497–515：spawn 闭包内创建 `Box<dyn VtEngine>`，调用 `TerminalScreenWorker::run`；L728–783：trait/具体引擎/worker 均私有，未增加 Send/Sync unsafe impl。`Rc<RefCell<Vec<Event>>>` 在 worker 内创建，命令 channel 断开后退出并在同线程 drop；没有把具体引擎或 handle 送出。静态扫描 worker impl 无 `self.term/parser/config`、`AlacrittyEngine`、`Processor`、`TermMode`、`AlacrittyConfig` 引用 | 通过（源码；D1/D2） |
| 状态与操作平移 | 同文件 L802–1304：原 Term、Config、Processor、事件队列、title、responder、event sink 转入 `AlacrittyEngine`。对比 HEAD 中原 worker 17 个方法的完整主体（含 query colors、resize、scroll、history、selection、拦截辅助等）逐字符一致（统一换行），另 `finish_feed`、`snapshot`、`advance_with_intercepts`、`viewport_images` 按职责分离作定点替换后完全一致。实际 core 全绿 | 通过 |
| 既有 facade 与命令、事件 | L231–493（既有 facade 操作）、L517–725（sender/request/command/proxy）逐字相同，唯构造接入新 API 和线程内装配变更。HEAD/工作树生产区可见函数声明：29→32（含两个 request wrapper 的 `snapshot`、`stack_scrolled_snapshots`；按本轮声明起始行口径），原声明全部保留、仅三个新入口；DTO/event/constants 区和 command enum 区逐字相同。`snapshot_request_preserves_command_order_without_blocking_caller`、`resize_bursts_settle_on_final_dimensions` 通过；L1554–1691 保留 deferred resize/回复和 offset 恢复顺序 | 通过 |
| responder / replay / title / transient event | L856–905、L1320–1323：原 `feed` 先拦截后一次 drain，`finish_feed` 对应旧实现除调用拦截外的完整函数体。live 回应、replay 更新 title 但不写应答或发事件；OSC 52 store/BEL 仍由原分支处理，load 无分支。`pty_responder_answers_cursor_position_and_mode_queries`、`replayed_history_does_not_answer_stale_queries`、颜色三测试、`engine_events_reach_sink_only_for_live_output`、`captures_osc_title_into_snapshot`、固定夹具通过。未对未覆盖的全部查询做独立字节穷举 | 通过（既有合同路径及普通测试） |
| snapshot DTO / keyframe / baseline | L1161–1304 引擎映射除 prompt/image 装饰移到 L1731–1740 外相同；`terminal_keyframe_mode_prefix` 起至内嵌 tests 前的全部编码/映射/helper 字符不变。DTO 序列化规则未变（images 仍 serde skip），baseline 的主/备屏分支、visible keyframe 的 reset 和 replay 顺序保持。固定夹具、`extended_underlines_carry_style_and_color_through_keyframe`、OSC8 两项、kitty flags、wide text、alt-screen keyframe/resize、visible keyframe 两项、parsed baseline 三项、remote output router 22 项均通过 | 通过 |
| OSC 133/1337 共享拦截、clear | L1320–1549 保留 64 KiB facade 分块下的 carry、分段 advance、图片预算/锚点；cursor_buffer_position 使用同一旧历史坐标公式，size 读同一 Term 网格尺寸，alt mode 使用原 `TermMode::ALT_SCREEN` 映射。L1743 image retain/map 除 alt flag 入参外一致。L941 clear 重建具体引擎并保留 responder/sink/query colors，L1682–1690 清空共享 marks/carry/images/capture/id，对应旧 worker 整体重置。`osc133_prompt_marks_record_absolute_lines_across_chunks`、`osc1337_inline_images_anchor_to_grid_and_reserve_rows`、`configured_colors_answer_dynamic_color_queries`（含 clear）、`clear_keep_prompt_moves_cursor_row_to_top_and_drops_history` 均通过 | 通过 |
| scroll、selection、resize 与下游 | 原 selection、parsed history、scrollback、scroll_to_offset 等方法主体一致；快照临时 seek 后恢复原 offset。core 滚动、overscan、scrollback、alt-screen resize 全通过；runtime-live host capture、manager 和 baseline 用例通过；桌面 binary 的 selection、viewport、render_snapshot、IME、output_protocol 等既有测试通过（§5）。不是原生窗口手动验收 | 通过 |
| 不改系统 PTY、wire、调用方与构建 | Git diff 限三份 core 源码及 fixture；[宿主 screen 构造](../../../../crates/codux-runtime-live/src/terminal_pty/session.rs#L137)、[桌面 screen 构造](../../../../apps/desktop/src/terminal/model.rs#L79)、[控制器历史 screen](../../../../crates/codux-terminal-core/src/remote_pty.rs#L30) 原入口仍在；PTY 构造、读取、resize、kill/wait、协议/FFI DTO、消费者、设置、CI/构建清单均未改。Windows job process-tree 回归实际通过。Agent smoke 的独立失败见 §6 | 通过（范围/接口检查；不将 smoke 算通过） |

### 3.1 前后表征证据与测试完整性

[phase1_legacy_screen.json](../../../../crates/codux-terminal-core/tests/fixtures/phase1_legacy_screen.json) 是前序旧实现实际生成的固定期望（实施报告 §4/5：旧版 red 采样、green 通过）。本轮解析 fixture 确认 history 44 UTF-8 字节、keyframe 85 字节、应答 6 字节、序列化快照 15 个字段；`legacy_screen_snapshot_baseline_and_responder_contract` 真实运行通过，逐 JSON 值比较历史/快照/应答，CPR 字节精确相同，replay 不增加应答。该固定样例不是全部状态空间，images 不在 JSON 序列化内（另有真实普通图片测试）；原基线不在本轮重新构建，证据来源区分明确。

程序化比对：原 headless 39→40、crate tests.rs 77→80、remote_output_router 22→22；保留的 138 个测试名称和测试代码区段完全一致，新增 4 个测试，不删除/重写旧断言，不增加 ignore 或 skip。实际组合回归 core 142/142，单独 `cargo test -p codux-terminal-core` 142/142（含 doc-tests 0）。runtime-live 的 1 个 ignored 是 HEAD 已存在的 `blackboard::terminal_owner::tests::owner_probe_child`，由其父测试按需启动辅助进程；Windows PTY 的 `pty_process_tree_fixture` 是既有测试夹具，直接执行时有环境门，真实 `closing_pty_terminates_shell_and_detached_descendants` 通过；不是本轮新增跳过。平台 cfg 排除与基准一致。`git diff --check`、定向 rustfmt、core check 均退出 0。未将格式/警告当作行为门槛降低。**T1.1 本地验收通过**。

## 4. T1.2 后端选择与默认构建

[headless_screen.rs](../../../../crates/codux-terminal-core/src/headless_screen.rs#L197) L197–286、[crate export](../../../../crates/codux-terminal-core/src/lib.rs#L14)、[新测试](../../../../crates/codux-terminal-core/src/tests.rs#L3)。

| 标准 | 实际证据 | 判定 |
|---|---|---|
| `VtBackendKind` 默认及 serde | Default=Alacritty、lowercase 两种名称、crate 根导出；`vt_backend_defaults_and_serde_names` 通过 | 通过 |
| 旧构造维持 Alacritty，新构造/只读诊断 | `new→new_with_responder→new_with_backend(Alacritty)`，三个 API 签名符合 D1；`legacy_constructors_use_alacritty_without_fallback` 验证两旧入口与显式 Alacritty 实际后端、无原因、同输入快照一致 | 通过 |
| Ghostty 不可用时构造期回退 | 所有 worker 实际只构造 Alacritty；请求 Ghostty 的 `backend_kind()`=Alacritty、`backend_fallback_reason()`=`Some("backend-unavailable")`，在首命令前确定；`unavailable_ghostty_falls_back_before_processing_without_rewriting_preference` 通过：初始空屏且无应答，replay 无应答/事件、live CPR 一次、BEL 一次、快照与显式 Alacritty 相同 | 通过 |
| 偏好不改写 | `kind` 按值传入，无设置持久化接口或写回路径；上述测试保存的 enum 值仍 serde 为 `"ghostty"`、实例诊断保持。此处仅构造偏好，非真实 `settings.json`/UI 验收，后者 T3.1–3.6 待实施 | 通过（T1.2 范围） |
| 默认构建无 Ghostty native | `cargo metadata --locked --offline --no-deps --format-version 1`：core/desktop features `{}`；core manifest/lock/build/CI 无 diff；`cargo tree --locked --offline -p codux-terminal-core -e normal,build --prefix none` 退出 0，含 Alacritty 0.26.0，无 Ghostty package/native build；`dumpbin /dependents` 对 core test exe、桌面 test exe、agent exe 均退出 0，均无 Ghostty DLL import；结合源码无 FFI/加载路径和未变构建清单，无新增 native 链接证据。PE direct imports 本身不证明全部传递依赖或静态符号，源码/依赖证据补足。feature 和实际 Ghostty 初始化属于 T2.1 起，不要求提前接入 | 通过（当前默认构建，不是正式发布包证明） |

**T1.2 本地验收通过**。无依据将实验 native 能力、设置持久化/UI、运行时失败分支、跨引擎互通认定为已实现。未发现 Phase 1 范围内需修改生产代码的合同违反。

## 5. T1.3 本轮实际 Windows 回归

命令均从仓库根运行，工具链见 §2，使用 `--locked --offline`，未改 test filter 或跳过参数。以下 exit 为观察到的真实命令退出状态；非 Cargo 的静态检查单独列出。构建警告主要为未改动的 unused/dead code、MSVC linker stdout 等，未视作测试失败；桌面还提示 `proc-macro-error2 v2.0.1` future incompatibility，非本次抽象新增依赖。

| ID | 实际命令 | 退出码 | 数量/耗时与结果 |
|---|---|---:|---|
| W1 | `cargo test --locked --offline -p codux-terminal-core -p codux-terminal-pty -p codux-runtime-live --lib` | 0 | runtime-live: 327 tests，326 passed / 0 failed / 1 ignored（3.40s）；core: 142 passed / 0 failed / 0 ignored（0.04s）；pty: 4 passed / 0 failed / 0 ignored（0.08s）。全组 472 passed / 0 failed / 1 既有 ignored，均 0 filtered out，构建 40.84s。**通过** |
| W2 | `cargo test --locked --offline -p codux --lib` | 101 | ``error: no library targets found in package `codux` ``；未运行任何测试，**命令目标错误**，非编译或单测失败 |
| W3 | `cargo run --locked --offline -p codux-agent -- smoke pty` | 1 | 构建 1m 04s 成功；进程实际启动，3s 标记等待失败；实际退出码 1，**冒烟失败** |
| W4（补验） | `cargo test --locked --offline -p codux --bin codux` | 0 | 319 passed / 0 failed / 0 ignored / 0 filtered out；测试 0.21s，构建 1m 32s。包含 terminal/grid/selection/IME/protocol/restore/viewport 测试；**实际桌面 binary 单测通过**，不覆盖 W2 原命令失败 |
| W5（复跑） | `cargo run --locked --offline -p codux-agent -- smoke pty` | 1 | 桌面构建完成后定向复跑（构建缓存 1.79s），仍得到完全相同错误与 raw snapshot；**失败可重复**，不归为偶发通过 |
| W6（T1.1/1.2 补验） | `cargo test --locked --offline -p codux-terminal-core` | 0 | 142 passed / 0 failed / 0 ignored / 0 filtered out；测试 0.03s，构建 1.80s；doc-tests 0。含新增 4 测试及全部旧 138 项 |
| W7 | `cargo check --locked --offline -p codux-terminal-core` | 0 | check 1.27s，成功 |
| W8 | `rustfmt --edition 2024 --config skip_children=true --check crates/codux-terminal-core/src/headless_screen.rs crates/codux-terminal-core/src/lib.rs crates/codux-terminal-core/src/tests.rs` | 0 | 定向格式检查通过，未执行格式化写入 |
| W9 | `git --no-optional-locks diff --check`；`git --no-optional-locks diff --exit-code -- Cargo.lock Cargo.toml ':(glob)**/Cargo.toml' ':(glob)**/build.rs' .cargo .github` | 0 / 0 | 仅现有 CRLF 提示；无 whitespace 错误、无 manifest/lock/build/CI 差异 |
| W10 | `cargo tree --locked --offline -p codux-terminal-core -e normal,build --prefix none`；`cargo metadata --locked --offline --no-deps --format-version 1` | 0 / 0 | 依赖与实际 target/feature 检查，详见 §4/6 |
| W11 | 本地 `dumpbin /dependents` 对 `target/debug/deps/codux_terminal_core-aa985590474490e1.exe`、`target/debug/deps/codux-07b975d4fb8bdbaa.exe`、`target/debug/codux-agent.exe` | 0 / 0 / 0 | 无 Ghostty DLL direct import，非完整发布包分析 |
| W12 | 本地 Python 只读 HEAD/工作树区域比较、测试名称及原断言检查、任务依赖解析 | 0 | `STATIC_COMPARE_EXIT=0`、`STATIC_MOVES_EXIT=0`、`STATIC_CONTRACT_GATE_EXIT=0`；见 §3/7 |

单测不重复累计：W1+W4=**791 passed、0 failed、1 既有 ignored、0 filtered out**（792 项枚举）；W6 的 142 是重复复验，不计入总数。W2 为命令失败，W3/W5 为冒烟失败，不混入 Rust 单元测试数量，也不能据 0 failed 宣称 T1.3 全绿。

## 6. 阻塞发现、归因与建议

### B1 — Spec 桌面命令与真实包 target 不匹配（验收命令阻塞；桌面功能补验通过）

- **Requirement / Spec**：`implement-spec`、`backend-default`；T1.3 的 `cargo test -p codux --lib` 及 D3 默认构建硬门槛。
- **事实证据**：W2 退出 101，`no library targets found in package codux`。[apps/desktop/Cargo.toml](../../../../apps/desktop/Cargo.toml) 未声明 lib；W10 metadata：`codux` targets `codux` (`bin`)、`open_url_windows` (`test`)、`build-script-build` (`custom-build`)，无 lib；[src/main.rs](../../../../apps/desktop/src/main.rs) 为现有入口。HEAD manifest 无变化；W4 验实实际桌面 binary 内嵌 319 项全绿，既非库测试失败也非缺依赖。`codux-runtime` 并非 `codux` 的同名 lib target，不混淆。
- **影响**：实际桌面测试内容已覆盖本机，原命令验收记录仍为失败，不能将假想 lib 目标视为成功。此命令错误独立于本次引擎重构。
- **原验收轮推荐**：由后续主控/用户明确确认对 Spec 中桌面测试入口的技术勘误（实际 `--bin codux`；相同问题也出现在 T3.3/T3.4，未来对应阶段核对），保留全部桌面测试、两平台运行及全绿要求，不新增空 lib 或放宽验收。**原独立验收轮未修改任何验收命令或标准。**
- **后续主控勘误（2026-12-04）**：依据 W2/W4/W10，T1.3 正确测试入口是 `cargo test -p codux --bin codux`。已同步 tasks.md 与缺口台账，Windows 桌面测试项由 W4（319 passed，0 failed/ignored/filtered）支持，B1 不再阻塞。W2 退出 101 保持原始历史记录。此仅为命令方法勘误，未改变用户确认的覆盖、全绿或双平台要求；B2、B3 仍阻塞 T1.3。以下原验收轮的状态表与结论保留以供追溯。

### B2 — Windows agent PTY 普通 smoke 未收到文本（运行失败，阻塞）

- **Requirement / Spec**：`implement-spec`、`backend-default`、`objective` 已确认的 PTY 保留边界；T1.3 agent smoke 全绿条件；非 Ghostty native 验证。
- **实际错误**（W3 与 W5 相同，Rust debug 格式原文）：

```text
error: PTY smoke output not observed: "\u{1b}[1t\u{1b}[6n\u{1b}[c\u{1b}[?1004h\u{1b}[?9001h"
error: process didn't exit successfully: `target\debug\codux-agent.exe smoke pty` (exit code: 1)
```

- **已确认事实**：[agent smoke.rs](../../../../apps/agent/src/smoke.rs#L35) `run_pty_smoke` 通过 `LocalPtyDriver` 执行普通 `printf codux-agent-pty-ok`，轮询 `session.snapshot()` 最长 3s，成功或失败后尝试 `session.kill()`。本轮实际只观察到终端启动/查询控制序列，没有目标文本；不是构建失败、不是测试跳过或缺失命令。桌面构建后 W5 复跑前核验 `conpty.dll` 与 `OpenConsole.exe` 在 `target/debug`、`target/debug/deps` 均存在且各自与 vendored 源文件 SHA256 一致（`c46dcd04f52b97f6a8cf53e8f547c85a821660bed18de2b3344afcd4a8389ad6`、`47828c3fe080212f69dfdb39ab3673170fcc7445924c76fe003cefd18247dd5d`）。这证明相邻部署文件存在，不声明已证实实际 DLL 加载路径。
- **归因范围**：[PTY lib.rs](../../../../crates/codux-terminal-pty/src/lib.rs#L301) `LocalPtySession::spawn` 走原始 PTY，L507 `snapshot` 直接读 `RingHistory::to_text()`，L606 `spawn_reader` 把原始输出直接加入 history。此 smoke 调用链不创建 `HeadlessTerminalScreen` 或 `VtEngine`；`git diff --exit-code -- apps/agent/src/smoke.rs crates/codux-terminal-pty/src/lib.rs`=0。相比 [windows_job.rs](../../../../crates/codux-terminal-pty/src/windows_job.rs#L105) 既有真实 job fixture 使用 screen responder 回答 ConPTY 查询，普通 smoke 的原始路径没有该 responder。**推断**：启动查询等待、默认 Windows shell（L898 PowerShell）与 POSIX `printf` 命令/启动参数（L689 `/C`）的兼容可能是原因；没有单独验证根因，不能认定为唯一原因或已修复，也没有构建 HEAD 旧 agent 作实测失败对照。静态调用链支持不直接归因本次 VT 抽象，仍必须作为实际失败登记。
- **影响**：Windows T1.3 尚未全绿；已有 runtime-live/job 单测成功也不能替代 smoke。G7 不关闭；G4 的 Ghostty PoC/生产路线仍是独立条件。
- **推荐**：另行授权维护 Work 在相同 Windows 环境诊断普通 shell 启动、ConPTY 查询处理及跨平台 smoke 命令，比较未重构基线，修复真实 PTY/测试路径；成功判据应为实际命令输出而非仅回显标记/忽略失败。完成后原 smoke 命令须退出 0 并观察正常输出；相关 PTY/runtime 单测再跑。验收 Work 不直接修改、绕过或强制结束无关进程。

### B3 — macOS 没有原生实测（环境阻塞，非运行失败）

- **Requirement / Spec**：`implement-spec`、`backend-default`、`phase1-decoupled`；T1.3 明确 Windows 与 macOS 各一轮，D3 关闭 feature 的矩阵硬门槛；G5/U4 的 Ghostty 双架构 PoC/签名公证另有独立要求。
- **事实证据**：§2 当前执行环境为 Windows MSVC。已有 [phase0-macos-poc.md](phase0-macos-poc.md) 无获准原生环境，Phase 0 G5 原生运行 0/2；[ci.yml](../../../../.github/workflows/ci.yml#L17) 只列 `windows-latest, macos-26`，不是本轮实际运行证明，且现有 CI 的 terminal runtime test 并不包含 T1.3 全部三条。没有使用未获准远端环境、WSL 或外部 runner。
- **影响**：本轮 macOS T1.3 三条均 **未执行**，无退出码、无测试数；不能以 Windows 结果替代。T1.3 完整通过必须有 macOS 原生实测各规定功能；G5 的 Ghostty arm64/x86_64、XCFramework、签名公证不能因完成本轮纯 Alacritty 测试而关闭。
- **推荐**：提供获准使用的原生 macOS 环境和可信已有依赖、SDK/linker/Rust，按实际架构记录平台身份、运行 T1.3 原全部验收（B1 勘误确认后使用真实桌面目标）。T1.3 不要求为了纯 Alacritty 获得 Ghostty native；G5 仍必须按独立原 Spec 双架构及签名公证门槛补齐。未取得运行证据不得勾选。

### 非阻塞观察

- `headless_screen.rs` L2837 起 responder 测试注释仍称 Ghostty worker，桌面部分旧测试命名也沿用 Ghostty。是前序 G13 文档漂移，不代表 native 已接入。留后续维护，不以风格偏好阻塞 T1.1/T1.2。
- 固定夹具覆盖有限样例，结合 138 个旧测试及实际下游测试提供普通行为的等价证据；不宣称所有 Unicode/查询、长时性能及跨平台/跨引擎穷尽。真正双引擎差分仍属 T2.6/T4.1，未因本轮缩减。

## 7. 阶段依赖与独立缺口判定

实际 tasks 解析共 29 项，仅 T1.1/T1.2 勾选；其余依赖按已确认 Spec 与前序实施记录交叉核对，不更改依赖和验收语句，T1.3 保持未勾选。（2026-12-04 状态；2026-12-05 起 T1.3 亦已勾选，见 §10。）

| 阶段/任务 | 当前依赖 | 判定 |
|---|---|---|
| T1.1 | 无（用户授权，仅此解除原 T0.6 依赖） | 本地通过 |
| T1.2 | T1.1 | 本地通过 |
| T1.3 | T1.2 | 依赖已满足；执行有结果但 B1/B2/B3 未闭合，不通过 |
| T0.6 / G6 | T0.1–T0.5；G3/G4/G5 独立条件 | 候选路线 A + vt-1.0.2，未定案；G3 Debian 10 真实基线/认可降级、G4 Windows 生产路线、G5 原生双架构/签名，均保留未决。与 G7 独立 |
| T2.1 | T1.3、T0.6 | 两个均未满足，禁止启动 |
| T2.2 | T2.1 | 阻塞 |
| T2.3 / T2.4 / T2.5 / T2.7 | 各依赖 T2.2 | 阻塞；回调/应答/恢复/OSC/ConPTY 门槛不降低 |
| T2.6 | T2.2–T2.5 | 阻塞；差分验收保留 |
| T3.1 | T1.3（原约定通过后可与 Phase 2 并行） | 阻塞；无需额外新增 T0.6 作为 T3.1 依赖 |
| T3.2 / T3.3 | T3.1 / T3.2 | 阻塞 |
| T3.4 | T3.1、T1.2；Ghostty 实际生效另需 Phase 2 | T1.2 已满足，T3.1 未满足，阻塞 |
| T3.5 / T3.6 | T3.4、T2.1 / T3.4 | 阻塞 |
| T4.1/T4.2/T4.3 | Phase 2、T3.6 / T4.1 / T4.1 | 阻塞 |
| T4.4 / T4.5 | T0.3/T0.4、T3.6 / T2.3 | 阻塞 |
| T5.1/T5.2 | Phase 4 全部通过、U1–U10/U14 放行、用户另行明确确认受控实验发布 / T5.1 且用户 go/no-go | 阻塞；Phase 1 授权不等于发布批准 |

G3/G4/G5/G6 独立事实与条件见 [implementation-gaps.md](implementation-gaps.md)、[Linux](phase0-linux-poc.md)、[Windows](phase0-windows-poc.md)、[macOS](phase0-macos-poc.md)、[供应链](phase0-supply-integrity.md)。保留 G1–G15 全部独立事项，G14 既有路线 A 材料完整性结论不转化为新材料或发布通过。台账 G2 旧的 “T1.1 依赖 T0.6” 是过时依赖描述，与授权及现行 tasks 不一致，本轮只同步此文字，不变更 G2 的路线状态或放行条件。

## 8. 交付与最终验收结论

- 新增本报告；更新 [tasks.md](tasks.md) 的状态注记（T1.1/T1.2 保持通过，T1.3 不勾选）和 [implementation-gaps.md](implementation-gaps.md) G7、总览与阶段摘要。B1/B2/B3 单独登记；不改变规范、依赖或验收标准，不擅自启动 Phase 2/3。（2026-12-04 交付时状态；2026-12-05 起 T1.3 已勾选，见 §10。）
- 本轮运行产物位于既有 `target/debug`；生产代码、依赖、Cargo.lock、编译脚本/CI、原表征夹具、原有 Phase 0/实施报告不改。验收前后哈希及 Git 状态核验成功：§2 五份文件与 design/proposal/行为规范/实施报告均匹配原哈希；G3–G6、G8–G15 各段保持原哈希；tasks.md 去除两处状态注记后恢复原文件哈希，T1.3 原验收区段独立哈希相同，29 项中仍仅 T1.1/T1.2 勾选。报告、tasks、台账均回读，分别 27/4/22 个相对链接可解析。程序化检查 `FINAL_DOC_VERIFY_EXIT=0`、`POST_VERIFY_EXIT=0`，仅表示文档及变更边界核验成功，不代表 T1.3 功能门槛通过。
- T1.1/T1.2：**本地通过**（现有 Alacritty 常规行为、API 与无 native 构建证据；没有发现新增实质性合同违反）。
- T1.3：**未满足完整验收**。Windows 三库 472 项 + 桌面实际 binary 319 项通过；原桌面命令 101、agent smoke 两次 1；macOS 无原生运行。修正验收入口须明确确认、不降低覆盖；修复/验证真实 smoke；补齐 macOS 原生回归，才可关闭 G7。（2026-12-05 已按 Windows-only 标准修订为通过，见 §10；本条为当时判定。）
- Phase 2/3/4/5 均未启动，T0.6/G3/G4/G5/G6 保留。整体双 VT 实施、设置功能和 Ghostty 发布仍未完成；稳定 Alacritty 的完整发布矩阵亦不能仅凭本机单测宣称通过。


## 9. B2 后续注记（2026-12-04）

独立诊断及复验见 [phase1-pty-smoke-followup.md](phase1-pty-smoke-followup.md)。本注记仅更新当前判定；§1–8 的原始测试、失败记录、B1 主控勘误及原阶段结论均按历史原样保留。

- B1：主控已完成技术勘误，`--bin codux` 实际 319 passed；W2 原退出 101 保留。
- B2：原 smoke 无正常启动查询消费者，Windows 默认 shell 的 POSIX 命令亦不适配。在真实 PTY 上单独改为 Windows 正常命令仍失败，接入已有 Alacritty responder 后通过；隔离未重构 HEAD 实际构建成功但原 smoke 同样退出 1、仅启动查询序列，支持非本次 VT 抽象直接引入的结论；最终修正仅在 smoke.rs，不改生产 PTY/协议/worker。新增真实 smoke 回归 1 passed；原 `cargo run --locked --offline -p codux-agent -- smoke pty` 退出 0，raw snapshot 有 `codux-agent-pty-ok`，无输入标记回显、无超时延长或跳过。复验三库 472 passed / 0 failed / 1 既有 ignored（不重复累计）；B2 本地关闭。
- Windows T1.3 三组规定验证现均有通过证据（桌面沿用 W4，未因 smoke-only 修改重复执行）；B3 macOS 原生三组仍未执行。**T1.3/G7 仍开放、T1.3 不勾选**；原全部覆盖、全绿、双平台要求不变。（2026-12-05 已按 Windows-only 标准修订为通过，见 §10；本条为 B2 当时的判定。）
- G3/G4/G5/G6、T0.6 及发布决策未改变；不启动 Phase 2/3，不批准 Ghostty 发布。

## 10. 2026-12-05 Windows-only 验收标准修订后的当前判定

- **用户修订**：2026-12-05 用户明确“不验证其他平台，验证 windows 平台即认为通过”。该修订仅适用于纯 Alacritty Phase 1/T1.3，不是对 Ghostty native PoC、T0.6 技术路线或后续发布的放行。
- **验收范围变化**：T1.3 必需平台由“Windows 与 macOS 各跑一轮（现有 CI 矩阵）”改为“仅 Windows”；Windows 平台规定回归通过即视为本阶段通过。macOS 原生回归记为未执行（B3），已从本阶段必需验收范围移除，不伪记为通过；历史双平台标准及本报告 §1–9 的原始结论作为历史事实保留。
- **Windows 证据来源**：W1 三库 472 passed / 0 failed / 1 既有 ignored；W4 桌面 `cargo test -p codux --bin codux` 319 passed / 0 failed / 0 ignored（B1 勘误后的正确入口）；[B2 补充报告](phase1-pty-smoke-followup.md) F2/F3 原 `cargo run --locked --offline -p codux-agent -- smoke pty` 两次退出 0 且观察到真实 `codux-agent-pty-ok`，F4 三库复验 472 passed / 0 failed / 1 既有 ignored，新增定向回归 1 passed。无新增 ignore/skip。
- **当前判定**：**T1.3/G7 在 Windows-only 范围通过，T1.3 勾选。** 本报告 §5 的 W2 退出 101 与 W3/W5 退出 1 保留为历史事实，分别由 B1 技术勘误和 B2 修复后的证据取代；§7–9 的“不通过/不关闭”结论已被本修订取代。
- **未改变的门槛**：T0.6/G3/G4/G5/G6 仍未放行；G5 的 Ghostty macOS 双架构、XCFramework 与签名公证要求独立保留；T2.1 仍同时依赖 T1.3 与 T0.6；Phase 2/3 未启动，后续实施按用户要求暂停，发布仍须用户另行确认。
