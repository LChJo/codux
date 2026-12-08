# T3.3 — VT 后端设置 UI 与 Windows 原生验证

日期：2026-12-05。范围：仅本次用户明确恢复的 T3.3。**Windows 本地验收通过；勾选 T3.3，不关闭 G9/Phase 3。** 这不是 Ghostty 引擎集成或发布验收。

## 1. 前置、权限和基线

- 读取了 [tasks.md](tasks.md) T3.3、[design.md](design.md) D4/§5、[spec.md](specs/terminal-vt-backend/spec.md)、[缺口台账](implementation-gaps.md) 及 `docs/spec/AGENTS.md`。
- T3.1、T3.2 已验收，复用 [phase3-settings-persistence.md](phase3-settings-persistence.md) 与 [phase3-settings-actions.md](phase3-settings-actions.md)。权威 T3.2 结果 `work_result:partner_run:action_332b2ae8-8187-4e8f-9f39-2586ab15bde8:COMPLETED`（PASSED），原 runtime 415 passed / 0 failed / 5 既有 ignored，desktop 321 passed / 0 failed / 0 ignored。该证据明确实际写失败不更新 summary、不广播成功事件；专用偏好事件不热更新 pane。本轮不重做前期调查。
- 开始与结束均在 main，HEAD `fe7606f8fdab7b5a305e01438d516b763337339b`；本地跟踪 ref origin/main（未网络查询远端），index 无 staged diff。已有 agent smoke、core 及 T3.1/T3.2 代码和 Spec 未提交修改保留；未提交、推送或发布。

## 2. 实施修改

| 路径（仓库相对） | 变更 |
|---|---|
| `apps/desktop/src/app/settings/panes/general.rs` | General → Terminal Text，Terminal Shell 后、Paste Images as Paths 前插入 VT 后端行。逻辑 id `settings-terminal-vt-backend`，复用 settings_row / settings_select 家族；状态模型、原因、偏好、实际、行内反馈及三个定向测试。 |
| `apps/desktop/src/app/settings/mod.rs` | 从当前 RuntimeService 取本地运行实例只读报告及已有 status_message，传入 General，非其他设置页。 |
| `apps/desktop/src/app/settings/widgets.rs`、`apps/desktop/src/app/app_select.rs` | 最小扩展选项级 disabled（默认 false），复用同一选择器与 PopupMenuItem；禁用项不安装点击回调、键盘跳过；已保存的禁用项仍可成为当前显示值，不禁用整个控件。 |
| `crates/codux-terminal-core/src/headless_screen.rs` | `VtBackendKind::unavailable_reason` 以当前构建真实能力为源，与既有构造期回退使用同一判断；不添加 feature/native 依赖、不改变构造实际后端。 |
| `crates/codux-runtime-live/src/terminal_pty/manager.rs` | 唯一只读诊断访问器 `vt_backend_reports` 读取当前运行的本地 session screen 的 `backend_kind()` / `backend_fallback_reason()`，无启动、关闭、重建或 PTY 行为变更、无协议 DTO 字段变更。 |
| `apps/desktop/src/app/settings_actions.rs` | 原 T3.2 保存链保持不变，只给 VT 保存错误加上下文供 UI 定向展示（包括 worker join 失败），其他设置原错误格式不变。 |
| `apps/desktop/runtime-assets/i18n/locales/settings.json` | 12 个键 × en/zh-Hans/ja/ko，含标签、默认/稳定、实验、帮助、偏好、未包含/初始化失败、新终端 Alacritty、实测本地会话、保存中/成功/失败；其他语言沿既有 fallback 约定。 |
| `apps/desktop/src/app/settings/panes/general/vt_backend_native.rs` | 仅 cfg(test, windows) 编译的 native GPUI 独立窗口测试，真实行与菜单、隔离配置、可用态显式预览、原生事件分发、完成回执。 |
| `apps/desktop/src/app/settings_actions/tests.rs` | 在既有真实 pane/cmd PTY 不变测试中增加保存前后本地实例实际后端报告断言。 |
| `tasks.md`、`implementation-gaps.md`、本报告 | 仅同步 T3.3 和当前摘要，历史验收与其他门槛保留。 |

### 真实生产行为

- 当前构建只接入 Alacritty（默认、稳定）；Ghostty capability 为 `backend-unavailable`，UI 说明此构建未包含实验后端、禁止选择 Ghostty。控件仍允许 Alacritty，且保存值是 Ghostty 时不会自动纠正持久值。
- 保存偏好与当前能力是不同信息。保存 Ghostty 时选择器仍显示 Ghostty（实验），帮助中明确显示偏好及未包含原因，并说明此构建的新终端使用 Alacritty。无实际本地实例时仅陈述构建行为，不称已观测某个实例；有运行实例时附加实际本地会话 screen 的报告（含存在的回退原因），不从设置值推断实际 Ghostty，也不声称远端宿主后端。
- 设置文本说明预期作用仅为新打开的终端，现有终端不变。T3.4 创建路径尚未读取偏好；当前不是可创建 Ghostty 的构建。已有合法 Ghostty 偏好来自设置文件/设置层，可从 UI 切回 Alacritty。选择同值不重新保存。选择器无禁用回调，真实选择动作再核对 capability。
- 成功后才由 T3.2 路径更新 summary/广播专用偏好事件。行内仅显示本动作的保存中、保存成功、保存失败，失败保留错误原因（可能是 OS 本地语言）。不将其他设置的失败误报为 VT 保存失败。没有调用 `apply_terminal_text_settings`、pane rebuild 或任何后端热切换。

### 四语覆盖

| locale | 选项 | 不可用/真实行为 |
|---|---|---|
| en | Alacritty (default · stable) / Ghostty (experimental) | Ghostty is not included in this build. / New terminals use Alacritty in this build. |
| zh-Hans | Alacritty（默认 · 稳定）/ Ghostty（实验） | 此构建未包含 Ghostty 实验后端。/ 此构建的新终端使用 Alacritty。 |
| ja | Alacritty（既定・安定版）/ Ghostty（実験的） | このビルドには Ghostty が含まれていません。/ このビルドの新規ターミナルは Alacritty を使用します。 |
| ko | Alacritty (기본 · 안정) / Ghostty (실험적) | 이 빌드에는 Ghostty가 포함되어 있지 않습니다. / 이 빌드의 새 터미널은 Alacritty를 사용합니다. |

测试直读 `i18n_bundle().strings[locale]` 校验 48 个精确非空词条，而非 translate fallback 掩盖漏译；JSON 可解析。英文状态/真实错误文案在 native 窗口实测，其余三语词条与映射验证，不把它们记为另三个原生窗口实测。

## 3. Windows 原生窗口四状态验收

**真实 native GPUI Windows 窗口，非 headless。** 测试从桌面 binary 测试子进程调用 `gpui_platform::application().with_assets(CoduxAssets)`、组件初始化、实际 `Root`、`open_window` 和同一 VT 行 renderer；使用独立 900×360 逻辑像素窗口，标题 “Codux T3.3 isolated native VT settings test”，`focus: false`。验证 `RawWindowHandle::Win32`、`IsWindow` 和 `IsWindowVisible`；最终全量日志实测 HWND=0xd52090，bounds origin(390,357)、size 900×360。测试通过 WindowHandle 对该窗口执行鼠标 down/up 与 down/enter 键；没有全局鼠标键盘操作、接管用户窗口或终止用户进程。状态日志来自真正调用的行 renderer，非静态状态单测替代。四态可复现步骤如下（本次选择步骤/原生日志归档，不提供截图）。

| 状态 | 驱动操作与观察 | 判定 |
|---|---|---|
| 可用 | 窗口内明确标记 “TEST ONLY — simulated capability, no Ghostty engine”；仅注入 UI capability=None（可用），点击 (740,160)，Down、Down、Enter，回调选择 Ghostty；行实际重渲染 selected=ghostty / ghostty_disabled=false；隔离文件仍为 alacritty。 | ✅ 原生 UI 夹具；非生产能力/引擎证据 |
| 禁用 | 清除预览，真实 capability，行 selected=alacritty / ghostty_disabled=true 并显示未包含原因。点击同一 selector，Down、Down、Enter，只分发 alacritty；config 字节不变；禁用项未安装鼠标回调。 | ✅ 真实构建能力、原生菜单键盘导航 |
| 已存偏好回退 | 以隔离服务种入合法 ghostty 偏好，再渲染。行 selected=ghostty / ghostty_disabled=true，出现 Preference: Ghostty、not included、New terminals use Alacritty in this build；文件保持 ghostty，无实际本地实例不显示 Actual local session backend。真实实例报告另由 §4 的 PTY 回归验证。 | ✅ 真实生产 capability 与合法偏好；无 Ghostty 实例 |
| 切回 | 点击 selector，Down、Enter → 原 T3.2 async 保存；回读 summary、settings.json 和成功反馈。行 selected=alacritty、Ghostty 仍禁用、VT backend preference saved. | ✅ 实际保存及重渲染 |
| 附加真实失败 | 再以隔离服务种入 ghostty，将隔离 settings.json 改为目录并保留 saved-settings.json，重复切回；实际 OS error 5，行保留 selected=ghostty 并显示 Failed to save VT backend preference，不广播成功（既有 T3.2 回归）。 | ✅ 失败反馈和缓存/summary 不变 |

最终原生 fixture 实际回读（见 [fixture readback](../../../../target/t33-fixture-readback.log)）：
- `C:/Users/Bry/AppData/Local/Temp/codux-t33-native-f8a6896c-e6e3-49c8-ba55-38a6d773fa41/completed` = `available preview, disabled, saved preference fallback, switch back, save failure verified`。
- `support/saved-settings.json` 为 `{"language":"english","terminalVtBackend":"ghostty"}`（pretty JSON）；`support/settings.json` 实为目录，故意不可写目标。
- 复现（仓库根 PowerShell，已安装 Cargo PATH）：`cargo test --locked --offline -p codux --bin codux terminal_vt_backend_ui_native_window -- --nocapture`。无用户配置参数；测试自动生成 UUID 独立 TEMP、隔离 HOME/USERPROFILE/APPDATA/LOCALAPPDATA/TEMP/TMP，自行关闭窗口，只在超时时终止其自己创建的子进程。真实生产构建不可出现 Ghostty 可用态，夹具不会写入真实 capability 或创建 Ghostty 引擎。

## 4. 测试驱动、命令与实际结果

PowerShell，仓库根；仅当前进程 PATH 加入已安装的 `C:/Users/Bry/.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin`。使用 `--locked --offline`，TEMP/TMP 为原工程既有仓库外 Windows TEMP `C:/Users/Bry/AppData/Local/Temp`，无下载/安装。T3.3 原 `-p codux --lib` 与 B1 同为技术笔误（该包无 lib target），使用有效 desktop binary 入口，不降低覆盖。

| 阶段 | 实际执行命令 | 退出码、结果 | 日志 |
|---|---|---|---|
| RED 状态/四语 | `cargo test --locked --offline -p codux --bin codux terminal_vt_backend_ui` | 101；缺 capability/UI 状态/键列表 E0425/E0433/E0599，0 tests 执行 | [red](../../../../target/t33-red.log) |
| GREEN 状态/四语 | 同上 | 0；2 passed / 0 failed / 0 ignored / 321 filtered | [targeted](../../../../target/t33-targeted.log) |
| 原生首轮 | `cargo test --locked --offline -p codux --bin codux terminal_vt_backend_ui_native_window -- --nocapture` | 101；0 passed / 1 failed / 0 ignored / 323 filtered。真实可见 HWND 已创建，测试驱动 typed Root update 在事件回调中重入，子进程 0xc0000409；非生产 capability 或引擎错误 | [native first](../../../../target/t33-native-first.log) |
| 原生复验 | 同上 | 0；1 passed / 0 failed / 0 ignored / 323 filtered；改为 AnyWindowHandle 不持有 Root 可变借用再分发事件，四态及真实失败通过 | [native second](../../../../target/t33-native-second.log) |
| RED 行内反馈 | `cargo test --locked --offline -p codux --bin codux terminal_vt_backend_ui_feedback` | 101；E0425 缺反馈映射，0 tests 执行 | [feedback red](../../../../target/t33-feedback-red.log) |
| 最终行为定向 | `cargo test --locked --offline -p codux --bin codux terminal_vt_backend -- --nocapture` | 0；6 passed / 0 failed / 0 ignored / 319 filtered（含 T3.2 两个测试及 T3.3 四个） | [targeted final](../../../../target/t33-final-targeted.log) |
| **最终 desktop 全量** | `cargo test --locked --offline -p codux --bin codux` | **0；325 passed / 0 failed / 0 ignored / 0 filtered，6.42s**；含原生四态及真实 PTY regression | [desktop full](../../../../target/t33-desktop-full.log) |
| core 只读能力关联 | `cargo test --locked --offline -p codux-terminal-core --lib legacy_constructors_use_alacritty_without_fallback` | 0；1 passed / 0 failed / 0 ignored / 141 filtered | [core legacy](../../../../target/t33-core-legacy.log) |
| core 回退关联 | `cargo test --locked --offline -p codux-terminal-core --lib unavailable_ghostty_falls_back_before_processing_without_rewriting_preference` | 0；1 passed / 0 failed / 0 ignored / 141 filtered | [core fallback](../../../../target/t33-core-fallback.log) |
| manager 定向首轮过滤 | `cargo test --locked --offline -p codux-runtime-live --lib terminal_manager_reuses_session_and_broadcasts_to_subscribers` | 0；0 tests / 327 filtered，确认该测试 cfg(unix)，**不计验收** | [manager filter](../../../../target/t33-live-manager.log) |
| manager Windows 复验 | `cargo test --locked --offline -p codux-runtime-live --lib terminal_process_and_runtime_binding_share_one_generated_instance_identity` | 0；1 passed / 0 failed / 0 ignored / 326 filtered | [manager Windows](../../../../target/t33-live-manager-windows.log) |

最终全量在定向之后完成（包括最末格式化、归并错误上下文与实例报告前后断言），不新增 ignore/skip。Cargo 既有警告仍有，不为消除警告扩大范围。未重新运行无关的 Phase 1 三库全量，也未改 runtime settings 持久化层或重复 runtime 415 项全量。

### 既有终端无副作用

最后的 desktop 全量实际执行 T3.2 `terminal_vt_backend_action_headless`，构建真实 cmd PTY/pane，真实输出 sentinel，三次偏好保存、一次真实失败、跨窗口事件；保存前后同 pane entity id、相同 terminal instance id、真实 PTY session created_at/cols/rows、屏幕 snapshot、font-size 27px 不变，既有会话仍 running；新增断言前后实际报告均为 Alacritty、无构造回退。真实写盘失败保持 ghostty summary 及原文件，不广播成功。回读 `C:/Users/Bry/AppData/Local/Temp/codux-vt-action-9c1d09d0-b46f-45c0-8fd4-033dfec152ad/completed` = `success, failure, existing pane and PTY verified`；saved-settings.json 保持 terminalFontSize 18、terminalVtBackend ghostty；试验目标为目录。见同一 readback 日志。此 headless 测试证明真实会话不变，与 §3 的真实原生 Window UI 证据分开。

## 5. 放行及剩余缺口

T3.3 规定的 Windows native 四态（其中可用态为隔离预览）、归档可复现步骤、四语完整键、有效 desktop binary 全绿均已满足；本项勾选。该结论不代表真实 Ghostty 创建成功或 Ghostty 生产可用。
- G9 保持开放，T3.4 创建路径接线、T3.5 回退日志/诊断链、T3.6 生命周期兼容性均暂停、未实施；Phase 2/4/5 暂停。
- G3/G4/G5/G6 与 T0.6 的既有门槛原样保留，T0.6 不放行；无 Ghostty native FFI、feature、native 依赖变更，不修改系统 PTY、远端协议、backend identity 或现有终端的创建/热更新路径。
- 异平台以及发布未执行且不属于本项 Windows 验收。本次授权不批准发布、签名、公证、远端 CI。按已确认 Spec 的后续门槛和用户确认继续，当前 Work 到此结束。