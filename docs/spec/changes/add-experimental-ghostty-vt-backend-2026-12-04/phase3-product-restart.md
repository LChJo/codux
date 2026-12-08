# T3.6：真实 Windows 主程序跨进程重启的布局、终端身份与创建偏好补验

> 日期：2026-12-06。范围：Windows 真实无参数 `codux.exe` 主入口、一个合成项目、一次正式“+”拆分、自然关闭、同一合成 profile 的第二次真实启动与恢复、创建时 `terminalVtBackend` 偏好及 feature-off 安全回退、新 PTY live、自然清理。**功能子范围 PASS；可见像素/实际窗格几何已在 2026-12-06 活动会话补验中通过（WGC 实帧、双 pane marker、pane 边界/内容区与运行时 cols/rows 一致，见 §14）；§8/§13 的断开会话 WGC 0 帧记录原样保留。T3.6、G9、Phase 3 及发布门槛均未关闭。** 未修改生产代码、wire/DTO/capability、session identity、留存策略、默认 Alacritty、系统 PTY、Ghostty native/FFI/feature 或 `Cargo.lock`；未提交、推送或发布。

## 1. 结论

1. **第一次真实 main**：PID **71108** / HWND **304485492**，`Codux Dev`，client **1280×820 @96 DPI**。通过真实“Click to start terminal”启动 A1；通过窗格标题栏真实“+”控件（client `1186,79`）执行一次 Right/Inner 拆分，新增 A2。A1 的 shell PID/creation 与 capture 前缀未被销毁，拆分后仍接受 live 输入。
2. **生产保存**：`WM_CLOSE` 自然 exit **0**；关闭 Job 前 `total=7 active=0 terminated=0`，无 forced-cleanup；7/7 自有 PID 消失。生产布局存储 `state-cache.redb` 中读取到 **2 个 top pane、2 个 terminal ID、`split_tree=Split(Horizontal, ratios=[0.5,0.5], leaves=[0,1])`、`top_grid` 两列 0.5/0.5、`bottom_ratio=0.24`**。A1/A2 的 terminal ID 与首次运行 `pty_attach` 日志中的 ID 集合一致；该轮两个 pane 均为 `initial_layout_timeout`，因此不使用 `initial_layout_ready` 作为 ID 证据。
3. **两次启动之间**：只把同一合成 profile 的 `terminalVtBackend` 从 `alacritty` 改为 `ghostty`；设置差异仅此一个键。布局存储 `after-first` 与 `before-second` 的 `state-cache.redb` 字节哈希相同，未重建、未注入布局、未伪造终端身份。
4. **第二次真实 main**：PID **101496** / HWND **33165982**。读取同一 profile 后，项目、两个 top pane、两个 terminal ID 与 Horizontal split tree 与首轮保存完全一致；两个恢复 pane 分别 attach 到相同 terminal ID，但各自创建**新的** shell/wrapper 进程（新 PID、新 creation、新 nonce）。两个 pane 的新 PTY 均接受新的唯一 ACK。
5. **创建偏好**：第二次运行前后磁盘设置始终为 `ghostty`，未被回退改写；产品仍为 feature-off 构建。按当前源码路径，请求 Ghostty 会在构造期安全回退到 Alacritty，原因 `backend-unavailable`；该“实际引擎”由代码路径和既有定向测试保证，**本次未直接观测产品进程内部 engine 值**。
6. **可见像素/实际窗格几何**：本次执行会话为 `connect_state=4`（disconnected），`input_desktop=null`。新 HWND 的 WGC 均为 `frames=0`、exit 4；`PrintWindow(PW_RENDERFULLCONTENT)` 只得到与终端输出无关的同一 7 色静态帧。因此本报告**不主张** marker 可见像素、两 pane 实际几何或 UI 实际布局通过；这不是产品显示缺陷结论。
7. **第二次自然关闭**：`WM_CLOSE` 自然 exit **0**；Job 关闭前 `total=7 active=0 terminated=0`；7/7 自有 PID 消失；settings 仍 `ghostty`，state 仍选中同一项目，malformed `.git` 哨兵不变，四次只读 parser 均 exit 0。

**本子范围判定：功能重启恢复（布局结构、两个终端 ID、split tree、创建偏好保留、新 PTY live、自然关闭/清理）PASS；可见像素与实际窗格几何 NOT VERIFIED。** 综合为**部分通过**，不释放 T3.6/G9/Phase 3。

## 2. 构建身份与执行环境

| 项目 | 实际值 |
|---|---|
| HEAD | `fe7606f8fdab7b5a305e01438d516b763337339b`，工作树 dirty（既有未提交改动保留） |
| 构建命令 | `cargo build --locked --offline -p codux --bin codux --message-format=json`，exit **0**，2.27s，Cargo artifact `fresh=true`，`features=[]` |
| 产品 | `target/debug/codux.exe`，183815680 bytes，SHA-256 `248124179c2e6534cf7313895540d94ef33bf2d3999fb7a269d5564290b4a150` |
| runtime rlib | `libcodux_runtime-84be7bb33171780f.rlib`，SHA-256 `39e5561bf1f72af780375579471ed8a418dd8b51fb3a242f4fbbb466fe70d212` |
| runtime-live rlib | `libcodux_runtime_live-81f3e8972d4ef98b.rlib`，SHA-256 `135594fadeef1a8caae0d1f59b7a857ef744c2d20c68534fcdb481647784f97a` |
| `session.rs` | SHA-256 `86dc4aa2bdc18c00e275c2fdab8998b6660e83eff6226161055a32d6fa893c7e`（与上次成功构建相同） |
| `Cargo.lock` | SHA-256 `288fddfebdc2f8227e9c1d75901634f7860a96428636d1ad3e644201833dd254` |
| Parser | `settings-check.exe`，SHA-256 `bbbd16fedceca3267153b17a673320ce73126525ea2f1c6dd893303224ad6608` |
| Layout probe | `layout-check.exe`，SHA-256 `5cdab70e1619f1e0c24fbcdef4bc50f4651dac1cd7b7926d301b0620ef96c813` |
| Wrapper | `t36-local-fixture.exe`，SHA-256 `d94d4389c59fa45cb9dddf82af128af578acbb1e07f943f0d8eb26855be38db5`（固定 `powershell.exe -NoLogo -NoProfile -NoExit -EncodedCommand`） |
| Capture helper | `capture_hwnd.exe`，SHA-256 `29c2931f186908e75a3d0fb425996e212e7503c82c9b3863befc3b1c1c921392`（复用已通过的 WGC helper） |
| 执行上下文 | Session 1 / `WinSta0\Default` / `remote_session=true`；`connect_state=4`（disconnected），`input_desktop=null`，DWM composition enabled |
| 场景根 | `target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/`（全新 UUID） |

构建证据：[build-identity.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/build-identity.json)、[build.jsonl](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/build.jsonl)、[build-exit.txt](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/build-exit.txt)、[build.stderr.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/build.stderr.log)。

## 3. 隔离预检（产品启动前）

全新根完整替换 `HOME/USERPROFILE/HOMEDRIVE/HOMEPATH`、`APPDATA/LOCALAPPDATA`、`ProgramData/PUBLIC`、`TEMP/TMP`、XDG、`GIT_CONFIG_SYSTEM/GLOBAL`（空配置）、最小 System32 PATH、死代理、`CODUX_AI_RUNTIME_DETECT=0`；未读取日常账户、CLI hook、SSH/token、真实项目或已安装 Codux。项目 A 使用 43-byte malformed `.git` 普通哨兵。

| 门控 | 实际结果 |
|---|---|
| 固定 Git 安装元数据 | 只读 observer：`C:\Program Files\Git` 为唯一推断安装根；`registry_selection_uncertain=false`、`path_selection_uncertain=false`、`PATH` 根为 `None`；未打开有效 repo/config/credential |
| 项目 A `.git` 哨兵 | 43 bytes，attrs 33，SHA-256 `69965cef7c00446cf183e6d1617998760734230978b9ced217d000bfac783bd6` |
| 直接 libgit2 探针 | `discover`/`open` 各 1 次，均 exit 0，均为 malformed `.git`，无 `UNEXPECTED_REPO` |
| 实际 Rust 设置语义 | parser exit 0；Alacritty、update/remote/WSL/pet/两项 ai.memory 全 false，providers/devices 0，sleep off；未改写 settings 字节 |
| 布局输入 | 首次启动前 layout probe 显示 `top_panes: []`；settings/state 与哨兵前后不变 |

证据：[metadata.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/metadata.json)、[git-probe-results.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/git-probe-results.json)、[sentinel-before.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/sentinel-before.json)、[parser-before-first.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/parser-before-first.log)、[layout-before.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/layout-before.log)、[prepare.out](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/prepare.out)。

## 4. 第一次真实 main：正式拆分与生产保存

产品 PID **71108** / HWND **304485492**，`Codux Dev`，client **1280×820 @96 DPI**；runtime-ready `projects=1 selected=<A>`。真实 UI 动作：点击终端启动区 `844,455`；点击窗格标题栏“+”控件 `1186,79` 执行 Right/Inner 拆分；未调用 `vt_lifecycle_native`、settings-window seam 或任何 app/test 注入。

| 项 | 实际值 |
|---|---|
| A1 shell | PID **111036**，creation **1796533952.0602124**，nonce `8ff06a54`，cwd `project-a` |
| A1 wrapper | PID **105224**，creation **1796533952.0127685**，parent=product |
| A2 shell | PID **82276**，creation **1796533959.1907215**，nonce `5ed57327`，cwd `project-a` |
| A2 wrapper | PID **119920**，creation **1796533959.140247**，parent=product |
| A1 连续性 | 拆分后 A1 PID/creation 不变；capture 前缀保留；A1 仍接受 `T36-LEFT-a2172c5f4858` |
| 运行日志 | `attach_pending` 2 次、`first_output terminal_id=` 2 次、`task-terminal-list rows=2` |
| 初始布局 | 两个 pane 均为 `initial_layout_timeout`（wait_ms=126/129），无 `initial_layout_ready`；**不把 128ms 作为验收门槛，也不据此判定产品缺陷** |
| 自然关闭 | `WM_CLOSE` exit **0**；Job 关闭前 `total=7 active=0 terminated=0`；无 forced-cleanup |
| 自有身份清理 | 7/7 `original_alive=false`；场景根 exe 扫描为空 |
| parser | `parser-after-first` exit 0，backend=`alacritty`，settings 字节未变 |

生产布局保存在 `appdata/Codux Dev/state-cache.redb`；在**副本**上用产品自身 `TerminalLayoutService` 只读读取（原文件在读取前后哈希不变）。实际结构：

- `top_panes`：2 项，title `Terminal 1` / `Split 2`；
- terminal IDs：`gpui-term-8eec24ad-b9b3-4b46-af0b-ace5612641e7-ac1f47a2-c012-4fbe-bf79-c3051782e2c8`、`gpui-term-8eec24ad-b9b3-4b46-af0b-ace5612641e7-4c037d12-69cc-4edd-85fd-6fce78b906c7`；
- `top_ratios=[0.5,0.5]`；`top_grid` 两列各 ratio 0.5、rows 1；
- `split_tree=Some(Split{axis:Horizontal, ratios:[0.5,0.5], children:[Leaf{pane:0}, Leaf{pane:1}]})`；
- `bottom_ratio=0.24`，`collapsed_panes=[]`，`error=None`。

证据：[first-run-summary.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/first-run-summary.json)、[layout-after-first.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/layout-after-first.json)、[runtime-first.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/runtime-first.log)、[shells-first.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/shells-first.json)、[pid-readback-first.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/pid-readback-first.json)。

## 5. 两次启动之间的唯一测试输入

第一次关闭后，settings 仍为 `alacritty`。仅将同一合成 profile 的 `terminalVtBackend` 改为 `ghostty`：

| 项 | 实际值 |
|---|---|
| 变化键 | `changed_keys=["terminalVtBackend"]` |
| settings SHA-256 | before `d67044254b90fb61ea248c221ff85677c82cfa5cd21ef9f6f5d2a9e9a2b92260`；after `04f89bae7739c07f433c34153b83f0ee048b382bb113b1758fd4cb84e50903c6` |
| `parser-before-second` | exit 0，backend=`ghostty`，只读，settings 字节未变 |
| 布局存储 | `after-first` 与 `before-second` 的 `state-cache.redb` SHA-256 均为 `0329e19293028774587987210902bc8696736917b1508b4f8c57e54866f9eae7` |
| 逻辑布局 | `after-first` 与 `before-second` 的 `TerminalLayoutSummary` Debug 完全相同 |

未在两次启动之间写入布局、终端身份或恢复数据；未用 capture 作为恢复来源。

证据：[settings-preference-diff.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/settings-preference-diff.json)、[parser-before-second.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/parser-before-second.log)、[layout-before-second.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/layout-before-second.json)。

## 6. 第二次真实 main：恢复与新 PTY live

产品 PID **101496** / HWND **33165982**，同一合成 profile、同一项目。启动前 layout probe 仍为 2 panes / 2 IDs / Horizontal split tree；第二次启动后两个 pane 均为 dormant，分别通过真实点击启动。

| 项 | 左 pane | 右 pane |
|---|---|---|
| 恢复 terminal ID | `...ac1f47a2-c012-4fbe-bf79-c3051782e2c8` | `...4c037d12-69cc-4edd-85fd-6fce78b906c7` |
| 新 shell PID | **12232** | **101972** |
| shell creation | **1796533987.675939** | **1796534001.40349** |
| 新 nonce | `65a8606f` | `31f37b9e` |
| wrapper PID | **120428** | **111344** |
| wrapper creation | **1796533987.6134744** | **1796534001.3530676** |
| 新 PTY live ACK | `T36-ACK-a2172c5f4858` | `T36-ACK-4af24002c2e0` |
| ACK 命中 | 左 capture 恰一次 | 右 capture 恰一次 |

- 第二次运行 `pty_attach` 的 terminal ID 集合与首轮保存的两个 ID 完全一致；`attach_pending` 2 次、`first_output` 2 次。
- 两个 pane 同样为 `initial_layout_timeout`（wait_ms 129/126），无 `initial_layout_ready`；**未把 timeout 当作产品显示或恢复失败**。
- terminal ID 与 capture 文件按 ID 复用，因此同一 capture 文件包含首轮输出前缀与第二轮新输出；第二轮 suffix 只含新 marker/ACK，未重新出现首轮 marker。该 capture 只是调试输出，不是生产恢复数据，也不是“屏幕已恢复旧输出”的证据。
- 第二次 `WM_CLOSE` 自然 exit **0**；Job 关闭前 `total=7 active=0 terminated=0`；7/7 自有 PID 消失；无 forced-cleanup。
- 第二次关闭后 layout probe 仍为 2 panes / 2 IDs / Horizontal split tree，Debug 与启动前完全相同；`state-cache.redb` 因正常启动/关闭重写而字节哈希变化（`f690b2819457490a8021c1dea11849acb50d5e9ed56c32de25f890224cb5ae2e`），但逻辑结构、terminal ID 与 split tree 不变。
- settings 仍为 `ghostty`；`parser-after-second` exit 0，backend=`ghostty`，只读；state 仍选中同一项目；哨兵不变。

证据：[second-run-summary.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/second-run-summary.json)、[layout-before-second.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/layout-before-second.json)、[layout-after-second.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/layout-after-second.json)、[runtime-second.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/runtime-second.log)、[shells-second.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/shells-second.json)、[pid-readback-second.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/pid-readback-second.json)。

## 7. 创建偏好与 feature-off 安全回退：证据等级

| 等级 | 内容 |
|---|---|
| **本次直接观察** | 第二次启动前/后 `settings.json` 的 `terminalVtBackend` 均为 `ghostty`；产品 `features=[]`；两次真实 main 都创建了新的 live PTY；第二次运行未把设置改写回 `alacritty` |
| **当前源码保证** | `terminal_config_for_settings` 把 `ghostty` 映射为 `VtBackendKind::Ghostty`（`apps/desktop/src/app/terminal_state.rs:1266`）；`TerminalPtySession` 在构造时调用 `HeadlessTerminalScreen::new_with_backend(config.vt_backend, ...)`（`crates/codux-runtime-live/src/terminal_pty/session.rs:226`）；feature-off 下 `Ghostty.unavailable_reason()` 返回 `backend-unavailable`，`new_with_backend` 实际把 `backend_kind` 设为 `Alacritty` 并保留 fallback reason（`crates/codux-terminal-core/src/headless_screen.rs:299-304`） |
| **既有定向测试（未重跑）** | [生命周期 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验) 已记录 core fallback 与 desktop 创建接线定向通过：`unavailable_ghostty_falls_back_before_processing_without_rewriting_preference`、`first_real_output_replaces_restored_bootstrap` 等；权威结果 `work_result:partner_run:action_edb959e9-a24c-46f4-8f8c-2a69d04852f7:COMPLETED` |
| **本次未直接观察** | 产品进程内部每个 session 的 `backend_kind()`/fallback reason；设置 UI 的“Actual local session backend: Alacritty”行；WGC/像素。未为观测新增生产 seam，也不把 WGC 当 engine 证明 |

**结论**：本次可确认“保存偏好为 ghostty、产品 feature-off、重建 screen 走当前既有 Ghostty→Alacritty 安全回退路径、新 PTY 实际可用”；不能把本次称为“直接观测到 Alacritty engine”，也不能称为跨引擎验收。

## 8. 显示观测：受限而非产品失败

| 项 | 实际结果 |
|---|---|
| 会话状态 | Session 1，`connect_state=4`（disconnected），`remote_session=true`，`input_desktop=null`，DWM composition enabled |
| WGC | 每个新 HWND 均成功创建 `GraphicsCaptureItem`（1282×821），但 `frames=0`，helper exit 4；首次/第一轮/第二轮/拆分/ACK 后均相同 |
| PrintWindow | `PW_RENDERFULLCONTENT` 返回 1280×820、7 色、1,049,600 个非零像素，但洋红 0；marker 输出前后 SHA-256 完全相同 `9ddbbef1fae4607567a3dd677a7f57b282dec94f421337611205715c8be91566`，不是终端 surface |
| 结论 | 本次**没有**新 HWND 的非零 WGC 实帧，也没有可见 marker/双 pane 像素/实际窗格几何证据；不将其判为产品显示缺陷。此前 Pi/RDP 通道正例（`work_result:partner_run:action_925b5e47-1c28-448a-82dd-52b4df7514e6:COMPLETED`）仍是历史证据，不外推到本次断开会话 |

若后续需要补可见像素/实际窗格几何，需要在**活动的 Windows 图形会话**（例如 RDP Active）重跑同一驱动；这是环境条件，不是新增签署、VM 或产品合同门槛。2026-12-06 后继通道复核确认当前仍为同一断开状态，产品分支未启动，见 [§13](#13-restart-display-recheck)。

2026-12-06 活动会话补验已在同一授权执行环境完成：自有窗口取帧正例通过后，真实第二次启动的两个恢复 pane 取得 WGC 实帧、可见 marker 像素与 pane 边界/内容区几何，并与运行时 cols/rows 一致；见 [§14](#14-active-session-restart-display)。本节上述断开会话 0 帧记录保留为历史证据。

证据：[display-context-first.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/display-context-first.json)、[display-context-second.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/display-context-second.json)、[wgc-frames-first.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/wgc-frames-first.json)、[wgc-frames-second.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/wgc-frames-second.json)、[first-a1.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/wgc/first-a1.log)、[second-ready.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/wgc/second-ready.log)。

## 9. 关闭、清理与前后门控

| 项 | 第一次 | 第二次 |
|---|---|---|
| `WM_CLOSE` | 自然 exit **0** | 自然 exit **0** |
| Job 关闭前 | `total=7 active=0 terminated=0` | `total=7 active=0 terminated=0` |
| 强制清理 | 无 | 无 |
| 自有 PID 回读 | 7/7 `original_alive=false` | 7/7 `original_alive=false` |
| parser | before/after 均 exit 0，backend=`alacritty` | before/after 均 exit 0，backend=`ghostty` |
| settings 门控 | update/remote/WSL/pet/两项 memory 全 false | 同左；backend 保持 `ghostty` |
| state | 同一项目且 selected 不变 | 同左 |
| 哨兵 | 43 bytes/attrs33/同 SHA-256 | 同左 |

两轮共 14 个自有 PID 回读全部消失；场景根 exe 进程扫描为空；未操作历史 PID/HWND。

## 10. 实际命令与退出码

| 命令（仓库根） | 退出码 | 证据 |
|---|---:|---|
| `cargo build --locked --offline -p codux --bin codux --message-format=json` | **0**（2.27s，features=[]） | [build-exit.txt](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/build-exit.txt) |
| `python -B target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/prepare.py` | **0** | [prepare.out](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/prepare.out) |
| `python -B target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/drive.py` | **0** | [drive.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/drive.log)、[drive-exit.txt](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/drive-exit.txt) |
| `python -B target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/verify.py` | **0** | [verify.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/verify.log)、[verify-exit.txt](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/verify-exit.txt)、[verification.json](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/verification.json) |

独立回读 `verification.json` 结论：`complete_pass=true`、`drive_exit=0`、layout Debug 三次相同、两个 terminal ID 与两次 `pty_attach` 集合一致、14/14 PID 消失、settings 仍 ghostty、显示观测标记为 `blocked-disconnected-session`。

## 11. 保留的驱动 RED

本子范围实际保留 3 个驱动侧 RED（均在 `attempts/` 下，未删除）：

| 证据 | 实际错误 | 处理 |
|---|---|---|
| [drive-attempt-initial-layout-timeout.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/attempts/drive-attempt-initial-layout-timeout.log) | 驱动断言 `("107","32") in ready_dims`，实际两 pane 均 `initial_layout_timeout` | 确认为既有初始布局时限现象；驱动改为记录 timeout，不新增 128ms 门槛，不判产品失败 |
| [drive-attempt-layout-id-subset.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/attempts/drive-attempt-layout-id-subset.log) | 驱动要求 `initial_layout_ready` 的 ID 集合等于两个布局 ID；A2 timeout 导致只有 1 个 | 改为以 `pty_attach` ID 集合为主证据，`initial_layout_ready` 只作子集 |
| [drive-attempt-capture-append.log](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/attempts/drive-attempt-capture-append.log) | 驱动误以为 capture 文件在第二次运行后不应含首轮 marker；实际 capture 按 terminal ID 复用并跨进程追加 | 改为“首轮前缀 + 第二轮 init 边界”的 suffix 检查：新 marker 恰一次、旧 marker 不重现；capture 仅为调试输出 |

另有早期“点击后立即输入导致 focus 尚未切换”的驱动时序 RED（`timeout waiting for A1 left live ACK`），通过等待 `terminal_focus focus_in` 后输入修复；该次日志在建立 `attempts/` 之前已被同根重跑覆盖，未作为本报告证据引用。上述均为驱动/断言问题，未发现可归因的产品缺陷。

## 12. 限制与仍开放的门槛

- 仅 Windows、单次 RDP Session 1、单合成项目、两 pane、feature-off Alacritty；不是完整 D5、跨设备、WSL、移动端、其他平台或跨引擎验收。
- 本次未获得可见 marker/双 pane 像素/实际窗格几何；两轮均为 `initial_layout_timeout`，因此也不把 `107/51` 列作为本次验收。不能从 capture 或持久化布局反推实际渲染。
- 实际 Ghostty engine 未直接观测；只确认保存偏好、feature-off 构建、当前源码回退路径和既有定向测试。未新增生产 seam。
- capture 是调试输出，不是生产恢复来源；本报告不主张跨进程输出历史恢复，也不授权新增输出/输入历史落盘。
- 正式 history proof/旧 peer 与资源合同、低于 2k 历史起点/超留存/绝对行身份/reflow/alt raw、G3–G6/T0.6、T2.1/T3.5、Phase 2/4/5、适用设备/平台/跨引擎及发布确认均独立保留。
- 本功能子范围无需新增用户材料、授权、签署或 VM；若后续要补可见像素/实际几何，需要活动的 Windows 图形会话（非签署门槛）。
- T3.6 未勾选，G9/Phase 3 保持开放；未提交、推送或发布。

## 13. 2026-12-06 后继通道复核：当前仍为断开会话，产品分支未启动

<a id="13-restart-display-recheck"></a>

> 范围：仅复核当前执行上下文、已知遗留 PID 与构建产物身份；未启动产品、未取帧、未创建合成 profile。**本子范围受阻（BLOCKED），不是产品缺陷，也不释放 T3.6/G9/Phase 3。**

### 13.1 当前实际执行上下文

| 项目 | 当前实际值 | 对比 |
|---|---|---|
| 进程/会话 | Session **1** | 与上次重启运行相同 |
| WindowStation / ThreadDesktop | `WinSta0` / `Default` | 相同 |
| InputDesktop | **null**（`OpenInputDesktop` 失败，error 5 = ACCESS_DENIED） | 上次重启运行相同；Pi 正例为 `Default` |
| WTS 连接状态 | **4 = WTSDisconnected**（`wts_query_ok=true`） | 上次重启运行相同；Pi 正例为 0 = WTSActive |
| DWM | composition enabled=true（hr=0） | 相同；DWM enabled 不等于该会话可呈现 |
| remote_session / screen | true / 1680×1050 | 相同 |
| `qwinsta` | Session 1 `Bry` 状态 **Disc**；console Session 2 为 `Conn` | 当前进程不在 Session 2，未切换 |

证据：[context.json](../../../../target/t36-restart-display-baacd58c-9354-4166-9ddc-a8025636a896/context.json)、[observation.json](../../../../target/t36-restart-display-baacd58c-9354-4166-9ddc-a8025636a896/observation.json)、[qwinsta.txt](../../../../target/t36-restart-display-baacd58c-9354-4166-9ddc-a8025636a896/qwinsta.txt)、[decision.json](../../../../target/t36-restart-display-baacd58c-9354-4166-9ddc-a8025636a896/decision.json)、[commands.json](../../../../target/t36-restart-display-baacd58c-9354-4166-9ddc-a8025636a896/commands.json)、[verification.json](../../../../target/t36-restart-display-baacd58c-9354-4166-9ddc-a8025636a896/verification.json)。

### 13.2 判定与未执行动作

- 当前状态与 §8 的 `connect_state=4` / `input_desktop=null` 完全一致；该状态下上次新 HWND 的 WGC 均为 `frames=0`/exit4，`PrintWindow` 只得到同一 7 色静态帧。按本项“先检查、不重放”的约束，**在启动产品前停止产品分支**。
- 未执行：未启动 `codux.exe`、未创建合成 profile、未运行原 `prepare.py`/`drive.py`、未做 WGC/PrintWindow 取帧循环、未连接或解锁 RDP、未切换桌面、未改显示/隐私/系统权限、未重跑 PTY/项目切换/hosted/移动矩阵。
- 未重放历史 UNKNOWN，也未操作旧 PID/HWND；原证据根仅只读参考。
- 因产品分支未启动，本根**不包含**产品截图、WGC 原始帧/裁剪、pane 几何/cols-rows 或两次启动/保存恢复关联；这些仍是待补证据，不以本报告存在推定通过。实际命令与退出码见 [commands.json](../../../../target/t36-restart-display-baacd58c-9354-4166-9ddc-a8025636a896/commands.json)。

### 13.3 遗留状态与构建身份（只读）

| 项 | 实际值 |
|---|---|
| HEAD | `fe7606f8fdab7b5a305e01438d516b763337339b`，工作树 96 个既有 dirty 条目保留 |
| 产品 exe | `target/debug/codux.exe` 183815680 bytes，SHA-256 `248124179c2e6534cf7313895540d94ef33bf2d3999fb7a269d5564290b4a150`，与上次重启构建相同 |
| Cargo.lock | SHA-256 `288fddfebdc2f8227e9c1d75901634f7860a96428636d1ad3e644201833dd254`，未变 |
| 构建进程 | `cargo.exe`/`rustc.exe`/`link.exe` 均 0 |
| Cargo 锁 | `target/debug/.cargo-lock` 存在、0 bytes；未删除、未清理 |
| 旧 14 个自有 PID | 全部 `alive=false`（71108、30488、105224、111036、83416、119920、82276、101496、80880、119076、120428、12232、111344、101972） |

### 13.4 剩余条件与影响

- 本子范围**受阻**：缺少“活动的 Windows 图形会话”（例如 RDP Active，且 `input_desktop=Default`）。这是执行环境条件，不是新增签署、VM 或产品合同门槛。
- 重启后双 pane 可见效果与实际几何仍未验证；功能子范围（布局/两个 terminal ID/split tree/创建偏好/新 PTY live/自然清理）PASS 保持不变。
- 旧 RED 原样保留：marker 0/预期 1、WGC 0 帧、PrintWindow 静态帧、`initial_layout_timeout`、CodexSandboxDesktop 观测 RED。
- 下一补救：在活动图形会话中先用本次只读观察脚本确认通道，再以全新合成根复用现成驱动执行“第一次正式拆分→保存→第二次恢复→双 pane marker/WGC 实帧/几何”；无需新增用户材料或授权。

## 14. 2026-12-06 活动会话重启显示补验

<a id="14-active-session-restart-display"></a>

> 范围：在当前活动 Windows 图形会话中，以全新合成根重跑既有隔离驱动，补齐 T3.6 真实第二次启动后双 pane 的可见效果与实际几何。**本子范围 PASS；仅释放“重启可见效果/几何”子范围，T3.6、G9、Phase 3 及发布门槛不关闭。** 未修改生产源码、wire/identity、留存策略、默认 Alacritty、系统 PTY、Ghostty native/FFI/feature 或 `Cargo.lock`；未提交、推送或发布。

### 14.1 通道正例（产品启动前）

| 项目 | 当前实际值 |
|---|---|
| 进程/会话 | Session **1** |
| WindowStation / ThreadDesktop / InputDesktop | `WinSta0` / `Default` / `Default` |
| WTS 连接状态 | **0 = WTSActive** |
| DWM / remote_session / screen | composition enabled（hr=0）/ true / 1680×1050 |
| 自有窗口 WGC 正例 | `probe.exe` PID 44424，exit **0**，`CHANNEL POSITIVE` |

正例结果（只读自有 HWND 的合成帧，未抓全桌面）：GDI 466×263 红/蓝均 **30756/30756**；DirectComposition 466×263 红/蓝均 **30756/30756**，Present 均 `0x00000000`；DComp + `WS_EX_NOREDIRECTIONBITMAP`（GPUI 同款）480×270 红/蓝均 **32400/32400**。六份原始帧 SHA-256 互不相同，见 [probe-verification.json](../../../../target/t36-restart-display-active-session-20261206/probe-verification.json)、[probe.log](../../../../target/t36-restart-display-active-session-20261206/probe.log)、[frames/](../../../../target/t36-restart-display-active-session-20261206/frames/)。正例成立后才启动产品分支。

### 14.2 构建与源码身份

`crates/codux-runtime-live/src/terminal_pty/session.rs` 的 SHA-256 已由上次构建身份的 `86dc4aa2...` 变为 `400eeb2f...`，因此按约定执行一次定向重建：`cargo build --locked --offline -p codux --bin codux --message-format=json`，exit **0**（2m16s），`features=[]`，`fresh=false`。

| 项目 | 实际值 |
|---|---|
| 产品 | `target/debug/codux.exe`，183881728 bytes，SHA-256 `7865e14109d980e5fd4c8bf2c1ec34c4059915d5ccc8c6660c230062ef12dd4e` |
| runtime rlib | `libcodux_runtime-84be7bb33171780f.rlib`，SHA-256 `d04b1e161431d780eb9fcdccadf2c6f504c9a385390d638e38988ab936c2f17d` |
| runtime-live rlib | `libcodux_runtime_live-81f3e8972d4ef98b.rlib`，SHA-256 `379ab100a4785227d64985c2ebeb0176d179c0240d8990b0b92fabe7bd9a9c91` |
| `session.rs` | `400eeb2f330d7e6f5a93a7ade1fdfb079478f38f92c4c31210c836cfc983c8f1` |
| `Cargo.lock` | `288fddfebdc2f8227e9c1d75901634f7860a96428636d1ad3e644201833dd254`（未变） |
| Parser / Layout probe | `a5a69b807f56647f5202d17324a410492cef3c269faf487c6b4f55fa6f7b1a8a` / `26b7740119180fed5e73d65f7b17b58f903be45a88871b8e0ab52e9d9b4ff0eb` |
| Wrapper / Capture helper | `0fdc989782731fb9f47a098d1535a4923d32aa012650dbb24e0acba750fc6c63` / `29c2931f186908e75a3d0fb425996e212e7503c82c9b3863befc3b1c1c921392` |

证据：[build-identity.json](../../../../target/t36-restart-display-active-session-20261206/build-identity.json)、[build.jsonl](../../../../target/t36-restart-display-active-session-20261206/build.jsonl)、[build-exit.txt](../../../../target/t36-restart-display-active-session-20261206/build-exit.txt)、[identity.json](../../../../target/t36-restart-display-active-session-20261206/identity.json)。

### 14.3 第一次真实 main（重启显示场景前置）

PID **102860** / HWND **251794414**，`Codux Dev`，client **1280×820 @96 DPI**。真实“+”拆分出两个 pane 后，WGC 帧 `split1`/`split2` 的洋红 marker 像素均为 **14360**（左 **7202** / 右 **7158**），两帧稳定差仅 **160 px**（光标）。`WM_CLOSE` 自然 exit **0**，关闭 Job 前 `total=7 active=0 terminated=0`。生产布局存储读取到 **2 个 top pane、2 个 terminal ID、`Split(Horizontal, ratios=[0.5,0.5])`**；`after-first` 与 `before-second` 的 `state-cache.redb` SHA-256 同为 `ec1350ca...`，未注入布局/身份。

### 14.4 第二次真实 main：恢复双 pane 的可见效果与几何

PID **120856** / HWND **246156322**。启动后、任何输入前的 `ready` 帧 marker 像素为 **0**，且已呈现与有内容时完全相同的窗格边框：列暗带 **409–418 / 846–852 / 1271–1279**，行暗带 **52–61 / 782–791**；两个恢复 pane 均显示 “Terminal is not running / Click to start terminal”。见 [second-ready.png](../../../../target/t36-restart-display-active-session-20261206/wgc/second-ready.png)。

启动两个恢复 pane 的新 PTY 后，`split1`/`split2`/`live` 帧的 marker 像素分别为 **14090 / 14078 / 14090**（左右均 >7000），左右 marker bbox 分别为 **430,107–830,147** 与 **864,107–1256,147**。见 [second-split2.png](../../../../target/t36-restart-display-active-session-20261206/wgc/second-split2.png)、[second-live.png](../../../../target/t36-restart-display-active-session-20261206/wgc/second-live.png)。

| pane | terminal ID | 运行时 cols×rows | marker 行（像素） | cell 宽×高 | 内容区（边框内） | grid 范围 | 一致性 |
|---|---|---|---|---|---|---|---|
| 左 | `...-83e48ad9-...` | **52×32** | 430..830 × 107..127（401×21） | **7.7115×21** | 419..845 × 62..781 | 430,107 → 831,779（401×672） | 完全落在内容区内 |
| 右 | `...-26463d66-...` | **51×32** | 864..1256 × 107..127（393×21） | **7.7059×21** | 853..1270 × 62..781 | 864,107 → 1257,779（393×672） | 完全落在内容区内 |

- **左右布局与分割比例**：两个 pane 同处一行（marker 同在 y=107），为左右分栏；内容区宽度 **427 / 418**，实测比例 **0.5053 / 0.4947**，与持久化的 `Horizontal` `ratios=[0.5,0.5]` 一致。
- **运行时 cols/rows 交叉核对**：两个 pane 内执行的控制台尺寸命令分别回报 **52×32** 与 **51×32**，与 `initial_layout_ready terminal_id=... cols=... rows=...` 完全一致；本次未出现 `initial_layout_timeout`。
- **换行余量独立核对**：marker 文本 53 字符；左 pane 52 列 → 1 个字符换行，实测换行块宽 **8 px**；右 pane 51 列 → 2 个字符换行，实测 **16 px**；两者均为 **8 px/格**，与首行 7.71 px 的格宽估计在取整范围内一致。
- **pane 局部可见更新**：两个恢复 pane 各收到新的唯一 ACK（`T36-ACK-977e9a07c096`、`T36-ACK-daf919c1cafc`）；`live` 帧相对 `split2` 的差异 **8115 px**，bbox **864,147–1255,308**，全部落在右 pane 内容区，左 pane 无变化。

几何原始数据与裁剪：[display-geometry.json](../../../../target/t36-restart-display-active-session-20261206/display-geometry.json)、[second-left-marker-crop.png](../../../../target/t36-restart-display-active-session-20261206/wgc/second-left-marker-crop.png)、[second-right-marker-crop.png](../../../../target/t36-restart-display-active-session-20261206/wgc/second-right-marker-crop.png)。

### 14.5 关闭、清理与门控

两次 `WM_CLOSE` 均自然 exit **0**；关闭 Job 前 `total=7 active=0 terminated=0`，无 forced-cleanup；两轮共 **14/14** 自有 PID 原身份消失。第二次运行后 settings 仍为 `ghostty`，state 仍选中同一项目，malformed `.git` 哨兵不变，四次只读 parser 均 exit 0；`after-second` 的 redb 哈希 `8902992e...` 与 `before-second` 不同（正常关闭保存），布局 Debug 三次完全一致。

### 14.6 保留的驱动 RED 与限制

- `attempts/attempt-1/`：新增的控制台尺寸步骤首次运行时，驱动未先重新聚焦左 pane，两条尺寸命令都进入当时聚焦的右 pane，左 pane 等待超时；产品仍自然 exit 0、Job active 0。仅修正自有驱动（输入前先 `focus_pane` 到目标 terminal），不是产品缺陷；原始日志保留。
- 仅 Windows、单合成项目、两 pane、feature-off Alacritty；Ghostty 实际 engine 未直接观测；不覆盖设备/WSL/macOS/Debian 10、跨引擎或发布门槛。本子范围 PASS 只释放“重启可见效果/几何”，T3.6/G9/Phase 3 仍开放。

独立回读：[verification.json](../../../../target/t36-restart-display-active-session-20261206/verification.json)、[verify.log](../../../../target/t36-restart-display-active-session-20261206/verify.log)、[verify-exit.txt](../../../../target/t36-restart-display-active-session-20261206/verify-exit.txt)。
