# T4.4 Windows 实装功能补测（completed-with-gaps）

> 2026-12-07，Windows x64，`I:\AI\codux`。在 v25 真机实装授权内执行。有界 UIA 探测未暴露可操作应用控件，**功能链 NOT_RUN，不是全部通过，也不据此判定产品缺陷**。off/on 独立安装、布局、主窗口、正常退出与卸载完成；稳定恢复及 CLI 真实退出码补取完成。T4.4 保持未勾选、G10 保持开放、T5.1 条件未达，不请求发布。

证据根：`target/t44-real-install-functional/`（下称 `E/`）。[结构化结果](../../../../target/t44-real-install-functional/final-status.json) 位于 `E/final-status.json`。历史 [实装冒烟报告](phase4-windows-real-install-smoke.md) 与 `target/t44-real-install-smoke/` 未修改；历史 UNKNOWN 不倒写。

## 1. 验收逐项对应

### 功能矩阵（每项不执行的原因及证据独立保存）

下列 `pending-*` 的 `.exit=NOT_RUN`，不是进程退出码。每项均有同名 `.command/.exit/.log`；注释命令仅记录跳过原因，没有投递输入。

| 功能标准 | 本轮结论 | 运行证据 / 未执行依据 |
|---|---|---|
| off 经 InvokePattern/原生对话框新建项目 | **NOT_RUN** | `uia-off-query` exit 2、`off-uia.json`；`pending-off-new-project`。没有暴露 New Project 控件，未调用 InvokePattern，未打开原生文件对话框。 |
| off 打开真实终端 | **NOT_RUN** | `pending-off-terminal`；依赖项目交互。 |
| off `echo T44_OFF_MARKER` 可见输出 | **NOT_RUN** | `pending-off-echo`；没有执行命令，WGC 仅为欢迎页。 |
| on 新建终端默认实际后端为 Alacritty | **NOT_RUN** | `pending-on-default-backend`；无运行时新建实例证据。未显式预置 `terminalVtBackend`，缺省设置仍不作运行时证明。 |
| 设置 UI 切 Ghostty 并真实保存反馈 | **NOT_RUN** | `pending-on-switch-ghostty`；没有进入设置 UI 或保存。 |
| 新实例实际使用 Ghostty | **NOT_RUN** | `pending-on-new-ghostty`；DLL 哈希与包体布局通过，不等于实例通过。 |
| T3.5 诊断/回退报告表面可读 | **NOT_RUN** | `pending-on-diagnostics`；无诊断 UI/后端实例日志，不能推断回退成功。 |
| on Ghostty `echo` 标记可见输出 | **NOT_RUN** | `pending-on-echo`；没有执行命令。 |
| 切回 Alacritty，另建实例再次实际 Alacritty | **NOT_RUN** | `pending-on-switch-back`；没有切换或新建。 |
| 恢复版 GUI | **NOT_RUN，原有用户门** | `pending-restore-gui`；用户真实 Data 的 update/remote 开启，未修改设置，不启动该 GUI。 |

**UIA 失败用户门已触发**：后续须有用户安排的隔离 Windows 用户/VM 与可靠已安装应用交互条件；本轮不创建新账户/VM、不扩大权限、不重复无效驱动。off UIA 能力前置不满足后，on 仅执行独立安装/启动观察/正常关闭/卸载，功能链及 on UIA 依赖项跳过（`uia-on.exit=NOT_RUN`，预生成命令从未执行）。不使用 core/PTY 夹具代替实装功能验收。

### 其他步骤及准确退出码

所有 `exit` 数字均为实测。控制进程与目标进程退出码分列；主窗口启动控制命令的 0 不能替代应用退出码。

| 步骤 | 状态 / 控制进程 exit | 目标真实退出码 / 对应证据 |
|---|---|---|
| 只读预检、哈希、原布局与 Data 基线 | PASS / `preflight` 0 | `baseline-state.json`、`baseline-shortcuts.json`、`baseline-installed-files.json`、`data-baseline.json`；无 GUI 实例，测试 off/on 目录不存在，稳定 529 文件匹配。 |
| off 安装 | PASS / `install-off` 0 | 安装器 **0**，PID 133760；`install-off-process-exit.json`、`install-off-state.json`。 |
| off 529 文件布局 | PASS / `layout-off` 0 | `off-installed-files.json`；每文件大小/哈希匹配 stage-off。 |
| off 隔离启动 / 捕获欢迎页 | PASS（仅窗口）/ `launch-off`、`capture-off` 均 0 | 应用 PID 74232、创建时间 1796655936.7491376、HWND 84087806、exe=`D:\CoduxSmoke\off\Codux.exe`；`off-process.json`、隔离启动日志、`off-welcome.png`。此时应用退出码待关闭。 |
| 首次 UIA 前置守卫 | **失败保留** / `uia-off` **1** | DateTime epoch 时区转换使创建时间比较失败，在 FromHandle 前中止；没有输入。原 `uia.ps1`、命令和日志原样保留。 |
| 正确时间核验后的两轮 UIA 查询 | **LIMITATION** / `uia-off-query` **2** | `uia-query.ps1`、`off-uia.json`：PID/exe/创建时间和 UIA root PID 均核验；两轮各 1 根节点，0 可操作应用元素。2 是能力不可用的驱动状态，不是 Codux 退出码。 |
| off 正常关闭 | PASS / `close-off` 0 | 应用真实 **0**，`off-app.exit`；身份复核后 WM_CLOSE，psutil 等待退出。 |
| off 自带卸载及残留 | PASS / `uninstall-off` 0 | 原卸载器真实 **0**，PID 107572；`uninstall-off-process-exit.json`、`off-uninstall-state.json`、`off-residuals.json=[]`。 |
| on 安装 / 541 文件与 DLL 核验 | PASS / `install-on`、`layout-on` 均 0 | 安装器真实 **0**，PID 126936；`install-on-process-exit.json`、`on-installed-files.json`。 |
| on 隔离启动 / 捕获欢迎页 | PASS（仅窗口）/ `launch-on`、`capture-on` 均 0 | 应用 PID 132064、创建时间 1796656064.8453195、HWND 42146806、exe=`D:\CoduxSmoke\on\Codux.exe`；`on-process.json`、隔离启动日志、`on-welcome.png`。没有后端运行时证明。 |
| on 正常关闭 | PASS / `close-on` 0 | 应用真实 **0**，`on-app.exit`；身份复核后 WM_CLOSE，psutil 等待退出。 |
| on 自带卸载及残留 | PASS / `uninstall-on` 0 | 原卸载器真实 **0**，PID 133832；`uninstall-on-process-exit.json`、`on-uninstall-state.json`、`on-residuals.json=[]`，含 DLL 移除。 |
| 恢复前只读核验 | PASS / `restore-preflight` 0 | 原位置 529 文件仍匹配、Data 相对本轮基线差异 0，`data-pre-restore.json`。 |
| 稳定恢复 / 布局 | PASS / `restore-install`、`layout-restore` 均 0 | 安装器真实 **0**，PID 133848；`restore-install-process-exit.json`、`restore-installed-files.json`，529 文件匹配 stage-off。 |
| 恢复 CLI `--version` 补取 | **PASS** / `restore-cli` 0 | CLI 原进程真实 **0**，PID 127356；`restore-cli-app.exit`、`restore-cli-process-exit.json`；stdout=`codux 2.1.5`，stderr 空。不是恢复 GUI 冒烟。 |
| 恢复登记/快捷方式/Data/无进程 | PASS / `restore-verify` 0 | `final-state.json`、`restored-shortcuts.json`、`data-post-restore.json`、`data-diff.json=[]`；594 个 Data 文件路径/大小/mtime 全程及恢复安装前后差异均 0。 |
| 结构化结果与 NOT_RUN 归档 | `finalize` 0 | `final-status.json`、全部 `pending-*` 配对；包含真实退出码、历史 UNKNOWN 和用户门。 |
| 交付自检 | 见 `delivery-check.command/.exit/.log` | `delivery-check-result.json`；仅检验交付、证据配对、UTF-8、台账勾选不变和最终只读状态，不把自检通过等同 T4.4 通过。 |

## 2. 输入身份、隔离与命令规范

### 逐一 SHA-256 核验

| 对象 | SHA-256 |
|---|---|
| off 正式安装包 `target/t44-release-smoke/installers/windows-off/codux-2.1.5-windows-x86_64off-setup.exe` | `4F44CF596C43FCB3CDECE00C059D5B4E8F8E5269D1F9013E6631BC072C13A79D` |
| on 正式安装包 `target/t44-release-smoke/installers/windows-on/codux-2.1.5-windows-x86_64on-setup.exe` | `6634573A3A098BD3EC65E2E6137088576D47F6A165E39603B423B4346BCEFE06` |
| on 实装 `ghostty-vt.dll` | `AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6` |
| off/on 自带及稳定恢复的 `Uninstall.exe` | `6DD1B54EA1E9BF86BE199A085E132057B58C0C34611B62F5422EFD98E2C57246` |
| 既有 WGC `target/t36-product-split-eef6f4d9-993c-4e41-ab46-9f9dde7e7a0d/capture_hwnd.exe` | `29C2931F186908E75A3D0FB425996E212E7503C82C9B3863BEFC3B1C1C921392`（预检读出并在使用前对照，未重编译） |

运行入口为 `python E/run.py <name>`，实际调用 `powershell.exe -NoProfile -NonInteractive -Command <记录命令及异常处理包装>`。入口拒绝覆盖已有 `.exit`，显式设置 Console OutputEncoding 和 `$OutputEncoding` 为 UTF-8；Python 文件写入也显式 UTF-8。截图/raw 为原生数据格式。本轮未导出新的 reg 文件。失败和跳过记录不被成功记录覆盖。

安装/卸载核心命令分别为：

```text
codux-2.1.5-windows-x86_64off-setup.exe /S /D=D:\CoduxSmoke\off
D:\CoduxSmoke\off\Uninstall.exe /S
codux-2.1.5-windows-x86_64on-setup.exe /S /D=D:\CoduxSmoke\on
D:\CoduxSmoke\on\Uninstall.exe /S
codux-2.1.5-windows-x86_64off-setup.exe /S /D=D:\Program Files\Codux
D:\Program Files\Codux\Codux.exe --version
```

`/D` 始终最末，带空格的 NSIS 目录参数整体作为最末尾命令行传入，InstallDir 回读确认没有误装到 `D:\Program`。安装器与卸载器使用 `Start-Process -PassThru`，立即保留原进程 `.Handle` 后有界 `WaitForExit(120000)`，再 `WaitForExit()` 和读取非空 `ExitCode`。CLI 同法，超时界限 30 秒。没有使用空 `Get-Process.ExitCode` 或控制命令 0 替代。卸载器所记为自带原进程的真实退出码；NSIS 内部复制/子阶段不另声称取得退出码，实际删除状态单独回读。有超时则停止并报告，不强杀；本轮没有超时。

每次卸载前核验自带卸载器哈希、共享登记 owner 和无 Codux 实例，仅 `/S`，不传删除 Data 选择，静默数据删除默认 NO。没有手工递归删除补救。卸载后测试目录、两共享登记键和两快捷方式均移除，原位置产品和 Data 仍存在。

启动只限 `D:\CoduxSmoke\off|on`，启动前确认 exe 邻接无 Data。HOME/USERPROFILE/APPDATA/LOCALAPPDATA/TEMP/TMP 及其他公共数据目录指向 `E/off-profile/`、`E/on-profile/`；预置隔离 `appdata/Codux/settings.json` 禁用 update/remote/WSL/pet/AI 自动记忆；HTTP/HTTPS/ALL_PROXY 指向 `http://127.0.0.1:9`。`terminalVtBackend` 未预置。环境记录见 `*-launch-environment.json`，设置及运行日志均在隔离 profile。没有注入历史捕获环境，没有终端命令输入或持续历史录制。两 profile 的 `state.json` 均 `{}`（`finalize.log`），无项目创建证据；测试目录未生成邻接 Data，卸载后目录不存在。

## 3. UIA 探测方法与边界

使用系统 Windows PowerShell 的内置 `UIAutomationClient`、`UIAutomationTypes`，未安装/下载依赖。对已核验 PID、创建时间、exe、HWND 使用 `AutomationElement.FromHandle`，再核验 UIA root 的 ProcessId；查询 `RawViewWalker`、Name/ControlType/ClassName/AutomationId/Enabled/Offscreen 和支持的 Patterns。上限 300 节点、12 层，两轮之间等待 3 秒；首轮查询用于触发可能的无障碍激活，再检查第二轮，均未截断。

实际两轮各只有：`Name=Codux`、`ControlType.Window`、`Class=Zed::Window`、enabled=true、offscreen=false；支持 `WindowPatternIdentifiers.Pattern`、`TransformPatternIdentifiers.Pattern`，没有子元素，没有应用级 InvokePattern/ValuePattern/SelectionItemPattern。欢迎页 WGC 明确可见 New Project、Open Project、Settings 等视觉按钮，但 UIA 未暴露它们。**可见图像不等于可操作控件，不用视觉坐标替代。** 本地 `apps/desktop/src` 与本机 gpui_windows 源码的只读定向查询未发现可用无障碍开关；不据此宣称所有平台永不支持 UIA。

首次 `uia-off` 的创建时间守卫因 PowerShell `[datetime]'1970-01-01Z'` 时区 Kind 转换失败，exit 1，在实际 UIA FromHandle 前已停。保留原脚本及失败记录，未重启应用；新 `uia-off-query` 使用 `DateTimeOffset.ToUnixTimeMilliseconds()`，确认与 psutil 创建时间相差小于 0.02 秒后才查询。正确查询的 exit 2 是明确能力限制。没有向根 Window/Transform 模式强行当作 New Project 调用，没有坐标点击、焦点断言、键盘投递或无限重试。原生对话框链因入口不可达，未执行。

两套 WGC 在各自核验过身份的窗口上完成，原工具内部各保留 2 帧同一欢迎页，图像位于 `off-welcome.png`、`on-welcome.png`；非黑像素与 identity match 在 `capture-*.log`。不是 echo 输出或后端诊断的证据。两应用关闭用 WM_CLOSE，经 psutil 正确获取原进程真实退出码 0；未强杀。

## 4. 稳定恢复与最终状态

恢复至 `D:\Program Files\Codux`，off 的 529 个 payload 大小/哈希匹配，无 `ghostty-vt.dll`。恢复 Codux.exe 哈希为 `D069D29E0A0D4CA4A163799B182E42D0E0A20A5F8AC061E87A391EE6504A7C3F`，与本轮基线一致；不声称回滚到更早一次安装的原始二进制。

回读登记：`HKCU\Software\Codux.InstallDir`、`HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Codux` 的 InstallLocation、DisplayIcon、UninstallString、DisplayVersion 正确。桌面 `C:\Users\Bry\Desktop\Codux.lnk` 与开始菜单 `C:\Users\Bry\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Codux\Codux.lnk` 均指向稳定 Codux.exe、参数空。快捷方式由安装器重建，不要求字节哈希不变。

用户真实 `D:\Program Files\Codux\Data` 只取元数据，不读取数据库内容、不修改/删除设置。`data-baseline.json`、`data-pre-restore.json`、`data-post-restore.json`、`data-final.json` 中 594 个文件的相对路径/大小/mtime 比较差异 **0**；这不是内容逐字节审计，未把元数据结论扩大为内容哈希证明。

恢复 GUI **NOT_RUN**，没有重启用户真实应用。**历史原应用关闭真实退出码 UNKNOWN 保持 UNKNOWN**。本轮仅补取安全 `--version` 的新进程真实退出码 **0**，输出 `codux 2.1.5`；不更改前轮报告或其空退出码文件。最终无 Codux 进程，off/on 测试安装目录及 DLL 不存在。空父目录 `D:\CoduxSmoke` 与本轮隔离证据/profile 有意保留，不伪称机器零残留。

## 5. 交付、自检与保留门槛

- 交付：本报告、`E/final-status.json`；同步 `tasks.md` 和 `implementation-gaps.md` 的当前横幅/T4.4/G10 状态。`E/delivery-check-result.json` 对应文件存在、正文、UTF-8、证据配对、全部任务勾选不变、Data 差异 0 和当前无实例/登记/快捷方式。其通过只代表本轮记录自检，不代表完整功能验收。
- 功能 NOT_RUN 九项、恢复 GUI NOT_RUN 一项；UIA 能力 LIMITATION。后续交互条件明确为**隔离 Windows 用户/VM 的用户门**，不是产品缺陷结论，也不因启动/安装/卸载通过而消除。
- T4.4 未勾选，G10 开放，T5.1 条件未达，不请求发布；T4.3 已按 v25 U10=A 勾选，本轮不改其他勾选、不关闭其他门。
- 上游许可证原文（Rust 严格 6 闭合／72 开放／3 无声明、uucode 两份）、三平台构建冒烟/正式 CI、Linux/Debian 10/macOS/真实设备/WSL、T4.2 剩余 10 场景仍待测试/用户门，未计通过。六条 A3 严格 RED、Ghostty origin 恢复缺口保留。默认 Alacritty、系统 PTY、固定 1.0.2、500/2000/200k、无新增历史落盘不变。
- 本轮没有下载、联网安装依赖、重建产品或 native、正式 CI、强杀、提交、推送、签名、凭据/付费或发布；没有修改产品代码、测试断言、Spec 行为或用户真实数据。隔离禁网设置/代理与操作命令为离线边界证据，未进行系统级抓包，不声称审计所有后台网络流量。

**本轮有界补测与恢复记录完成，功能验证仍有缺口，不请求或宣称验证方接受。**
