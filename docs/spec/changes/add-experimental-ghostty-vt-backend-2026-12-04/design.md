# 双 VT 后端架构设计（Alacritty 默认 / Ghostty 实验）

> **当前决策（2026-12-06，v16 答复后）**。D7 与 U2–U6 的现行结论以本页定案注记及[T0.6 定案记录](phase0-route-decision.md)为准。以下设计阶段和 Windows 子决策记录保留当时状态。

> 状态：已确认 Spec。本文保留设计阶段的事实与拟议方案；**【事实】**＝已在设计阶段源码或调研证据中核实；**【拟议】**＝本方案的设计决策；**【未验证】**＝相应阶段前置条件，见文末「未验证事项与发布阻塞」及 [implementation-gaps.md](implementation-gaps.md)。2026-12-04 用户“批准 Phase 1 先行”：纯 Alacritty 抽象重构与普通功能回归可先于 T0.6，实施证据见 [phase1-implementation.md](phase1-implementation.md)。T0.6 仍未定案，Ghostty native 集成、平台和发布门槛不变。

## 1. 现有架构事实（本次源码核对）

### 1.1 VT 引擎创建点（全仓共 3 处生产路径 + 1 处测试夹具）

| # | 实例角色 | 创建点 | 构造方式 | 消费方 |
|---|---|---|---|---|
| 1 | 宿主会话 screen（查询应答 + 远端 baseline/keyframe 权威） | `crates/codux-runtime-live/src/terminal_pty/session.rs:137` | `HeadlessTerminalScreen::new_with_responder(cols, rows, initial_remote_screen_scrollback, Some(responder))` | 桌面宿主与 agent 宿主共用同一 `TerminalManager`；远端协议 |
| 2 | 桌面 pane 渲染 screen（本地与远端 pane 共用） | `apps/desktop/src/terminal/model.rs:79` | `HeadlessTerminalScreen::new(config.cols, config.rows, config.scrollback)`，无 responder；`set_event_sink` 承接 OSC 52/BEL；恢复时 `process_replay`（model.rs:110-125） | GPUI 渲染器 |
| 3 | 控制器历史 screen（远端输出路由内） | `crates/codux-terminal-core/src/remote_pty.rs:30`，经 `RemoteTerminalOutputRouter`（`remote_output_router.rs:230`）创建 | `HeadlessTerminalScreen::new(80, 24, 2_000)` | 移动端 FFI（`crates/codux-protocol-ffi/src/output_router_exports.rs:34`）与桌面远端控制器 |
| 4 | ConPTY 进程树测试夹具（仅测试） | `crates/codux-terminal-pty/src/windows_job.rs:118` | `new_with_responder`（应答 ConPTY 的 CPR 查询） | 回归测试 |

【事实】创建点 1 的时序：`spawn_local_pty`（session.rs:98）先于 screen 构造（session.rs:137）；PTY reader 线程在会话注册之后才由 `spawn_headless_reader` 启动（manager.rs:112-127）。**screen 构造完成前没有任何字节被处理、没有任何查询应答被写出**——这是安全回退的天然边界（见 §6）。

【事实】会话复用判定 `RequestedTerminalIdentity` 只包含 `cwd / project_id / session_key`（`terminal_pty/config.rs:133-137`），不含 scrollback 等渲染参数。后端字段同样不参与复用判定，因此切换设置不会导致既有会话被替换。

### 1.2 设置持久化与消费链

【事实】桌面设置为 support 目录下的 `settings.json`（`apps/desktop/runtime/src/config.rs:324-325`），同一文件有两条读写路径：

- **raw 键值路径**：`SettingsService::update_string(key, value)`（`settings/service.rs:16-21`）写入 camelCase 键；`summary_from_raw`（`settings/summary.rs`）读取并归一为 `SettingsSummary`（`settings/types.rs`），缺失值取 `settings/default_summary.rs` 默认。终端现有键：`terminalFontFamily`、`terminalFontSize`、`terminalPadding`、`terminalLineHeight`、`terminalScrollbackLines`、`terminalPasteImagesAsPaths`、`terminalShell`。
- **typed 镜像路径**：`AppSettings`（`settings/app_settings/types.rs`，serde `#[serde(default = …)]`）+ `sanitize_settings`（`app_settings/sanitize.rs`）。枚举型键的未知值回退默认已有先例：`update.channel` 非 `beta`/`nightly` 一律归一 `stable`（sanitize.rs:88-92）。

【事实】完整消费链（以 shell/scrollback 为参照）：

```text
设置 UI（settings/panes/general.rs，settings_select_impl + settings_row）
  → settings_actions.rs::set_terminal_*（save_settings_async）
  → RuntimeService::set_terminal_*（runtime_state/service_projects_settings/settings.rs，
      update_settings_with_side_effects 包装）
  → SettingsService::update_string("terminalXxx", …) → settings.json
  → SettingsSummary → app.state.settings
  → terminal_config_for_settings（apps/desktop/src/app/terminal_state.rs:1261）
  → TerminalConfig（apps/desktop/src/terminal/config.rs:1-17）
  → terminal_pty_config_with_view（apps/desktop/src/terminal/pane.rs:407-431）
  → TerminalPtyConfig（crates/codux-runtime-live/src/terminal_pty/config.rs:8-36，serde camelCase）
  → TerminalManager::create / ensure_session_with_context（manager.rs:60/91）
  → TerminalPtySession::spawn → 创建点 1
```

【事实】「仅影响新终端」的设置先例：`terminalShell` 的帮助文案即 “Applies to newly opened terminals.”；`apply_terminal_text_settings`（settings_actions.rs:172）只对既有 pane 热更新字体/颜色等渲染参数，scrollback/shell 只作用于新建。

### 1.3 引擎对外合同（必须逐条保持）

【事实】`HeadlessTerminalScreen` 公开 API（headless_screen.rs:225-443）：`new` / `new_with_responder` / `set_event_sink` / `set_query_colors` / `process` / `process_replay` / `replace_visible_with_keyframe` / `replace_with_keyframe` / `resize` / `set_scrollback` / `scroll_lines` / `scroll_pixels` / `settle_pixel_scroll` / `scroll_to_bottom` / `scroll_to_offset` / `input_mode` / `snapshot_at_offset_request` / `display_offset` / `clear` / `clear_keep_prompt` / `snapshot` / `selection_span` / `snapshot_request` / `baseline_snapshot_request` / `remote_viewport_snapshot_request`。

合同要点（详见已附源码调研报告 §6.3）：

1. **快照 DTO** `TerminalScreenSnapshot`（headless_screen.rs:40-79）：cells（SGR 4:x 下划线样式、SGR 58 下划线色、OSC 8 链接、宽字符 width）、cursor（形状/可见）、`input_mode`（alt-screen、鼠标模式、bracketed paste、focus、kitty flags 回读）、title、`wrapped_rows` 软换行、`prompt_marks`（OSC 133;A 绝对行坐标）、overscan `margin_rows*`、`scroll_pixel_offset`、images（`#[serde(skip)]`，仅桌面进程内）。被 GPUI 渲染器、FFI JSON、协议 `screenData` keyframe 三方消费。
2. **查询应答**：`TerminalPtyResponder = Arc<dyn Fn(&[u8]) + Send + Sync>`（headless_screen.rs:20），在 worker 线程应答 DSR/CPR、DECRQM、DA、kitty、XTVERSION、OSC 10/11/4；**replay 绝不应答**（`process_replay`）。
3. **keyframe/baseline**：Codex 自有格式——模式前缀 + 逐 cell SGR/OSC8 重编码 + 光标定位；normal-screen 用解析后紧凑 ANSI（`parsed_history_data`），alt-screen 用 raw replay + keyframe；`replace_visible_with_keyframe` 只换可见网格不污染 scrollback。
4. **事件**：`TerminalScreenEvent::{ClipboardStore, Bell}`；OSC 52 读取被拒绝（防泄漏）。
5. **自定义拦截**：OSC 133;A prompt marks（cap 500）、OSC 1337;File 内联图片（预算 32 张/64MB）、跨 chunk carry；64KiB 分块 feed。
6. **引擎无关侧扫描**：桌面 `terminal/protocol.rs` 的 DEC 2026/2031、OSC 9/777 与 runtime-live `terminal_pty/osc.rs` 的 AI 状态 watcher 都作用于原始字节流，不在引擎内，替换引擎不影响它们。

### 1.4 上游与历史事实（引自两份已附调研结果）

- 【事实】libghostty-vt 1.0.2（2026-11-24）；C ABI 自 1.0.0 稳定，但 **snapshot 字节格式单独版本化、不在 ABI 承诺内**；MIT；源码构建需 Zig 0.17 且必须用 release tarball。
- 【事实】无官方 Rust 绑定；社区 `libghostty-vt 0.2.2` pin pre-1.0 源码、`!Send + !Sync`、自述不稳定；`ghostty-vt-rs-sys 0.3.1` 对齐 1.0.2 但仅 raw FFI；存在 fork 分裂。
- 【事实】官方 Windows 预编译为 `*-windows-gnu`；MSVC 可链接其 DLL 的 import library，**官方静态库不被 MSVC `link.exe` 接受**；Linux 无官方预编译；macOS/iOS 提供静态 XCFramework。
- 【事实】C API 约定：库不创建线程；同一 handle 非线程安全；回调在触发线程同步执行、借用数据必须复制；`vt_write` 不可重入。
- 【事实】ConPTY 场景必须设 `GHOSTTY_TERMINAL_OPT_RESIZE_PULL_SCROLLBACK=false`（官方 scrollback 指南），否则 resize 后与 ConPTY 自带屏幕缓冲不一致。
- 【事实】默认 `SCROLLBACK_MAX_BYTES=10,000`（按 page 裁剪实际约 400KB/终端）、Kitty graphics 默认 10MB 存储上限；与 Codex 现有 `RingHistory` 字节预算（128KiB–8MiB，`capture.rs:506`）模型不同。
- 【事实】Codux v1.9.0（2026-06-18，CHANGELOG.md:450）从 vendored Ghostty bindings 迁到 alacritty 并清除 Zig 构建残留；**迁离动机未记录**。`crates/codux-terminal-core/README.md:12` 仍写 “libghostty-vt backed headless screen”，属过期文档，实施阶段应一并修正。
- 【未验证】GHSA-jqr7-69mm-v35h（宽页缩窄崩溃）的 affected/patched 版本表未取到，1.0.2 是否已修复未知。

## 2. 目标架构（拟议）

```text
┌────────────────────────── 桌面进程（GPUI） ──────────────────────────┐
│ 设置 UI: General → Terminal Text → 「VT 后端」                        │
│   terminalVtBackend ∈ {alacritty(默认), ghostty(实验)}                │
│        │ SettingsSummary.terminal_vt_backend                         │
│        ▼                                                             │
│ TerminalConfig.vt_backend ──► pane 渲染 screen（创建点 2）            │
│        │ terminal_pty_config_with_view                               │
│        ▼                                                             │
│ TerminalPtyConfig.vt_backend（#[serde(skip)]，不上 wire）             │
│        ▼                                                             │
│ TerminalManager ─► TerminalPtySession::spawn                         │
│   ├─ portable-pty / ConPTY / Job Object / killpg ……【完全不变】       │
│   └─ HeadlessTerminalScreen（创建点 1，公开 API 不变）                │
│        └─ worker 线程持有 Box<dyn VtEngine>                           │
│             ├─ AlacrittyEngine（现实现平移，默认）                    │
│             └─ GhosttyEngine（#[cfg(feature = "ghostty-vt")]）        │
│                  └─ 最小安全 FFI → libghostty-vt 1.0.2 native lib    │
│   RingHistory / CaptureReader / AI watcher / 远端 baseline ……【不变】 │
└──────────────────────────────────────────────────────────────────────┘
控制器侧（本轮固定 Alacritty）：
  RemoteTerminalOutputRouter → RemotePtySession.history_screen（创建点 3）
  移动端 FFI / 桌面远端控制器；agent / WSL 宿主会话同创建点 1，默认 Alacritty
```

**核心原则：引擎类型不泄漏。** `VtBackendKind` 只出现在构造参数与只读诊断访问器中；业务层、GPUI 渲染、协议 DTO、FFI 签名均不出现 alacritty/ghostty 具体类型。快照 DTO 与 keyframe 格式是唯一跨引擎、跨进程、跨设备的状态表示。

## 3. 决策记录

### D1 适配边界：`HeadlessTerminalScreen` 内部双引擎，facade 不变

在 `headless_screen.rs` 内引入私有 `VtEngine` trait，把现有 alacritty 相关状态与操作平移为 `AlacrittyEngine`；`HeadlessTerminalScreen` 保留命令通道 + worker 线程外壳与全部公开方法签名。新增构造入口：

```rust
// 拟议 API（实施阶段可微调命名，合同不变）
pub enum VtBackendKind { Alacritty, Ghostty }   // serde: "alacritty" / "ghostty"
impl HeadlessTerminalScreen {
    pub fn new_with_backend(
        kind: VtBackendKind, cols: usize, rows: usize, scrollback: usize,
        responder: Option<TerminalPtyResponder>,
    ) -> Self;                                 // 失败时内部回退 Alacritty
    pub fn backend_kind(&self) -> VtBackendKind;          // 实例实际后端
    pub fn backend_fallback_reason(&self) -> Option<String>; // 回退原因（无回退为 None）
}
```

现有 `new` / `new_with_responder` 保留并委托 Alacritty，保证未接线调用方（创建点 3、测试夹具）行为不变。

**理由**：全仓 alacritty 依赖仅此文件；快照/responder/keyframe 合同渗透三方消费者，facade 不变则消费者零改动。**否决的替代方案**：在 `TerminalDriver` 层或新建 crate 做双引擎——会把引擎选择泄漏到会话/协议层，且属无必要大重构。

### D2 引擎分发与线程归属：worker 线程独占 `Box<dyn VtEngine>`

沿用现有「mpsc 命令通道 + 专用 worker 线程」模型：引擎实例在 worker 线程创建、使用、销毁，永不跨线程。快照以复制的 DTO（`Send`）返回。这同时满足 alacritty 现状与 libghostty 的 C API 约定（同一 handle 非线程安全、库不创建线程、社区绑定 `!Send + !Sync`）。

Ghostty 适配的线程细则（拟议，PoC 验证）：
- `ghostty_terminal_new` 在 worker 线程执行；`WRITE_PTY` 等回调在同一线程同步触发，回调内**复制**借用字节后交给现有 `TerminalPtyResponder`（其本身 `Send + Sync`，写 PTY writer）。
- 回调内不得再调用 `vt_write`（不可重入）、不得阻塞。
- 不引入 `unsafe impl Send/Sync`；若 PoC 证明需要跨线程共享 render state，则放弃该路径（本轮不接 render state）。

### D3 编译期能力门与运行时选择分离

- `codux-terminal-core` 新增 cargo feature `ghostty-vt`，**默认关闭**；桌面 app 以同名 feature 透传。关闭时：不编译 Ghostty 模块、不链接 native 库、产物与现状一致。
- 运行时能力判定 `VtBackendKind::Ghostty` 是否可用 = feature 开启 **且** native 库加载/版本校验通过（启动时一次性探测，结果缓存）。
- feature 关闭的构建中，设置里的 Ghostty 选项**禁用并说明原因**；保存值仍可为 `"ghostty"`（见 D4），创建实例时回退 Alacritty 并报告。
- 不依赖 Ghostty 的稳定构建必须始终可发布：现有 CI 矩阵（windows-latest、macos-26）在 feature 关闭下全绿是硬门槛。

### D4 运行时设置：键、值、默认与兼容

| 项 | 设计 |
|---|---|
| 持久化键 | `settings.json` 顶层 `terminalVtBackend`（camelCase，与 `terminalShell` 等一致） |
| 枚举值 | `"alacritty"`（默认/稳定）、`"ghostty"`（实验） |
| 默认值 | `"alacritty"`；`default_summary.rs` 与 `AppSettings` serde default 同步新增 |
| 缺失处理 | 旧配置文件无此键 → 读取为 `"alacritty"`，不触发写回迁移 |
| 未知值处理 | trim 后大小写不敏感匹配；无法匹配 → 归一 `"alacritty"`（沿用 `update.channel` sanitize 先例）；sanitize 在 `summary_from_raw` 与 `sanitize_settings` 两处一致 |
| 写入 | `SettingsService::set_terminal_vt_backend(value)` → 归一 → `update_string`；`RuntimeService::set_terminal_vt_backend` 经 `update_settings_with_side_effects` 包装，**无针对既有会话的副作用** |
| Summary | `SettingsSummary.terminal_vt_backend: String`（`settings/types.rs` + `summary.rs`） |
| 偏好 vs 实际 | 保存值是用户偏好，永不因回退/不可用被改写；实例实际后端由 `backend_kind()` 报告，UI 分开展示 |

### D5 作用范围与宿主权威

- **设置只影响后续创建的 VT 实例**。现存会话、PTY 进程、渲染 screen 不因设置切换被销毁、重启或重放；不提供 live hot-swap。
- **宿主会话后端由宿主进程自主决定**：`TerminalPtyConfig.vt_backend` 标记 `#[serde(skip)]`，**不进入远端协议与 runtime-stdio 帧**。远端控制器的 `terminal.create` 载荷无法携带/覆盖宿主后端——宿主权威由构造保证，而非运行时检查。
- 各路径本轮行为：

| 场景 | 宿主会话 screen（创建点 1） | 客户端渲染 screen |
|---|---|---|
| 桌面本地终端 | 桌面设置（经 `TerminalPtyConfig.vt_backend`） | pane model 用桌面设置（创建点 2） |
| 桌面远端 pane | 远端宿主自主决定（本轮 = Alacritty） | pane model 用**本地**桌面设置（渲染引擎是客户端本地状态；字节仍先经宿主 baseline/keyframe） |
| WSL 终端 | WSL sidecar 内 agent 自主决定（本轮 = Alacritty） | pane model 用本地桌面设置 |
| agent 远端主机 | agent 自主决定（本轮 = Alacritty，无设置界面） | 同上 |
| 移动端控制器 | 宿主自主决定 | 创建点 3 固定 Alacritty（FFI 无设置通道，移动端 UI 列后续范围） |

- **跨引擎组合必须互通**：宿主 Ghostty × 客户端 Alacritty（及反向）经 Codex keyframe/baseline 格式交换状态，格式与引擎无关；组合矩阵回归是发布门槛（tasks T4.1）。
- 会话生命周期细则：
  - **拆分视图**：新 pane = 新 VT 实例，用当前设置；既有 pane 保持原引擎。
  - **项目切换/恢复**：pane model 重建时按当时设置选引擎；宿主会话若被复用（`RequestedTerminalIdentity` 匹配）则保持原引擎。
  - **应用重启**：恢复持久化布局结构、终端身份与 split tree；重建 screen 按创建时设置选引擎，必要时先安全回退。已结束的本地 PTY 不要求跨进程存活，显式挂载可创建新 PTY。仅当恢复来源已有非空 `output_tail`（如进程内缓存）时，在新 screen 上执行一次安全 replay（model.rs:110-125），不产生 PTY 输入应答。现有磁盘布局不生产输出 tail；不要求跨进程输出历史恢复，不新增生产输出或输入历史落盘（`restart-recovery-contract`）。
  - **断线重连/reattach**：宿主会话与其引擎不变；客户端按基线恢复流程重建渲染状态，不要求两端引擎一致。
  - **复用判定**：后端字段不参与 `RequestedTerminalIdentity`，切换设置不触发 `remove_incompatible_session`。

### D6 初始化失败的安全回退

回退边界 = **screen 构造期、首字节处理之前**（§1.1 时序保证此时 PTY 已 spawn 但 reader 未启动、responder 未写出任何字节）：

```text
new_with_backend(Ghostty, …)
  ├─ feature 关闭 / capability 探测失败 ─► AlacrittyEngine，reason="backend-unavailable"
  ├─ native 初始化/ABI 校验失败 ─────────► AlacrittyEngine，reason="ghostty-init-failed: <详情>"
  └─ 成功 ─► GhosttyEngine，reason=None
```

- 回退只发生在构造边界；**运行中引擎故障不做静默热切换**（避免重复应答/重复事件），按现有错误路径报告。
- 回退不修改保存偏好；通过 `runtime_log_line("terminal", …)` 记录实际后端与原因，桌面在创建回退时给出状态提示（沿用 `status_message` 模式），设置页展示「偏好 Ghostty / 实际 Alacritty + 原因」。
- 对创建点 2，若已有非空 `output_tail`，回退判定必须先于 `process_replay` 恢复引导，保证恢复字节只进入一个引擎且不产生 PTY 输入应答；无 tail 则不重放，不因此新增磁盘生产者。

### D7 Ghostty 集成路线：官方 1.0.2 C ABI + 最小 in-repo 安全封装（优先评估）

**T0.6 已定案。** 采用路线 A，官方 1.0.2 C ABI + 仓内手写 Rust 薄 FFI 和安全封装。库 tag 为 `vt-1.0.2`，peeled commit 为 `573c4a21e02311ae87844af26b6a7a179f82858e`。T2.1 依赖已满足。Windows 产品测试与延后平台分别记录，见[T0.6 定案记录](phase0-route-decision.md)。

**定案前的候选比较与 Windows 子决策**

- **首选**：pin 官方 1.0.2 release 产物（校验 SHA256/minisign），在 `codux-terminal-core` 内新增 feature-gated 最小 FFI 模块（手写或 bindgen 生成的 `extern "C"` 声明 + 安全封装），封装负责：回调数据复制、匹配 destructor 释放、panic 捕获、编译期 `GHOSTTY_VT_VERSION_AT_LEAST` + 运行期 `ghostty_version()`/`ghostty_build_info()` 双重校验、bindings 与 native 库同 pin。
- **Windows 子决策（2026-12-06）**：Windows 生产构建采用固定版本源码离线交叉构建。输入为官方 1.0.2 release 源码、离线依赖和 Zig 0.17.1；产物为 `x86_64-windows-gnu` DLL 与 COFF import library。官方预编译 zip 不再是该路线的前提；本地 DLL 不是官方预编译资产。该选择只确定 Windows 路线，不是 T0.6 整体完成；详见 [phase0-windows-route.md](phase0-windows-route.md)。
- **备选**：`ghostty-vt-rs-sys 0.3.1`（对齐 1.0.2 的 raw FFI）+ 自建安全层。**不采用** `libghostty-vt 0.2.2`（pin pre-1.0，ABI 错位）。
- 整体路线仍由 Phase 0 PoC 结果和 T0.6 定案；Windows 子决策已记录，但不替代整体定案。若两条路线都不满足平台门槛，实验后端不发布，Alacritty 不受影响。
- 不跟 Ghostty main 分支（version.h 已写 1.0.3 但未发布）；升级走独立验证。

### D8 状态表示与持久化：Codex 格式是唯一权威

- 跨引擎差分、远端 baseline/keyframe、恢复 replay 一律使用现有 `TerminalScreenSnapshot` DTO 与 Codex keyframe/紧凑 ANSI 格式。
- **不持久化、不上 wire libghostty snapshot 字节**（官方明确其格式不在 ABI 承诺内）。
- `RingHistory`（文本历史）与 `CaptureReader` 输出管线保持不变；Ghostty 内部 scrollback 上限按 Codex `scrollback_lines` 设置配置（`SCROLLBACK_MAX_LINES`），字节预算与 page 开销在 PoC 实测（U10）。

**v19 选项 a（2026-12-07）**：采用 [逐项合同修订](phase2-contract-revision-option-a.md)，仅接受实验 Ghostty 1.0.2 的 A1 整页留存不足、V2 裁剪软换行扩宽重现、A3.3 keycap VS16 缺失、A3.10 独立 bytes keyframe 软换行缺失、A3.12 compact baseline 源分界不可证这五类限制。Alacritty 的精确留存及恢复合同不变。配置仍为 500/2000/200k，不扩大 native 预算，不新增输出或输入历史落盘。

[E0 可证性](phase2-e0-provability.md) 裁定通用前提不成立：公开 ABI 不足以证明跨 mutation 内容身份、无损历史交接及完整状态重建。方案 B 通用 D8 修订及 E1/E2/E5 gated off；[受限 E1](phase2-e1-restricted-proto.md) 的硬换行隔离原型不接入产品。保持现有 DTO、bytes envelope、紧凑 ANSI 和远端协议，不加入推断式重建或源分界扩展。未知、不完整或不一致的远端历史仍安全拒绝，已有 pane 保留原状态。具体已知差异不是恢复成功豁免。

### D9 拦截层去留

- **OSC 1337;File 内联图片**：libghostty 原生支持 Kitty graphics 而非 iTerm2 File 协议，现有共享拦截层（base64 解码、cell 跨度、预算）**保留为引擎无关层**。
- **OSC 133;A prompt marks**：libghostty 有 semantic prompt 能力，但其行坐标语义与现有「绝对缓冲行坐标、cap 500」合同是否等价属未验证（U7）；PoC 确认前保留共享拦截实现。
- Kitty graphics 本轮不接入渲染；file/临时文件/共享内存图片加载保持默认关闭。

### D10 平台矩阵与 native 分发（实施阶段，本轮不改构建脚本）

| 平台 | 路线（Windows 已定；其余仍为拟议） | 分发 |
|---|---|---|
| Windows x86_64 MSVC（现发布目标） | 官方 1.0.2 源码固定版本离线交叉构建（WSL Zig 0.17.1，`-Dtarget=x86_64-windows-gnu`），产出 DLL + COFF import library；禁止 GNU 静态归档混链 MSVC exe。2026-12-06 Windows 子决策，见 [phase0-windows-route.md](phase0-windows-route.md) | DLL 随 exe 同目录部署，参照 `apps/desktop/build.rs:30-76` 的 conpty.dll 部署/占用处理模式 |
| macOS arm64 / x86_64（现发布目标） | 官方 XCFramework 静态库（两架构分别验证） | 静态链接；签名/公证回归 |
| Linux x86_64（agent） | Zig 0.17 源码构建或经验证的预编译归档；Debian 10 基线兼容性实测 | agent 包内静态链接或随包分发 |
| Android / iOS | **本轮范围外**，移动端构建 feature 关闭 | 后续范围 |

- 许可证：libghostty-vt MIT 与 Codux GPLv3 兼容；静态分发需附第三方 notices/SBOM（实施阶段交付物）。
- CI：feature 关闭矩阵必须保持全绿；feature 开启的验证 job 先 Linux 后 Windows/macOS（实施阶段新增）。

### D11 安全姿态（只开必要 effects）

Ghostty effects 白名单（拟议）：`WRITE_PTY`（查询应答）、bell、clipboard store（OSC 52 → 接现有剪贴板授权路径，不默认放行）、semantic prompt（若 D9 采用）。`TITLE_REPORT`、`XT_CHECKSUM_REPORT`、file/shm 图片加载保持默认关闭；APC 字节上限保持默认。AI watcher 与桌面侧扫描走原始字节流，不依赖新增 effects。本方案不包含任何漏洞利用、攻击测试或恶意输入构造操作；异常输入健壮性以上游 fuzz 承诺与常规回归为据。

## 4. 契约明细（两后端共同遵守）

| 契约 | 内容 | 验证锚点 |
|---|---|---|
| 生命周期 | 构造（含回退）→ process/resize/scroll → 快照 → 销毁；引擎实例线程独占 | headless_screen 内嵌测试 |
| 输入输出 | `process` 64KiB 分块；`process_replay` 绝不产生应答/事件；responder 字节与 alacritty 现状逐条对齐（DSR/CPR、DECRQM、DA、kitty、XTVERSION、OSC 10/11/4） | `headless_screen.rs:2656-2762` 既有测试 |
| 快照 | DTO 字段、SGR 4:x/58、OSC 8、宽字符、cursor 形状、input_mode kitty flags、wrapped_rows、prompt_marks、overscan 全量对齐 | 差分测试（CODUX_TERMINAL_CAPTURE 语料） |
| 增量/恢复 | keyframe 编解码往返、`replace_visible_with_keyframe` 不污染 scrollback、parsed-history 基线保样式/换行 | `headless_screen.rs:2444-2496, 2944` |
| 滚动历史 | scrollback 上限语义、像素滚动小数累积、scroll_to_offset、远端只读视口 overscan | `headless_screen.rs:2871-2925` |
| resize | 网格 resize 与 OS PTY resize 分离（后者仍由 `LocalPtyProcessHandle::resize` 承担）；alt-screen resize 语义；**Windows ConPTY 下 `RESIZE_PULL_SCROLLBACK=false`**；resize 突发收敛 | `headless_screen.rs:2477-2496` + ConPTY 手动回归 |
| 事件 | OSC 52 写入→ClipboardStore（读取拒绝）、BEL→Bell；通知/进度等仍由引擎外侧扫描负责 | 既有测试 + 桌面 output_protocol 测试 |
| 内存 | RingHistory 预算不变；Ghostty page 开销与图片存储上限纳入 PoC 实测 | U10 |

## 5. 设置 UI 设计（拟议）

- 位置：General 设置页 → 「Terminal Text」卡片（`settings/panes/general.rs:156`），在 「Terminal Shell」行之后、「Paste Images as Paths」行之前新增一行。
- 控件：`settings_select_impl`，id `settings-terminal-vt-backend`；选项 `Alacritty`（标注「默认 · 稳定」）与 `Ghostty`（标注「实验」）。
- i18n 键（实施阶段补全 en/zh/ja/ko）：`settings.terminal_vt_backend`（“VT Backend”/“VT 后端”）、`settings.terminal_vt_backend.help`（“Applies to newly opened terminals. Ghostty is experimental.”/“仅应用于新打开的终端。Ghostty 为实验后端。”）、实验/禁用/回退提示文案。
- 状态展示规则：
  1. capability 可用：两选项均可选；选择即保存（`save_settings_async` 模式），状态栏反馈保存结果。
  2. capability 不可用（feature 关闭或 native 探测失败）：Ghostty 选项禁用，帮助文案说明原因（“此构建未包含实验后端”/“实验后端初始化失败”）。
  3. 保存偏好为 Ghostty 但实际回退：选择器仍显示 Ghostty（偏好），行内附「当前新终端实际使用 Alacritty + 原因」提示；**不改写保存值**。
  4. 切换成功不触碰既有终端；帮助文案明确「仅应用于新打开的终端」。
- 动作：`settings_actions.rs::set_terminal_vt_backend`，仿 `set_terminal_shell`（含 `status_message` 与 `invalidate_ui_region`）；不调用 `apply_terminal_text_settings` 之类对既有 pane 的热更新。

## 6. 回滚路径

| 层级 | 操作 | 效果 |
|---|---|---|
| 用户 | 设置切回 Alacritty | 后续新建实例全部 Alacritty；已运行的 Ghostty 实例继续运行至关闭，不被强切 |
| 构建 | 关闭 `ghostty-vt` feature 发布 | 所有实例 Alacritty；保存偏好保留，UI 显示禁用与原因 |
| 实施 | 各 Phase 独立回滚（见 tasks.md） | Phase 1 抽象重构可整体 revert（行为等价）；Phase 2/3 按 feature/开关复位 |
| 应急 | Ghostty 运行期严重问题 | 引导用户切回 Alacritty 并新建终端；不承诺运行中实例热切换 |

## 7. 未验证事项与发布阻塞（缺口文档）

> 本节是实验后端放行的唯一缺口清单。「放行条件」未满足前，相关需求不得进入受控实验发布；Alacritty 默认路径的发布不受这些缺口阻塞（feature 关闭即现状）。

> **2026-12-06 状态注记**。下表保留原验证动作与放行条件。U4、U5 以及 T3.6 设备和适用平台/WSL 实测按用户决定延后。编码完成后标记待测试，不计为通过或永久豁免。编码、Windows 测试与发布准备可继续。Windows 测试完毕后即批准发布，实际执行仍须独立确认。[T0.6 定案记录](phase0-route-decision.md)

| # | 事项 | 影响的需求 | 现有证据 | 影响 | 验证动作 | 放行条件 | 决策属性 |
|---|---|---|---|---|---|---|---|
| U1 | v1.9.0 迁离 Ghostty 的动机 | 全部 Ghostty 需求 | CHANGELOG.md:450 仅述事实；Zig 残留清除暗示构建复杂度，未证实 | 若迁离原因（如构建/维护成本）在 1.0.2 下仍成立，实验后端可能重蹈覆辙 | Phase 0 考古 v1.9.0 前后提交与 issue；对照 1.0.2 现状逐条评估 | 动机已查明且逐条有对策；若存在无法对策的根因，**需用户决策**是否继续 | 用户决策点 |
| U2 | Rust 绑定路线（官方薄 FFI vs ghostty-vt-rs-sys） | R1/R10 | **2026-12-06 定案**。路线 A 已定案，Linux 薄 FFI 最小运行通过。路线 B 仅静态比较。[Linux PoC](phase0-linux-poc.md)。原记录：上游调研 §5：无官方绑定、社区分裂、`!Send/!Sync` | 选错路线导致 ABI 错位或维护负担 | T0.2 PoC 两路线各做最小 feed→snapshot 验证 | 一条路线在 Linux 完成验证并记录决策 | 实施前置验证 |
| U3 | Windows MSVC 链接与 CRT | R2/R10、Windows 发布 | **2026-12-06 定案**。G4 受控复现比对 PASS。固定源码离线交叉构建 DLL + COFF import library，产品级 feature 与打包待验。[复现报告](phase0-windows-reproduction.md)。原记录：T0.3 已实测：官方 1.0.2 源码离线交叉构建的 DLL + import library 可被 MSVC 链接并正常运行；2026-12-06 Windows 生产构建路线已选定为固定源码离线交叉构建（[phase0-windows-route.md](phase0-windows-route.md)） | Windows 是主发布平台；库级链接已通过，产品级 feature 构建、打包和回归未执行 | T0.3 链接 PoC 已完成；后续按 T2.1/T4.4 完成 feature 开启的产品级构建、打包与回归。不再需要自建 MSVC 静态归档路线 | x86_64-pc-windows-msvc 下 feature 开启构建+运行通过（产品级，未完成） | 实施前置验证 |
| U4 | macOS 双架构打包/签名 | R2/R10、macOS 发布 | **2026-12-06 定案**。G5 待测试。可信 XCFramework 本体待核验，双架构原生运行 0/2，待用户安排环境后重启。[macOS 核查](phase0-macos-poc.md)。原记录：官方 XCFramework 含 arm64/x86_64 静态库；社区预编译仅 arm64 | 发布矩阵要求两架构 | T0.4：两架构分别构建、签名/公证冒烟 | 两架构 feature 开启产物通过冒烟 | 实施前置验证 |
| U5 | Linux Debian 10 基线 + Zig 0.17 | agent 平台 | **2026-12-06 定案**。G3 待测试。Rust PoC 最终链接最高 GLIBC_2.28，Ubuntu 普通功能通过。Debian 10 真实运行与完整 agent 离线链接待用户安排环境后重启。[链接基线](phase0-linux-debian10-linkage.md)。原记录：上游调研 §5.6：Linux 无官方预编译；agent 在 Debian 10 基线 Docker 构建 | agent 无法启用实验后端则 Linux 仅 Alacritty（可接受降级） | T0.2 附带验证基线容器内构建耗时与 glibc 兼容 | 构建通过，或明确记录 Linux 实验后端缺席并获认可 | 实施前置验证 |
| U6 | GHSA-jqr7-69mm-v35h 修复覆盖 | R10（版本 pin） | **2026-12-06 定案**。T0.5 已核验修复提交 0af5c9e55 是 vt-1.0.2 的祖先。该公告已修复，版本 pin 放行。[版本安全核验](phase0-version-safety.md)。原记录：公告存在（Moderate，宽页缩窄崩溃）；affected/patched 表未取到 | 若 1.0.2 受影响，pin 版本存在已知崩溃 | 核验公告 patched 版本/commit 与 1.0.2 关系；必要时等待修复版 | 确认 pin 版本已修复或有明确缓解 | 实施前置验证（阻塞 pin 定案） |
| U7 | OSC 133 行坐标语义等价 | R8（prompt_marks） | libghostty 有 semantic prompt；现有合同为绝对缓冲行坐标 cap 500 | prompt 跳转（cmd+up/down）错位 | T2.5 差分：同语料下 prompt_marks 对比 | 等价则用原生；不等价保留共享拦截层并记录 | 实施前置验证 |
| U8 | 查询应答全集对齐 | R8（responder） | 上游 WRITE_PTY 回调机制存在；逐条应答内容未实测 | TUI 探测失败/挂起（kitty、DECRQM、OSC 10/11） | T2.3 对照既有 responder 测试逐条差分；ConPTY 下复测 | 既有 responder 测试在 Ghostty 引擎全绿 | 实施前置验证 |
| U9 | resize/reflow 与 ConPTY 一致性 | R8（resize） | 官方指南要求 ConPTY 设 RESIZE_PULL_SCROLLBACK=false；reflow 差异未知 | 窗口拖动后屏幕错位、历史丢失 | T2.7：vim/tmux/PowerShell 反复 resize + 突发收敛测试 | Windows/macOS resize 回归通过 | 实施前置验证 |
| U10 | Codux 负载性能/内存 | 实验发布 go/no-go | 上游基准（1.0.2 release notes）非 Codux 实测；默认 page ~400KB/终端、图片 10MB 上限 | 多终端场景 RSS 失控或渲染卡顿 | T4.3：真实语料 + 1/10/100 终端 RSS、吞吐、快照延迟对比 | 不劣于 Alacritty 基线或差异可接受并记录；**是否接受差异需用户决策** | 用户决策点 |
| U11 | Android/iOS 工具链集成 | 后续范围 | 上游 iOS XCFramework 存在；Android 需 NDK 交叉编译，未验证 | 移动端无法启用实验后端 | 后续范围独立 PoC | 本轮不阻塞（移动端固定 Alacritty） | 后续范围 |
| U12 | snapshot 字节格式不稳定 | R8/R10 | 官方 stability 页明确排除 | 跨版本持久化损坏 | 设计已规避（D8：不持久化 native snapshot）；回归确认无泄漏 | 代码审查确认无 native snapshot 持久化/wire 路径 | 设计已规避 |
| U13 | agent/WSL 宿主侧设置通道 | R6 扩展 | agent 无设置 UI；TerminalPtyConfig 后端字段不上 wire | 远端宿主本轮无法选 Ghostty | 后续范围：宿主侧配置接口设计 | 本轮不阻塞（固定 Alacritty 已定义） | 后续范围 |
| U14 | `TERM_PROGRAM=ghostty` wrapper 兼容 | R8（AI CLI 行为） | tool-wrapper.sh:991 设 TERM_PROGRAM=ghostty；部分 AI CLI 行为与该身份绑定 | 引擎更换后工具行为漂移 | T4.2 附带复验 Claude/Codex 等 wrapper 场景 | 关键 AI CLI 场景回归通过 | 实施前置验证 |

**用户决策点汇总**：U1（历史根因无法对策时是否继续）、U10（性能/内存差异是否接受）、以及 Phase 5 是否进入受控实验发布与后续是否转正/移除 Alacritty（独立决策）。其余为实施前置验证，不需要用户预先判断。

**v19 相关 U 项增量**：U9 仅按新合同记录 A1/V2 和 A3.10 的已知 reflow 限制；Windows no-pull 不变，A3 其余几何、真实 TUI 和其他平台验证仍开放。U10 的 Codux 性能/内存必须经 T4.3 实测，是否接受差异仍须用户另行决策；受限 E1 的 RSS 结果不代替它。U12 保持无 native snapshot 持久化及 wire 路径。U6 的固定 1.0.2 路线不变，U7 的 prompt marks 合同不变；U13 远端扩展仍不在本轮范围。Windows 测试完毕后的条件性决定不替代 T5.1 实际发布独立确认。

## 8. 实施入口（现有代码锚点）

- [VT 引擎 facade 与合同](../../../../crates/codux-terminal-core/src/headless_screen.rs)
- [宿主会话创建点](../../../../crates/codux-runtime-live/src/terminal_pty/session.rs)
- [会话管理与复用判定](../../../../crates/codux-runtime-live/src/terminal_pty/manager.rs)
- [TerminalPtyConfig / RequestedTerminalIdentity](../../../../crates/codux-runtime-live/src/terminal_pty/config.rs)
- [桌面 pane 渲染创建点](../../../../apps/desktop/src/terminal/model.rs)
- [TerminalConfig 与设置消费](../../../../apps/desktop/src/terminal/config.rs)、[terminal_config_for_settings](../../../../apps/desktop/src/app/terminal_state.rs)
- [创建配置组装 terminal_pty_config_with_view](../../../../apps/desktop/src/terminal/pane.rs)
- [设置服务 terminal setters](../../../../apps/desktop/runtime/src/settings/service_preferences/terminal.rs)、[summary](../../../../apps/desktop/runtime/src/settings/summary.rs)、[typed/sanitize](../../../../apps/desktop/runtime/src/settings/app_settings/sanitize.rs)
- [RuntimeService 设置包装](../../../../apps/desktop/runtime/src/runtime_state/service_projects_settings/settings.rs)
- [设置 UI General 面板](../../../../apps/desktop/src/app/settings/panes/general.rs)、[设置动作](../../../../apps/desktop/src/app/settings_actions.rs)
- [控制器历史 screen（本轮不改）](../../../../crates/codux-terminal-core/src/remote_pty.rs)、[FFI 路由（本轮不改）](../../../../crates/codux-protocol-ffi/src/output_router_exports.rs)
- [ConPTY 部署模式参照（本轮不改）](../../../../apps/desktop/build.rs)

### D8 增量：历史重连证明与有限恢复（2026-12-06）

用户已确认 `bounded-safe-history-recovery`：保持 500/2000/200k、无新增历史落盘，未知/false/不一致及不支持证明的旧端安全拒绝，已有画面和锚点不覆盖。采用独立 V1 capability 与 per-request proof；具体 wire 见 [协议](../../../protocol.md)，实施和真实验证边界见 [历史证明专项报告](phase3-history-proof.md)。不改变双 VT API、系统 PTY、无落盘重启合同及发布门槛；旧旧端风险保留，不代表完整 T3.6 通过。
