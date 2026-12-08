# T3.2 — RuntimeService 包装、异步设置动作及反馈链路

> 2026-12-05：T3.2 已实施并通过 Windows 本地验收，Runtime 415 passed / 5 既有 ignored、桌面 binary 321 passed，均 0 failed。仅恢复 T3.2，T0.6 未放行；G9 保持开放；保存 Ghostty 偏好不代表启用 Ghostty 或批准发布。

## 1. 前置与范围

- 按 [tasks.md](tasks.md) T3.2、[design.md](design.md) D4/D5 与 [需求增量](specs/terminal-vt-backend/spec.md) 实施，遵守 `docs/spec/AGENTS.md`。
- 继承 T3.1 已验收结果 `work_result:partner_run:action_ae8f54f4-05f7-48a8-9f3e-910b8369217a:COMPLETED`（[设置持久化报告](phase3-settings-persistence.md)：定向 28 passed、全库复验 413 passed / 0 failed / 5 既有 ignored）；Phase 1 Windows-only 已通过，未重跑其 PoC/PTY 全量回归。
- 写入前核查 Git 状态及差异，保留已有 agent smoke、core 引擎抽象及测试、T3.1 设置字段/默认/归一/测试、Spec 文档；仅定向编辑本项直接所需文件。

## 2. 实现与路径

| 文件（仓库根相对） | 修改 |
|---|---|
| `apps/desktop/runtime/src/runtime_state/service_projects_settings/settings.rs` | RuntimeService setter 经既有 `update_settings_with_side_effects` 调用 SettingsService |
| `apps/desktop/runtime/src/settings/service_preferences/terminal.rs` | VT 偏好专用确认写入，沿用原归一函数；不改变其他设置项的异步写入 |
| `apps/desktop/src/app/settings_actions.rs` | `set_terminal_vt_backend` 通过 `save_settings_async`，成功应用本地 summary、发布偏好更新、状态反馈；失败走既有错误反馈 |
| `apps/desktop/src/app/app_events.rs` | 标记偏好更新 revision，区分通用设置更新；避免收到单纯 VT 偏好广播的其他窗口对已有 pane 热更新 |
| `apps/desktop/runtime/src/runtime_state/service_core_tests.rs`、`service_core_tests/settings.rs` | 注册并新增两组 RuntimeService 测试 |
| `apps/desktop/src/app/settings_actions/tests.rs` | 事件合并边界及 Windows headless 动作实际链路测试 |
| 本报告、`tasks.md`、`implementation-gaps.md` | 记录本项结果及开放缺口 |

设置动作将同步磁盘写入放在既有异步 worker 中，不阻塞 UI 线程。原 `update_string` 经 `ConfigStore::save_snapshot` 仅更新缓存并排队，后台磁盘写失败只写日志，可能先报告成功。针对本项真实保存/失败合同，VT setter 改用现有 `ConfigStore::update_sync`：在写锁内准备下一份 raw，复用 `sanitize_terminal_vt_backend`，写入成功才交换缓存并递增 revision、返回 summary；失败返回 Err、缓存未变。沿用原保存行为清除 AI legacy runtimeTools，其他字段保留。未改变 T3.1 的归一/缺失键/默认合同。

`RuntimeService::update_settings_with_side_effects` 比较变更前后的 AppSettings；其副作用分支仅涉及 language、icon_style、sleep_mode、remote，单改 VT 偏好不命中。成功回调调用 `apply_settings_summary_local`，而非会发布通用事件的 `apply_async_settings_summary`；再发布专用 revision 和 child-window settings 通知。接收窗口 `apply_settings_update_event` 只在最新为 VT 偏好更新且没有尚未消费的通用更新时走轻量 summary 路径，避免调用 `apply_terminal_text_settings`（该方法会设置 PTY query colors 并遍历 pane 调用 `update_config`）。通用更新仍走原路径，避免将其他设置更新误吞。失败走 `save_settings_async` 的 Err 分支，不应用 summary、不发更新事件。

本项没有调用终端创建、替换、重建、重放、resize、kill 或实际后端选择；不修改 TerminalConfig、TerminalPtyConfig、RequestedTerminalIdentity、wire 或任何 native 依赖。Alacritty 仍为默认且唯一实际接入的生产 VT。

## 3. 验证方式

- RuntimeService 定向两组：真实隔离 JSON，不调用全局 flush 作为成功前置；循环验证混合大小写 Ghostty、未知、Alacritty 及合法 Ghostty 的归一值，校验磁盘、返回 summary、reload 和 typed snapshot 一致且其他字段保留。真实写入失败夹具将已加载的 settings.json 路径替换为目录，检查返回 Err、revision 及缓存仍为旧值、原文件备份不变。
- 桌面事件测试：检查未消费通用事件不被后到的 VT 偏好事件掩盖、无新 revision 不重放。
- 桌面动作测试：由同一测试 binary 的子进程调用 GPUI 原有 `gpui_platform::headless()` 入口，不打开可见原生窗口；Windows headless 平台的退出会结束进程，因此父测试要求子进程退出成功且写出明确完成回执，设有有界超时。通过真实 `CoduxApp`、`save_settings_async` 及 RuntimeService，检查保存中与成功/失败状态、真实配置、请求窗口及接收窗口 summary、失败不广播。真实本地 cmd PTY 与 pane 已创建，检查 pane entity、实例标识、故意不同于设置的字体大小（可区分是否调用热更新）、screen snapshot 及存活会话信息，验证同一会话未替换、内容未变。

## 4. Windows 执行记录

PowerShell，仓库根运行；初始 PATH 无 Cargo，仅当前子进程 PATH 增加已安装 `C:/Users/Bry/.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin`，`CARGO_NET_OFFLINE=true`。使用原始 Windows TEMP/TMP（`C:/Users/Bry/AppData/Local/Temp`，仓库之外）和 UUID 隔离配置；桌面 headless 子进程另设隔离 APPDATA/LOCALAPPDATA/HOME/USERPROFILE/TEMP/TMP。无下载、安装或依赖修改。

| 轮次 | Cargo 命令 | 退出码 / 结果 | 原始日志（仓库内） |
|---|---|---|---|
| 基线过滤（新增测试前） | `cargo test --locked --offline -p codux-runtime --lib runtime_state::app_runtime_ready_tests::terminal_vt_backend` | 0；0 tests / 418 filtered out，不计入验收 | `target/t32-runtime-baseline.log` |
| RED runtime wrapper | 同上 | 101；E0599 缺 setter，0 测试运行 | `target/t32-runtime-red.log` |
| RED 实际写入 | 同上 | 101；0 passed / 2 failed / 0 ignored / 418 filtered out；仅有 wrapper 时真实磁盘仍未写入、目标不可写却返回 Ok | `target/t32-runtime-red-write.log` |
| RED desktop | `cargo test --locked --offline -p codux --bin codux terminal_vt_backend` | 101；E0560/E0599 缺动作及事件标记，0 测试运行 | `target/t32-desktop-red.log` |
| GREEN runtime 全库 | `cargo test --locked --offline -p codux-runtime --lib` | 0；415 passed / 0 failed / 5 既有 ignored / 0 filtered out；13.14s（含 2 个新测试及 T3.1 既有测试） | `target/t32-runtime-full.log` |
| Desktop 定向首轮 | `cargo test --locked --offline -p codux --bin codux terminal_vt_backend` | 101；1 passed / 1 failed / 0 ignored / 319 filtered out；2.39s。事件测试通过，headless 夹具创建实际 PTY 前遭遇 OS error 5 | `target/t32-desktop-targeted.log` |
| GREEN Desktop 全量 binary | `cargo test --locked --offline -p codux --bin codux` | 0；321 passed / 0 failed / 0 ignored / 0 filtered out；2.38s（含 2 个新测试） | `target/t32-desktop-full.log` |

Desktop 定向首轮的失败发生在 `TerminalPane::spawn_with_pty_config` 返回 Err，未进入动作测试；隔离日志仅到 AI runtime 启动资产准备，`AIRuntimeBridge::prepare` 会清理其 home 下旧管理 hook。首轮已隔离 APPDATA/TEMP，但尚未隔离 HOME/USERPROFILE；补齐二者并建空 home 目录后，同样生产代码的 Desktop 全量 binary 通过。只修正本次测试夹具环境，不修改生产 PTY/AI runtime；不新增 ignore/skip。

最终 headless 夹具回读：`C:/Users/Bry/AppData/Local/Temp/codux-vt-action-1e697cfc-54db-4419-8969-3922b3faa75d` 中 `completed` 内容为 `success, failure, existing pane and PTY verified`；真实 `support/saved-settings.json` 为 `{"terminalFontSize":"18","terminalVtBackend":"ghostty"}`（pretty JSON），故意不可写目标 `support/settings.json` 为目录。隔离 trace 实际记录一次 pty_attach/view_create，三次 queued → start → ok 及一次 queued → start → failed（os error 5）。已将完成回执、配置回读和相关日志行留存在 `target/t32-desktop-headless-evidence.log`。

测试经过真实 runtime 和桌面动作异步完成：保存成功时两窗口 summary、磁盘规范值及成功反馈一致；失败时仅显示真实失败反馈，两窗口 summary 仍为 ghostty，事件 revision 不变。现存 pane entity/terminal instance ID、字体配置 sentinel、宿主 screen snapshot、活跃会话创建时间、列行数均不变；测试末尾才清理本测试创建的 PTY。父测试要求明确完成回执，防止 Windows GPUI headless 退出码单独造成误判。无新 ignore/skip；runtime 5 既有 ignored 未跑，未运行其他平台。

## 5. 验收与剩余缺口

T3.2 保存 → summary → 异步反馈链路与本项无既有会话副作用的 Windows 验收通过，可单独勾选。两套 full 回归共 736 passed / 0 failed / 5 既有 ignored（2 + 2 个新增测试；不重复计入定向）。G9/Phase 3 仍开放；T3.3–T3.6（UI/i18n、创建路径、能力/回退诊断、生命周期全表回归）继续暂停。Phase 2/4/5 继续暂停；G3 Debian 10、G4 Windows 生产路线、G5 macOS 双架构及签名公证、G6 T0.6 仍开放。发布必须另行用户确认。没有提交、推送、发布、签名、公证、远端 CI、下载/安装或启动 WSL，未实现 UI 控件或创建路径。本 Work 于 T3.2 收口后停止。
