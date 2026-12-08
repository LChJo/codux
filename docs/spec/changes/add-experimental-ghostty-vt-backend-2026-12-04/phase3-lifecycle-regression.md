# T3.6 — 作用范围与生命周期本地回归

日期：2026-12-06，Windows x86_64 MSVC；HEAD `fe7606f8fdab7b5a305e01438d516b763337339b`。T3.4 前置已满足（[创建接线证据](phase3-creation-wiring.md)）；T3.5 不属于本项依赖。**本项部分完成，T3.6 不勾选，G9 / Phase 3 保持开放。** 本报告完成当前授权内的本地检查，不替代完整场景验收。后继 Work 已补齐 Windows 原生窗口夹具的正式 split、双项目切回和两次独立进程的磁盘布局恢复；历史严格磁盘 output_tail 验收实测失败（见 §5，marker 0 vs 1）；用户 v12 已选择不新增落盘，修订合同的 Windows 原生重启及独立内存 replay 定向复验通过（见 §13），不是磁盘 replay 修复。后继本机隔离 smoke 支线最终 transport/serve 均退出 0，含真实协议/PTY marker 与进程网络观测，详见 [phase3-loopback-smoke.md](phase3-loopback-smoke.md)；原默认联网命令未执行。Alacritty 是默认且唯一实际引擎；Ghostty 仅为保存偏好，新建请求回退原因 `backend-unavailable`，不写回偏好。两偏好均实际运行 Alacritty，不是跨引擎测试。

## 1. D5/T3.6 全场景矩阵

证据层级：**R** = 真实隔离 Windows 进程/GPUI 模型；**A** = 自动化单元、组件、模拟传输或序列化；**S** = 静态调用链；**N** = 完整场景未实测。T3.4 复用证据不计为本轮新发现或新运行；本轮改变桌面配置刷新后重跑其直接受影响的 desktop binary 全量。

| D5 场景 | 本地事实与证据 | 完整验收状态 |
|---|---|---|
| 桌面本地 | R（T3.4 + 本轮 desktop 全量）：真实 cmd PTY、pane/model，新偏好在宿主和新渲染实例生效（Ghostty → Alacritty 回退）；旧 pane entity、session instance、PTY snapshot/created_at/尺寸保持；保存值不改写。 | 本地新建/偏好隔离通过；完整 UI 生命周期见下 |
| 桌面远端 pane | R：T3.4 pending hosted renderer 使用本地偏好；A：真实 controller 捕获的 create payload、host plan、serde/stdio 帧不含后端，额外字段不能改变宿主默认；S：宿主自主构造。后继 R：真实本机严格 loopback pane/controller/host/PTY 双端交互、偏好保留与新 screen 基线见 §7。 | 部分：本机旧 normal/alt 基线恢复、history/anchor、GAP/BOUNDARY 已转绿（§8）；N：超留存/alt→normal、跨设备/完整产品入口 |
| WSL 宿主 | S：WslRuntimeClient 将 config 序列化；agent RuntimeStdioTerminals::create 反序列化后采用默认；桌面渲染由本地 TerminalConfig 构造。A：T3.4 帧测试；R：本轮 Windows runtime-stdio 正式入口 hello/create/input/output/同 ID 复用/close，额外后端字段不阻塞创建。 | N：未启动 WSL，Windows stdio 不是 WSL 原生证据；实际后端默认由静态/serde 证明，stdio 协议不报告引擎 |
| agent 宿主 | S：agent terminals.rs 自行构造 TerminalPtyConfig，默认 Alacritty，无桌面偏好通道；R：本机 agent PTY smoke 和 stdio；A：前驱 host plan。 | 本机 R：隔离 feature-on transport/serve 完整协议通过（[报告](phase3-loopback-smoke.md)）；N：跨设备/真实桌面远端 pane 不替代 |
| 移动端历史 screen | S：codux-protocol-ffi/output_router_exports.rs 创建 RemoteTerminalOutputRouter → RemotePtySession::new → HeadlessTerminalScreen::new，固定 Alacritty；A：core baseline/replay 与 manager baseline round-trip/overlap 测试。 | N：未运行移动设备/模拟器及 FFI 应用订阅链 |
| 拆分 | S：split_terminal_direction 取当前 terminal_config_from_settings，pending_with_pty_config 创建新 pane、插入 split tree、attach；R：同一隔离 GPUI fixture 在切换后新建真实 pane 与 PTY，旧 pane/entity/instance/snapshot 不变；A：桌面全量内 split/layout 测试。 | 前次 N；本次 R：原生窗口夹具调用正式 split action，split tree、逻辑焦点、真实 cmd PTY 及旧 screen/创建偏好验证通过（§5） |
| 项目切换/恢复 | S：select_project → schedule_terminal_layout_restore → mount_visible_terminal_views_for_restore；新 model 用当前配置，匹配 registry pane 保持实例；R：直接走项目恢复使用的 refresh_terminal_pane_config 对真实旧 pane 测试，先 RED 再修复；新 pending restored model 根据当前偏好创建。A：restore 定向 14 项（含切回 worktree、dormant、hosted reuse）、manager 同 identity。 | 前次 N；本次 R：两个隔离临时项目真实 select_project 切换/切回，匹配 pane/PTY 复用、进程内 nonce、持久布局及回退偏好验证通过（§5） |
| 应用重启 / 已有 tail 安全 replay | R：§13 两次独立原生窗口夹具实际布局、终端 ID、split tree 恢复，boot tail=[0,0]；新 PTY、新 screen 请求 Ghostty → Alacritty 安全回退，偏好保留。独立 pending model 注入内存 tail，marker 恰一次；A：core stale/color query 无输入，回退先于 replay。 | 修订后的本机分支通过；旧磁盘严格 RED 保留（§5/6），现合同不要求跨进程输出历史。N：完整产品入口、native init-failed、其他平台和真实跨引擎。 |
| 断线重连/reattach | A：hosted restore mock 不 reopen、连接失败状态清除、baseline/keyframe/watermark/held output；R：本机 manager reattach 专项，见 §2；后继 §7 真实 transport 断链与新 controller rebind、同 session reattach。 | 部分：实际 loopback 控制链断开与恢复、live 和新 screen baseline 通过；旧 screen 离线 GAP=0 vs 1 RED；normal/alt 及跨设备尚未补齐 |
| 同 identity 复用 | R：T3.4 Windows 实际 PTY Arc::ptr_eq + 进程生成 INSTANCE；本轮 stdio 同 id/createdAt、list 仅一个运行会话；S：RequestedTerminalIdentity 只比较 cwd/project_id/session_key。后继 §7 同 host session/created_at/进程 nonce/engine/viewport 连续。 | 本机及严格本机 hosted 复用通过，不代表跨设备或 WSL |

D6：回退在构造期且发生在 replay 前；当前不可用回退已实测，不覆盖 ABI/native 初始化失败/运行中错误路径。T3.5 回退日志/创建反馈仍按 T2.1 依赖推进；不修改系统 PTY、协议、identity 或 native/feature。

## 2. 运行记录、失败及复验

仓库根 PowerShell，PATH 使用现有 `C:\Users\Bry\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin`，所有 Cargo 命令 `--locked --offline`，TEMP/TMP 指向仓库外独立 UUID TEMP（`codux-t36-a27fef35-8b10-4e6b-af71-9bf62c7a71ed`）；GPUI 子进程另设 home/appdata 等。未连接外部服务、未启动 WSL、未使用真实账户/凭据、未操纵日常窗口。日志路径相对报告；重复过滤/全量统计不相加。

| 命令 | 退出码 / 实测数量 | 日志 |
|---|---|---|
| `cargo test --locked --offline -p codux-runtime-live --lib terminal_pty::tests::manager -- --test-threads=1` | 0；7 passed / 0 failed / 322 filtered（含原既有夹具入口） | [manager](../../../../target/t36-manager.log) |
| `cargo test --locked --offline -p codux-runtime-live --lib terminal_pty::tests::viewport -- --test-threads=1` | 0；**0 tests**，329 filtered；现有用例 cfg(unix)，不是通过 | [viewport](../../../../target/t36-viewport.log) |
| `cargo test --locked --offline -p codux --bin codux restore -- --test-threads=1` | 0；14 passed / 0 failed / 311 filtered | [restore](../../../../target/t36-desktop-restore.log) |
| `cargo test --locked --offline -p codux --bin codux viewport -- --test-threads=1` | 0；17 passed / 0 failed / 308 filtered | [desktop viewport](../../../../target/t36-desktop-viewport.log) |
| `cargo test --locked --offline -p codux-terminal-core --lib baseline` | 0；26 passed / 0 failed / 116 filtered | [baseline](../../../../target/t36-core-baseline.log) |
| `cargo test --locked --offline -p codux-terminal-core --lib replay` | 0；4 passed / 0 failed / 138 filtered | [replay](../../../../target/t36-core-replay.log) |
| `cargo test --locked --offline -p codux-runtime --lib remote::host::tests::terminal_buffer -- --test-threads=1` | 0；1 passed（session scoped output sequence）/ 419 filtered | [host buffer](../../../../target/t36-host-buffer.log) |
| `cargo test --locked --offline -p codux-runtime --lib remote::host::tests::terminal_viewport -- --test-threads=1` | 0；**0 tests**，420 filtered；Windows 不覆盖该组 | [host viewport](../../../../target/t36-host-viewport.log) |
| RED `cargo test --locked --offline -p codux --bin codux terminal_vt_backend_action_headless -- --nocapture` | 101；1 failed，左 Ghostty / 右 Alacritty，子进程断言 panic | [RED](../../../../target/t36-restore-red.log) |
| GREEN `cargo test --locked --offline -p codux --bin codux -- --nocapture` | 0；325 passed / 0 failed / 0 ignored / 0 filtered，6.88s | [desktop full](../../../../target/t36-desktop-green.log) |
| `cargo run --locked --offline -p codux-agent -- smoke pty` | 0；真实 PTY 输出 `codux-agent-pty-ok`、terminal=6b7273c9-1e95-4ffa-bef0-1270deb76e65 | [pty](../../../../target/t36-pty.log) |
| `cargo run --locked --offline -p codux-agent -- smoke transport` | **未执行**（无退出码）；见 §3 预检 | 无运行日志 |
| `cargo run --locked --offline -p codux-agent -- smoke serve` | **未执行**（无退出码）；见 §3 预检 | 无运行日志 |
| 后继 `cargo run --locked --offline -p codux-agent --features smoke-loopback -- smoke transport` | **0**；真实 host.info marker、绑定/广告/对端 127.0.0.1，3 次进程 socket 采样 | [完整隔离证据](phase3-loopback-smoke.md) |
| 后继 `cargo run --locked --offline -p codux-agent --features smoke-loopback -- smoke serve` | **0**；全部原域断言、真实终端 marker、双向 blob 及 42 次进程 socket 采样 | [完整隔离证据](phase3-loopback-smoke.md) |
| `python docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/phase3-stdio-probe.py` | 首次 1（TEMP 子目录权限失败，未启动 agent）；复验 0，agent 实际退出 0；HELLO windows 3、OUTPUT CODUX_T36_STDIO_OUTPUT、REUSE 同 ID/createdAt、CLOSE confirmed | [first](../../../../target/t36-stdio-first.log)、[stdio](../../../../target/t36-stdio.log) |
| `cargo test --locked --offline -p codux-runtime-live --lib vt_backend_reattach_retains_host_and_viewport -- --nocapture` | 首两轮 101（Windows helper cfg(unix)，第二次替换未生效）；最终 0，1 passed / 0 failed / 329 filtered，真实原宿主 Arc/instance/引擎/屏幕、viewport owner 不变，重挂 replay 与 client baseline 内容一致 | [first](../../../../target/t36-reattach-first.log)、[second](../../../../target/t36-reattach-second.log)、[final](../../../../target/t36-reattach.log) |

新增 reattach/viewport 专项通过后，重跑同一 manager 定向命令，最终 8 passed / 0 failed / 0 ignored / 322 filtered，退出码 0（[manager final](../../../../target/t36-manager-final.log)）；新增覆盖包含真实 PTY 的输出 marker、host Arc 与 process instance、Alacritty 实际后端无回退、host screen snapshot 与 viewport owner 持续，以及 reattach 后客户端 baseline/keyframe 恢复 marker。

RED 根因：复用 pane 的 refresh_terminal_pane_config → TerminalView::update_config 将新设置的 vt_backend 写进旧 view 的配置，虽然底层 engine 不变，却使该实例的创建偏好失真。最小修复：仅 update_config 保留原 vt_backend；其他文本/配色等更新照旧。不改 engine/PTY/identity。扩展既有隔离 headless fixture 验证 refresh 与实际恢复 screen（新增只读 snapshot accessor）；最终日志有 3 次 `T3.6 restored screen preference=...`，Ghostty/Alacritty/Ghostty 对应回退 / 无回退 / 回退，marker 恰一次，原宿主不变。无新增 ignore/skip。

stdio 夹具使用正式 agent runtime-stdio 子进程、UUID TEMP 与隔离 HOME/USERPROFILE/APPDATA/LOCALAPPDATA，真实 protocolVersion=3、输出 Base64 解码、匹配创建时间与列表而非仅进程启动。首轮 Python mkdtemp 子目录权限失败；改为 UUID 正常目录并沿用隔离 TEMP 后实际通过。脚本只关闭自身会话及进程，保留日志/夹具目录。不把 Windows stdio 等同于 WSL 或 serve。

## 3. 剩余缺口与补齐条件

| 未实测必需场景 | 影响 / 推荐补齐 | 环境或授权条件 |
|---|---|---|
| 完整产品重启与其他适用平台（本机分支已通过） | §13 修订后的重启合同：本机布局/身份与新实例、独立内存 tail 安全 replay 通过；旧严格 RED 是历史合同失败，不再要求跨进程输出历史，不新增落盘。 | 无磁盘二选一决策待办。完整产品须先证明启动服务隔离；其他 Spec 平台仍按原门槛。 |
| 真实远端 pane + disconnect/reconnect/reattach | 后继 [严格本机 hosted 专项](phase3-hosted-loopback-reconnect.md)：真实 Windows 桌面 pane/controller/host/PTY，session/进程 nonce/engine/viewport/live 连续，新 screen reattach baseline+live 通过，严格旧 screen GAP=0 vs 1 RED。host keyframe 生成但 desktop 不消费独立 screenData。normal/alt、现存 screen 缺帧恢复与 hosted replay 查询不应答仍缺。 | 本机夹具无需新环境授权；需补现存 screen 基线/增量协调及无重复/无丢帧，若产品或协议合同需改变须确认具体范围；真实跨设备测试仍需隔离授权环境，无真实账户凭据。 |
| WSL sidecar | 实际 WSL distro 中启动 agent；桌面偏好和 wire 不能改变 WSL 宿主 Alacritty；同样验证 PTY/恢复 | 用户提供可用隔离 WSL distro 并允许启动；本轮明确禁止 |
| agent smoke transport/serve | 历史预检：smoke.rs run_transport_smoke_async 与 host.rs run_serve_smoke_async 配置 `relay_preset=global`，示例 relay URL 不是禁网开关；iroh_link.rs endpoint_builder 使用 `presets::N0`（默认 relay/DNS discovery），即使禁 mDNS 仍不限制外部服务。现有 ignored controller reconnect 夹具也使用同工厂；不能在当前禁止外部服务条件下运行。serve 另有 `sh` / `/tmp` 的 Unix 夹具假设（未执行，不推断失败）。 | 后继已完成 smoke-only 隔离工厂及 Windows 夹具；最终两个显式 `--features smoke-loopback` 命令退出 0，逐域及地址证据见 [报告](phase3-loopback-smoke.md)。原默认联网命令仍未运行；不等同真实远端/跨平台验收。 |
| 移动端 | 验证实际移动 app 经 FFI 收到 baseline/keyframe/live，历史 screen 固定 Alacritty（即使宿主偏好不同） | 提供隔离移动设备/模拟器、测试宿主与测试网络；本轮无外部/其他平台执行权限 |
| 其他必需平台/实验后端 | Windows-only 修订只针对 T1.3，不豁免此项完整场景。跨引擎实际互通和 native init-failed 合同等后续依赖未满足，不以回退冒充。 | Spec 原平台条件及 Phase 2 后的实验构建；G3/G4/G5/G6 与 T0.6 必须按原门槛补齐 |

放行：D5 全表必需自动化和真实场景逐项有可复验证据，三个指定 smoke 均实测通过；无新增人工签署门槛。T3.5 仍依赖 T2.1；G9/Phase 3 和 Phase 4/5 保持开放，Phase 5 仍需原用户确认。用户已恢复全部非阻断暂停，不再次询问阶段边界；只保留上述真实环境/权限阻断。

## 4. 本 Work 文件范围

- `apps/desktop/src/terminal/view.rs`：最小配置刷新修复、只读测试 helper。
- `apps/desktop/src/app/settings_actions/tests.rs`：复用配置 RED/GREEN、实际 pending restored model replay。
- `crates/codux-runtime-live/src/terminal_pty/tests/{manager,mod}.rs`：Windows reattach/viewport 专项及共享测试读取 helper。
- 本报告、`phase3-stdio-probe.py`、定向同步 `tasks.md` 与 `implementation-gaps.md`；日志位于 target。
- 保留前驱所有工作树改动，未提交/暂存/推送/发布、未变更依赖/native/FFI/协议或系统 PTY。

## 5. 后继 Work：隔离 Windows 正式动作与双进程磁盘恢复

**2026-12-06 结论：Windows 原生窗口夹具中的正式拆分、双项目切换/切回、独立进程受控关闭与磁盘结构恢复已通过；D5 重启 output_tail 严格断言失败，仍未验收。** 并非完整产品入口启动，不是跨引擎验证，不覆盖 transport/serve 或其他平台。此处增量未重跑 §2 已通过的模型/manager/stdio/pty。

### 5.1 隔离预检与实际执行边界

- [main.rs](../../../../apps/desktop/src/main.rs) 只有 wrapper helper、version/help 与正常启动，无 profile 参数。完整入口首先 RuntimeState::load，再 open_main_window → CoduxApp::new → app_runtime_ready / start_power_settings_sync / runtime event loop；更新默认启用（[defaults_impl.rs](../../../../apps/desktop/runtime/src/settings/app_settings/types/defaults_impl.rs)），[UpdateService::summary](../../../../apps/desktop/runtime/src/update.rs) 在 enabled 时读取 manifest；[runtime_actions.rs](../../../../apps/desktop/src/app/runtime_actions.rs) 有 saved host reconnect 与后台刷新。未证明完整产品启动链无外联/系统副作用，故不执行 main。
- 复用 T3.2/T3.3 子进程经验：[vt_lifecycle_native.rs](../../../../apps/desktop/src/app/vt_lifecycle_native.rs)（仅 Windows cfg(test)）。GPUI 原生 Win32 HWND、真实 CoduxApp entity 和 TerminalView；辅助构造器 + Main 模式、真实 shared manager；真实 prepare_boot_terminal_state / spawn_terminal_tabs、ensure_terminal_slot_mounted、split_terminal_direction、select_project、persist_current_terminal_layout、shutdown_main_window。轻量容器渲染 pane，非产品菜单/侧栏/启动服务；焦点为 GPUI 逻辑焦点，非物理键盘或用户窗口控制。未运行 CoduxApp::new 的 app_runtime_ready、power sync、账户/daemon 或 runtime event loop；实际项目切换后台加载仅指向两个 local project。
- [runtime_paths.rs](../../../../crates/codux-runtime-live/src/runtime_paths.rs)：debug support 固定为 APPDATA/Codux Dev，日志及 runtime support 在其内；runtime root/event/log preview/绑定目录位于 TEMP 派生 codux-dev 根。父进程创建专属 target/t36-native-UUID；子进程 env_clear，只设置必要系统字段、工作区内 HOME/USERPROFILE/APPDATA/LOCALAPPDATA/TEMP/TMP/ProgramData/PUBLIC 等，显式验证 support/runtime/log 路径。清除继承的 token、配置/provider 路径环境，不读日常账户/SSH 配置/凭据；RuntimeInventory 从仓库已有 assets 阶段化到隔离 runtime root。两 project 无远端 target、非 Git 仓库，Git 系统配置禁用、全局配置指向夹具、禁止交互，PATH 仅系统目录。SSH profile 空；设置预写 update.enabled=false、remote.isEnabled=false、wslEnabled=false、pet.enabled=false；读取 state 前回读前三项，读取后断言 update/remote disabled。未调用 host start，remote controller/WslRuntimeManager 仅构造；无 wrapper/helper、WSL/SSH 启动、socket/单实例产品入口交互。未改变系统网络策略；这是调用路径预检与断言，非抓包或 OS 沙箱级网络证明。
- cmd 启动前查询 HKCU/HKLM Command Processor AutoRun（x64 registry view），两项均返回「unable to find the specified registry key or value」；有值或不能证明不存在则夹具拒绝继续。[spawn_local_pty](../../../../crates/codux-terminal-pty/src/lib.rs) 使用各终端自己的 Windows job；timeout 仅 kill/wait 自己创建的测试二进制子进程（不枚举/泛杀其他进程）。正常流程等待 attach 完成，正式 shutdown_main_window kill_if_present，量测 manager 无 running PTY，flush config，写 completion receipt，GPUI quit；父进程核对退出码与 receipt。归档夹具，不清理用户文件。

### 5.2 新增定向验证与 RED/GREEN

仓库根 PowerShell，现有 Windows x86_64 MSVC；PATH 前置 C:\Users\Bry\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin；Cargo 构建 TEMP/TMP 使用仓库外 Join-Path $env:TEMP ('codux-t36-native-build-'+[guid]::NewGuid()) 创建的唯一目录；子进程 TEMP/TMP 切至工作区夹具。每轮命令：

    cargo test --locked --offline -p codux --bin codux terminal_vt_lifecycle_native -- --nocapture

首轮仅编译加 --no-run；严格末轮在相同代码上额外设置 $env:CODUX_T36_REQUIRE_DISK_REPLAY='1'（仅测试断言，不是生产选项）。普通运行打印 D5 磁盘 replay 是否满足，严格运行要求 count=1；前者不替代严格 D5。

| 运行 | 实际退出码 / 结果 | 证据 |
|---|---|---|
| 首次编译 --no-run | 101；split_tree_leaf_count 未导入，未启动进程 | [build](../../../../target/t36-native-build.log) |
| 首次原生夹具 | 101，0 passed / 1 failed / 325 filtered；Win32 HWND / attach 出现，cmd prompt 未出现；子进程 0xc0000409 | [first](../../../../target/t36-native-first.log)、[create](../../../../target/t36-native-a41fd395-12f4-433b-8231-b404ee6b8685/create.log) |
| 二次原生夹具 | 101，0 passed / 1 failed / 325 filtered；增加窗口观察、query colors 与诊断，cmd session exited，raw 43 字节 ConPTY 序列，无 prompt | [second](../../../../target/t36-native-second.log)、[create](../../../../target/t36-native-07ea13d6-44d6-431e-97fb-dcc5dc450e5a/create.log) |
| 第三次：夹具修正 | 101，0 passed / 1 failed / 325 filtered；规范 cmd 绝对路径、补必要 OS 环境字段且 ProgramData/PUBLIC 仍隔离。两个子进程均退出 0，split/项目切换/结构恢复/关闭通过；严格 marker=0 vs 1 RED。多项夹具变量同轮修正，不断言单个环境字段是唯一根因 | [third](../../../../target/t36-native-third.log)、[首次](../../../../target/t36-native-d1ec6c91-1143-4e59-9bfe-18284748b76b/create.log)、[重启](../../../../target/t36-native-d1ec6c91-1143-4e59-9bfe-18284748b76b/restore.log) |
| 增强常规回归 | 0；1 passed / 0 failed / 0 ignored / 325 filtered；增加实际 screen identity、进程内 nonce 及布局比较，报告 D5 disk replay NOT verified | [final](../../../../target/t36-native-final.log) |
| 最终常规 GREEN | 0；1 passed / 0 failed / 0 ignored / 325 filtered，8.50s；增加 B 持久布局、显式挂载的新 PTY 创建时刻及回退、原始 settings 读回 | [verified](../../../../target/t36-native-verified.log) |
| 最终严格 D5 RED，同代码 | 101；0 passed / 1 failed / 0 ignored / 325 filtered，8.30s；两子进程实际 0，唯一失败为 disk output_tail not restored，count=0 | [strict](../../../../target/t36-native-strict.log)、[首次](../../../../target/t36-native-bf73a665-e8e3-430b-a3da-bd80954d1806/create.log)、[重启](../../../../target/t36-native-bf73a665-e8e3-430b-a3da-bd80954d1806/restore.log) |

本 Work 未改生产路径或降低 T3.6 门槛；仅新增 cfg(test, windows) 模块和 view.rs cfg(test) 只读 screen identity accessor，前次 update_config 保留创建偏好的修复完整保存。严格 D5 仍 RED，普通回归只断言已支持的结构和无重复 marker 并打印缺口。

### 5.3 最终常规运行的两次启动实证

夹具目录 target/t36-native-913a09b2-3b06-443c-bea0-ab62949758d8：

| 场景 | 实测断言与结果 |
|---|---|
| 第一次启动 PID 31052，HWND 0x5c51974 | [create.log](../../../../target/t36-native-913a09b2-3b06-443c-bea0-ab62949758d8/create.log)：A boot leaf、旧 cmd 输出 prompt；分段构造 marker 的 echo，client screen 上 T36-DISK-MARKER 恰 1 次（非命令回显+输出重复）。旧 screen 地址 0x1fa7427be00，实例 8b99290f-91ee-5467-ade4-7a462659f0d6；真实宿主 Alacritty 无 fallback。 |
| 正式 split | A 两个 ID、树 horizontal/ratios [0.5,0.5]，新 pane 获逻辑焦点；旧 pane entity、screen 指针、Alacritty 创建偏好保持；新 pane Ghostty 请求 / 实际 Alacritty / backend-unavailable，第二个 cmd prompt。宿主报告恰 2 个（一无回退、一有回退）。 |
| A→B→A | B 自己的 ID 和 cmd prompt，三个宿主报告（二回退、一无回退）；切回 A 同两个 pane entity 与 terminal_instance_id、旧 screen 指针/创建偏好/marker 不变，split pane 创建偏好 Ghostty 不被刷新覆盖。旧宿主 created_at 相同，进程局部随机环境变量在切回后通过 echo 返回（证明不是重建出相同逻辑 UUID）；保存配置直接 JSON 回读 ghostty。 |
| 落盘 & 受控关闭 | A 两 pane horizontal split；B 一 pane leaf，来自 RuntimeService reload_terminal_layout；[布局证据 A](../../../../target/t36-native-913a09b2-3b06-443c-bea0-ab62949758d8/layout.json)、[两个 ID](../../../../target/t36-native-913a09b2-3b06-443c-bea0-ab62949758d8/layout-ids.json)、[首次 session](../../../../target/t36-native-913a09b2-3b06-443c-bea0-ab62949758d8/first-session.json)、[关闭 receipt](../../../../target/t36-native-913a09b2-3b06-443c-bea0-ab62949758d8/create.completed)。关闭后 manager 无 running PTY，进程退出 0。 |
| 第二次启动 PID 86464，HWND 0x7501058 | [restore.log](../../../../target/t36-native-913a09b2-3b06-443c-bea0-ab62949758d8/restore.log)：同 support 独立读取实际缓存，A 的完整 serialized layout 与第一次一致，两个 dormant pane 且空 manager，保存偏好 ghostty。显式 mount 新 screen 报实际 Alacritty/backend-unavailable，真实新 cmd prompt；created_at 2026-12-05T17:04:06.334650+00:00 vs 首次 17:04:00.887059900+00:00。工程合同是退出 kill 本地 PTY、重启仅结构/身份恢复不自动起 shell，显式 mount 后创建新进程合理；确定性 logical instance UUID 不是 OS 进程跨重启复用证明。 |
| 磁盘历史严格断言 | 第二次 boot slot tail 长度 [0,0]，新 screen 在 attach/live 之前 marker=0；[计数](../../../../target/t36-native-913a09b2-3b06-443c-bea0-ab62949758d8/replay-count)、[保存设置](../../../../target/t36-native-913a09b2-3b06-443c-bea0-ab62949758d8/appdata/Codux%20Dev/settings.json)、[关闭 receipt](../../../../target/t36-native-913a09b2-3b06-443c-bea0-ab62949758d8/restore.completed)。最终严格运行再得 count=0，两进程退出 0，严格总命令退出 101。 |

### 5.4 实际合同缺口与后续最小条件

- [terminal_layout.rs](../../../../apps/desktop/runtime/src/terminal_layout.rs) TerminalLayoutSummary/TerminalPaneSummary 只有结构/ID/title，由 PersistentCacheStore 保存，并非 terminal output 持久库；[worktree_load.rs](../../../../apps/desktop/src/app/project_actions/worktree_load.rs) spawn_persist_terminal_layout_snapshot 仅写结构；[terminal_runtime.rs](../../../../apps/desktop/runtime/src/terminal_runtime.rs) 的 output_tail 属于内存运行态 DTO。[state.rs](../../../../apps/desktop/runtime/src/runtime_state/state.rs) load_from_support_dir 初始化 TerminalRuntimeSummary::default；[terminal_state.rs](../../../../apps/desktop/src/app/terminal_state.rs) prepare_boot_terminal_state 也显式以空 runtime summary 构造，boot 不启动 dormant shell；[terminal_mount.rs](../../../../apps/desktop/src/app/terminal_worktree_actions/terminal_mount.rs) ensure_terminal_slot_mounted 将 slot tail 传给 pending_with_restored_output。实际失败不是丢失某个选择器字段，而是生产磁盘持久化路径没有 output_tail 数据源。
- [model.rs](../../../../apps/desktop/src/terminal/model.rs) 先构造 HeadlessTerminalScreen::new_with_backend，后 process_replay（若非空），reader task 再创建；此前 §2 synthetic replay/no reply 测试保留。此次非空磁盘 replay **没有发生**，不能把新 screen 正确回退或没有历史应答当成磁盘 replay 顺序/不应答通过；尚需真实 disk tail（含 DSR 等查询），构造后首个 live 字节前验证 marker 恰一次、查询不产生输入应答、原活会话不受影响。首次真实 marker 与两次退出证明该失败不是仅有文件存在或模拟注入。
- 若保留严格跨进程非空 replay 要求，实现需要新增生产 raw terminal output 持久化合同，而非夹具或 VT 接线的小修复；不引入未经明确的终端输出落盘行为、不把 fixture 证据文件当作生产恢复输入。后继独立合同核查已完成，见 §6；未修改系统 PTY、wire、session identity 或 Ghostty 接入。
- 其他缺口继续按 §3、§7：既存 hosted screen 缺帧恢复/真实跨设备/WSL/移动端/适用平台、native init-failed（本机隔离 transport/serve 后继已通过，见 [报告](phase3-loopback-smoke.md)） 和 T3.5←T2.1。用户无需为本项非阻断部分再次授权；需要的环境/隐私存储决策仅对应具体阻断，不增加人工签署要求。T3.6、G9/Phase 3、Phase2/4/5、T0.6/G3/G4/G5/G6 原门槛不变。

## 6. 独立历史合同核查

> 历史只读核查；当时的 HITL 选项及失败事实保留。当前用户 v12 已选择方案 A，见 §13。

后继只读结果 `work_result:partner_run:action_3fa16ad7-18ef-48b9-a336-f6617b36487e:COMPLETED`（静态源码证据，无运行验证）：布局缓存只存结构/身份；`TerminalRuntimeSummary.output_tail` 为内存 DTO，boot 为默认空，项目切换可经进程内缓存恢复；消费链已具备，但不存在跨进程输出生产者。调试 `CODUX_TERMINAL_CAPTURE` 不可作为生产恢复来源；整个 summary 含 `input_history`，不得整体落盘。现有内存容量和 UI 清屏不等于磁盘容量/清除授权；未批准输出范围、容量、保留/删除/清除、正常退出/崩溃、隐私策略。

独立 HITL 释放条件（二选一，未决定）：用户明确不新增落盘，将 T3.6 重启要求收敛为结构/身份恢复、创建时引擎与有 tail 时安全 replay；或另批受限输出持久化合同，明确上述全部策略并排除输入历史。保留 §5 实测严格 RED（marker 0 vs 1），不注入历史、不代用户选择、不改变验收。此合同缺口不阻断本机 hosted 联调。

## 7. Windows 严格本机 hosted 重连增量

[专项报告](phase3-hosted-loopback-reconnect.md) 保存三轮实际 Windows 原生窗口联调、构建及严格网络日志。最终 12 项延迟断言 11 true/1 false；child exit 0（GPUI quit），父驱动读取断言 manifest 后 exit 101。真实 host/session/PTY nonce/viewport/Alacritty 连续，旧 screen identity 与 live 恢复，新 screen 创建时 Ghostty 请求回退并保留设置；正式 reattach host 单一 baseline、随后 live、第二真实 PTY 输出隔离均验证通过。旧 pane rebind 断线期间 GAP 丢失（严格 RED 0 vs 1），不能将新 screen baseline 成功推广为既有 screen 恢复。实际 host keyframe 生成，desktop 转发 data、忽略独立 screenData；须处理现有 screen 的缺帧协调、不重复及查询不应答/alt screen。99 次进程 socket 采样 196 rows 全 loopback，非全机抓包；完整产品入口、跨设备/引擎/平台/WSL/移动端未覆盖。保持 G9/Phase 3/T3.6 开放，磁盘 RED 和 §6 HITL、T3.5←T2.1、G3–G6/T0.6、发布原门槛不变。

## 8. 后继 hosted 安全回放与增量边界修复状态

[后继实施与最小恢复合同提案](phase3-hosted-loopback-reconnect.md#后继实施历史回放安全修复与既存-screen-增量合同阻塞2026-12-06)：内部历史/live 类型从 controller 经 pane 到 model 保留，历史 process_replay 且不走实时查询/通知；正常 live 行为与独立 screenData 忽略保护保持。Windows 定向 controller 4、desktop 42 passed，均 0 failed；feature-off 检查 exit 0。实际 strict 原生最终 13/15 true、父驱动 101，原 GAP=0 仍 RED，新增 BOUNDARY 宿主 screen=1、旧 screen=0；新 pane normal baseline/live、第一/第二 session 隔离、同主宿主 session/nonce/引擎/viewport、偏好保存仍通过。新增第二真实 PTY 进入 alt mode、宿主原始查询 CSI ?996n、正式新 pane alt reattach、PTY input_snapshot.bytes=35→35，证明该历史查询未写 PTY；不等于旧 screen alt 重连或全部实际查询全集通过。[最终断言](../../../../target/t36-hosted-8c57b64d-fa7b-481e-b965-5b5c8c0a14cb/checks.json)、[网络](../../../../target/t36-hosted-8c57b64d-fa7b-481e-b965-5b5c8c0a14cb/network.log) 实际 103 samples/201 rows 仅 loopback、受控关闭。

现有 normal tail compact data 与 raw watermark 不可直接对应，历史 offset 页没有原子 raw watermark，seq 是 host flush counter，离线无 viewer 未累积。按本 Work 正式合同风险控制，未改变 wire 或用整尾、重建、清屏冒充恢复；该历史 raw 增量提案不再阻断已确认 D5/D8 基线重建，既有 baseline 接线需实测。其余 D5 矩阵缺口、§5/6 独立磁盘 0 vs 1 HITL、完整产品、WSL/移动端/其他平台与 T3.5、G3–G6/T0.6、Phase 2/4/5 发布门槛不变；T3.6 未勾选。

## 8. 既有 hosted 基线事务严格复验

[专项报告](phase3-hosted-loopback-reconnect.md#既有宿主基线恢复事务2026-12-06)：当前 D5/D8 既有合同接线已完成，原 GAP=0 / BOUNDARY=0 历史 RED 转绿。Windows 隔离真实 pane/controller/host/PTY两轮 20/20、父退出 0，旧 normal/alt、滚动历史 58→64 / anchor cells 连续、新 pane reattach、旧四 marker 各一次、安全 replay、session/PTY/viewport/引擎 identity、偏好与第二会话隔离均实测；进程树清理及网络仅 loopback。保留窗口不足、alt→normal 隐藏 primary 验证及失败重试边界仍开放，明确拒绝不可信覆盖。普通历史恢复不再等待 absolute raw 增量合同审批。独立磁盘 output_tail RED 的用户选择仍待决，其余完整产品入口、平台/跨引擎及原阶段/发布门槛不变。T3.6/G9/Phase 3 未勾选。

## 9. 隐藏 primary 恢复及同会话安全重试的严格复验

[专项报告](phase3-hosted-loopback-reconnect.md#隐藏-primary-恢复与同会话有界重试2026-12-06) 已完成普通保留窗口内旧 alt→normal 与故意不可信候选→同 session 有界重试，前一节 E/F 20/20 与历次 RED 保留为历史结果。最终 C/D 各 28/28 true、child/父 0；原 20 条保持，新增 failure visible/原 alt snapshot 不变、正常返回、隐藏 primary anchor cells/wrap 连续（总行数 87→93）、四 marker 各一次、同 shell nonce/创建时间/screen/engine/viewport、历史查询不写真实 PTY、新 pane reattach、偏好与隔离。真实输入 155→181 仅主动 BOUNDARY 26 字节，后续 LIVE 与新 pane 无额外历史应答。网络 32/31 samples、60/59 rows 仅 127.0.0.1，受控关闭无观察树残留。controller 9、core 144、desktop output 16/binding 8 passed，feature-off 0；定向 RED、命令及原生证据链接见专项报告。正式 wire、生产持久化、依赖/锁、宿主 identity 不变。超留存/跨截断重复行绝对身份衔接仍待具体方案，候选缺前缀及不完整 alt raw 安全拒绝；独立 §5/6 磁盘 RED 0 vs 1 HITL 与完整产品/WSL/移动端/其他平台/跨引擎验收仍开放。T3.6/G9/Phase 3 保持未勾选；T3.5←T2.1、G3–G6/T0.6 与其他阶段/发布门槛不变。

## 10. 超留存既存产物核验

[超留存专项报告](phase3-retention-boundary.md) 对三组既存运行做了只读对账，未重跑、未构建、未改生产代码：

- **line 组是产品 RED**：重复行 + 宿主 2k 行窗口截断被错误接受（`accepted-truncated`、`safe=false`），旧 `T36-RET-BASE` 消失、旧历史行身份被同形新行替代（before 523 行/anchor 500/BASE 1 → after 2000 行/anchor 1977/BASE 0），严格父驱动 101（`retention history continuity`）。模型级 `hosted_repeated_retention_boundary_requires_row_identity` 在当时源码 FAILED 101；当前有界修复已通过，见 [专项报告 §11](phase3-retention-boundary.md#11-2026-12-06-有界模型安全修复当前-work)。
- **unicode/alt 组是安全拒绝**：`rejected-unchanged`、父 0；unicode 的 200k 字符上限绑定且 capped 无 `BASE`，但缺当前 reflow 字段/文件；alt 的 raw tail `startOffset=54`、`hasPrevious=true`，只能安全拒绝。
- **版本不匹配**：三次运行早于当前 reflow/ack/attempts 源码与驱动；当前二进制已被 build4 覆盖，build5 无成功记录。三组 28/28 仅原 C/D 断言，不含 retention。
- **后继**：本轮已完成 2k 饱和及候选本地饱和的模型安全拒绝，并验证完整窗口；当时仍需当前二进制/驱动原生三组（现有隔离开发测试授权已覆盖，见 §11）、低于上限的历史起点证明，以及真正恢复超留存的绝对行身份/reflow/alt raw 合同。T3.6/G9/Phase 3 保持未勾选；磁盘 RED HITL、T3.5←T2.1、G3–G6/T0.6、Phase 2/4/5 与发布门槛不变。

## 11. 当前原生专项与完整窗口复验

[超留存报告 §12](phase3-retention-boundary.md#12-2026-12-06-当前修复原生专项复验六个全新隔离夹具) 已完成首轮及加强轮原生 line/unicode/alt，最新三组各父/子 0/0、28/28 完整窗口含 normal、hidden-primary 及一次安全 retry，专项全部两代 Err→可见拒绝、原 screen/底部/完整 primary/wrap/anchor 和输入/identity/隔离保持。Unicode 实际 widen/restore 与 wire/ack/attempts 证据已补。历史 line 的具体饱和 RED 转为原生安全拒绝，非恢复成功；首轮 Unicode 完整窗口 LIVE=0、父101（最终新轮绿未解释原因）及实际宿主 U+FFFD 仍需局部后继，低于2k原点合同继续开放。现有隔离程序化入口授权已覆盖，无新增签署需求。§5/6 磁盘 output_tail 0 vs1 及二选一、完整产品/跨设备/WSL/移动端/适用平台/跨引擎、G3–G6/T0.6、T2.1/T3.5、Phase2/4/5 与用户发布确认条件不变；Phase1 Windows-only 不外推，T3.6/G9/Phase3 不勾选。
## 12. LIVE 与 Unicode 定向修复

[§13](phase3-retention-boundary.md#13-2026-12-06-live-与-unicode-定向诊断修复) 接续 §11 两项历史局部缺口：可复现新 pane compact replay 游标覆盖 LIVE 与 hidden cursor keyframe 位置丢失均 RED→GREEN；原生两次严格父/子0、28/28，完整窗口 normal/hidden-primary/有界 retry/无历史额外 PTY 写入保留。原 cmd/type 实际原始 PTY ingress 已含645个合法编码替换，Unicode 行输出夹具修复后完整目标字符序列 exact，FFFD0，实际 reflow 与安全拒绝通过；独立增量 decoder 反例也修复。旧首轮父101、历史精确事件顺序缺失、§11 前期证据仍保留，不将后来通过外推至任意 shell 或平台。无需新增用户签署；低于2k历史起点合同、真实超留存恢复、磁盘 output_tail 0 vs1 二选一、完整产品/跨设备/WSL/移动端/适用平台/跨引擎、G3–G6/T0.6、T2.1/T3.5 与后续阶段/发布门槛不变；Phase1 Windows-only 不外推；T3.6/G9/Phase3 不勾选。

## 13. 无新增输出落盘的重启合同与定向复验

**2026-12-06：修订后的 Windows 本机重启分支通过；T3.6/G9/Phase 3 仍开放。** 用户 v12 已确认 `restart-recovery-contract`（requirements revision 7）：恢复布局结构/身份/split tree，重建 screen 使用创建时设置及必要安全回退；若恢复来源已有非空 `output_tail`，只在选定引擎上安全 replay 一次且不产生 PTY 输入应答。无跨进程输出历史恢复要求，不授权新增生产输出或输入历史落盘。前文各历史二选一描述由本决策取代，不是旧严格 RED 的生产修复。[D5/D6](design.md#d5-作用范围与宿主权威)、[T3.6](tasks.md)、[正式 delta](specs/terminal-vt-backend/spec.md)、[G9](implementation-gaps.md) 同步。

### 隔离实测与历史证据

- 复用权威原生命周期结果 `work_result:partner_run:action_a6177dfa-a146-458c-a445-a6564c92a1f2:COMPLETED`、只读存储调查 `work_result:partner_run:action_3fa16ad7-18ef-48b9-a336-f6617b36487e:COMPLETED` 及最新 LIVE/Unicode `work_result:partner_run:action_63b9f33e-0ec8-4b48-a952-47e5ce191423:COMPLETED`，不重跑相关矩阵。旧 [严格 RED](../../../../target/t36-native-strict.log) 实测 exit 101、marker 0（预期 1），文件 SHA256 `AE8F5F2D118AC7930DEF01CF6F40FB175EC755303B3252466A5B2639802E1037` 前后相同；保留 §5 全部旧结果和失败语义。
- 本次只改 [Windows cfg(test) 原生夹具](../../../../apps/desktop/src/app/vt_lifecycle_native.rs) 与规范/报告；去除旧 `CODUX_T36_REQUIRE_DISK_REPLAY` 活动门槛，明确断言 dormant、两 pane tail/bytes 为零、恢复 screen 创建偏好和实际回退、旧 marker 为零、保存设置不变。另用正式 pending constructor 构造独立非空内存 tail（marker + CPR + 颜色查询），未 attach，不写入或注入磁盘恢复数据。既有 split/A→B→A/identity/布局/关闭断言保留。测试变更仅刻画已确认合同，无生产功能修复、无伪造 RED→GREEN。
- 使用既有 Windows x86_64 MSVC 工具链 PATH 前置 `C:\Users\Bry\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin`；本次构建 TEMP/TMP 为工作区内独立 `target/t36-restart-build-b762ef39-3159-40d7-8ef9-b526f2f0a353`（成功编译）。父进程 unset CHILD/ROOT/旧严格变量，实际随机 fixture `target/t36-native-448c1033-3250-47b3-be91-43d65f5b30b7`。子进程沿用 env_clear、独立 HOME/APPDATA/support/temp/项目/DB、update/remote/WSL 禁用及 cmd AutoRun 预检。未启动主产品、WSL/SSH/远端服务或访问真实用户配置；未做网络抓包，不将入口隔离等同 OS 级网络证明。仅受控关闭自有 fixture PTY。

| 实际命令（仓库根，offline/locked） | 退出码 / 数量 | 证据 |
|---|---|---|
| `cargo test --locked --offline -p codux --bin codux terminal_vt_lifecycle_native -- --nocapture` | 0；1 passed / 0 failed / 337 filtered；create、restore 均 0，两个独立 PID | [父日志](../../../../target/t36-restart-contract-native.log)、[create](../../../../target/t36-native-448c1033-3250-47b3-be91-43d65f5b30b7/create.log)、[restore](../../../../target/t36-native-448c1033-3250-47b3-be91-43d65f5b30b7/restore.log) |
| `cargo test --locked --offline -p codux-terminal-core --lib replay` | 0；4 passed / 0 failed / 141 filtered | [core replay](../../../../target/t36-restart-contract-core-replay.log) |
| `cargo test --locked --offline -p codux-terminal-core --lib unavailable_ghostty_falls_back_before_processing_without_rewriting_preference` | 0；1 passed / 0 failed / 144 filtered | [core fallback](../../../../target/t36-restart-contract-core-fallback.log) |
| `cargo test --locked --offline -p codux --bin codux first_real_output_replaces_restored_bootstrap -- --nocapture` | 0；1 passed / 0 failed / 337 filtered | [bootstrap](../../../../target/t36-restart-contract-bootstrap.log) |
| `cargo test --locked --offline -p codux --bin codux hosted_history_is_replayed_without_queries_and_preserves_normal_and_alt_grid -- --nocapture` | 0；1 passed / 0 failed / 337 filtered | [model replay](../../../../target/t36-restart-contract-model-replay.log) |

**实际读回：** create PID 101688 有真实 Win32 HWND、真实 cmd PTY、旧 marker 恰一次；正式 split 形成 2 叶水平 tree；A→B→A 后旧 pane/screen/instance/created_at/进程 nonce 均保留。restore PID 79084 读取同一隔离生产布局存储，完整序列化 layout 与前次相等、两个终端 ID 完全一致、初始 dormant，output tails `[0, 0]`、bytes 均 0，manager 初始为空；显式挂载后真实 `created_at` 从 `2026-12-05T23:38:47.383982100+00:00` 变为 `2026-12-05T23:38:52.860696800+00:00`，这是合理的新 PTY。新 screen 配置 Ghostty、实际 Alacritty/`backend-unavailable`，旧 marker=0；真实 manager 同样回退，`settings.json` 与 reload_settings 读回均为 `ghostty`。两次子进程均写 completion 并确认无运行 PTY。

**独立 tail 验证：** 新 pending screen 用当前 Ghostty 偏好，内存 `T36-MEMORY-REPLAY` 恰一次、实际 Alacritty/`backend-unavailable`、manager 会话数仍为 1。构造顺序见 model.rs：先 `new_with_backend` 再 `process_replay`；core fallback 测试在处理字节前断言 actual/reason/空 screen，历史 CPR/BEL 无 reply/event、之后 live CPR/BEL 可正常应答/通知，偏好序列化保留。core replay 的 stale CPR 与颜色查询、model 历史 normal/alt 多类查询无写入及后继 live 写入通过；bootstrap 的首次权威实时输出取代恢复画面通过。内存注入并非跨进程磁盘来源，不能称为真实磁盘 replay。现有进程内项目恢复链及最新真实 hosted 安全查询证据按原报告复用。

**未新增持久化证据：** 本轮代码仅 cfg(test) fixture，无生产存储、schema、退出 flush、设置、协议、依赖或 Cargo.lock 变更；§6 静态结论仍适用（布局/身份持久化，boot runtime summary 空；含 input_history 的 DTO 不可整体落盘）。本次实际两个进程读取生产布局、恢复 tail/bytes 全空，隔离 `state.json` 无 outputTail/inputHistory 或旧 marker，settings 仍 ghostty；夹具的 `layout.json`、`replay-count`、create/restore.log 是测试证据文件而非恢复来源。不能据此断言所有其他产品存储或诊断日志都无敏感内容。

### 剩余缺口（非本次分支阻塞）

| 要求 | 证据 / 影响 | 补救与确需用户提供的条件 |
|---|---|---|
| 低于留存上限的历史起点证明，D5/D8 | [超留存 §11–13](phase3-retention-boundary.md)：低于 2k 的配置/字符预算仍不可区分，已证明的饱和窗口拒绝不是一般完整证明 | 明确与 session/布局代次绑定的原子历史起点证明，未知时安全拒绝；仅涉及新合同/字段时确认具体变更。无需新本机测试授权 |
| 超留存行身份/reflow/缺失数据/alt raw | 实际 line、Unicode、alt 饱和样本安全拒绝，不是真恢复；最新 LIVE/Unicode 定向修复通过但旧首轮精确触发未记录 | 明确绝对行身份、reflow 映射和缺失数据来源；若合同无法保证则明确可见拒绝范围，不能静默覆盖。另有合同范围变化才需用户决策 |
| 完整产品/跨设备/WSL/移动端/其他平台及跨引擎 | 此次仅 Windows GPUI fixture，Alacritty 唯一实际引擎；本机 loopback、旧 hosted 完整保留窗口既有通过 | 完整入口隔离预检；需相应隔离宿主/网络、WSL distro 启动授权、移动设备/模拟器与适用平台环境；跨引擎待真实 Ghostty。Phase 1 Windows-only 不外推 |
| G3–G6/T0.6、T2.1/T3.5、Phase 2/4/5 与发布 | Debian 10、Windows 生产路线、macOS 两架构等缺口不变；未验证 native init-failed、跨引擎性能/功能 | 依原台账平台/构建与路线条件补齐，T2.1 后方可放行 T3.5；按原 Spec 执行功能性能矩阵与发布确认。未获发布授权 |

T3.6 仍未勾选，G9 与 Phase 3 不关闭；不再索取已经解决的磁盘二选一，不增用户签署门槛。其余阶段、平台、wire、系统 PTY/session identity 与发布条件不变。

最终回读：本节 14 个本地文件链接及四份交叉引用存在，两个要求的报告均在工作区根目录下，严格 RED 当次哈希未变、T3.6 仍未勾选（[回读日志](../../../../target/t36-restart-contract-doc-readback.log)，exit 0）；原生夹具 `rustfmt --edition 2024 --check` 最终 exit 0（[日志](../../../../target/t36-restart-contract-rustfmt-final.log)）。首次格式检查仅发现新增长诊断行换行问题，已整理。未暂存、提交、推送或发布。

## 14. 2026-12-06 完整 Windows 主入口隔离有界实测

**有限子范围 PASS，产品验收仍开放。** 接续只读核查 `work_result:partner_run:action_708c6fd9-1a77-4847-b0f8-8f10d64cefaf:COMPLETED`。本次不使用 `vt_lifecycle_native` settings-window seam，而是无参数执行当前 Windows debug 产品 `target/debug/codux.exe`。不选择项目、不打开终端、不开 daemon/helper/WSL/远端设备；没有生产代码、feature、lock、wire/identity、留存策略或输出/输入历史持久化变更。不重跑此前矩阵。

### 14.1 构建与启动前语义门控

- 执行 `cargo build --locked --offline -p codux --bin codux --message-format=json`（现存 MSVC 工具链，`CARGO_NET_OFFLINE=true`、`CARGO_INCREMENTAL=0`，无下载），真实 exit **0**，58.01s；[命令](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/build-command.txt)、[退出](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/build-exit.txt)、[Cargo stderr](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/build.stderr.log)、[artifact JSONL](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/build.jsonl)。HEAD `fe7606f8fdab7b5a305e01438d516b763337339b`（当前未提交工作树构建，不是单纯 HEAD 内容）；exe 183746560 bytes，SHA-256 `ADDCEF16F8CD3D1FF54A1BAC76AE156F2E25044CC09CFCD049CFD7898664BEBF`，Cargo artifact 的 `codux` 和 `codux_terminal_core` features 均为空；[身份](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/binary-identity.txt)。驱动启动前再次核验该 hash。
- 独立 [Rust 语义检查器](../../../../tools/t36-full-entry-settings.rs) 用 `rustc` 链接上述 Cargo artifact 精确的 `libcodux_runtime-7eaebab85c052b7e.rlib`，无生产 seam、未调用 `RuntimeState::load`，调用实际 `AppSettingsStore`/`SettingsService::summary`/不加载 manifest 的 `UpdateService::settings_summary`，并断言文件读取未改写原始字节、实际 APPDATA 与 TEMP 解析在执行根内。[编译命令](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/parser-build-command.txt)、[编译日志](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/parser-build.log)、[exit 0](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/parser-build-exit.txt)。
- **schema 勘误（实际 RED→GREEN 的门控夹具，不是生产缺陷修复）**：原建议顶层 `memory` 被实际解析忽略，两个自动项均 true；负例只运行 parser，exit 101 并出现 `memory injection gate`（[负例](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/parser-negative.log)）。实际键为 `ai.memory.automaticInjectionEnabled`、`ai.memory.automaticExtractionEnabled`，两项明确 false 后，[正例](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/parser-positive.log) exit 0，typed/summary 均验证 `terminalVtBackend=alacritty`，update/remote/WSL/pet/两项 memory 自动开关 false，provider/device 数量 0，remote host/token 空、sleep off；独立 update service 也 false。仅当这些断言通过且 HOME/CWD 为空、support 仅含 settings 时才执行产品。
- [运行驱动](../../../../tools/t36-full-entry-observe.py) 使用全新 `target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46`，替换环境而非继承（等效 env_clear），HOME/USERPROFILE、APPDATA/LOCALAPPDATA、TMP/TEMP、ProgramData/ALLUSERSPROFILE/PUBLIC、Git 全局配置全部重定向，白名单系统路径，仅使用 root/cwd（空目录）。[环境](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/environment.json)、[启动前设置](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/settings-before.json)、[实际驱动命令](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/driver-command.txt)。Job Object 先创建并读回 `KILL_ON_JOB_CLOSE=8192`、无 breakaway，`CREATE_SUSPENDED | DETACHED_PROCESS` 创建，成功 Assign 后才 Resume；失败 finally 只清理本 Job，自有进程未自然退出则判失败。代理指向 loopback:9 只是兜底，不是网络隔离证明。

### 14.2 最终实际断言与证据边界

原始 [驱动 JSONL（PID/窗口、Job、socket、时间、退出）](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/observe.jsonl)、[驱动 stderr](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/observe.stderr.log)、[launch stdout/stderr](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/launch.log)（两者均空）、[runtime 主日志](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/appdata/Codux%20Dev/runtime-rust.log)、[live runtime 日志](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/tmp/codux-dev/live-rust.log)、[驱动 exit 0](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/driver-exit.txt)。下表时间使用 Windows 本地 UTC+8（JSONL 为 UTC）。

| 验收点 | 判定 | 真实观察 |
|---|---|---|
| 离线 locked 构建 | PASS | Cargo 0，当前 debug exe 身份/hash 一致，无 Ghostty feature |
| 启动前门控语义 | PASS | 错误层级 parser 101；正确层级 parser 0；无项目/profile 资产预置；路径和字节不变断言通过 |
| 真实主窗口 | PASS | 无参数 PID **94400**，09:04:20 `EnumWindows`/`GetWindowThreadProcessId` 匹配 HWND **165746266**、visible=true、标题 `Codux Dev`（先验 PID 后读标题）；09:05:26 关闭前再次匹配 |
| startup/runtime-ready | PASS | 09:04:18 `startup codux 2.1.5 launched os=windows`；09:04:20 `app_runtime_ready start projects=0 selected=none`、finish elapsed_ms=10，projects=0 selected=none |
| 后台初始化 | PASS | 09:04:20.590 start、09:04:20.873 finish elapsed_ms=282；live log 实际 prepare、清理 stale 0/0、两个 watcher 指向隔离 TEMP；仅限该初始化链到达与返回，不是 AI/provider 功能验收 |
| 持续运行 | PASS | startup-ready 后单调时钟保持 **65.1680826s**，71 次自有 Job 样本均 total=1 active=1，未提前退出，关闭前窗口仍在 |
| 定时活动（runtime refresh） | PASS（所见两次） | 09:04:21.652 有 activity tick；09:04:53.509、09:05:25.385 两条 `scheduled_refresh=true`，对应 `ssh_remote_actions.rs` 取走 `pending_runtime_refresh`，由 `spawn_runtime_scheduled_refresh` 完成后赋值；不是单凭存活时长判断。这证明两次 refresh 结果实际被消费，不保证精确周期或所有 tick |
| 60s power sync / 每个 200ms、1s tick | 未验证 | 源码有循环，本次无独立 power tick 或每次循环的可观测事件；不增生产日志/seam 或新增人为门槛 |
| WM_CLOSE 正常退出 | PASS | 09:05:26 重新核对 PID/HWND 后 `PostMessageW(WM_CLOSE)` 成功，15s 限内同秒真实 Wait/exit **0**，不是测试 quit 或强杀 |
| 自有进程清理 | PASS | 产品退出后的 Job `cleanup-before`/`cleanup-after` 均 total=1 active=0（关闭 Job 句柄前）；三个 parser Job 亦各 total=1 active=0；无 forced-cleanup；驱动真实 exit 0 |
| 退出后配置及空 profile | PASS（所测范围） | [退出后设置](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/settings-after.json) 字节有变化（序列化格式），[parser 再读](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/parser-after.log) exit 0，全部门控仍关闭；remote-controllers.json 不存在，state.json/triggers.json 均 `{}`，实际生成的空 DB/profile/runtime 资产均见[文件清单](../../../../target/t36-full-entry-30d4260e-4796-4cb0-b22e-43bd90218c46/file-inventory.json) |
| 外联/外部写入绝对否定 | 未验证 | 71 次 PID 样本 socket rows=0，Job 无后代；不是全量抓包、系统范围文件审计或无任何网络调用证明。OS GUI/字体/IME 缓存不计作应用无写入；隔离 HOME 内实际出现空 `AppData/Local` 目录 |

### 14.3 保留失败与恢复经过

1. 构建根 `t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3` 初次驱动在 hash 身份读取前置断言处 `KeyError: sha256`，exit 1，[原日志](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/attempt-1-observe.stderr.log)。身份文件格式错误（单行），未创建 appdata、未启动 parser 或产品；修正记录格式后仅 parser 负例运行，实际门控 RED 101，但 Job total=2/active=0，父断言 exit 1（额外瞬时进程未识别，不能认定它是某一特定进程）。[原 Job 证据](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/observe.jsonl)、[错误](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/observe.stderr.log)。产品尚未启动。仅将驱动改为 DETACHED_PROCESS，并另建隔离根。
2. `t36-full-entry-23dcf288-ad5e-4c90-88ff-3f95ada0fd67` 两个 parser Job 都 total=1 active=0，负例 101/正例 0；无参数产品 PID 2236 suspend→assign→resume 后首个 EnumWindows 返回 0、LastError 0 被驱动误判，父 exit 1；立即强制清理，Job total=1 active=0、PID 已不存在；无 runtime log，不能作为成功启动或自然退出证据。[实际失败运行](../../../../target/t36-full-entry-23dcf288-ad5e-4c90-88ff-3f95ada0fd67/observe.jsonl)、[错误](../../../../target/t36-full-entry-23dcf288-ad5e-4c90-88ff-3f95ada0fd67/observe.stderr.log)。独立只读 EnumWindows 复核亦 0/0 callbacks/0 error；仅在 LastError=0 时将空枚举当作尚未找到窗口继续有界等待，真实错误仍失败；新隔离根才完成 §14.2。前两轮失败不作为产品 GREEN，不重放未知历史效果。

### 14.4 范围与后继条件

本次仅释放当前 Windows 空 profile 完整入口的启动/后台初始化/有界活动/正常关闭/本 Job 清理子范围。不验证真实项目、账户、PTY/终端创建、完整 D5 生命周期矩阵、既存数据迁移、跨设备/WSL/移动端/其他平台/跨引擎或 Ghostty 产品能力。本机两次 scheduled refresh 有证据，power 与其他未观测定时任务仍按实际证据边界记录，无人为新增签署/测试门槛。后继仍需按 [G9](implementation-gaps.md#g9--phase-3设置持久化与创建路径接线backend-setting-需求落地点) 的正式原子历史 proof/旧 peer 兼容、500/2000/200k 留存及绝对行身份/reflow/alt raw 合同的实际条件，以及适用环境验证推进；不可把本次空入口通过外推为正式恢复/跨设备产品验收。既有重启合同和历史 marker 0/预期 1 RED 保留，不新增输出或输入历史落盘。**T3.6 未勾选，G9/Phase 3 保持开放；Alacritty 默认，Ghostty 实验关闭，T3.5←T2.1、G3–G6/T0.6、Phase 2/4/5 和原平台/用户发布确认门槛不变。** 当前有限 AFK 层无新增用户条件，无提交、推送或发布。

### 14.5 选中合成项目普通本地 PTY：安全预检实际阻塞

**2026-12-06 本次 Work 的有限子范围未通过，停止于实测安全预检；没有启动产品，非 PTY 产品 RED。** 当前唯一安全目标仍为选中全新空项目后的普通本地 PTY（非 trigger）。前序 §14.1–14.4 空入口 PASS 与历史严格失败保持原样，不重跑。

**新发现及实际反例：** 工作区 [Git 只读身份](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/worktree-identity.txt) 确认 I:/AI/codux 为工作树，真实 .git 位于同目录，故指定的 target 新根下空非 Git 项目有真实 Git 祖先。`apps/desktop/runtime/src/runtime_state/state.rs:2–17` 在启动加载选中项目时调用 `load_git_workspace`；`loaders.rs:50–56` → `crates/codux-git/src/service/repository.rs:17–25` → `repository.rs:1–6` → `repo_open.rs:9–12` 调用 `git2::Repository::discover`。git2 0.21.0 的 repo.rs:250–265 直接传 native across_fs=1、ceiling=null，随后 Repository::open。libgit2-sys 0.18.4+1.9.3 的 repository.c:920–966、1242–1259 只在 OPEN_FROM_ENV 时取 GIT_CEILING_DIRECTORIES；此 discover 未设置该 flag。另有 `codux-git/src/watch.rs:212–252` 解析实际仓库根及其 git dirs，可能监控真实父工作树。以上为源码风险，不执行真实项目扫描以验证泄漏。

为避免触碰真实仓库数据，使用全新 target 根内的最小**合成父 .git**（仅 HEAD、config、空 objects/refs），其下 synthetic-parent/target/project-a 为空目录；门控相关环境使用完整替换、空 profile、Git 配置空文件、System32 PATH、死代理及 CODUX_AI_RUNTIME_DETECT=0，额外设置 GIT_CEILING_DIRECTORIES 到合成父仓库的 target。探针不调用 Repository::open，不访问父真实 Git 工作树内容，不加载产品/PTY。使用已有产品离线构建同一 artifact 的 liblibgit2_sys-f5c208d41d128f37.rlib，直接调用同款 native discovery；显式 ceiling 对照仅用于因果检验，不是生产修复。[源码](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/git-discovery-preflight.rs)、[编译命令](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/compile-command.json)、[exit 0](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/compile-exit.txt)、[环境](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/environment.json)、[驱动源码](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/run-preflight.py)、[命令](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/probe-command.txt)。

| 验收点 | 实际判定 / 退出码 | 原始证据 |
|---|---|---|
| 已有离线 feature-off 构建身份 | 前序 cargo build --locked --offline -p codux --bin codux --message-format=json exit 0；本次读取当前 exe hash 仍 ADDCEF16F8CD3D1FF54A1BAC76AE156F2E25044CC09CFCD049CFD7898664BEBF；未重建、未声称重新完成 source/artifact 验收 | [原构建](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/build.jsonl)、[本次 hash](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/product-binary-sha256.txt) |
| 显式 ceiling 对照 | PASS：PID 111788，native_rc=-3 (not found)，exit 0 | [原始输出](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/explicit-ceiling.log) |
| 产品同款 null ceiling 预检 | **RED：PID 107344，native_rc=0，found=synthetic-parent/.git/，预期 -3，隔离断言 exit 101**；环境 ceiling 未生效 | [原始输出](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/product-discover.log) |
| 控制程序与清理 | 驱动 exit 0 表示严格采集到对照 0/预期 RED 101，不能当产品通过。两次均 CREATE_SUSPENDED→自有 Job flags=8192→Resume，total=1 active=0（关外层 Job 前），无 forced-cleanup | [Job JSONL](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/probe.jsonl)、[驱动 exit](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/probe-driver-exit.txt) |
| 初次预检失败 | 首根 05a31af2-1aae-4644-a187-ad736093d649：编译 0，两个子 PID 41504/17920 皆 exit 101（仅 Windows 路径分隔符字符串断言，尚未 native discovery），当时驱动只采集状态 exit 0；保留失败，在全新根修正 PathBuf 比较、加强对照与 RED 判据，无产品尝试 | [首次 Job](../../../../target/t36-project-pty-05a31af2-1aae-4644-a187-ad736093d649/probe.jsonl)、[首次错误](../../../../target/t36-project-pty-05a31af2-1aae-4644-a187-ad736093d649/product-discover.log) |
| 已知自有 PID 清理回读 | 四个探针 PID 仅逐个 OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION) 均返回 NULL/87，回读 exit 0（首次 PowerShell -c 引号错误 exit 1 原样保留，无查询） | [回读](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/known-pid-readback.log)、[exit](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/known-pid-readback-exit.txt)、[首次命令错误](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/known-pid-readback-command-error.log) |
| 设置语义、wrapper、项目激活、普通 PTY | **未执行**：预检 RED 后未编译 wrapper/设置检查器，未写入产品 settings/state，未调用真实 main、未见 runtime-ready projects=1；无 PID/HWND 消息、attach、capture marker、产品→wrapper→PowerShell/conhost 身份链。源码确认 unknown shell 无 PowerShell hook 参数，仍待通过安全前置后的实际核对 | 不得借用空入口 parser 通过或 PTY fixture 作证 |
| WM_CLOSE 与产品清理、退出后门控 | **未执行**：无产品退出码、无产品 Job、无门控回读；只记录了预检 PID 清理。无全局键鼠、trigger、真实启动脚本、WSL/remote 或生产历史落盘；未主动打开真实账户配置 | 无产品运行证据 |

**安全处理与后继条件：** 不把 Git CLI 的 GIT_CONFIG_NOSYSTEM/GLOBAL/CEILING_DIRECTORIES 当作所有 libgit2 路径的隔离证明。从源码 repository.c:1130、1360–1436，普通 repository open 的 config_path_system/global 仅在 use_env 为 true 时采用上述变量；Windows sysdir.c:224–254、277–280 的系统路径还可来自 PATH 或注册表。因此在空项目内改建合成仓库虽能改变祖先发现，无法单独证明 Git 配置不越界，且改变已确认的空非 Git 夹具；未尝试、不读取实际系统/账户 Git 配置。不会使用触发器（未门控的全机进程命令行枚举）、未加 -NoProfile 的默认 PowerShell、cmd AutoRun、全局键鼠、迁移/遮蔽真实 .git、生产 seam 或实际工作树扫描绕行。探针重定向环境及 Job 非 OS 级网络/注册表隔离。本次无 capture；将来 target 内的 capture 也仅为测试原始输出，不是生产恢复历史或 VT 渲染证明。

**补救及该子范围释放条件：** 先提供无真实 Git 祖先、Git 系统/账户配置也可证隔离的专用可执行工作区/沙箱，或在原 Spec 范围内另行明确最小 Git 边界生产方案并通过启动/刷新/watcher 的定向安全证明；仍需遵守工作区写权限。然后按本 Work 原计划在全新根创建空项目、隔离 profile、正确 ai.memory/update/remote/WSL/pet/provider 等实际设置语义、精确存在且 hash 验证的未知名 NoProfile 包装器和无 trigger；确认产品 selected、attach/marker/PID 真实链后才能 WM_CLOSE，产品自然 exit 0、外层 Job 关闭前 active=0、已知子进程消失、无驱动强杀、退出前后门控保持。仅当前具体隔离阻塞需要环境或 Git 边界决定，其他授权内工作不因此暂停。不增加用户签署门槛。G9 当前条目同步；T3.6/G9/Phase 3 仍开放，历史 marker 0/预期 1 RED 未覆盖，不新增生产输出/输入历史落盘。Alacritty 默认、系统 PTY 保留、Ghostty feature-off；正式 history proof/旧 peer、500/2000/200k 策略、G3–G6/T0.6、T2.1/T3.5、跨设备/WSL/移动端/其他平台/跨引擎与发布确认仍独立开放。未提交、推送、发布。

**文档回读**：[范围/链接/历史 RED 核验](../../../../target/t36-project-pty-163ac2fd-9088-4d8a-ab33-bdb0438a87ef/doc-readback.log)，exit 0；G9 仅当前首条修改，§14 原字节前缀完整，新证据链接存在，T3.6 仍未勾选。


### 14.6 malformed Git 哨兵原生对照与初始化边界

**本轮实际结论：** malformed 普通 .git 确实阻断同产品版本的祖先发现，并在有效 repository/config 打开之前报错；实际 GitService workspace 和 GitWatchManager 公共接口也通过定向原生预检。独立的 libgit2 全局初始化会在发现前探查真实 Windows Git 安装路径，环境替换不能证明该路径隔离。按全部安全门槛成立才运行产品的约束，本轮未启动真实入口，不视为普通 PTY 生命周期失败或通过。

#### 材料、对照和实际退出

沿用 §14.5 的四个已知探针 PID 41504/17920/111788/107344：读取既有 Job JSONL 与 NULL/87 清理日志，均在关 Job 之前 active0；不再对这些历史 PID 执行任何终止，不重放旧失败/UNKNOWN。未改真实 .git、生产源码、绑定、正式协议及历史留存。前序产品 offline locked feature-off 构建已 exit0；今回仅核对相同二进制 SHA-256 ADDCEF16F8CD3D1FF54A1BAC76AE156F2E25044CC09CFCD049CFD7898664BEBF 和 fingerprint 链 codux-10c317b0c659bbd5 → codux-runtime-7eaebab85c052b7e → codux-git-05e92b1b16464939 → git2-ce62d74e55e61ffb → libgit2-sys-f5c208d41d128f37（git2 0.21.0、libgit2-sys 0.18.4+1.9.3）；[链接/哈希回读](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/linkage.log)，非重新产品构建。仅 rustc 离线直接链接已有 rlib；先有 argv 索引断言失败 [日志](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/linkage-argv-error.log) exit1，随后链接缺 windows.0.52.0.lib [日志](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/compile-link-error.log) exit1，补齐已安装 windows import libs 后 [最终编译命令](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/compile-command.json)、[日志](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/compile.log)、[exit0](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/compile-exit.txt)。没有下载/安装或改源依赖。

在全新 t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb 根构造 synthetic-parent/.git（仅合成 HEAD/config/空 objects/refs；没有 git init 或有效 repo open），同一父布局下 sibling project-a 无 .git、project-b 固定普通只读 .git，精确字节为 T36 synthetic non-repository stop sentinel 加 LF。[预检源码](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/git-sentinel-preflight.rs)、[驱动](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/run-preflight.py)；执行命令 python -B target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/run-preflight.py，子命令为 git-sentinel-preflight.exe <全新根绝对路径> <mode>。完整替换探针环境，含 home/appdata/localappdata/tmp/programdata/public/cwd/XDG/HOMEDRIVE/HOMEPATH、最小 System32 PATH、Git 空配置防御、死代理及 CODUX_AI_RUNTIME_DETECT=0；未设置 ceiling 或测试专用 git opts/registry mock；[实际环境](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/environment.json)。仅原生 discover A 和 B 使用 across_fs=1/null ceiling；A 不调用 Rust discover/open，避免打开有效父仓库；Rust B 在 native B 成功后按严格断言执行。

| mode | 实际输出/判定 | 子进程 exit 与原始日志 |
|---|---|---|
| native-a | libgit2=1.9.3，native_rc=0，发现合成 synthetic-parent/.git/；**对照不隔离**，退出0表示符合负对照预期 | [0](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/native-a-exit.txt) / [log](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/native-a.log) |
| native-b | native_rc=-1、found=""、project-b/.git malformed，祖先发现停止 | [0](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/native-b-exit.txt) / [log](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/native-b.log) |
| rust-discover | Error code -1 klass 6 malformed | [0](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/rust-discover-exit.txt) / [log](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/rust-discover.log) |
| rust-open | 直接 Repository::open(project-b) 同样 code -1 klass 6 malformed | [0](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/rust-open-exit.txt) / [log](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/rust-open.log) |
| workspace | GitService::workspace_snapshot：uninitialized、is_repository=false、remotes=[]、status/review error 同 malformed | [0](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/workspace-exit.txt) / [log](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/workspace.log) |
| watch | GitWatchManager::watch 注册 project_path=repository_path=project-b、is_repository=false，随后 unwatch Ok | [0](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/watch-exit.txt) / [log](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/watch.log) |

原生探针 pid 119700/102960/108676/41572/99172/110516 均 CREATE_SUSPENDED→独立 no-breakaway KILL_ON_JOB_CLOSE Job（8192）→Resume；每个 total1、active0（关 Job 前）、terminated0、自然 exit0，未调用强杀。[Job JSONL](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/probe.jsonl)、[驱动退出](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/probe-driver-exit.txt)、[仅已知 PID 回读](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/pid-readback.json)（六个 OpenProcess NULL/87）。哨兵路径前后 resolve 一致，43 bytes、Windows attributes=33（readonly+archive）、非 link/reparse，根内各祖先无 reparse；SHA-256 69965cef7c00446cf183e6d1617998760734230978b9ced217d000bfac783bd6；每个子进程前及整体退出后回读，[前](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/sentinel-before.json) / [后](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/sentinel-after.json) 字节完全一致。哨兵保留不删除。

#### 实际消费者和独立未满足的隔离边界

- 同版本 git2 repo.rs:250–265 先 crate::init，再 raw discover(1,null)，仅成功才 Repository::open。libgit2 repository.c:519–551 的 read_gitfile 非 gitdir 前缀返回 -1；813–815 goto out，不再 ascend；1242–1259 raw discover 只在 find_repo 成功时填 buffer；1107–1149 open_ext 在 find_repo error 时先 cleanup，repository_alloc/obtain_config_and_set_oid_type 在其后。原生 A/B 与 Rust B 结果支持该分支。没有主动打开有效父 repo 或 Config::open_default。
- RuntimeState::load/load_from_support_dir 与选中项目加载（state.rs:2–17、122）→ loaders.rs:50–76（fresh support 缓存 miss）→ GitService::workspace_snapshot/open_git_repository/repo_open.rs:9–12；同错误返回 git_workspace_error_snapshot（repository.rs:130–143），无父仓库 fallback。
- service_git_watch.rs:52–91 的本地重载/刷新同 workspace；project_activity/lifecycle.rs:39–64 首次激活、refresh.rs:137–175 定时 Worktree/Refresh job、git_jobs.rs:92–111 先 snapshot，仅 is_repository && remotes 非空才 fetch 系统 Git，B 实际两者皆 false/空。worktree/scan.rs:47–68、service_snapshot.rs:4–30 和 git_ops/discovery.rs:29–40 的 root fallback 保持 normalize(project_path)，再次 discover 在同一哨兵处报错，不扫描祖先；无 remote/hosted 项目。GitService::trust_project_directory 的 Config::open_default 是另一个明确操作，不是 malformed 的自动处理；clone_ui.rs owner mismatch 判据不匹配本错误。
- codux-git/src/watch.rs:212–252 resolve_watch_target 的 repository_root 错误走 project_path.clone，is_repository=false；只构造该项目和其存在的 .git watch_paths，不调用 repository_git_dirs、无祖先路径。实际 public watch 注册/撤销成功证明此合成分支，不代表任意 watcher 事件。service_activity.rs:91–127 先以同 workspace 注册文件 watcher，再 Git watcher；files/watch.rs:26–80 与 files/path.rs:7–19 canonical_root 仅 canonicalize 指定目录并递归 watch 该 root，无 Git root 回退；此处为源码核查，未单独执行文件 watcher 定向探针或真实产品定时任务。
- **剩余独立门槛**：实际链接源码 git2-0.21.0/src/lib.rs:766–773 → libgit2-sys-0.18.4+1.9.3/lib.rs:4708–4715 → libgit2/src/libgit2/libgit2.c:34–46 在首次 crate::init 中调用 git_sysdir_global_init；sysdir.c:436–459 遍历 system/global/xdg/programdata/template/home guess。Windows system/template guess（277–280、422–425）→ git_win32__find_system_dirs（224–256），无条件尝试 find_sysdir_in_registry；117–130 查 HKCU/HKLM Git_is1/Wow6432Node InstallLocation，75–114 RegOpenKeyExW/RegQueryValueExW 后 _waccess，append_subdir 还检查 etc/template 目录存在。该调用发生在 malformed 判断之前，非错误后 repo/config fallback；替换 HOME/PATH/GIT_CONFIG_NOSYSTEM/GLOBAL 不阻止注册表路径探查。没有额外读取实际注册表值、实际 Git 配置或凭据，没有 syscall 追踪，不能声称实际发现了哪个安装路径、打开配置或执行系统 Git；但当前执行环境没有能证明这些系统路径查找被限制到合成数据的隔离证据。此次真实同版本探针本身具有上述初始化路径，不能把其结果写成 OS 级完全隔离。按本轮明确系统 Git 路径安全条件，结论为**发现屏障成立，完整安全门槛未满足**，不是关闭判据取绿灯。

#### 条件执行与释放范围

产品真实无参数 main、项目 state/settings 写入和实际 Rust 语义 parser、未知名 NoProfile wrapper 编译/hash、PID/HWND 主窗、runtime-ready projects1、普通 pane attach/capture marker/$PID/身份链、WM_CLOSE、产品自然退出与产品 Job active0/退出后设置回读均**未执行**；没有产品 PID、产品退出码或 capture，不借 projects0/旧 fixture 冒称通过。没有全局键鼠、trigger、WSL、remote、生产输出/输入落盘。最小外部释放条件：能证实合成视图下 Windows Git 安装路径注册表及对应安装目录路径查找不接触真实账户/系统 Git 路径的可执行隔离环境（例如专用隔离 VM/沙箱）；保留 malformed 固定资产在新根即可，不需要创建有效子仓库、移动 BOUND 工作树或改生产代码。若仅允许初始化安装路径元数据探查而不允许有效 repository/config/credential 打开，须明确原安全边界是否覆盖此元数据查询，不能由本次探针自行放宽。后续仍须实际成功的前后 settings/哨兵回读、普通 attach/marker/PID 与自然关闭证据，capture 不证明 VT 渲染。仅本子范围受阻，非阻断授权分支继续，不新增签署门槛。保留 §14.5 及旧 marker0/预期1 RED；T3.6/G9/Phase 3 仍开放，Alacritty 默认、Ghostty feature-off、系统 PTY 保留。历史 proof/旧 peer/留存合同、500/2000/200k、G3–G6/T0.6、T2.1/T3.5、跨设备/WSL/移动端/其他平台/跨引擎、后续阶段及发布确认独立保留。未提交、推送、发布。


### 14.7 Windows Git 安装元数据与本地路径边界

**本层仅观察，固定安装元数据路径安全条件成立；后继有限普通 PTY 层可继续，产品未启动。** 关联 implement-spec、continue-nonblocking、T3.6/G9。完整读取前序 action_0627e28d-44e9-4dfc-8e36-4280aab4f3fc 结果及原 [环境](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/environment.json)、[linkage](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/linkage.log)、[Job](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/probe.jsonl)、[PID 回读](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/pid-readback.json)。原六项退出均 0、Job active0（关 Job 前）、terminated0、NULL/87，末记录 product_started=false；前后哨兵元数据（43 bytes、attrs33、SHA-256 69965cef7c00446cf183e6d1617998760734230978b9ced217d000bfac783bd6）一致。仅回读历史日志，无待重试产品 PID，不重放/终止历史 PID。

**源码核定（预测，不是产品 syscall 观测）。** 实际链接 fingerprint 见 §14.6（git2 0.21.0/libgit2 1.9.3，原 x86_64 MSVC 链）；读取 `C:/Users/Bry/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/libgit2-sys-0.18.4+1.9.3/libgit2/src/libgit2/sysdir.c`。lookup_registry_key 以 KEY_READ 默认进程视图打开，RegQueryValueExW 只接受 REG_SZ 且长度合法，去掉一个尾部反斜杠并 _waccess(F_OK)，**不会展开 REG_EXPAND_SZ**；find_sysdir_in_registry 按下表短路顺序选第一项成功者。明确 Wow6432Node 是显式 key 字符串，不是 KEY_WOW64_32KEY；原生 x64 无 WOW64 flag。find_system_dirs 先查 PATH 再独立查 registry，两者均存在且字串相同才去重，PATH 根优先加入。path_w32.c:191–247、265–351 使用 PATH（不是 PATHEXT/系统 SearchPath），对 git.exe、git.cmd 分别尝试原名、追加 .exe、追加 .cmd，只做 _waccess(0)，不执行 Git；sysdir.c 去文件名，并在适用时去 bin/cmd。append_subdir 按空、mingw64、mingw32 架构根依次检查 etc 与 share/git-core/templates；fs_path.c:587–592 的 exists → win32/posix_w32.c p_access → _waccess。global/home、xdg、programdata guess 的 ExpandEnvironmentStringsW 用完整替换环境；所有这些是 sysdir 全局 init 的目录存在性查找，不是打开配置文件。GIT_CONFIG_NOSYSTEM/GLOBAL 不证明此初始化查找隔离。

**实际固定注册表观察**（64-bit Python，winreg.OpenKey(KEY_READ) / QueryValueEx，仅以下四项 InstallLocation；不枚举；类型码 1=REG_SZ）：

| 优先级 | hive / key（均以 SOFTWARE 开头） | 实际结果 |
|---|---|---|
| 1 | HKCU / Microsoft\Windows\CurrentVersion\Uninstall\Git_is1 | open WinError 2，key 缺失，未取值、无类型 |
| 2 | HKCU / Wow6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Git_is1 | open WinError 2，key 缺失，未取值、无类型 |
| 3 | HKLM / Microsoft\Windows\CurrentVersion\Uninstall\Git_is1 | REG_SZ，原值 `C:\Program Files\Git\`，本地根存在 |
| 4 | HKLM / Wow6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Git_is1 | open WinError 2，key 缺失，未取值、无类型；观察器查询，源码在第 3 项成功即短路 |

没有拒绝或 REG_EXPAND_SZ 返回，没有未解析变量；源码推断产品将选择第 3 项 `C:\Program Files\Git`，并非已运行该产品而实测返回根。显式展开仅用原 environment.json 的替换字典，不读真实 HOME/账户环境；下次新夹具替换路径须重新核对。

**实际路径观察。** 先文本拒绝 UNC/设备名/相对路径/未解析变量及歧义组件；仅对候选盘符 QueryDosDeviceW 后确认直接 \Device\HarddiskVolume 映射，GetDriveTypeW=3 (DRIVE_FIXED)，再按祖先顺序 GetFileAttributesW（最终项若为 symlink 返回链接自身属性，不追踪目标）；遇 reparse/offline/未明或缺失祖先时停止其后续路径调用。C: → \Device\HarddiskVolume3，I: → \Device\HarddiskVolume6；非网络映射，所有已存在的被检查节点均无 reparse/offline，未发现需跟随的链接，无目录枚举或文件内容读取。属性原值、每项祖先和错误码见原始 JSON；缺失节点 WinError 2，子候选通过缺失祖先判定不可存在而未访问。

| 候选（G = C:\Program Files\Git，S = C:\WINDOWS\System32，R = 上轮合成根） | 观测分类 |
|---|---|
| G、C:\、C:\Program Files | 本地固定卷、存在目录、无 reparse/offline |
| S、C:\WINDOWS | 本地固定卷、存在目录、无 reparse/offline |
| S\git.exe、git.exe.exe、git.exe.cmd、git.cmd、git.cmd.exe、git.cmd.cmd | 六项均明确缺失（2），本地祖先安全；推断 PATH 不返回根 |
| G\etc、G\mingw64\etc | 存在目录（attrs16），本地、非 reparse |
| G\mingw32\etc | 本地 mingw32 祖先缺失（2），未访问子项 |
| G\share\git-core\templates | 本地 share 祖先缺失（2），未访问子项 |
| G\mingw64\share\git-core\templates | 全部祖先及最终目录本地存在（attrs16）、非 reparse |
| G\mingw32\share\git-core\templates | 本地 mingw32 祖先缺失（2），未访问子项 |
| R\home（HOME、HOMEDRIVE+HOMEPATH、USERPROFILE，global/home 各一轮） | 同一合成目录、存在、本地、非 reparse |
| R\xdg-config\git、R\appdata\git、R\localappdata\git | 各本地祖先目录存在、最终项缺失（2） |
| R\home\.config\git（三个 home 变量来源） | .config 祖先缺失（2），未访问子项 |
| R\programdata\Git | 本地祖先存在、最终项缺失（2） |

此为当前时点的逐级元数据观察（不是路径锁定或运行时 trace；GetFileAttributesW 与产品 _waccess 的返回语义不完全等同）。不能据此证明任意文件配置、全部产品行为、所有 OS 元数据虚拟化或绝无外联/宿主写入。未打开真实 gitconfig、repository/config、credential、助手或账户 CLI 配置；未运行系统 Git、产品、PTY、原探针、回归矩阵或联网下载/安装；未改注册表、真实安装目录、生产代码。

**证据及退出。** 全新根 `target/t36-git-install-boundary-89d4556a-fa48-49ce-8305-9fa553f7d421/`。[观察脚本](../../../../target/t36-git-install-boundary-89d4556a-fa48-49ce-8305-9fa553f7d421/observe.py)，命令 `C:\Python313\python.exe -I -S -B target/t36-git-install-boundary-89d4556a-fa48-49ce-8305-9fa553f7d421/observe.py`（NoProfile shell）。首次固定观察后历史 probe.jsonl UTF-16 BOM 用 UTF-8 解码失败，exit 1（[stderr](../../../../target/t36-git-install-boundary-89d4556a-fa48-49ce-8305-9fa553f7d421/observation.stderr.log)、[exit](../../../../target/t36-git-install-boundary-89d4556a-fa48-49ce-8305-9fa553f7d421/observation-exit.txt)）；保留失败，仅修正旧日志 BOM 解码再执行同限定固定元数据查询，非重放旧探针。最终 [原始 JSON](../../../../target/t36-git-install-boundary-89d4556a-fa48-49ce-8305-9fa553f7d421/observation-final.json)、[stderr](../../../../target/t36-git-install-boundary-89d4556a-fa48-49ce-8305-9fa553f7d421/observation-final.stderr.log)、[exit 0](../../../../target/t36-git-install-boundary-89d4556a-fa48-49ce-8305-9fa553f7d421/observation-final-exit.txt)；纯文本 gate 断言及六项历史清理日志核对通过。命令记录见 [commands](../../../../target/t36-git-install-boundary-89d4556a-fa48-49ce-8305-9fa553f7d421/commands.txt)；[文档回读](../../../../target/t36-git-install-boundary-89d4556a-fa48-49ce-8305-9fa553f7d421/doc-readback.log)。

**后继释放条件/真正缺失条件。** §14.6 按当时完整虚拟化安装元数据的内部测试方法停止是事实，并不等于用户权限合同强制 VM 或签署；当前用户明确允许这些固定只读初始化元数据及安全本地目录观察，实际结果满足这一层边界。malformed 哨兵导致发现与有效 repo/config 前提前错误的既有原生证据仍适用，且与独立初始化互不替代。下一 Work 可在既有权限下按有限普通 PTY 路径继续（不是本层启动授权），无需用户提供 VM、材料、签署或新增批准。须在全新 target 根复用固定 malformed 普通只读哨兵（核对 43 bytes/hash/属性、祖先不带 reparse、始终保留），验证当前 feature-off 产品链接身份、重核四项值与全部必要路径及新根的完整替换环境（HOME/USERPROFILE/HOMEDRIVE/HOMEPATH、APPDATA/LOCALAPPDATA、ProgramData、PUBLIC/TMP/XDG、空配置、最小 System32 PATH、死代理、CODUX_AI_RUNTIME_DETECT=0），不得使用真实项目或账户 profile；不因 GIT_CONFIG_* 假定所有读取隔离，不创建有效子 repo。沿 §14.5/14.6 已确认消费者约束、实际 Rust 设置 parser 前后门控（Alacritty、ai.memory/update/remote/WSL/pet 等关、空设备/provider）和精确未知名 NoProfile wrapper/hash，无 trigger；自有 suspended→no-breakaway Job→resume、只对自有 PID/HWND 限定激活及 WM_CLOSE、有界超时，先验项目 selected/runtime-ready projects=1、普通 pane attach/marker、产品→wrapper→shell/PID 身份，再自然 exit 0、外 Job 关闭前 active0、已知自有进程消失且回读门控与哨兵未变，不把强杀或 capture 当正常退出/VT 渲染。若任何路径变为网络/未明/reparse、有效仓库/配置/凭据、真实项目扫描、外联或越界写入等不能排除，立即停止该候选/产品层，只有相应具体安全边界缺失才需更安全执行环境或权限范围决策；不是预设 VM 门槛。死代理/Job 不是 OS 级网络/文件隔离。

**仍未验证**：实际产品选中项目/runtime-ready、普通 pane attach/marker、身份链、WM_CLOSE、产品自然退出、清理及退出后门控：全部未执行，无产品 PID/退出码/capture。T3.6/G9/Phase 3 保持开放；正式历史起点 proof、旧 peer、500/2000/200k 留存、G3–G6/T0.6、T2.1/T3.5、跨设备/WSL/移动端/其他平台/跨引擎及发布用户确认独立保留。Alacritty 默认，Ghostty feature-off，系统 PTY 保留；不新增生产输出/输入落盘、不改 wire/identity/消费者，不重放历史 UNKNOWN，不重开已验收 Windows Phase1 或无落盘重启合同，不暂停其他非阻断工作；未提交、推送、发布。


### 14.8 真实入口选中项目及普通本地 PTY

**2026-12-06，有限子范围 PASS，最终严格驱动与证据回读均 exit 0。** [专项报告](phase3-product-pty-lifecycle.md) 完整列实际命令、身份、预检、操作/失败/修复、断言和逐项未验收条件。§14.5/14.6 旧原生 RED/屏障与当时停止事实、§14.7 固定初始化元数据释放条件全部原样保留；不重跑历史六探针、不重放 UNKNOWN。当前产品 hash/feature-off 与 git2 0.21.0/libgit2 1.9.3 链一致，无重建；每个全新根固定四项安装值和 C/I 本地候选、哨兵 43 bytes attrs33 hash、完整替换环境及实际 Rust settings parser 门控通过。不再将 VM/签署作为这个测试的单独门槛。

| 实际轮次 | 断言 / 证据 |
|---|---|
| 首轮 RED（辅助驱动） | 产品 PID32180/HWND121381056，projects1/selected，普通 click 后 raw 33 bytes，漏列产品旁 bundled OpenConsole.exe 导致驱动 exit1，marker 与完整子身份未完成；真实 WM_CLOSE 自然0、Job total4 active0 terminated0、无强杀；已知 PID 消失、哨兵/parser 后门控保持。[首轮日志](../../../../target/t36-product-pty-1a249465ab8/drive.jsonl)、[exit](../../../../target/t36-product-pty-1a249465ab8/drive-exit.txt)、[PID 回读](../../../../target/t36-product-pty-1a249465ab8/known-pid-extra-readback.json)。核对实际 bundled ConPTY hash 相同后仅修驱动并新根重试。 |
| 最终普通 pane PASS | 产品 PID123292/HWND89726330；runtime-ready projects=1 selected=`04c8ebba-347a-4342-9988-4314b1c65269`，malformed 错误及 repo=false remote_refresh=skipped；真实 pending/pty_attach 129ms/attach_pending 261ms ok=1 total=1 error=none/first_output。raw 70 bytes 中 `T36-PTY-1c5f879ed88b4c24 PID=112268` 恰一次；本 Job product→wrapper102960→PowerShell112268（固定 NoProfile），另 product→OpenConsole89148，PID time/exe/parent/cwd 实测。WM_CLOSE 后同秒自然0，关 Job 前 total4 active0 terminated0，无强杀；四本次身份及两 parser PID 消失。[最终 JSONL](../../../../target/t36-product-pty-1a2494a95b6/drive.jsonl)、[runtime 日志](../../../../target/t36-product-pty-1a2494a95b6/appdata/Codux%20Dev/runtime-rust.log)、[最终 exit0](../../../../target/t36-product-pty-1a2494a95b6/drive-exit.txt)、[独立核验](../../../../target/t36-product-pty-1a2494a95b6/verification.json)/ [exit0](../../../../target/t36-product-pty-1a2494a95b6/verify-exit.txt)。 |
| 前后门控 | parser 前后各0，Alacritty/关闭门控、精确 wrapper、state 单项目 selected 保留，settings/state JSON 语义完全相同，哨兵前后 size/attrs/hash 相同。不新增生产输入/输出历史落盘。 |
| 仍未验证 | PrintWindow 返回 true 但 before/after 黑底、实际 initial_layout_timeout 128ms，raw 非 VT 像素或初始 layout 时限证明；未进行其他完整产品场景、全系统调用/网络 trace。Job/死代理不是 OS 隔离。 |

只释放本次限定 Windows 无参数 main/普通 PTY 子范围，无需用户提供额外材料或签署；后继局部渲染采取可靠的仅本次 HWND 观测，再核实际布局时限。T3.6/G9/Phase 3 保持开放；独立 history proof/旧 peer/500/2000/200k、G3–G6/T0.6、T2.1/T3.5、跨设备/WSL/移动端/其他平台/跨引擎、Phase2/4/5 及发布确认不变，Phase1 Windows-only 与 §13 修订重启合同不重开，旧 RED marker0/预期1 保留。Alacritty 默认，Ghostty feature-off，系统 PTY；不改生产代码，不提交、推送或发布。


#### 14.8.1 真实入口显示/初始布局专项后继补证

**2026-12-06：观测通道实测 RED，产品显示/实际初始布局未验证（不是产品 RED）。** [专项 §6](phase3-product-pty-lifecycle.md#6-2026-12-06-显示初始布局补证独立-afk) 记录源码链、构建漂移、实际命令与限制。旧最终 root 只读回查：四本次身份及两 parser PID 已消失，PNG SHA-256 相同且 RGB 差分为空，原 raw70 bytes/唯一 marker/attach/WM_CLOSE 自然0/Job active0 结论不变；不重放 UNKNOWN。当前 exe 仍为原 feature-off hash，独立 runtime 完整性准备层源码已变化（11:19:42 > 09:00:54 exe），下一新产品运行需 offline locked rebuild 与重新核身份，本轮预检失败未重建/未启动产品。

初始 layout 来自 TerminalView→TerminalElement.prepaint 的 grid/record_layout 一次性通知（resize 亦可发送），wait 在后台 spawn_blocking→每 terminal thread::spawn，不阻塞 GPUI UI 线程；配置等待 120ms，旧 128ms 是实测，None 表示等待未收到值，不证明没有后续布局。普通 local attach 先用配置尺寸，已有 last_resize 在绑定时 apply，迟到布局可通过首次 claim/resize debounce 收敛；actual prepaint/paint/present 尚无实证。PrintWindow(GDI) true 不是 GPUI DirectComposition swap-chain 像素证明。

本机 VS/SDK WGC 自有 HWND 探针 [preflight](../../../../target/t36-display-observe-20261206/preflight.log) exit0（session1 / CodexSandboxDesktop、IsSupported=true、硬件 D3D11 与 CreateForWindow 成功，不是帧证明）；[DirectComposition probe](../../../../target/t36-display-observe-20261206/gpu-frame.log) exit5，Present 0x087a0001 OCCLUDED、item0×0、framepool HRESULT0x80070057；[普通窗口对照](../../../../target/t36-display-observe-20261206/gpu-normal.log) exit7，即使 visible、non-minimized、client384×221 仍 OCCLUDED/item0×0。双颜色读回 oracle 未成立；[独立回读](../../../../target/t36-display-observe-20261206/verification.json) exit0 只证明所测限制及全部九 PID 不存在。无需再跑已绿 PTY 矩阵，不改生产代码；未发现可归因的具体产品缺陷。剩余实际条件是授权 runner 能从自己的新 HWND 取得非零且随已知 GPU 内容变化的 DWM/WGC（或等效）真实帧，先通过通道对照，再复用 §14.7–14.8 的完整安全门控（新根、当前构建、parser、哨兵、NoProfile wrapper、bundled ConPTY、Job/WM_CLOSE），补 marker 与 viewport 收敛证据；不要求 VM/签署/全局截图/系统设置改变，不使用 raw 或模型日志冒充像素。不自动关闭 T3.6/G9/Phase3、不重开修订重启合同或 Phase1 Windows-only，原 RED/平台/发布及独立 history proof/旧 peer/留存缺口均保持。

**2026-12-06 后继：Pi/RDP 通道正例与最小真实入口显示/布局补验 PASS（本子范围）。** 新 Work 在 `Session 1 / WinSta0\Default / RDP Active` 的实际执行上下文重做自有 HWND 通道：GDI、DirectComposition、DComp+`WS_EX_NOREDIRECTIONBITMAP` 三类窗口 WGC 红/蓝均 100%，Present 均 0；[probe 回读](../../../../target/t36-pi-gpu-probe-20261206/probe-verification.json) / [probe log](../../../../target/t36-pi-gpu-probe-20261206/probe.log)。随后按 §14.7–14.8 门控 offline locked 重建当前 worktree feature-off exe（SHA-256 `B20838C3...`，features []；parser `C1E232AF...`），新根 `target/t36-pi-display-20261206/` prepare/parser/哨兵/环境全部通过，实际运行一次无参数 main：PID 100828/HWND 39720796，1280×820@96，`initial_layout_ready cols=107 rows=32 wait_ms=34`（本轮无 timeout），普通 PTY attach ok，raw 139 bytes 唯一 marker；WGC marker/settled 帧洋红 bbox 均 430,107,1068,127，文字 ink 430,112,691,127，settled1/2 raw 字节相同，pane 边框/内容区与 107×32 grid 几何一致；WM_CLOSE 自然 exit0、Job total4 active0、无强杀、PID/parser/哨兵前后门控通过。[专项 §7](phase3-product-pty-lifecycle.md#7-2026-12-06-pirdp-显示通道正例与最小真实入口显示布局补验) / [verify.json](../../../../target/t36-pi-display-20261206/verification.json)。**释放的是所测 Pi/RDP 通道与本次显示/布局子范围；不关闭 T3.6/G9/Phase3，不重开旧 CodexSandboxDesktop RED、Phase1 Windows-only 或 §13 重启合同；其他平台/完整产品/Ghostty/正式 history proof/旧 peer/留存/发布门槛保持。** 未发现产品缺陷，未改生产代码。

#### 14.8.2 真实入口拆分、双项目切回与会话复用（本子范围 PASS）

<a id="1482-真实入口拆分双项目切回与会话复用本子范围-pass"></a>

**2026-12-06：真实 Windows 无参数主入口的正式拆分、合成项目 A→B→A、既有 pane/PTY 复用与返回后 live 输入，本子范围 PASS。** 完整命令、构建身份、预检、UI 路由、逐帧/进程/capture 证据和未覆盖项见[专项报告](phase3-product-split-switch.md)。本轮不是旧 `vt_lifecycle_native.rs` cfg(test) 夹具：实际运行 feature-off `codux.exe` 的完整 main/runtime event loop，使用真实项目行点击、T01 标题栏“+”控件和发往本次自有 HWND 的输入；未调用 app/test seam，未使用全局键鼠、SendInput、桌面切换或全桌面捕获。

- 全新根 `target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/`；当前 worktree offline locked 重建 exit 0（`features=[]`，exe `24812417...`，parser `07422c...`）。双项目 malformed `.git` 哨兵 43 bytes/attrs33/同 SHA-256，同链 libgit2 `discover/open` 四探针均 malformed、无有效 repo；固定 Git 安装元数据只读核定、完整环境替换及实际 Rust 设置语义回读通过。
- 产品 PID117056/HWND33563202，`Codux Dev` 1280×820@96，`projects=2 selected=A`。A1 PID80996/creation 1796532006.0962164；真实“+”拆分后 A2 PID121660/creation 1796532015.9167354；B1 PID84636/creation 1796532035.8627791。product + 3 wrapper + 3 shell + 3 OpenConsole = 10 个自有进程，父链/creation 实测。
- 拆分后 A1 PID/creation/capture 前缀不变且仍接受 `T36-LEFT-e98b56667382`；WGC `split1/2` 双 pane marker 6797/6874 px、两帧 raw 相同。A→B 后 WGC `b-selected` 无 A marker 泄漏，B1 cwd=project-b 独立；B→A 后 A1/A2 同 PID/creation/nonce，capture 前缀保留，WGC `return1/2` 双 marker 6797/6874 px、两帧 raw 相同；返回后 A2 live ACK `T36-ACK-6c26f39e1b61`。左窗格 marker 在 resize 后位于 scrollback，滚轮回看后可见，不是输出丢失。
- `WM_CLOSE` 自然 exit 0；Job 关闭前 `total=10 active=0 terminated=0`，无强杀，10/10 PID 消失；parser 前后 0，设置门控、`state.json` selected A/双项目及双哨兵保持。[独立回读](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/verification.json) exit0；[驱动](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/drive.log)、[shells.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/shells.json)、[split1.png](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/wgc/split1.png)、[return2.png](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/wgc/return2.png)、[return-live.png](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/wgc/return-live.png)。

**释放与保留**：只释放本机 Windows 真实 main 的拆分/双项目切回/既有 pane 复用/返回后 live/自然关闭清理子范围；不证明完整 D5、跨进程 split tree 重启、真实 Ghostty、跨设备/WSL/移动端/其他平台/跨引擎/性能或发布。WGC 是窗口合成帧，不是 backing texture 或内部 screen/engine 值；capture 仅调试数据。T3.6/G9/Phase 3 仍开放；G3–G6/T0.6、T2.1/T3.5、Phase 2/4/5、其他平台/设备与发布确认不变。本子范围无需新增用户材料、授权、签署或 VM。

## 15. 2026-12-06 真实主程序跨进程重启（功能子范围 PASS；可见像素受限）

<a id="15-真实主程序跨进程重启功能子范围-pass可见像素受限"></a>

**功能重启恢复 PASS；可见像素/实际窗格几何未验证（会话断开，WGC 0 帧）；T3.6/G9/Phase 3 仍开放。** 完整命令、构建身份、预检、两轮 UI 动作、保存/恢复结构、偏好证据等级、显示限制和保留 RED 见[真实重启专项报告](phase3-product-restart.md)与[独立回读](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/verification.json)。

- 当前 worktree offline locked 构建 exit 0（`features=[]`、`fresh=true`，exe `24812417...`，session.rs `86dc4aa2...`）；全新根 `target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/` 完成完整环境替换、固定 Git 元数据、43-byte/attrs33 malformed `.git` 哨兵、同链 libgit2 `discover/open` 均 malformed、实际 parser 前后门控。
- 第一次真实无参数 main PID71108/HWND304485492，正式“+”拆分出 A1 PID111036 / A2 PID82276；A1 拆分后 PID/creation/capture 前缀不变且仍接受 live ACK；WM_CLOSE 自然 exit0，Job total7 active0 terminated0、7/7 PID 消失。生产 `state-cache.redb` 副本只读回读 2 个 top pane、2 个 terminal ID、`Split(Horizontal, ratios=[0.5,0.5], leaves=[0,1])`、top_grid 两列 0.5、bottom_ratio 0.24；两个 ID 与首次 `pty_attach` 集合一致。
- 两次启动之间只改 `terminalVtBackend` 为 `ghostty`；`after-first` 与 `before-second` 的 redb 字节哈希相同（`0329e192...`），未注入布局/身份。第二次真实 main PID101496/HWND33165982 恢复相同项目、2 pane、2 terminal ID 与 split tree；两个 pane 分别创建新 shell PID12232/PID101972（新 creation/nonce），新 live ACK `T36-ACK-a2172c5f4858` / `T36-ACK-4af24002c2e0` 各恰一次；WM_CLOSE 自然 exit0，Job total7 active0、7/7 PID 消失；settings 仍 ghostty、parser 前后 0、哨兵不变。
- **显示限制**：执行会话 `connect_state=4`（disconnected）、`input_desktop=null`；WGC 对新 HWND 均 `frames=0`/exit4，`PrintWindow` 仅返回同一 7 色静态帧；两轮均为 `initial_layout_timeout`。因此不主张可见 marker/双 pane 像素/实际窗格几何，不新增 128ms 门槛，也不把 WGC 当 engine 证明。实际 Alacritty 由当前源码路径与 §13 既有定向测试保证，未直接观测产品内部 engine 值。
- **释放与保留**：只释放 Windows 真实 main 的“正式拆分→生产保存→跨进程布局/两个 terminal ID/split tree 恢复→创建偏好保留→新 PTY live→自然关闭/清理”功能子范围。可见像素/实际几何、完整 D5、真实 Ghostty、跨引擎、跨设备/WSL/移动端/其他平台/性能/发布仍开放；capture 仅调试输出，不主张跨进程输出历史恢复。若补可见像素/实际几何，需要活动的 Windows 图形会话（例如 RDP Active），不是新签署/VM 门槛。
- **2026-12-06 后继通道复核**：当前执行上下文仍为 Session 1 / `WTSDisconnected(4)` / `input_desktop=null`，与本次 WGC 0 帧状态相同；按约束未启动产品分支、未取帧、未创建合成 profile，详见[重启报告 §13](phase3-product-restart.md#13-restart-display-recheck)。可见像素/实际几何仍开放。
- **2026-12-06 活动会话重启显示补验**：同一授权执行环境变为 WTSActive 后，先完成自有 HWND WGC 正例，再以全新合成根重跑驱动；第二次真实 main 的两个恢复 pane 取得 WGC 实帧与可见 marker（左右均 >7000 像素），实测 pane 边界/内容区、52×32 与 51×32 运行时 cols/rows、左右分割比例 0.5053/0.4947 均与持久化布局一致。仅释放重启可见效果/几何子范围；T3.6/G9/Phase 3 仍开放。详见[重启报告 §14](phase3-product-restart.md#14-active-session-restart-display)。

