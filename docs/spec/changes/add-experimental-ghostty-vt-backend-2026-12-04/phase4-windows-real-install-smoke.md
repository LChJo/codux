# T4.4 Windows 真机实装冒烟报告（completed-with-gaps）

> 2026-12-07，Windows x64，工作区 `I:\AI\codux`。依据 v25 真机实装授权执行。**不是全部通过**：真实安装、包文件核对、主窗口启动、off/on 正常退出和卸载已执行；终端行为/后端切换未完成，恢复版 GUI 未启动。T4.4 不勾选、G10 不关闭，不发布。

## 1. 结论和验收逐项对应

所有运行证据根目录：`target/t44-real-install-smoke/`（下文简称 `E/`）。每项操作的准确 PowerShell 源命令见同名 `.command`，实际控制进程退出码见 `.exit`，UTF-8 输出见 `.log`。执行入口为 `python E/run.py <name>`；此入口实际调用 `powershell.exe -NoProfile -NonInteractive -Command <记录的命令及异常处理包装>`，拒绝覆盖已有操作的 `.exit`。表内 0/1 是观察值，不把 `UNKNOWN`、`NOT_RUN` 或消息投递成功算作功能通过。

| 用户步骤/标准 | 结论 | 对应运行证据（均在 E/） |
|---|---|---|
| 1. 两包哈希、登记键/快捷方式和文件基线 | 完成；保留首次基线命令失败 | `baseline` exit **1**：活跃数据库读锁；哈希、注册表导出和快捷方式快照在失败前已完成。`baseline-inventory` exit **0**：产品文件哈希、Data 仅元数据，1125 文件（594 个 Data 文件）。见 `baseline-state.json`、`baseline-files.json`、两份 `.reg`。 |
| 2.a off 真实安装/布局 | 通过 | `install-off` exit **0**；`layout-off` exit **0**，529 个 payload 文件逐一大小/SHA-256 匹配正式 stage-off，另有实际生成的 Uninstall.exe。 |
| 2.b off 主窗口/存活 | 已观察；首次驱动失败保留 | `launch-off` exit **1**（应用已启动，前台焦点断言失败，无键盘输入）；`readback-off` exit **0**（Responding=true）；`capture-off` exit **0**，WGC 图像确认为欢迎页。PID 130300，HWND 25695778，exe 路径为真实安装目录。 |
| 2.c off 终端执行简单命令/输出 | **NOT_RUN，不计通过** | `off-newproject` 控制命令 exit **0**仅代表向归属已核验窗口投递点击和完成捕获；前后画面相同，未建立项目/终端交互。`pending-off-terminal.exit=NOT_RUN`。没有执行 echo 命令。 |
| 2.d off 正常关闭 | 通过 | `close-off` exit **0**；WM_CLOSE 后由 psutil 等待得到应用真实退出码 **0**（`off-app.exit`）。未强杀。 |
| 3. off 自带卸载及残留 | 通过 | `uninstall-off` exit **0**；`off-uninstall-state.json`、`off-residuals.json=[]`：测试安装目录、共享登记键、桌面/开始菜单快捷方式均已移除；原安装及 Data 仍存在。 |
| 4.a on 真实安装/DLL/布局 | 通过 | `install-on` exit **0**；`layout-on` exit **0**，541 文件匹配正式 stage-on；DLL 大小 2,574,336 B、哈希匹配固定值。 |
| 4.b on 主窗口/存活 | 通过窗口启动子项 | `launch-on` exit **0**；实际启动 PID 110440、HWND 91362294，启动阶段日志完整，WGC 欢迎页可见。应用退出码在关闭时另取，不以启动控制命令的 0 代替。 |
| 4.c 默认实际 Alacritty、设置切 Ghostty、新建实例/诊断/命令、切回 | **NOT_RUN，不计通过** | `pending-on-backend.exit=NOT_RUN`。依赖可靠 UI 交互；off 驱动未完成此条件，因此停止这条依赖链。没有切换设置、没有新建或诊断实际 VT 实例。隔离设置中显式预置的 `alacritty` **不是**未配置默认值或实际后端的证明；DLL 存在也不是 Ghostty 引擎实例证据。 |
| 4.d on 正常关闭 | 通过 | `close-on` exit **0**；应用真实退出码 **0**（`on-app.exit`），未强杀。 |
| 5. on 自带卸载及残留 | 通过 | `uninstall-on` exit **0**；`on-uninstall-state.json`、`on-residuals.json=[]`：DLL、包文件、目录、共享登记键、快捷方式均移除。 |
| 6.a 恢复原位置稳定安装、文件/登记/快捷方式 | 完成 | `restore-preflight` exit **0**；`close-original` 控制进程 exit **0**（原应用退出码 **UNKNOWN**，详见 §5）；`restore-install` 安装器真实 exit **0**；`restore-verify` 中布局检查匹配 off 的 529 文件，登记/快捷方式回读正确。Data 安装前后元数据差异 **0**。 |
| 6.b 恢复版启动 | **部分完成，不是 GUI 冒烟通过** | `Codux.exe --version` 实际输出 `codux 2.1.5`，但 CLI 真实退出码 **UNKNOWN**。`restore-verify.exit=0` 只是 PowerShell 控制进程状态，不能证明该 CLI exit 0。`pending-restore-gui.exit=NOT_RUN`；当前没有 Codux GUI 进程。 |
| 7. 报告和命令归档 | 已交付 | 本文件；`final-status.json`；最终 `report-check-utf8.command/.exit/.log` 检查文件存在、证据配对及最终只读状态，不代表完整产品冒烟通过。首次 `report-check` exit **1** 的编码失败证据保留。 |

初期只读能力探测已从本 Work 实际工具回执归档为 `probe-*.command/.exit/.log`，没有重新执行；表格/JSON 显示格式规范化处在日志中注明。`probe-environment` exit 1 是未安装 `pwsh`，实际执行使用可用的 Windows PowerShell。不得据此推断产品失败。

首次报告自检 `report-check` exit 1：Windows PowerShell 向 Python stdin 管道输出中文断言字符串时使用默认 ASCII `$OutputEncoding`，日志出现 `AssertionError: ???`。报告和外部安装状态未因此改变；保留原命令/日志。只读重验使用显式 UTF-8 的 `report-check-utf8`，没有重复安装、卸载、关闭或启动已完成目标。

## 2. 输入身份与前置状态

未下载、未重新构建 native 或产品，使用已经构建的正式 NSIS 包。`Get-FileHash -Algorithm SHA256` 实测：

| 输入 | SHA-256 |
|---|---|
| `target/t44-release-smoke/installers/windows-off/codux-2.1.5-windows-x86_64off-setup.exe` | `4F44CF596C43FCB3CDECE00C059D5B4E8F8E5269D1F9013E6631BC072C13A79D` |
| `target/t44-release-smoke/installers/windows-on/codux-2.1.5-windows-x86_64on-setup.exe` | `6634573A3A098BD3EC65E2E6137088576D47F6A165E39603B423B4346BCEFE06` |
| on 实装目录 `ghostty-vt.dll` | `AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6` |

先读取既有 `target/t44-release-smoke/registry-before.log`（UTF-16），定位两个 HKCU 键；随后导出**当前**登记键至 `registry-baseline-0.reg`、`registry-baseline-1.reg`（reg.exe 原生格式，两个 reg export 真实 exit 0）。日志和命令本身为 UTF-8。

基线：`D:\Program Files\Codux`，2.1.5，Publisher duxweb；桌面和开始菜单快捷方式均指向原位置；一个原有活跃实例 PID 70852，窗口 Codux；`D:\CoduxSmoke\off`、`D:\CoduxSmoke\on` 均不存在，未覆盖已完成的冒烟目录。

首次递归哈希到 `Data\state-cache.redb` 时遇到活跃读锁，`baseline.exit=1` 原样保留。后续**只补齐只读文件基线**，未重复安装、导出或覆盖基线：产品文件核对哈希，Data 仅记录路径、长度和修改时间，不读取数据库内容。原实例一直保留到恢复原位置之前。

## 3. 实际命令、运行及退出码

下面是实际外部操作的核心命令，完整守卫、等待和回读语句在对应 `.command`。`/D` 始终是 NSIS 命令行最后一项。

```text
# install-off（安装器 0）
...\codux-2.1.5-windows-x86_64off-setup.exe /S /D=D:\CoduxSmoke\off
# 实际启动（首次启动控制命令 1；应用后续正常退出 0）
D:\CoduxSmoke\off\Codux.exe
# close-off：核验 PID/创建时间/exe 后 PostMessageW(WM_CLOSE)，等待应用退出 0
# uninstall-off（自带卸载器原进程 0）
D:\CoduxSmoke\off\Uninstall.exe /S

# install-on（安装器 0）
...\codux-2.1.5-windows-x86_64on-setup.exe /S /D=D:\CoduxSmoke\on
# launch-on（启动控制命令 0；应用后续正常退出 0）
D:\CoduxSmoke\on\Codux.exe
# close-on：核验 PID/创建时间/exe 后 PostMessageW(WM_CLOSE)，等待应用退出 0
# uninstall-on（自带卸载器原进程 0）
D:\CoduxSmoke\on\Uninstall.exe /S

# close-original：Get-Process 校验基线 PID/路径，CloseMainWindow，等待退出
# restore-install（安装器 0）
...\codux-2.1.5-windows-x86_64off-setup.exe /S /D=D:\Program Files\Codux
# restore-verify：仅 CLI 模式，不初始化 GUI/runtime
D:\Program Files\Codux\Codux.exe --version
```

安装器使用 `Start-Process -PassThru` 和有界等待读取其实际退出码。卸载仅通过各自**实际安装目录自带**的 `Uninstall.exe /S`，先校验 SHA-256 `6DD1B54EA1E9BF86BE199A085E132057B58C0C34611B62F5422EFD98E2C57246`、登记 owner 与该目录无运行实例；`Start-Process -Wait -PassThru` 后回读残留。所记卸载器退出码是原进程实际值；NSIS 复制到临时路径的内部阶段没有另行声称取得独立退出码，最终删除状态有单独实测证据。静默数据删除提示默认 NO；未传入删除 Data 的选择。

恢复到带空格的原位置时，`ArgumentList '/S',"/D=$dest"` 生成的 `/D=D:\Program Files\Codux` 是 NSIS 最末尾目录参数，不在后面附加任何参数；实际 InstallDir 回读确认完整路径，未误装到 `D:\Program`。

### 应用隔离与 GUI 证据

off/on 启动时把 HOME、USERPROFILE、APPDATA、LOCALAPPDATA、TEMP/TMP 等指向 `E/off-profile/`、`E/on-profile/`；预置隔离 `appdata/Codux/settings.json`，禁用更新、remote、WSL、pet 和 AI 自动记忆，HTTP/HTTPS/ALL_PROXY 指向不可用的本地代理。未注入历史捕获环境、未复用会持续录制终端输出的旧驱动。启动时实装目录还没有 Data，故隔离 APPDATA 的已有设置被采用；启动日志实际位于该隔离目录。

窗口存在性、标题、路径和响应有进程回读证据。普通 PrintWindow 路径得到黑图（`off-window-readback.png`），**不算渲染通过**；随后仅对归属已核验的欢迎页使用既有 `capture_hwnd.exe`（不重编译）进行 Windows Graphics Capture。`off-startup-wgc.png`、`on-startup.png` 均可见实际欢迎页；捕获日志记录 PID、创建时间、exe、HWND identity match 和非黑像素。未捕获任何用户终端历史。

`launch-off` 的焦点断言失败后没有再次启动 off，没有向当前全局前台窗口输入。只读回读证实已经启动的实例正常；后续仅向该 HWND 投递一次 New Project 点击。传输成功不能证明 UI 动作成功：捕获前后 FNV 同为 `6156669768aa7fba`，应用仍为未选项目的欢迎页，`off-profile/appdata/Codux/state.json={}`。没有发送 echo，也没有以额外 core/PTy 夹具替代已安装应用内的终端操作。停止这条交互依赖链后，off 清理和 on 独立安装/启动/卸载仍可执行。

## 4. 注册表、快捷方式与残留

两个准确登记键：

- `HKCU\Software\Codux`（InstallDir）
- `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Codux`

| 状态 | InstallDir / InstallLocation | DisplayIcon / UninstallString | EstimatedSize |
|---|---|---|---:|
| 基线 | `D:\Program Files\Codux` | 原位置 Codux.exe / Uninstall.exe | 264598 |
| off 安装后 | `D:\CoduxSmoke\off` | off 目录对应文件 | 265164 |
| off 卸载后 | 两键不存在 | 不存在 | — |
| on 安装后 | `D:\CoduxSmoke\on` | on 目录对应文件 | 267860 |
| on 卸载后 | 两键不存在 | 不存在 | — |
| 稳定恢复后 | `D:\Program Files\Codux` | 原位置 Codux.exe / Uninstall.exe | 265164 |

存在登记时 DisplayName=Codux、DisplayVersion=2.1.5、Publisher=duxweb、NoModify=1、NoRepair=1；QuietUninstallString 为对应 Uninstall.exe 加 `/S`。恢复快照 `restored-state.json` 保留全部读出字段。

快捷方式准确路径：

- `C:\Users\Bry\Desktop\Codux.lnk`
- `C:\Users\Bry\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Codux\Codux.lnk`

off 安装时原登记已存在，NSIS 非 fresh 分支只更新开始菜单；桌面仍指向原安装，这是实测结果，不伪称两者均指向 off。off 卸载删除两个共享快捷方式。on 此时为 fresh，二者均指向 on；on 卸载再次移除。恢复时为 fresh，二者均重新指向 `D:\Program Files\Codux\Codux.exe`，参数为空。快捷方式文件本身是重建的，哈希不与基线逐字节一致。

卸载后两个测试目录均不存在（含 on 的 DLL），没有手工删除补救。`D:\CoduxSmoke` 空父目录仍保留；不把它隐瞒为“机器零残留”。证据目录、隔离测试配置/诊断数据库和欢迎页捕获有意保留供复核；它们不属于生产用户数据，也不含本次未运行的终端输入/输出历史。未删除 `%APPDATA%` 或原安装 `Data`。

## 5. 稳定恢复与准确限制

恢复前先核对原目录全部非 Data 基线文件，差异 **0**（`restore-preflight`），确认 off/on 操作未改动原产品文件。随后只向基线原实例发送正常关闭。它已退出且未强杀，但本次 PowerShell `Get-Process` 对象的 ExitCode 读出为空：**原应用真实退出码 UNKNOWN**，不能用 `close-original.exit=0` 替代。

原位置以 feature-off 正式包恢复，安装器 exit **0**。`restore-installed-files.json` 的 529 个 payload 文件与已核验 stage-off 全部匹配，恢复后的 Codux.exe SHA-256 为：

`D069D29E0A0D4CA4A163799B182E42D0E0A20A5F8AC061E87A391EE6504A7C3F`

没有 ghostty-vt.dll；登记及快捷方式正确，原安装被保留。相对基线的产品内容差异为：Codux.exe、Uninstall.exe、settings 国际化资源、wrapper helper 共 **4 个更新文件**，新增 SBOM.json 和 THIRD-PARTY-NOTICES.txt 共 **2 个文件**（`restored-product-diff.json` 的 10 行是 4 对旧/新加 2 个新增，不是 10 个变化文件）。这是同版本正式 off 包恢复，不是原二进制的逐字节回滚。

恢复安装前后 Data 路径/长度/修改时间比较差异 **0**（`data-pre-restore.json`、`data-post-restore.json`）。此结论限于安装器前后，不把原应用正常关闭可能引起的用户状态更新说成“全程零写入”。没有对生产输入/输出历史作持久化操作。

原位置自身 `Data/settings.json` 中 `update.enabled=true`、`remote.isEnabled=true`、wslEnabled=false。源码 `crates/codux-runtime-live/src/runtime_paths.rs` 的候选顺序是 exe 邻接 Data 优先于 APPDATA，且 Data 已有设置；仅传隔离 APPDATA 不能确保恢复 GUI 离线。未擅改这些现有设置，未做恢复 GUI 启动，也没有捕获原用户项目画面。最终稳定安装存在，但 GUI 不运行，**不能声称恢复版 GUI 冒烟通过或现场证明全部功能可用**。

安全 CLI 模式 `--version` 在 main 参数处理阶段就返回，不初始化 GUI/runtime，实际输出 `codux 2.1.5`（`restore-version-stdout.log`），stderr 为空。此次 Start-Process/WaitForExit/Refresh 后 ExitCode 也为空，原始 `restore-cli-app.exit` 留空状态保留；随后 `exit $null` 使 PowerShell 控制命令返回 0，不能当作 CLI 真正返回 0，也不能把未执行到的后续断言算通过。**CLI 真实退出码 UNKNOWN；未为补取退出码重复启动这个已完成目标。** 最终只读检查对既有 stdout 做内容核对，并明确保持此缺口。

## 6. 开放项及范围约束

1. off 真实终端 echo 输出未验证；on 默认实际 Alacritty、Ghostty 设置保存/新建实际实例/诊断/echo/切回未验证，均 NOT_RUN。须有可靠的已安装应用交互条件后补测，不能以本报告的包体和启动证据替代。
2. 恢复版 GUI 待离线安全条件明确后补测；原应用关闭和恢复 CLI 两个真实退出码未捕获，保持 UNKNOWN，不重写为 0。
3. `baseline` exit 1、`launch-off` exit 1、黑图和无 UI 动作响应均保留。它们属于本次测量/驱动限制，不能直接定性为产品功能缺陷，也不允许据此宣称全绿。
4. 本次没有 Safety Net 拦截；没有绕过安全决定，没有强杀、手动删除安装目录/用户数据、联网下载、重建、CI、签名、提交、推送或发布。
5. 本 Work 仅新增本报告和证据目录内的一次性脚本/日志，不修改产品代码、测试断言、tasks.md、implementation-gaps.md 或 Spec。台账由后续 Work 处理；T4.4/G10 不变。
6. 其他阶段和六条 A3 RED、Ghostty origin 恢复限制、T4.2 剩余场景、Linux/macOS/设备待测项均未重验，不计通过。本次也不处理许可证材料或发布确认。

**本次实装操作与证据报告完成，但完整 T4.4 实装冒烟尚有缺口；不请求或宣称验证方接受，不构成发布授权。**
