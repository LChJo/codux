# T4.2 Windows 离线交互补测收口（层85定向补充）

日期：2026-12-08（Asia/Shanghai）。工作区：`I:\AI\codux`。**结论：completed-with-gaps；T4.2/T4.4 不勾选，G9/G10 开放，T5.1 条件未达，未发布。**

证据根：`target/t42-windows-interactive-supplement/`，下称 `E/`。结构化结果：`E/final-status.json`。这是执行与交付自检结论，不宣称独立验收方接受。

## 1. 中断接续、盘点与隔离

源 Work 在已有 marks/effects 取证后于 MODEL 阶段 `assistant_error` 中断，随后 `verification_file_missing`；报告和 final-status 当时不存在，不把该失败改写为成功。本轮先只读盘点后接续，不整体重放：

- `E/supplement-inventory.json` 收录接续前全部 **1388 个文件**（含 app/profile/raw 帧等嵌套文件，不等同于64个逻辑取证入口）。四份 Markdown 与各自 `*.baseline` **字节级一致**，没有源 Work 已写入的台账增量，也没有图片/字体专用驱动证据。原进程 PID **124476**、创建时间和路径匹配；继续使用该隔离实例，没有重新启动或重新创建项目。
- 当前只读会话查询 `display-context-supplement.command/.exit/.log`：真实 exit **0**，session=1、Active(0)、input_desktop=Default、remote_session=false、DWM composition=true。`supplement-current.*` 的动态 WGC exit **0**，可见既有终端；不重复 UIA 路线。
- `supplement-preflight-r2.command/.exit/.log`、`supplement-preflight.json`：现场逐一核验 **541 个 feature-on release 文件**与 `build-identity.json` 一致。EXE 为 `3BD589F8E1430EEA13CEA62A3D1AD49F6ABAC2426043C1BCA926578333AE9EC0`；唯一 Ghostty 模块路径为 `E/app/ghostty-vt.dll`。设置选择 Ghostty、真实模块加载、单一终端 runtime attach/首输出交叉关联，不以 DLL 文件存在或偏好单独冒充后端证明。
- 固定 Ghostty **1.0.2** DLL 测前和收尾（含固定原件）SHA-256 均为 `AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6`。无重建、无 native 改动。
- **隔离生效**：现场读取原进程环境与 `on-launch-environment.json` 逐项相符（Windows 环境键按不区分大小写比较）。HOME/USERPROFILE/APPDATA/LOCALAPPDATA 等均位于 `E/on-profile/`；EXE 邻接 `E/app/Data` 不存在。runtime 日志和设置位于隔离 APPDATA。禁用 update/remote/WSL/AI 自动记忆，代理指向本机不可用端口；无 capture/replay/observe 环境注入。未读写用户真实 settings/Data 内容。
- 原终端 identity：`gpui-term-2c54c960-0bc8-51d8-aa24-ca51860f554b-47e20406-2b23-462a-b598-2a02ebe3fc6c`。每项补充操作复用 `drive.py` 的 exe/PID/创建时间/HWND owner 守卫；命令投递前点击目标 pane 并匹配 runtime 焦点。截图是 WGC，不是产品历史捕获。合成测试负载仅来自既有 `payload.ps1`。

## 2. 计数口径与12场景结果

**完整清单：2 PASS／2 部分（PARTIAL）／1 已知差异（DIFFERENCE）／7 NOT_RUN。** 其中场景10为前次有效结果保留；本轮四个目标场景3/5/8/9为 **1 PASS／2 部分／1 已知差异**。相较原1通过、1差异、10待测试，仅场景3升为Windows范围通过；其余9项仍未完整通过（2部分＋7未运行）。部分不计通过，场景8的局部进展不抵消六条几何 RED。

| # | 原清单 | 当前状态 | 对应运行证据与仍缺子项 |
|---:|---|---|---|
| 1 | Claude Code alt-screen handoff | NOT_RUN | 既有本地 `--help` 与 core 夹具保留，见[原回归报告](phase4-realworkload-regression.md) §3、§5。仍需用户安排真实 Claude 交互、alt-screen/远端移交及主屏返回；origin 未证拒绝不算恢复通过。本轮未调用模型。 |
| 2 | Codex 标题 spinner / OSC 9;4 | NOT_RUN | 原帮助启动、进度夹具不升格；需用户安排真实 turn/标题与进度输出或可离线运行的真实会话。没有凭据/模型调用。 |
| 3 | OSC 133 跳转 | **PASS（Windows Desktop）** | 复用 `marks-long-output.*`、`marks-long-up1..up6.*` 及各自 `-frame.* / -runtime.json / .png`；七个块各26行，共182行，另有 DONE。Win+Up 截图顶部依次为 MARK_06→05→04→03→02→01；`marks-long-down1-frame.png` 顶部返回 MARK_02。`marks-queued-up1/up2-frame.png` 为06→05；`marks-bottom.png` 可见末尾DONE和prompt。相关入口 exit **0**；未重新发 marks。范围仅此真实PowerShell/PTY/Desktop键盘跳转，不替代AI应用或其他平台。 |
| 4 | DEC 2026 / 2031 | NOT_RUN | 原同步输出/主题协议夹具保留；缺少相应真实 TUI 的同步帧及主题切换呈现负载，不安装新工具。 |
| 5 | OSC52 / BEL / 通知 | **部分：发送已证，三种效果均未接受** | 复用 `effects-output.* / effects-active-output.*`（exit 0）、`effects-frame.png / effects-active-frame.png`，可见SENT及下一prompt。剪贴板退避重试仍受观察驱动权限限制，见§3。截图没有捕获通知，未观测声音，不把发送成功计作效果通过。 |
| 6 | kitty 应用 nvim / helix | NOT_RUN | 原PATH无nvim/hx/helix；需用户提供已安装编辑器与离线项目，验证键入/修饰键/退出恢复。本轮未下载或安装。 |
| 7 | IME | NOT_RUN | 需真实Windows中英文IME候选窗、组合与提交；WM_CHAR合成输入和既有`ime_*`夹具均不替代真实IME。 |
| 8 | 宽字符 / Nerd Font | **DIFFERENCE，交互子项部分补齐** | `supplement-font-output.* / -frame.png`、`supplement-font-select.* / -selection.png`：中文、U+F120/U+E0B0/U+F015三个可辨识图标无tofu，整行选区高亮可见；操作符独立呈现符合既有禁合字策略。`supplement-font-copy.*`已投递复制键，但`font-clipboard-readback.json`仍为访问拒绝，复制内容不计通过。复杂TUI连续编辑/reflow、精确fallback字体来源仍未证；六条A3严格RED保持开放，未重跑、不改判。 |
| 9 | 内联图片 | **部分** | `supplement-image-output.* / -frame.png`、`supplement-image-scroll-output.* / -scrolled.png / -anchor.png`及wheel证据：真实图像显示、滚动后回看锚定通过。`supplement-budget-output.* / -first-four.png / -boundary.png / -tail.png`：35图中01–03空位、04–35可见，符合最新32图预算。远端渲染 **NOT_RUN**；本轮Desktop未压到64MiB总字节门槛，原core字节预算夹具保留，不算GUI压测。 |
| 10 | 租约过期移交 | **PASS（保留前证）** | 复用[原回归报告](phase4-realworkload-regression.md) §3.1/§5 `workload-*`真实Windows PTY用例，未重跑。不替代真实跨设备网络。 |
| 11 | WSL / SSH / agent | NOT_RUN | 保留原WSL枚举`E_ACCESSDENIED`、SSH无离线目标与agent默认PTY smoke的边界；需用户安排可用WSL发行版/权限、离线目标及真实agent/设备矩阵。本轮无远端连接、无提权。 |
| 12 | `TERM_PROGRAM=ghostty` wrapper U14 | NOT_RUN | 原假Kimi launcher/帮助夹具不升格；需真实Kimi/Kimi-Code、zsh/POSIX环境及用户安排的应用会话，U14不关闭。 |

场景1/2/4/6/7/11/12的NOT_RUN是本轮没有执行相应真实交互，不否认历史夹具已通过。原协议/core负载未改，不为未覆盖项伪造新运行证据。

## 3. OSC52退避重试与effects裁定

- 原 `osc52-clipboard.exit=1` 与第12行 `OpenClipboard(None)` AssertionError原样保留，仅表明观察脚本打不开剪贴板。
- 本轮 `clipboard-retry.py` 显式声明Win32签名，按 **0/0.05/0.1/0.2/0.4/0.8/1/1/1/1秒**退避，10次均 `opened=false / GetLastError=5 (ERROR_ACCESS_DENIED)`；`GetOpenClipboardWindow=0`，没有证据可归咎于某个占用应用。`osc52-clipboard-retry.command/.exit/.log/.json`保留完整尝试，控制命令exit **1**。
- **结论：DRIVER_LIMITATION，不是产品RED，也不是OSC52成功或失败判定。** 不绕过权限、不提权、不清空剪贴板、不读取或归档无关文本、不把权限失败归因于产品。精确补测前提是当前观察进程获得正常剪贴板读取能力，或用户提供可核验的合成marker回读；不笼统要求重装/新建VM。
- 字体选区复制后的独立 `font-clipboard-readback.*` 同样10次error5、控制exit1。已投递复制键不等于复制成功；未粘贴无法核验的剪贴板内容，避免把无关内容输入终端。
- `effects-frame.png` 与 `effects-active-frame.png` 没有可见通知；截图采样在负载之后，缺少足以断定通知从未显示的时序证据。BEL没有音频观测，因此铃声/通知继续未证，不虚报通过或产品缺陷。源码 `model.rs:709–747`仅作路由解释，不能替代运行呈现。

## 4. 图片、字体与可重复的取证检查

### 4.1 图片

`payload.ps1 image` 从既有`tile.png`经真实PowerShell输出OSC1337；WGC图像可见绿色底、黄色边框及“T42 INLINE IMAGE”，位于`T42_IMAGE_ABOVE/BELOW`之间，并预留5行。输出32行后图像离开当前视口，向上滚动后同图与上下标记重新出现。

`pixel-readback.json`用PIL在限定终端矩形中检查绿色图像区域，前后bbox分别为 **[536,183,689,259]** 与 **[536,614,689,690]**，同x/同宽高，只随历史位置移动。这里是确定性像素/布局检查，不是OCR或完整原始bytes捕获。

`budget`经真实PTY输入35张不同带标签蓝色图片。第一组边界截图中BUDGET_01/02/03后空位，04–16有图；中段11–26和末段21–35图像连续，可见DONE。程序分别校验13、16、15个蓝色矩形段，结合视觉标签覆盖04–35共32个唯一图；原绿色旧图也已被驱逐。符合`headless_screen.rs::enforce_image_budget`的最新32图策略。只验证数量驱逐，不声称压满64MiB或整个进程内存上限，亦不把native Kitty预算与共享OSC1337预算混为一谈。

### 4.2 字体与选区

本机既有字体文件：`C:\Users\Bry\AppData\Local\Microsoft\Windows\Fonts\SarasaTermSCNerd.ttc`。可见中文字形与三个PUA图标通过，不依靠“文件存在”推断实际渲染。默认Windows字体源码为Consolas，PUA路径指定`Symbols Nerd Font Mono`，未跟踪DirectWrite具体fallback face，**不声称已证明Sarasa这个face被选中**。

`renderer.rs:53–71`明确使用`FontFeatures::disable_ligatures()`；实际`-> => == != <= >= ffi`分字显示符合原策略，“没有合字”不是本轮缺陷。选区截图覆盖整条`ASCII COPY | 中文 | … | END`；复制回读受§3限制。复杂TUI连续编辑、reflow与六条A3严格几何差异不由静态字形通过抵消。

所有已判读图片及SHA-256见`visual-observations.json`。相关新driver/WGC `.exit`均0（剪贴板读取两个控制入口除外）；runtime仅作目标身份与焦点证据，图像正确性通过实际读图判读，不以文件存在代替功能通过。

## 5. 失败记录、收尾与边界

| 检查 | 运行结果及证据 |
|---|---|
| 初轮preflight | `supplement-preflight.*` exit1：psutil返回大写环境键，而脚本区分了`ProgramData`大小写。仅调整target取证脚本按Windows语义比较，`supplement-preflight-r2.*` exit0；未改产品或启动环境。 |
| 初轮像素读回 | `supplement-readback.*` exit1：绿色阈值包含了青色命令文本抗锯齿像素，导致bbox不等。限定绿色通道比后`-r2.*` exit0，图像文件原样保留；不改功能判据。 |
| 首轮交付自检 | `delivery-check.*` exit1：Counter省略零计数键，而JSON显式保留NOT_RUN=0，导致直接dict比较失败；仅修正target自检按键比较含零值，`delivery-check-r2.*` exit0、257项通过。状态数据和功能判据未变。 |
| 剪贴板两组 | 均10次error5，控制exit1；完整失败保留，驱动限制，不计产品RED。 |
| 应用正常关闭 | `close-on-supplement.command/.exit/.log` exit0，已核验原PID/创建时间/HWND后WM_CLOSE；`on-app.exit=0`为**目标应用真实退出码**，不是仅控制脚本返回码。不强杀。 |
| 无残留进程 | `supplement-final-state.json`、`supplement-readback-r2.log`：Codux进程列表为空；交付自检再次只读确认。测试profile和取证按要求保留，不声称机器零文件残留。 |
| 用户Data | `D:\Program Files\Codux\Data`基线与收尾均 **594文件，路径/大小/mtime_ns差异0**；`data-baseline.json / data-final.json / data-diff.json=[]`。仅元数据，不读内容、不改、不删；不是内容哈希审计。 |
| 固定文件 | 收尾541个release文件逐一哈希不变；固定DLL原件及隔离副本哈希一致；`E/app/Data`仍不存在。 |

未发现可确证的新产品合同违反；不将未观测效果宣称为“产品无缺陷”。本轮仅写报告、final-status、四份Markdown台账及target取证，未改产品源码/测试/构建脚本/CI，未新增产品输出或输入历史落盘；PSReadLine测试负载使用SaveNothing。已有runtime诊断日志、测试截图和隔离profile属于取证，不是新增产品历史持久化。

默认Alacritty、feature默认关闭、系统PTY、500/2000/200k、固定1.0.2不变。v19八项例外不扩大；v20六条A3严格RED未重测、不改判、不计通过；Ghostty宿主origin恢复缺口仍开放。Linux/macOS/真实设备/适用WSL继续待测试；恢复版真实GUI、许可证原文与正式CI的既有缺口保留。无下载、联网操作、安装、提权、远端连接、凭据、提交/推送、签名或发布；未做抓包，不扩大为“所有后台流量已审计”。

## 6. 台账同步与验收标准对应

四处同步：`tasks.md`当前横幅及T4.2批注；`implementation-gaps.md`当前横幅、T4.2缺口行和汇总行；`phase4-realworkload-regression.md` §3；`phase4-user-decision-pack.md` §4。用唯一“层85补充收口”标记区分历史，保存原基线、旧批注及U10 v25=A状态；不重复追加，也不倒写历史测试结果。

| 验收标准 | 运行证据与范围 |
|---|---|
| 指定报告存在 | `delivery-check-r2.command/.exit/.log`与`delivery-check-result.json`对本文件执行存在性、UTF-8与非空检查，最终回读另见`delivery-check-final.*`。 |
| `E/final-status.json`存在且与逐项证据一致 | 同一自检解析12项状态/计数、验证全部引用文件和driver三件套；关联`visual-observations.json`与`pixel-readback.json`。视觉判断不由schema校验代替。 |
| 四份台账同步且幂等 | 自检检查各唯一标记恰好一次、§3/§4状态及计数一致；回读同内容再次应用为no-op；所有任务框与源baseline完全相同。 |
| 收尾及门槛未改变 | 自检核对真实exit0、Data元数据差异0、当前无进程；T4.2/T4.4未勾选、G9/G10开放、T5.1条件未达、未发布。 |
| BODY_PRESENT | 本轮返回摘要列出计数、剪贴板限制、剩余门槛及收尾。正文由实际最终答复满足，不伪造程序验收。 |

交付自检 **257项通过，exit0**；失败与定向复验均保留。自检仅证明交付/证据一致性，不等于T4.2完整通过。

T4.2并未完整收口为通过，T4.4/G9/G10不关闭。Windows测试仍未完毕；T5.1条件未达，不请求现在发布，实际发布仍依既有独立确认要求。本轮不添加额外用户签署要求，不替代用户已给出的授权或决定。

## 7. 层87：交互会话回读、通知时序与共享字节预算补测

日期：2026-12-08。结论仍为 **completed-with-gaps**；当前计数 **2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**，场景5/8/9仍分别为PARTIAL/DIFFERENCE/PARTIAL。只新增图片字节预算子项通过，不把局部进展升级为整个场景通过。上文是原批次事实，不倒写；当前增量以本节、`E/effects-observation-r2.json`与`E/final-status.json`为准。

### 7.1 只读拓扑与隔离

- `layer87-preflight.command/.exit/.log`、`preflight-r2-result.json`：起始无Codux进程，既有profile完整、update/remote/WSL/AI禁用；541个release文件及文件集合均与原build-identity一致，EXE邻接Data不存在。真实用户Data仅元数据594文件、与原基线相同；未读其内容或settings。
- `session-topology-r2.json`：当前观察进程 **session 1 / WinSta0 / Default**；隔离Codux PID105820也是session1，其窗口线程desktop=Default。目标进程窗口站未直接跨进程查询，应用ConPTY子进程回报 **session1/WinSta0/Default**。因此“当前观察者在session0”的假设被否定，不能倒推原观察进程当时的拓扑，error5的确切安全策略根因仍未知。
- `layer87-launch.*`复用`E/app/`及`E/on-profile/`，未启动用户真实安装。启动环境与原隔离映射逐项相符；旧`on-process.json`保留为`on-process.json.r2-baseline`。恢复项目只点击启动一个终端；`layer87-terminal-runtime.json`、`layer87-identity.*`证明同一终端ID的单次pty_attach/first_output，唯一固定Ghostty DLL实际加载。驱动继续执行exe/PID/创建时间/HWND owner及runtime焦点守卫。

### 7.2 剪贴板交互会话回读

方法：守卫后经应用PowerShell ConPTY PID36076调用已有Python的纯标准库helper `clipboard-child-r2.py`；`clipboard-route-r2.json`确认shell父进程为目标Codux，helper自行查询窗口站/桌面/session。保留原effects发送及font-copy前证，先比较已有OSC52 marker，再为通知采样重发一次既有`payload.ps1 effects`并做fresh readback。重启没有输出历史，字体负载仅为重新建立选区这一必要前置，不把字形/高亮等原PASS重计为本轮通过。

| 子项 | 实际结果 | 一一对应证据 |
|---|---|---|
| 已有OSC52 marker预读 | DRIVER_LIMITATION；opened=false，10次error5 | `clipboard-prior-r2.json`、`layer87-prior-retry.*` |
| fresh OSC52效果回读 | DRIVER_LIMITATION；opened=false，exact_match=false/contains=false（未读取，不代表内容不匹配） | `clipboard-effects-r2.json`、`layer87-effects-timed.*` |
| 选区复制内容回读 | DRIVER_LIMITATION；复制键投递exit0，交互子进程仍10次error5，内容未读 | `layer87-copy-attempt.*`、`layer87-selection-readback.*`、`clipboard-selection-r2.json` |

聚合见`clipboard-interactive-readback.json`。上限4096 UTF-16单元，只允许合成marker布尔比对，`unrelated_text_archived=false`；所有OpenClipboard均失败，未取得文本。没有清空/粘贴未知剪贴板、没有提权或绕权。未打开时不记EXPECTED_MARKER_ABSENT，不据此判产品RED。

初次helper因隔离HOME使用户site-packages不可用而`ModuleNotFoundError: psutil`，`layer87-prior-readback-frame.png`保留；只移除取证helper第三方依赖，未安装模块、未放松隔离。`layer87-init.exit=0`只证明驱动成功，不冒充子命令成功。聚合结果记录此失败。

### 7.3 通知及时捕获与BEL

`effects-timing-r2.py`先启动WGC再投递Enter；既有effects负载延迟900ms发出。`notification-timing-r2.json`记录：捕获开始1796663130.452，发送1796663131.770–3131.804，捕获结束1796663137.167（Unix秒）。6.5秒捕获共143帧，覆盖发送前后；`layer87-effects-timed.command/.exit/.log/-runtime.json`配对，WGC真实exit0。12个均匀分布样本组成`notification-contact-r2.png`，可见SENT，未见toast；**notification_display=NOT_PROVEN**，不声称每帧都人工检查或通知从未显示。

既有`activate-owned`前台激活本轮AttachThreadInput断言失败（`layer87-activate.exit=1`），原样保留；没有进一步激活绕行。时序补齐不能消除前台状态限制，不据此判产品缺陷。BEL由同一负载发送，但当前工具无获准可用的音频回读通道，WGC不是音频证据；**audible_bell=NOT_RUN（环境限制）**。未安装/开启音频捕获或声称听到了铃声。

### 7.4 共享OSC1337聚合64MiB字节压力

`prepare-byte-fixture-r2.py`将原`payload.ps1`逐字节复制到`byte-fixture-r2/`（哈希相同，原文件不变），仍运行原budget分支经真实PTY发送35张图；只将已有tile输入加入合法PNG ancillary填充块至每张 **3,145,728字节（3MiB）**。35张均PIL解码通过且像素与原tile完全一致；每张base64为4MiB，低于单图OSC捕获上限。总encoded-image输入 **110,100,480字节（105MiB）**，不是解码后像素大小或进程RSS。输入清单及哈希见`byte-fixture-r2.json`。

- `layer87-byte-output.*`：守卫焦点后投递原budget脚本；初次`layer87-byte-tail.png`仍在BUDGET_01，只是进行中、不算通过。随后`layer87-byte-progress.png`显示21–35图像、DONE及prompt，证明此批完成。
- `layer87-byte-first.png`：BUDGET_01–14槽位空白、IMG15/16可见；`layer87-byte-boundary.png`：11–14空、15–25可见；progress帧21–35可见，覆盖15–35全部21张唯一图。没有把历史槽位裁剪误当预算驱逐。
- `observe-results-r2.py`限定矩形x=537–592、y=125–948做蓝色像素行段读回，分别得到 **2/11/15** 个图像矩形段；首图帧第一蓝段y>850、边界帧380<y<420，与视觉标签15对应。结果、截图哈希和断言见`gui-byte-threshold-r2.json`。
- **gui_byte_threshold=PASS（仅此Windows共享OSC1337子项）**：最终保留15–35共21张=63MiB；再留一张为66MiB，跨过64MiB预算。驱逐边界符合字节预算而非32图数量上限（仅21张）。这是3MiB步进的跨阈值测试，不声称精测恰好64MiB的边界、native Kitty预算、整机RSS上限或远端图片。

远端渲染仍NOT_RUN，场景9仍PARTIAL。不改产品预算/留存代码，不重放原数量上限/锚定等已PASS项作为新验收。

### 7.5 收尾、交付与不变门槛

`layer87-close.*`身份守卫后WM_CLOSE正常关闭，`on-app-r2.exit=0`为目标真实退出码；`layer87-final.* / final-state-r2.json`确认无Codux残留进程。收尾541个release文件及固定DLL哈希不变（`AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6`），EXE邻接Data不存在。`data-final-r2.json`仍594文件，与原基线元数据相同，`data-diff-r2.json=[]`。未读取/改写/删除用户Data内容。

`delivery-check-r3.command/.exit/.log`及`delivery-check-r3-result.json`逐项核对两个FILE_EXISTS目标、报告/四台账UTF-8/非空/计数/唯一标记、全部任务框与原baseline及本轮baseline一致、回读幂等no-op、证据引用/帧哈希/三件套、真实exit0/无进程/Data差异0。自检只证明交付与证据一致性，不等于T4.2完整通过或独立验收接受。BODY_PRESENT由最终返回摘要提供，不伪造程序结论。

四台账同步当前横幅/相应T4.2行与§3/§4，保留旧批注和源baseline。T4.2/T4.4未勾选，G9/G10开放，T5.1条件未达，未发布。默认Alacritty、feature默认关闭、系统PTY、500/2000/200k、固定1.0.2、无新增产品输入/输出历史落盘不变；v19八项例外、六条A3严格RED及origin缺口均未扩大、未重跑、未改判、不计通过。其他真实AI/TUI/IME/编辑器/远端/环境/许可证/CI缺口保留；无下载/安装/联网/远端连接/凭据/模型调用/提权/提交/推送/签名/发布，不新增用户签署要求。

## 8. 层88：剪贴板只读安全诊断与143帧全量候选区判读

日期：2026-12-08。**completed-with-gaps**；本轮是新的根因调查，不重放层85/87 effects、复制或图片发送。计数不变：**2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**。保留 `E/final-status.json` 的全部层87键值，仅新增 `layer88`；旧状态逐字节备份为 `E/final-status.json.layer88-baseline`，历史事实不倒写。

### 8.1 起始核查与安全边界

`layer88-preflight.command/.exit/.log`、`preflight-state-r3.json`：起始无Codux进程；541个release文件集合及每个SHA-256与原build-identity一致，固定1.0.2 DLL仍为 `AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6`；EXE邻接Data不存在。隔离profile目录/环境映射完整，update/remote/WSL/AI禁用、代理为既有本机不可用端口；未读用户settings。真实用户Data只查路径/大小/mtime_ns，594文件与原基线差异0。五个既有JSON证据可解析，143帧逐一哈希一致，无缺失、未补造。

为查询真实Codux与ConPTY shell令牌，复用原 `E/app/`、`E/on-profile/` 启动本轮PID **131124**（创建时间1796665007.9463055、HWND **16584652**）。所有交互经exe/PID/创建时间/HWND owner守卫；只启动既有终端，诊断命令投递前点击目标pane并断言同一terminal ID的runtime焦点。PowerShell PID **103028**，父PID131124；helper PID **54772**。`on-process-r3.json`保留本轮身份，未覆盖层87 `on-process.json`。

没有调用OpenClipboard或任何剪贴板写/清空API，没有读取、粘贴或归档未知文本；未提权、改DACL/系统设置、逃逸或重分配job。新脚本仅位于target取证目录。`DuplicateToken`仅构造AccessCheck输入，不安装到线程/进程、不修改权限；PowerShell Add-Type仅为当前PowerShell自身的只读job P/Invoke诊断，不改产品源码/构建脚本。PSReadLine诊断脚本设置SaveNothing；隔离profile与诊断输入/日志属于夹具，不宣称夹具零文件变化。

### 8.2 剪贴板根因：UNDETERMINED（非产品RED）

完整原始值、逐进程身份、父链、DACL SDDL、假设裁定与释放条件：**`E/clipboard-rootcause-r3.json`**。原始分项见 `observer-security-r3.json`、`target-security-r3.json`、`conpty-self-security-r3.json`、`powershell-job-self-r3.json`；命令/exit/log见 `layer88-observer`、`layer88-target-r2`、`layer88-child`、`layer88-powershell-job`。

| 未测假设 | 本轮原始值与判断 |
|---|---|
| Job UI限制 | 观察者PID136892、Codux PID131124：IsProcessInJob成功、false。观察者 `QueryInformationJobObject(NULL,4)` 失败error5、返回长度0；**不是READCLIPBOARD被置位证据**。Codux无job，UI限制为不适用，不能把NULL调用冒充远端PID查询。PowerShell自身查询成功、返回4字节、UI原始值 **0**；helper同样0，READCLIPBOARD(2)/WRITECLIPBOARD(4)均false。没有确认直接进程job UI禁读。 |
| 父链来源 | 观察者父链bash/Joi有job成员，explorer无job；远端job UI原始值未获取。该API需要job句柄、没有PID参数；未抽取/复制远端job句柄、注入进程或绕权，限制来源保持未知，不伪填0。 |
| 用户/完整性/logon/session | 观察者、Codux、PowerShell、helper和GetShellWindow对应explorer PID11756均为 SID `S-1-5-21-704903232-3417209993-3375731954-1000`，完整性SID `S-1-16-8192`（Medium），AuthenticationId High=0 / Low=**986262**（0xF0C96），session=**1**。所测身份字段不匹配假设被否定；不扩大为所有有效安全策略相同。 |
| WinSta0 DACL | 观察者/helper为WinSta0/Default；GetUserObjectSecurity(owner/group/DACL=7)成功，428字节、完整SDDL已存。对各进程令牌AccessCheck请求WINSTA_ACCESSCLIPBOARD=4，API成功、AccessStatus=true、GrantedAccess=4。**未确认DACL拒绝**；DACL允许不代表历史OpenClipboard必成功。 |

**分类：UNDETERMINED。** 未确认job UI禁读、所测token/session不匹配或WinSta0 DACL拒绝，不能写成“已确认为执行通道job/令牌限制”。本轮不再OpenClipboard、不重跑marker读回，无法逆推层87旧PID当时的策略；原两组10次error5事实不改写，两项回读仍 **DRIVER_LIMITATION**，不判产品RED。

**精确释放条件**：需获准观察通道实际成功打开剪贴板并只回读约定合成marker，分别核验OSC52与选区复制；或者用户提供可核验的两项合成marker回读。session1/WinSta0、相同令牌或DACL允许均不足以解除观察门。若后续确认具体限制，由其管理方提供无该限制的获准通道；本Work不提权、逃job或改策略，不笼统要求重装/VM，也不要求无关剪贴板文本。

### 8.3 通知：143帧扫描与实际读图，仍NOT_PROVEN

**`E/notification-fullframe-r3.json`**包含全部143帧号/原图SHA-256/逐角区差异像素数及bbox/逐帧判定摘要；**`notification-visual-review-r3.json`**关联候选裁图及判读。不是“文件存在即通过”。

- 按文件数字帧号排序，使用发送前第1帧为基线。原捕获1796663130.452–1796663137.167，发送1796663131.770–3131.804，被捕获窗口包裹；没有逐帧时间戳，不把约第29帧写成精确时刻。
- 对每帧1602×1026 RGB图计算全图差异bbox，并扫描四角各640×360区域：TL `[0,0,640,360]`、TR `[962,0,1602,360]`、BL `[0,666,640,1026]`、BR `[962,666,1602,1026]`。**任一RGB像素变化即标记**，不设面积/颜色阈值滤掉小toast。143帧均处理；1/2帧角区未变，其他 **141帧**标记。
- 候选按角区原尺寸RGB字节SHA-256分组，共 **138组**（TL137、TR1）。`notification-fullframe-r3-review/sheet-01.png`至`sheet-18.png`均已实际读图，原尺寸裁图不缩放；相同RGB裁图共享判读，逐组列对应帧号和PNG哈希。另实际读取基线第1帧、发送附近第29帧及最后第143帧整图。TL仅应用项目活动点/分支spinner变化（最多737像素），TR是终端标题栏工具按钮状态（最多390像素，局部bbox `[407,92,604,107]`），不是系统toast或终端通知横幅。BL/BR与基线逐像素相同。
- 结果：**FULL_FRAME_NO_TOAST_OBSERVED**，严格限于上述全部保留帧的已观察候选角区，`notification_display=NOT_PROVEN`。没有确认toast，不宣称“通知从未显示”。

**新增精确观察边界**：既有helper源码 `target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/capture_hwnd.cpp:171` 使用 **CreateForWindow(Codux HWND)**，不是CreateForMonitor；层87命令/log的HWND/PID与1602×1026 item相符。四角是**应用窗口角区，不是屏幕角区**。独立Shell系统toast不在该窗口表面内，故143帧全量无toast仍不能排除系统通知曾显示。历史发送前后未记录GetForegroundWindow归属，PostMessage/runtime焦点及WGC可见不替代真实前台证据；层87AttachThreadInput失败仍保留，未重试。

本轮**不重发effects**：同一HWND-only捕获的已知盲区不会因再次发送消失，不为已完成发送制造新验收；可选一次重发额度未使用。释放条件为获准、能看到系统toast的观察表面（用户核验合成通知，或先处理无关桌面隐私后的有界monitor/toast窗口观察），以后获准发送时还须前后真实前台owner与发送/捕获全量时序。未扩展抓取整个用户桌面、不改焦点辅助设置。BEL仍 **NOT_RUN**，无获准音频通道，WGC不是音频证据。

### 8.4 失败保留、收尾与验收对应

`layer88-target.command/.exit/.log`保留 **exit1**：首个点击只选中已有项目行，尚无PowerShell子进程，查询断言停止。`layer88-current.* / layer88-current.png`读图确认“Click to start terminal”，随后针对该按钮启动既有终端，`layer88-target-r2.*`及两项self查询exit0。不是产品失败；未重放effects或复制动作。此前两次尝试读取不存在的候选脚本名仅是探索失配，没有执行旧发送。

`layer88-close.command/.exit/.log`：本轮身份守卫后WM_CLOSE正常关闭；**`on-app-r3.exit=0`为目标真实退出码**。`layer88-final.* / final-state-r3.json`：无Codux残留，541release文件集合及逐一哈希不变、固定DLL哈希不变、EXE邻接Data不存在。`data-final-r3.json`仅元数据594文件，与原Data基线差异0；未读内容/改settings/删用户Data。

| 验收/约束 | 本轮证据与结论 |
|---|---|
| FILE_EXISTS `clipboard-rootcause-r3.json` | `delivery-check-layer88.command/.exit/.log`及`delivery-check-layer88-result.json`检查UTF-8、JSON解析、分类/逐进程原始值/释放条件；只读诊断已交付，确切根因仍未知，不把交付检查写成效果PASS。 |
| FILE_EXISTS `notification-fullframe-r3.json` | 同一检查核对143帧、141标记帧、138组候选、哈希/判读引用；实际读图见§8.3及visual-review文件。系统toast显示仍未证。 |
| r2基线、计数、四台账及门槛 | 自检逐键确认原final-status未改，仅新增layer88；四处唯一层88标记、全部任务框不变；同步计划以当前内容再次应用为no-op，保留本轮baseline及增量。 |
| 收尾 | 同一检查再次核对541哈希、594元数据、无进程、真实exit0、无邻接Data，命令/exit/log配对；自检不替代功能/独立验收。 |
| BODY_PRESENT | 最终正文列明两项结论、证据路径、计数、门槛、收尾，不伪造程序对最终答复的接受。 |

四台账按§6口径新增层88事实与精确释放条件，旧批次记录不倒写。场景5仍PARTIAL、8仍DIFFERENCE、9仍PARTIAL、7 NOT_RUN不变；六条A3严格RED、Ghostty宿主origin及其他环境/设备待测试不重测、不计通过。**T4.2/T4.4不勾选，G9/G10开放，T5.1条件未达，不发布、不请求现在发布**。默认Alacritty、Ghostty feature默认关闭、系统PTY、500/2000/200k、固定1.0.2、v19八项例外不扩大、无新增产品输出/输入历史落盘均不变。未改产品源码/测试/构建脚本/CI；无下载、联网/远端连接、安装、提权、凭据、签名、提交、推送或发布，不新增签署要求。

