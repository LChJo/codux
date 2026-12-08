# T4.4 Windows 实装功能第三轮：坐标/键盘/焦点/WGC 验证

> 2026-12-07 23:33–23:48（Asia/Shanghai），Windows x64，`I:\AI\codux`。**本轮七项功能 7 PASS / 0 NOT_RUN / 0 RED；T4.4 整体仍为 completed-with-gaps，未勾选，G10 开放，T5.1 条件未达，未发布。** 这是本轮执行结果，不宣称独立验收方接受。

证据根：`target/t44-real-install-functional-r2/`（下称 `E/`）。[结构化结果](../../../../target/t44-real-install-functional-r2/final-status.json)：`E/final-status.json`。前两轮报告与失败记录保持原样；本轮成功不倒写历史 NOT_RUN/UNKNOWN。

## 1. Phase A：只读前置裁定

**`drive_feasible=true`，允许进入 Phase B。当前没有“需隔离 Windows 用户/VM”的实装功能环境门，也没有 release 缺失取证通道的证据。** GPUI UIA 只有根节点不是输入驱动的必要阻断；本轮没有查询 UIA。

| 前置标准 | 实测/核查结果 | 证据及退出码 |
|---|---|---|
| 当前 Windows 图形会话 | **PASS**：实际查询观察进程所在 session=1，`connect_state=0 / Active`，`input_desktop=Default`，`remote_session=false`，DWM HRESULT=0、composition=true。不是沿用旧 disconnected 快照。 | `display-context.ps1`、`display-context.command/.exit/.log`、`display-context.json`；观察进程真实 exit **0**。最终 `display-context-final.json` 同为 Active。 |
| 既有 WGC 与驱动工具 | **PASS**：六个工具/脚本存在，逐一哈希归档；WGC 哈希匹配指定值。静态复核 HWND→PID、exe/创建时间核验、坐标点击、WM_CHAR/Enter、焦点与 marker 逻辑。 | `phase-a-inventory.command/.exit/.log`，exit **0**；`tools-and-packages.json`、`source-review.json`。 |
| release 日志通道 | **PASS（静态可用，随后动态证实）**：runtime_trace 无 debug-only 条件；两套 stage release EXE 均含 `runtime-rust.log`、`terminal-focus`、`focus_in terminal_id=`、`initial_layout_ready`、`first_output`、`task-terminal-list` 字面量。Phase B 的实装日志实际出现这些键。 | 上述 inventory 证据；`off-echo-runtime.json`、`on-ghostty-terminal-runtime.json`、`on-new-alacritty-terminal-runtime.json`。字面量存在本身不计功能通过。 |
| release 实际引擎身份通道 | **PASS**：设置页诊断读取 live manager 的 `vt_backend_reports()`，进一步读取正在运行 screen 的 `backend_kind()` / `backend_fallback_reason()`；不是回显偏好。 | `source-review.json`；补充 `backend-report-source.json`。后续由 WGC 截图与模块变化取证。 |
| release 输出通道 | **PASS**：Active 会话满足 WGC 前提，Phase B 真实窗口随后产出非黑可见帧；不使用产品原始历史捕获。 | `feasibility.json`；`off-welcome.log`、`off-echo.png`、`on-echo.png`。 |
| 包及 DLL 身份 | **PASS**：off/on 正式 NSIS 包和 stage-on DLL 哈希均与给定值一致；安装后 529/541 文件逐一与 stage 大小/哈希匹配。 | `tools-and-packages.json`；`layout-off`、`layout-on` 各 exit **0**，`*-installed-files.json`。 |

### 哈希

| 对象 | 现场 SHA-256 |
|---|---|
| `target/t44-release-smoke/installers/windows-off/codux-2.1.5-windows-x86_64off-setup.exe` | `4F44CF596C43FCB3CDECE00C059D5B4E8F8E5269D1F9013E6631BC072C13A79D` |
| `target/t44-release-smoke/installers/windows-on/codux-2.1.5-windows-x86_64on-setup.exe` | `6634573A3A098BD3EC65E2E6137088576D47F6A165E39603B423B4346BCEFE06` |
| `ghostty-vt.dll`（stage 与 on 实装一致） | `AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6` |
| `target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/capture_hwnd.exe` | `29C2931F186908E75A3D0FB425996E212E7503C82C9B3863BEFC3B1C1C921392` |
| off / 恢复 `Codux.exe` | `D069D29E0A0D4CA4A163799B182E42D0E0A20A5F8AC061E87A391EE6504A7C3F` |
| on `Codux.exe` | `3BD589F8E1430EEA13CEA62A3D1AD49F6ABAC2426043C1BCA926578333AE9EC0` |

安装、卸载前也分别核验安装器和自带卸载器哈希，不仅依赖 Phase A 的一次读出。

## 2. Phase B：七项标准与运行证据一一对应

下表所有路径均在 `E/`。每项独立有 `check-<id>.command/.exit/.log`，七个校验子进程真实退出码均 **0**。这些检查验证文件、设置、runtime 身份与证据关联；**界面文字与 marker 输出通过已读取的 WGC 图像作视觉判读，不声称使用 OCR，也不把仅有截图文件等同图像内容正确。** 判读记录及图像 SHA-256 为 `visual-observations-hashed.json`。

| # / 标准 | 结论与实测依据 | 独立配对及原始证据 |
|---|---|---|
| 1. off：新建项目→真实终端→echo 输出 | **PASS**。欢迎页 New Project、填写 `T44-off`、Choose Folder 选择本轮隔离 home、Create；真实点击 start terminal。确认目标 runtime terminal_id 聚焦后投递 `echo T44_OFF_MARKER`。图像中命令、独立输出行 `T44_OFF_MARKER` 和下一 PS prompt 均可见。 | `check-off-echo.*`；`off-open-create.*`、`off-form-filled.png`、`off-create-submit.*`、`off-start-terminal.*`、`off-echo.command/.exit/.log`、`off-echo.png`、`off-echo-runtime.json`。 |
| 2. on：未预置偏好时实际 Alacritty | **PASS**。新 profile 的 backend 键缺省，真实新建唯一实例 T01；设置页实时诊断显示 `Actual local session backend: Alacritty`。不是仅凭缺省配置推断。 | `check-on-default-backend.*`；`on-default-settings.json`（键不存在）、`on-default-terminal-runtime.json`（单一新 identity、attach/首输出）、`on-default-diagnostics.command/.exit/.log`、`on-default-diagnostics.png`。 |
| 3. 设置 UI 切 Ghostty、写盘与保存反馈 | **PASS**。真实下拉选择 Ghostty；隔离设置实际写入 `terminalVtBackend=ghostty`；runtime `set_terminal_vt_backend ok`，界面显示 `VT backend preference saved.`。旧 T01 实际后端仍 Alacritty。 | `check-on-switch-ghostty.*`；`on-select-ghostty.*`、`on-ghostty-saved-settings.json`、`on-ghostty-save-feedback.command/.exit/.log`、`on-ghostty-save-feedback.png`、同名 `-runtime.json`。首次较浅滚动的 `on-save-feedback.png` 下方内容被裁切，不单独作反馈证明。 |
| 4. 新建实例实际 Ghostty | **PASS**。UI 拆分新建 T02、新 runtime identity/attach/首输出；此前模块无 DLL，此后加载 `D:\CoduxSmoke\on\ghostty-vt.dll`。同时 live 诊断新增 `Actual local session backend: Ghostty`，原 T01 仍为 Alacritty。使用模块变化＋live screen 报告＋唯一新增实例的交叉证据，不把 DLL 在包内当作实例证明。 | `check-on-new-ghostty.*`；`on-new-ghostty.*`、`on-ghostty-terminal-runtime.json`、`on-default-modules.json`、`on-ghostty-instance.command/.exit/.log`、`on-ghostty-instance-modules.json`、`on-ghostty-diagnostics.png`。 |
| 5. T3.5 诊断/回退报告表面可读 | **PASS（诊断表面范围）**。设置页可读实际 Alacritty/Ghostty 两类 live session backend；与源码 live screen 报告路径一致，未出现 fallback reason。本轮没有人为破坏 DLL 或诱发初始化失败，**不声称本轮重测了失败回退分支**；历史 T3.5 证据保持。 | `check-on-diagnostics.*`；`on-ghostty-diagnostics.command/.exit/.log`、`on-ghostty-diagnostics.png`、`backend-report-source.json`。 |
| 6. Ghostty echo 输出 | **PASS**。点击右侧 T02，最新焦点记录匹配 T02 的 terminal_id 后投递 `echo T44_ON_MARKER`。右 pane 有命令、独立 `T44_ON_MARKER` 输出和下一 prompt；左侧 T01 无该 marker。 | `check-on-echo.*`；`on-echo.command/.exit/.log`、`on-echo.png`、`on-echo-runtime.json`。不以单纯发送成功代替输出证明。 |
| 7. 切回 Alacritty，另建实际 Alacritty | **PASS**。先 UI 关闭原 T01，并观察 live 诊断仅 Ghostty；UI 切回 Alacritty，设置写盘与保存反馈通过；另建全新 T03；再 UI 关闭 T02，此时 task-terminal-list=1、界面只有 T03，实时诊断仅 `Actual local session backend: Alacritty`，模块也不再有 Ghostty DLL。因此不是旧 T01 的诊断残影或偏好推断。 | `check-on-switch-back.*`；`on-only-ghostty-diagnostics.png`、`on-alacritty-saved-settings.json`、`on-alacritty-save-feedback.png`、`on-new-alacritty-terminal-runtime.json`、`on-only-new-alacritty-runtime.json`、`on-switchback-diagnostics.command/.exit/.log`、`on-switchback-diagnostics.png`、`on-switchback-instance-modules.json`。 |

### 实例关联

| 包 / 实例 | runtime terminal_id |
|---|---|
| off T01 | `gpui-term-2ce728bd-1636-53d6-9b31-1554f2a3fa11-8a78e75c-7a79-4318-8ae8-447502ab678d` |
| on T01（默认 Alacritty） | `gpui-term-e6e6bd88-eb75-54e2-a8d3-6738381153f2-b6100f53-8ed9-4c56-95c6-c2d9f2cdd8bb` |
| on T02（Ghostty） | `gpui-term-e6e6bd88-eb75-54e2-a8d3-6738381153f2-bb67f1a0-13d8-4357-aa3a-1d63619b6a70` |
| on T03（切回后的 Alacritty） | `gpui-term-e6e6bd88-eb75-54e2-a8d3-6738381153f2-0c14b602-73b6-4645-b7bc-a86e75ce984b` |

## 3. 驱动、隔离及边界

- Phase A 只作 Win32/PowerShell 会话读取、工具/包/源码核验与主机元数据基线，无安装、产品启动、截图或输入。`feasibility.json` 写入后才执行 `install-off`。
- 复用 T3.6 的 **PostMessage 坐标点击＋WM_CHAR/Enter＋runtime 焦点断言＋既有 WGC** 方法，但未直接运行其完整 `prepare.py/drive.py/owned.py`：旧 OwnedJob 有 kill-on-close/强制终止路径，旧 raw capture/ACK 链有历史捕获环境；本轮均不启用。`E/drive.py` 是测试取证驱动，不是产品新增钩子或功能。
- 每次 UI 操作前核验 PID/exe/创建时间、HWND owner 与窗口类；子窗口须唯一标题匹配。两次终端命令输入前点击目标 pane，确认最近的 `terminal-focus focus_in` 是该 terminal_id，再发送。已聚焦 pane 再次点击不会重新发出 focus_in，故保留相同实例的最新焦点记录，并结合点击/可见输出确认；不捏造每次点击都有新日志。
- 观察时主窗口 client 为 1280×820（WGC 图像 1602×1026），子窗口分别 620×446、740×560、980×720；依据本次实际图像确定客户区坐标，不盲用旧分辨率。WGC 工具每次也复核 HWND→PID、exe、创建时间。
- 操作按 one-shot 名归档，不覆盖已有 `.exit`。有界重试/等待；身份异常或超时即停，不强杀。本轮未发生超时、身份守卫失败或 WGC 通道丢失。
- 安装/启动仅 `D:\CoduxSmoke\off`、`D:\CoduxSmoke\on`。HOME/USERPROFILE/APPDATA/LOCALAPPDATA/TEMP/TMP 等指向 `E/off-profile/`、`E/on-profile/`；初始设置禁用 update、remote、WSL、pet、AI 自动记忆；backend 键初始不存在。代理为 `http://127.0.0.1:9`。见 `app.py`、`*-launch-environment.json`、`on-default-settings.json`；未启动用户真实应用或恢复 GUI。
- 项目只经真实 UI 创建，目录为本轮隔离 home；测试 `.git` stop sentinel 避免向上发现工作区仓库。未以预置 state、core/PTY 夹具或测试 binary 替代实装 UI。
- 无 `CODUX_TERMINAL_CAPTURE` / replay/observe 注入；未开启产品输出/输入历史捕获、未修改产品代码/测试断言/Spec 行为、未新增产品历史持久化。测试截图、日志摘录及隔离 profile 保留在证据根。没有联网、下载依赖、创建账户/VM、扩大权限、强杀、提交/推送/签名或发布。未做网络抓包，不扩大为“所有后台网络流量已审计”。
- `prepare.py` 复用时生成的 `uia-off/on.command` 只是未执行模板；对应 `.exit=NOT_RUN`、`.log` 明确未运行，不是 UIA 失败或产品退出码。

## 4. 收尾、恢复与真实退出码

安装、卸载使用原进程 handle＋有界 WaitForExit；应用通过已核验窗口 WM_CLOSE 正常关闭、等待原 PID 退出。控制进程的 `.exit=0` 不替代目标进程退出码。

| 步骤 | 目标 PID | 目标真实退出码 | 证据 |
|---|---:|---:|---|
| off 安装 | 74272 | **0** | `install-off-process-exit.json`、`install-off.command/.exit/.log` |
| off 正常退出 | 121440 | **0** | `off-process.json`、`off-app.exit`、`close-off.command/.exit/.log` |
| off 卸载 | 93852 | **0** | `uninstall-off-process-exit.json`、`off-residuals.json=[]` |
| on 安装 | 133484 | **0** | `install-on-process-exit.json`、`install-on.command/.exit/.log` |
| on 正常退出 | 115044 | **0** | `on-process.json`、`on-app.exit`、`close-on.command/.exit/.log` |
| on 卸载 | 72920 | **0** | `uninstall-on-process-exit.json`、`on-residuals.json=[]` |
| 稳定 off 恢复安装 | 98048 | **0** | `restore-install-process-exit.json`、`restore-install.command/.exit/.log` |

两个 `echo` 是存活 PowerShell 中的 builtin，没有单独进程退出码，本轮未另取 `$?`；其验收依据是独立可见输出及下一 prompt，不伪称 echo 进程 exit 0。校验子进程、WGC 工具与目标应用的退出码各自标注。

**恢复结果 PASS**：

- `D:\CoduxSmoke\off|on` 均不存在，卸载登记与快捷方式清理时均为空；仅保留空父目录及隔离测试证据，不声称机器零残留。
- 原位置 `D:\Program Files\Codux` 用同版本 off 正式包恢复，**529 个 payload 文件**逐一大小/哈希匹配 stage-off，无 Ghostty DLL。`layout-restore`、`final-readback` 均 exit **0**，`final-installed-files.json` 归档完整。
- `HKCU\Software\Codux.InstallDir`、卸载登记版本/路径与桌面/开始菜单快捷方式正确，见 `final-state.json`、`final-shortcuts.json`；稳定 exe 哈希与本轮基线相同。
- **是否触碰用户 Data：否（不读内容、不改、不删，仅取元数据）。** `D:\Program Files\Codux\Data` 的 **594 文件**在 baseline、off 卸载后、恢复前、恢复后、最终的路径/大小/mtime_ns 快照一致，差异 **0**。证据 `data-baseline.json`、`data-post-off-uninstall.json`、`data-pre-restore.json`、`data-post-restore.json`、`data-final.json`、`data-diff.json=[]`。这是元数据一致性，不是内容哈希审计。
- 最终无 Codux 进程，见 `final-state.json`，交付自检再只读复核。恢复版 GUI **NOT_RUN**：用户真实 Data 的离线安全条件仍为原用户门，本轮不启动、不改真实设置。恢复 CLI 之前真实 exit 0 保留，本轮未重跑；原应用历史关闭退出码仍 **UNKNOWN**。

## 5. 精确环境门与仍开放的验收范围

**本轮七项功能没有剩余环境门。** Active 会话下实装 release 可被坐标/键盘/焦点/WGC 方法驱动；前轮仅因 UIA 根节点就要求隔离用户/VM 的推论，不再适用于这七项。若将来会话断开且 WGC 无帧，具体前提是恢复 **Active 图形会话/可访问输入桌面**，不是一概要求新建用户/VM；本轮没有断开态实测，不将旧态猜测为当前事实。

仍保留：

1. **恢复版真实 GUI**：NOT_RUN，仍须用户真实 Data 的离线安全条件；不由本轮隔离功能成功自动解除。
2. **T4.4/G10 整体**：上游许可证原文（Rust 严格 6 闭合／72 开放／3 无声明、uucode 2 份原文）、三平台构建冒烟及正式 CI 仍有缺口；许可证用户签署现状不倒写上游核验为通过。
3. **T4.2**：剩余 10 个完整真实负载场景仍待测试；Desktop 整机性能与长期真实 TUI 仍 NOT_RUN。本轮 echo 不替代这些场景。
4. **其他环境**：Debian 10/Linux 基线与完整 agent 链接、macOS 双架构/可信 XCFramework、真实设备互操作及适用平台/WSL 继续待测试，不计通过。
5. 六条 A3 严格几何 RED、Ghostty 宿主 origin 恢复缺口保持开放，不扩大 v19/v20 例外、不计通过；默认 Alacritty、系统 PTY、固定 1.0.2、500/2000/200k、无新增产品历史落盘不变。
6. T4.3 已按 v25 U10=A 勾选，不改；**T4.4 不勾选、G10 不关闭、T5.1 条件未达、不发布**。本 Work 不构成发布授权或本人签署，也不替代 T5.1 独立确认。

## 6. 交付自检

`E/delivery-check.command/.exit/.log` 与 `E/delivery-check-result.json` 对应以下标准：BODY_PRESENT、指定报告和 JSON 存在、UTF-8/JSON 可读、七项状态及原始证据/配对完整、任务勾选完全不变、保留门槛、Data 元数据差异 0、当前无实例、测试目录不存在和稳定安装登记/快捷方式正确。

**自检只证明交付记录的完整性与最终状态，不等于 T4.4 通过。** 同步文件为本报告、`tasks.md`、`implementation-gaps.md`；历史报告不改，产品代码/Spec/构建产物不改。
