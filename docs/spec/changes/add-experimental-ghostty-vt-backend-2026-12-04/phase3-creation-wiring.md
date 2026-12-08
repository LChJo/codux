# T3.4 — 新终端 VT 后端偏好接线与隔离验证

日期：2026-12-06；Windows x86_64 MSVC。本次范围为已确认 Spec 的 T3.4，T3.6 由后继 Work 负责。用户已恢复 T3.4 及后续非阻断暂停，原依赖、技术决策和发布门槛不变。

## 1. 结论与实现边界

**T3.4 本地 Windows 验收通过，可以勾选；G9/Phase 3 保持开放。** Alacritty 仍是默认且唯一实际接入的 VT 引擎。保存 ghostty 表示偏好，当前构建的真实新建 screen 请求 Ghostty 后回退为 Alacritty（`backend-unavailable`），没有运行 Ghostty，也没有改写偏好。此次接线不需要 T2.1/T0.6 放行；实际 Ghostty 接入仍需满足这些条件。

| 文件（相对仓库根） | 改动 |
|---|---|
| apps/desktop/src/terminal/config.rs | TerminalConfig 增加 VtBackendKind 字段，默认 Alacritty |
| apps/desktop/src/app/terminal_state.rs | terminal_config_for_settings 读取已归一的 summary 字段（ghostty → Ghostty，其余 → Alacritty） |
| apps/desktop/src/terminal/pane.rs | terminal_pty_config_with_view 传递新实例的偏好 |
| crates/codux-runtime-live/src/terminal_pty/config.rs | TerminalPtyConfig 增加本地字段、serde(skip)；序列化及 stdio 帧回归 |
| crates/codux-runtime-live/src/terminal_pty/session.rs | 宿主真实 screen 改用 new_with_backend，仍安装原 responder |
| apps/desktop/src/terminal/model.rs | 桌面真实 screen 改用 new_with_backend，仍无 responder |
| apps/desktop/src/terminal/view.rs | 仅 cfg(test) 的只读真实 screen 后端报告 |
| crates/codux-runtime-live/src/terminal_pty/tests/manager.rs | 新增 Windows 真 PTY 创建及同 identity 复用测试 |
| apps/desktop/src/app/settings_actions/tests.rs | 扩展隔离 headless 测试：偏好切换后新宿主、新桌面本地/hosted 渲染 screen，旧 pane 不变 |
| apps/desktop/runtime/src/remote/controller.rs | 原实际 create 发送捕获测试显式请求 Ghostty，验证载荷隔离 |
| apps/desktop/runtime/src/remote/host/tests/terminal_lifecycle.rs | 原 host create plan 测试添加非协议字段，验证宿主默认未被覆盖 |
| docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/tasks.md、implementation-gaps.md、本报告 | 同步 T3.4 及后续非阻断恢复状态 |

未改 Cargo.toml/Cargo.lock、FFI、native 依赖、feature、capability、现有 manager 诊断、新日志或创建反馈（T3.5）；未改 PTY spawn/kill/wait/resize、wire DTO、backend/session identity。此前 Phase 1 和 T3.1–T3.3 的工作树改动均保留。旧构造入口可继续使用，remote_pty.rs、移动 FFI 历史 screen、通用夹具维持 Alacritty。

## 2. 两创建点的偏好与真实后端证据

- 本地创建链：SettingsSummary → terminal_config_for_settings → TerminalConfig → terminal_pty_config_with_view → TerminalPtyConfig → TerminalManager → TerminalPtySession::spawn。桌面渲染并行从 TerminalConfig → TerminalView::new → TerminalModel::new。
- 宿主 screen 构造仍在 PTY spawn 之后、注册 reader 之前，原 initial_remote_screen_scrollback/responder/query colors 顺序未改；桌面在 set_event_sink 和 process_replay 之前构造。无第二次构造、重复进料或重复应答路径，现有 replay/事件行为不变（源码顺序回读与完整 core/desktop 回归）；完整重启/重连情境仍归 T3.6。
- 新增 Windows 专项 `vt_backend_creation_and_identity_reuse`：用既有隔离测试进程作为真实 PTY，Alacritty 初建 → 同 terminal id/identity 改 Ghostty → Arc::ptr_eq 证明同宿主对象、无回退 → 新 terminal id 创建 → 实际 Alacritty + backend-unavailable，收到进程直接输出的 INSTANCE 与运行时绑定的生成实例 ID 一致。仅清理本测试创建的会话。RequestedTerminalIdentity 仍只有 cwd/project_id/session_key；remove_incompatible_session 与桌面 pending/hosted config match 未改。
- 扩展真实 headless `terminal_vt_backend_action_headless`：复用 T3.2 正式 RuntimeService/异步保存入口、真实 cmd PTY、GPUI pane/model；切换 ghostty → 非法值归一 alacritty → ghostty。每次由更新后主窗口 summary 生成配置并实际新建本地 pane+宿主，读取两真实 screen 的实际后端和回退原因；同时通过 pending hosted pane 构造路径创建本地 renderer（不建立远端连接）。旧 pane entity/instance、配置、font size 27px、宿主屏幕 snapshot、created_at、运行状态和尺寸不变。真实文件回读仍为所保存偏好。最终故意不可写的保存失败仍无 summary 更新/成功广播。
- 最终全量日志实际输出：

  ```text
  T3.4 preference=Ghostty, actual=Alacritty, fallback=Some("backend-unavailable"); existing pane unchanged; new local host and local/hosted render screens verified
  T3.4 preference=Alacritty, actual=Alacritty, fallback=None; existing pane unchanged; new local host and local/hosted render screens verified
  T3.4 preference=Ghostty, actual=Alacritty, fallback=Some("backend-unavailable"); existing pane unchanged; new local host and local/hosted render screens verified
  ```

隔离夹具回读（本次全量，2026-12-06 00:20:53 本地时间）：

- `C:/Users/Bry/AppData/Local/Temp/codux-vt-action-bcd3dc4d-a798-4d3c-9d4a-81b0503df6e5/completed` = `success, failure, existing pane and PTY verified`。
- 同目录 support/saved-settings.json 保持 terminalFontSize "18"、terminalVtBackend "ghostty"；support/settings.json 为测试故意制造的不可写目录。没有触碰用户真实设置。真实 native 四态仍随 desktop 全量执行，Ghostty 可用态依然只是隔离预览。

## 3. 协议隔离与宿主权威

| 路径 | 核对和实测 |
|---|---|
| TerminalPtyConfig serde | Ghostty 和默认 Alacritty 配置序列化结果相同；正常往返默认 Alacritty；额外的 vtBackend/vt_backend 不参与反序列化 |
| runtime-stdio | 用实际 RuntimeStdioFrame::Request + encode/decode 函数编码 terminal.create（与 WslRuntimeClient 请求路径一致），字节无 vtBackend、ghostty；添加额外字段的帧反序列化回 TerminalPtyConfig 后仍为 Alacritty。源码确认 WslRuntimeClient::open_terminal 使用 serde_json::to_value(config)，agent RuntimeStdioTerminals::create 直接 from_value。未启动 WSL |
| 远端 terminal.create | RemoteController::open_terminal 真正经过 CapturingReplyTransport 的请求载荷，无 vtBackend/vt_backend/ghostty；原 project/worktree/env 约束仍断言。host remote_terminal_plan_from_envelope 对额外字段仍产生默认 Alacritty，原 layout/restore 断言未删 |
| agent / 移动 | agent 的 terminal.create 手工构造白名单及默认值，无设置入口；remote_pty/FFI 继续使用旧构造，无 FFI 通道。Windows agent 编译检查通过，未接入 native |

远端 pane 渲染本地偏好与宿主自主决定是两件事：上表证明本地偏好不进入 wire，也不能覆盖接收方的默认；隔离 Hosted renderer 证明桌面渲染可以独立选择。真实双端连接与生命周期全场景由 T3.6 另验，不将捕获传输或 pending renderer 记为真实跨机器联调。

## 4. 测试驱动和实际命令

仓库根 PowerShell，当前进程 PATH 加入已安装的 `C:/Users/Bry/.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin`；TEMP/TMP 保留仓库外的 Windows TEMP。headless 子进程自动以 UUID TEMP 隔离 HOME/USERPROFILE/APPDATA/LOCALAPPDATA/TEMP/TMP，不写真实用户配置。所有 Cargo 命令使用 --locked --offline，无安装或下载。以下日志为实际执行产物（相对本报告）。

| 阶段 | 命令 | 退出码、统计 | 日志 |
|---|---|---|---|
| RED 宿主/serde | `cargo test --locked --offline -p codux-runtime-live --lib vt_backend` | 101；E0560/E0609 缺 vt_backend，0 tests | [red-live](../../../../target/t34-red-live.log) |
| GREEN 宿主/serde | 同上 | 0；2 passed / 0 failed / 0 ignored / 327 filtered | [target-live](../../../../target/t34-target-live.log) |
| RED 桌面 | `cargo test --locked --offline -p codux --bin codux terminal_vt_backend_action_headless` | 101；E0609/E0599 缺配置字段及测试报告读取，0 tests | [red-desktop](../../../../target/t34-red-desktop.log) |
| GREEN 桌面 | 同上 | 0；1 passed / 0 failed / 0 ignored / 324 filtered | [target-desktop](../../../../target/t34-target-desktop.log) |
| 实际远端载荷 | `cargo test --locked --offline -p codux-runtime --lib open_terminal_sends_project_and_worktree_scope` | 0；1 passed / 0 failed / 0 ignored / 419 filtered | [target-remote](../../../../target/t34-target-remote.log) |
| 宿主 create plan | `cargo test --locked --offline -p codux-runtime --lib remote_terminal_create_plan_does_not_reuse_saved_layout_terminal` | 0；1 passed / 0 failed / 0 ignored / 419 filtered | [target-host-plan](../../../../target/t34-target-host-plan.log) |
| **最终两库全量** | `cargo test --locked --offline -p codux-runtime-live -p codux-terminal-core --lib` | **0；runtime-live 328 passed / 0 failed / 1 既有 ignored；core 142 passed / 0 failed / 0 ignored；各 0 filtered** | [live-core-full](../../../../target/t34-live-core-full.log) |
| **最终 desktop 全量** | `cargo test --locked --offline -p codux --bin codux` | **0；325 passed / 0 failed / 0 ignored / 0 filtered，7.38s** | [desktop-full](../../../../target/t34-desktop-full.log) |
| agent 直接依赖编译 | `cargo check --locked --offline -p codux-agent --bin codux-agent` | 0；19.48s，编译检查不统计 tests | [agent-check](../../../../target/t34-agent-check.log) |

RED 首个 shell 调用因 PowerShell Stop 把 Cargo stderr 警告当作 NativeCommandError，立即以正常错误处理重跑并取得上述 Cargo 101（完整 RED 日志）。随后最小接线转绿；补强实际 stdio 编码与 hosted renderer 断言后，两套最终全量均通过，无新增 ignore/skip。runtime-live 既有 ignored 为 owner_probe_child。未用前序 T3.3 结果替代本次；T3.4 原命令误写 codux --lib（与 B1 及 T3.3 一致，无 lib target），本次以真实 binary 入口修正，不降低覆盖。既有编译警告保留。

## 5. 交接与未验证项

- T3.6 后继 Work：复用本次真实新建 PTY/渲染 screen、同 identity 复用、隔离保存及实际 wire 测试证据；仍需要该项 D5 全表、完整拆分/项目切换/重启 replay/断线重连/远端、WSL/agent/移动情境的场景清单和其指定 smoke 验收。当前未启动 WSL、未执行跨平台/真实远端全矩阵，不提前宣称 T3.6 通过。
- T3.5 仍依赖 T2.1，未实施新日志/创建提示；G9 与 Phase 3 不关闭。G3 Debian 10、G4 Windows 生产路线、G5 macOS 双架构、G6/T0.6 继续阻塞；Phase 2/4/5 原依赖与发布用户确认不变。当前无 Ghostty native 实际运行证据、不批准集成或发布。
- HEAD：`fe7606f8fdab7b5a305e01438d516b763337339b`；未暂存、未提交、未推送、未发布。保留进入本 Work 前的 core/agent/设置/UI/Spec 工作树修改；本项生产接线仅定向修改上述文件。
