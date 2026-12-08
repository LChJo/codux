# 新增实验性 Ghostty VT 后端（Alacritty 保持默认）

> 状态：已确认 Spec，Phase 0 历史调查与 PoC 证据见 [implementation-gaps.md](implementation-gaps.md)。2026-12-04 用户“批准 Phase 1 先行”，仅实施纯 Alacritty 抽象重构及普通功能回归，实测状态见 [phase1-implementation.md](phase1-implementation.md)。Ghostty、设置接线、平台放行及发布仍为后续阶段，不宣称已集成或验收。

## 背景

以下事实已由本目标的两份已完成调研（Codux 源码架构分析、libghostty-vt 上游调研）与本次针对性源码核对确立：

1. **PTY 与 VT 仿真已解耦。** OS PTY 由 `codux-terminal-pty` 中的 `portable-pty 0.9`（Windows ConPTY / Unix openpty）承担；VT 状态引擎是 `codux-terminal-core/src/headless_screen.rs` 中的 `alacritty_terminal 0.26`。`crates/README.md` 明文规定 terminal core 不得启动进程。
2. **libghostty-vt 只是 VT 仿真库。** 官方 `terminal.h` 明确「It doesn't draw and it doesn't talk to a pty」；公开 C API 没有任何 spawn/openpty/read/write(fd)/kill/wait 能力。因此「替换系统 PTY」不可行，可行边界是**替换 PTY 之上的 VT 状态引擎**。
3. **上游已具备稳定 C ABI。** libghostty-vt 1.0.0（2026-11-06）起 C ABI 稳定，最新正式版 1.0.2（2026-11-24），MIT 许可。但 Rust 绑定无官方方案、社区绑定分裂且线程模型受限（`!Send + !Sync`），Windows MSVC 链接官方静态库不被 `link.exe` 接受，snapshot 字节格式不在 ABI 承诺内。
4. **Codux 曾用过 Ghostty。** `CHANGELOG.md` v1.9.0（2026-06-18）记载从 vendored Ghostty bindings 迁移到 `alacritty_terminal` 并清除 Ghostty/Zig 构建残留；**迁离的具体动机未被记录**，重新引入前必须先调查（见 design.md 未验证事项 U1）。
5. **引擎替换面收敛。** 全仓 alacritty 依赖仅在 `headless_screen.rs` 一个文件；但其对外合同（快照 DTO、查询应答 responder、keyframe/baseline 编码、replay 语义）被 GPUI 渲染器、移动端 FFI 与远端终端协议三方消费，必须逐条保持。

## 目标

- 在 `codux-terminal-core` 内建立统一的 VT backend 抽象，使 `HeadlessTerminalScreen` 的对外 API 与快照/协议合同不变，内部可承载两个引擎实现。
- **Alacritty 保持默认、稳定后端**；Ghostty 作为**实验后端**，仅在启用编译期 feature 的构建中可选。
- 在桌面设置的终端区域新增「VT 后端」选项，允许用户更改后续新建终端实例的默认后端；保存偏好与实例实际后端严格区分。
- 定义安全回退、作用范围（仅新实例）、宿主权威（远端/WSL/agent 宿主自主决定）与回滚路径，保证任何情况下 PTY 层、GPUI 渲染与远端协议语义不退化。

## 变更概要

- **后端抽象**：`HeadlessTerminalScreen` 保持现有公开 API；内部引入私有 `VtEngine` trait 与 `VtBackendKind { Alacritty, Ghostty }` 枚举，引擎实例固定在现有 screen worker 线程内（拟议，见 design.md D1/D2）。
- **编译期能力门**：`codux-terminal-core` 新增默认关闭的 `ghostty-vt` cargo feature。未启用时产物与现状完全一致，Ghostty 选项在运行时不可选。
- **运行时设置**：`settings.json` 新增键 `terminalVtBackend`，取值 `"alacritty"`（默认）/ `"ghostty"`；缺失或未知值一律归一为 `"alacritty"`；沿用现有 `SettingsService` → `SettingsSummary` → `TerminalConfig` → 创建路径（拟议，见 design.md D4）。
- **设置 UI**：General 设置页「Terminal Text」卡片新增一行后端选择，Ghostty 标注实验状态；能力不可用时禁用该选项并给出原因；保存偏好为 Ghostty 但实际回退时明确展示差异，不静默改写用户选择。
- **安全回退**：Ghostty 引擎初始化失败时，在**首字节处理之前**的构造边界回退 Alacritty，记录并报告实际后端与原因；不触碰已运行的引擎、不重放字节。
- **作用范围**：设置只影响后续创建的 VT 实例；现存会话与进程不被销毁或重启，不提供 live hot-swap。远端宿主、WSL sidecar、agent 与移动端控制器本轮固定 Alacritty（宿主权威，见 design.md D5）。

## 影响范围

各阶段计划触及的代码路径（实际 Phase 1 范围见实施报告）：

| 层 | 路径 | 变更性质 |
|---|---|---|
| VT 引擎 | `crates/codux-terminal-core/src/headless_screen.rs` | 内部重构为 backend 抽象 + Alacritty 适配；新增 Ghostty 适配模块（feature 内） |
| VT 引擎 | `crates/codux-terminal-core/Cargo.toml` | 新增默认关闭的 `ghostty-vt` feature 与可选 native 依赖 |
| 会话创建 | `crates/codux-runtime-live/src/terminal_pty/session.rs:137`、`config.rs` | `TerminalPtyConfig` 新增不参与 serde 的后端字段；创建点按配置选引擎 |
| 桌面渲染 | `apps/desktop/src/terminal/model.rs:79`、`config.rs`、`pane.rs:407` | `TerminalConfig` 携带后端偏好并传入渲染 screen |
| 设置 | `apps/desktop/runtime/src/settings/`（types/summary/default_summary/service_preferences/app_settings） | 新键、默认值、sanitize、setter |
| 设置 | `apps/desktop/runtime/src/runtime_state/service_projects_settings/settings.rs` | `set_terminal_vt_backend` 包装 |
| 设置 UI | `apps/desktop/src/app/settings/panes/general.rs`、`settings_actions.rs`、i18n 资源 | 新设置行、实验标注、禁用态、回退提示 |
| 控制器 | `crates/codux-terminal-core/src/remote_pty.rs`、`crates/codux-protocol-ffi/` | **本轮不改**：控制器历史 screen 固定 Alacritty |
| PTY | `crates/codux-terminal-pty/`、`apps/desktop/build.rs` 的 ConPTY 部署 | **本轮不改**；实施阶段仅按平台矩阵追加 Ghostty native 库分发 |

- 受影响 spec：`terminal-vt-backend`（新增，见 [specs/terminal-vt-backend/spec.md](specs/terminal-vt-backend/spec.md)）。
- 远端终端协议（v3.2）消息集、keyframe/baseline 字节格式、viewport 租约语义**不变**；后端字段不上 wire。
- 依赖前提：两份已完成调研结果（`work_result:partner_run:action_b5bb2421…`、`work_result:partner_run:action_f1fd3b94…`）。

## 非目标

- **不替换 OS PTY / portable-pty**：spawn、resize（`TIOCSWINSZ`/`ResizePseudoConsole`）、kill/wait、Job Object/进程组、ConPTY vendored DLL 加载序全部保留。
- **不做 live hot-swap**：不切换已运行终端实例的引擎，不重放历史字节到运行中引擎。
- **不移除 Alacritty**：是否转正 Ghostty、是否移除 Alacritty 是实验发布后的独立决策。
- **不重写 GPUI 渲染器 / 输入编码**：`renderer.rs`、`keys.rs`、`mouse.rs`、`terminal_input.rs` 与引擎无关的原始字节侧扫描（DEC 2026/2031、OSC 9/777）保持不变；本轮不接入 libghostty 的 render state 或 input encoder。
- **不做移动端设置界面与 Android/iOS native 集成**：列为后续范围；移动端构建保持 feature 关闭。
- **不做 agent/WSL 宿主侧设置界面**：本轮其宿主会话固定 Alacritty；远端配置同步列为后续范围。
- **不做性能断言**：上游基准数字仅作量级参考，Codux 负载实测是实施阶段门槛。
- **不修改其他原有 Spec**；Phase 1 不修改 Cargo 依赖或构建脚本，不提交、不推送、不切分支。

## 文档导航

- [行为规范（delta）](specs/terminal-vt-backend/spec.md)
- [架构与决策（含未验证事项与发布阻塞）](design.md)
- [实施任务与验收](tasks.md)
