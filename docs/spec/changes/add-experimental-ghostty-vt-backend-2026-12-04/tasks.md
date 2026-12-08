# 实施任务与验收

> **2026-12-08 v32 最终收口（当前状态）**：用户决定（sourceRevision=32）「按 Windows 当前版本测试即可，汇总测试情况，其他系统和缓做门禁事项均可撤销不做了，Windows 冒烟完毕即收尾」。测试范围仅限 Windows 当前版本。其他环境待测试项（Linux/Debian 10 基线与完整 agent 链接、Linux agent 包、macOS 双架构原生运行、可信 XCFramework、签名公证、真实新新/新旧设备互操作、移动端/适用平台/WSL 覆盖）与缓做门禁事项（T4.2 剩余观察门及 7 个 NOT_RUN 真实会话场景、T4.4 恢复版真实 GUI、正式 CI、许可证上游原文 68 Rust＋2 uucode、Desktop 整机端到端与长期真实 TUI、Ghostty origin 完整恢复证明）均按用户 v32 撤销不做，状态记为 OUT_OF_SCOPE，不再保留为待办。Windows 实装冒烟七项功能 **7/7 PASS（0 NOT_RUN／0 RED）**，off/on 安装、应用正常退出、卸载及稳定 off 恢复的真实退出码均 0（[第三轮报告](phase4-windows-real-install-functional-r2.md)）。目标按 **completed-with-gaps（撤销范围）** 收口；v19 八项文档化例外与 v20 六条 A3 几何严格 RED 为已定案文档化差异，保持原记录、不计通过。T5.1 不勾选、未发布，不构成发布授权或本人签署。Windows 测试汇总见 [windows-test-summary-v32-final.md](windows-test-summary-v32-final.md)。以下所有既有横幅、执行批注和复选框逐字保留历史。

> **2026-12-08 v31 当前状态**：T5.1 用户已决定暂缓发布（defer-release，超时默认按用户选择同等处理），本目标按 completed-with-gaps 收口；T5.1 不勾选、发布门槛保留开放，未发布，不构成发布授权或本人签署。以下旧横幅保留历史。

> Windows 测试收口：completed-with-gaps（v26 用户决定 accept-gaps；剩余缺口开放、不计通过；发布仍须 T5.1 独立确认）
>
> **2026-12-08 v26 当前状态**：T4.2、T4.4、G9/Phase 3、G10/Phase 4 均按 T2.6/G8 先例带缺口收口。T4.2/T4.4 保持未勾选，不计 PASS；T4.3 仍已勾选（U10=A）。T4.2 为 2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN；T4.4 实装七项 7 PASS，恢复版真实 GUI、正式 CI、许可证上游原文仍开放。六条 A3 几何 RED、origin 恢复缺口、Desktop 整机端到端及长期真实 TUI、其他环境待测试均不改判。v26 仅满足 v16 的 Windows 测试完毕前提，T5.1 未勾选，待用户独立确认，未发布。见[缺口台账](implementation-gaps.md) v26 决定记录、[发布确认材料](phase4-user-decision-pack.md)。以下 v26 前的横幅和执行批注保留各自时点的状态，以本条及任务新增状态为准。

> **2026-12-08 层88（当前T4.2根因补查，completed-with-gaps）**：[补充报告§8](phase4-t42-windows-interactive-supplement.md#8-层88剪贴板只读安全诊断与143帧全量候选区判读)。证据 `target/t42-windows-interactive-supplement/clipboard-rootcause-r3.json`、`notification-fullframe-r3.json`。剪贴板根因 **UNDETERMINED**：观察者/Codux无job，PowerShell自身及helper UI限制0；SID/Medium/logon/session一致，WinSta0 DACL AccessCheck允许；父链远端job限制及旧error5策略来源未定，不能归因产品。两回读仍DRIVER_LIMITATION；需获准通道实际核验合成marker或用户可核验回读，不以同session/令牌即放行。143帧全量扫描、141标记帧/138组候选实际读图无toast；**HWND-only WGC非屏幕捕获**，系统toast观察和历史前台归属缺口仍存，通知NOT_PROVEN、BEL无音频NOT_RUN，未重发。12场景仍 **2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**；本轮真实正常退出0、无Codux进程、541release/DLL不变、无邻接Data、594用户Data元数据差异0。T4.2/T4.4未勾选，G9/G10开放，T5.1条件未达，不发布。A3六条RED/origin/其他环境门及v25决定不变；以下旧增量保留当时事实。

> **2026-12-08 层87（当前T4.2增量，completed-with-gaps）**：[补充报告§7](phase4-t42-windows-interactive-supplement.md)，证据 `target/t42-windows-interactive-supplement/effects-observation-r2.json`。12场景 **2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**。当前观察者及PTY helper同在session1/WinSta0/Default，session0假设不成立；交互子进程OSC52/选区回读仍error5（不读取文本，非产品RED）。通知6.5秒及时WGC采样仍NOT_PROVEN，BEL无音频通道NOT_RUN；共享OSC1337 GUI字节预算PASS（105MiB输入、21张/63MiB保留，01–14驱逐）。正常关闭真实exit0，无进程，541文件/DLL不变，594用户Data元数据差异0。T4.2/T4.4未勾选，G9/G10开放，T5.1条件未达，未发布。六条A3 RED/origin/U10及其他缺口不变。下列旧横幅保留当时事实，当前以本增量为准。

> **2026-12-08 层85补充收口（T4.2 当前状态，completed-with-gaps）**：[交互补充报告](phase4-t42-windows-interactive-supplement.md)，结构化证据 `target/t42-windows-interactive-supplement/final-status.json`。12场景：**2 PASS、2 PARTIAL、1 DIFFERENCE、7 NOT_RUN**；场景3 OSC133键盘长历史上下跳转通过（复用层85证据），场景5仅真实发送已证、OSC52观察驱动10次退避均error5，不判产品RED，BEL/通知未证；场景8字形/禁合字策略/选区高亮通过，复制回读受限，六条几何RED不变；场景9本地图像/滚动锚定/32图数量预算通过，远端及GUI总字节阈值未测。正常退出真实0，无Codux进程，594个用户Data文件元数据差异0，未读内容/改/删。T4.2/T4.4未勾选，G9/G10开放，T5.1条件未达，未发布；T4.3/v25 U10=A、origin、其他环境/正式CI/许可证缺口不变。下列旧批注保留当时结果，T4.2以此增量为准。

> **2026-12-07 T4.4 第三轮当前状态（整体 completed-with-gaps，七项功能 7 PASS）**：[第三轮报告](phase4-windows-real-install-functional-r2.md)，证据 `target/t44-real-install-functional-r2/final-status.json`。Phase A `drive_feasible=true`；session=1 / Active(0)、input_desktop=Default、remote_session=false、DWM=true；release 日志及 WGC 可用。身份核验＋坐标/键盘＋焦点断言＋WGC 已验证 off echo、on 默认实际 Alacritty、UI 切 Ghostty/保存、新建实际 Ghostty、诊断表面、Ghostty echo、切回新建实际 Alacritty，**7 PASS / 0 NOT_RUN / 0 RED**。UIA 根节点不是这些功能的环境门；前轮“必须隔离用户/VM”推论不再适用。off/on 安装、应用正常退出、卸载及稳定 off 恢复的目标真实退出码均 0；529/541 布局、卸载残留空、恢复 529 文件/登记/快捷方式通过；594 个用户 Data 文件各次元数据差异 0，未读内容/修改/删除，最终无实例。恢复版真实 GUI 仍 NOT_RUN（离线安全用户门），历史原应用关闭 UNKNOWN 保留，前轮恢复 CLI 真实 0 本轮未重跑。T4.4 未勾选、G10 开放、T5.1 条件未达、不发布；T4.3/v25、六条 A3 RED、origin、其他环境、许可证上游原文和正式 CI 门槛不变。以下旧横幅保留历史，不作为当前交互可行性结论。

> **2026-12-07 T4.4 实装功能补测（历史，completed-with-gaps）**：[补测报告](phase4-windows-real-install-functional.md)，证据 `target/t44-real-install-functional/`。两轮 UIA 仅有 Zed::Window 根节点、无可操作应用控件；off echo 与 on 默认实际后端/切换/新建/诊断/echo/切回均 `NOT_RUN`，转为**隔离 Windows 用户/VM 的可靠交互用户门**，不再重复无效驱动，不判产品缺陷。off/on 重装、529/541 文件布局、欢迎页、应用真实退出 0、卸载真实退出 0 且残留清单空。稳定 off 恢复安装器真实退出 0，529 文件匹配，登记/快捷方式正确；恢复 CLI 本次真实退出码 **0**、输出 `codux 2.1.5`。594 个用户 Data 文件全程及恢复前后元数据差异 0。原应用历史关闭退出码仍 **UNKNOWN**，恢复版 GUI **NOT_RUN（用户门）**。T4.4 未勾选、G10 开放、T5.1 条件未达，不请求发布；T4.3/v25 及其他门不变。以下旧批注保留历史，CLI 新取证以本条为准。

> **2026-12-07 v25 收口（当前状态）**
>
> U10=A 已接受，仅限实验 Ghostty 后端已量化的 Windows 差异。T4.3 按对比报告归档、显著劣化项提交用户决策的判据勾选；Desktop 整机端到端和长期真实 TUI 仍为 `NOT_RUN`，不宣称整机性能等价。许可证用户书面签署已记录（brycen），严格包内 Rust 6 闭合／72 开放／3 无声明、uucode 2 份原文仍缺，未证项不计通过。[真机实装冒烟报告](phase4-windows-real-install-smoke.md)：off/on 实装、窗口观察、正常退出和卸载已执行；终端及后端切换、恢复版 GUI 未验证，结果为 completed-with-gaps。
>
> T4.2/T4.4 未勾选，G9/Phase 3、G10/Phase 4 开放。六条 A3 几何 RED、Ghostty 宿主 origin 恢复缺口、其他环境待测试及正式 CI 门槛均保留。T5.1 条件未达，未请求发布；本次决定不替代发布本人签署，不构成发布授权。[v25 决定记录](phase4-user-decision-pack.md#7-v25-用户决定记录2026-12-07)。下列旧横幅保留为历史记录，以本横幅为当前状态。

> **2026-12-07 v24 U10 当前状态**：按选项 B 完成 Windows 离线补测（[补充报告](phase4-u10-option-b-supplement.md)）。Core 正式 60/60 exit 0，等历史每屏均 131 行；native 图片 10/100 终端各五轮通过；真实 CLI 帮助五轮通过；Desktop 整机及长期真实 TUI 未测。U10 暂缓接受，待复审；T4.3 保持未勾选，G10 保持开放。既有判据及发布门槛不变，本轮不构成发布授权。以下旧状态保留原文。

> **2026-12-07 许可证复核收口（当前状态）**：81 项 Rust 例外复核完成（10 可确认一致／0 实质差异／68 确需上游／3 无声明；严格包内口径 6 闭合／72 开放）。72 开放 = 68 确需上游＋4 辅助证据；另有 3 无声明·不可推断，单列且不计通过。4 项辅助证据（asn1-rs-impl、zune-core、zune-inflate、zune-jpeg）来自同仓库或同 crate 其他版本原文，不计强闭合。uucode 2 份原文仍缺，是独立用户材料门槛。Rust 81 项与 uucode 2 份原文分两栏，不合并计数。旧横幅及原分类保留为历史，以本注记为准。T4.4 不勾选，G10/Phase 4 不关闭；U10 待复审，T5.1 条件未达，不构成发布授权。[用户决策包](phase4-user-decision-pack.md)。

> **2026-12-07 Phase 4 Windows 正式构建当前状态**。[正式构建、安装包与许可证核验报告](phase4-windows-release-smoke.md) §2–6：feature-off/on 的 release 构建、正式 NSIS 打包、实际包解包及包体哈希核验均通过。两套安装、启动和卸载冒烟均为 `NOT_RUN`，现有安装无法安全隔离。Rust 881 项原文特征核验已完成，81 项例外待复核。uucode 两个引用原文仍缺。T4.1 保持 Windows completed-with-gaps；T4.2 为 1 通过、1 已知差异、10 待测试。T4.3 的 18 组基准均 exit 0，U10（A/B/C）待用户决定。T4.2/T4.3/T4.4 仍不勾选，G10/Phase 4 仍开放。六条 A3 几何 RED 和 Ghostty 宿主 origin 恢复缺口不计通过，其他环境及正式 CI 待测试。Windows 收口后提交 U10 与 T5.1 决策包给用户。v16 条件性发布决定和 T5.1 独立确认门槛不变，本轮不构成发布授权。下列旧横幅及批注保留原文，反映当时状态。

> **2026-12-07 Phase 4 Windows 当前状态**。T4.1 保持 Windows completed-with-gaps；T4.2 已实测（12 场景：1 通过、1 已知差异、10 待测试），T4.3 已实测（18/18 exit 0，U10 待用户决策），两项均未勾选。T4.4 Windows DLL 部署、notices/SBOM、G13 修正、CI 草案及定向回归已实施，T4.4 未勾选。其他环境及正式 CI 待测试；G10 不关闭，六条几何 RED、origin 恢复缺口不计通过。U10/T5.1 门槛不变，不构成发布授权。[Windows 打包报告](phase4-packaging-windows.md)。下列旧状态批注保留原文。

> **2026-12-07 v23 收口（当前状态）**。T4.1 已按选项 a 在 Windows 范围以 completed-with-gaps 收口并勾选，T4.2/T4.3 解锁。Ghostty 宿主 origin 未证的恢复缺口仍开放，不计恢复通过。T2.6/G8/Phase 2 保持带缺口收口，六条严格几何 RED 不计通过。T3.6/G9/Phase 3 与 G10 仍开放，移动端、其他环境仍待测试。U10/T4.3 与 T5.1 门槛不变，本收口不构成发布授权。[v23 收口记录](phase4-t41-settlement.md)。以下 v20 及早期状态批注保留原文，反映当时状态。

> **2026-12-07 v20 收口（当前状态）**。T2.6/G8/Phase 2 均为 completed-with-gaps，六条严格几何 RED 随附为开放缺口、不计通过。用户批准按已知开放缺口继续 Windows 测试与发布准备；解锁 T4.1 Windows 矩阵。T3.6/G9/Phase 3 不关闭，其他环境仍待测试，U10/T4.3 与 T5.1 门槛不变。[v20 收口记录](phase2-v20-settlement.md)。下列早期状态批注保留原文。

> **当前执行状态（2026-12-06，v16 答复后）**。T0.6/G6 已定案，T2.1 已完成 Windows 验收、Linux/macOS 待测试，见[FFI 层报告](phase2-ffi-layer.md)。G3、G5 及 T3.6 的真实设备和适用平台/WSL 实测延后。Windows 环境测试完毕后即批准发布，实际执行按 T5.1 独立确认。下列早期批注保留当时的门槛，现行范围见[T0.6 定案记录](phase0-route-decision.md)。

> 状态：已确认 Spec，Phase 0 历史调查与 PoC 证据见 [implementation-gaps.md](implementation-gaps.md)；2026-12-04 用户决策“批准 Phase 1 先行”，仅解除 T1.1 对 T0.6 的依赖。T1.1/T1.2 实施与本地验收见 [phase1-implementation.md](phase1-implementation.md)，独立复验见 [phase1-regression.md](phase1-regression.md)。Windows 桌面真实 binary 入口已勘误且通过（B1）；[B2 补充报告](phase1-pty-smoke-followup.md) 确认修复后的 agent PTY smoke 实测通过，三库复验通过。**2026-12-05 用户明确修订 Phase 1/T1.3 平台验收范围：仅验收 Windows，Windows 规定回归通过即视为本阶段通过，不再要求验证其他平台**；macOS 原生回归记为未执行并已从本阶段必需验收范围移除（B3，非通过），历史双平台标准见 T1.3 执行状态与 [phase1-regression.md](phase1-regression.md) §10。T1.3/G7 在 Windows-only 范围通过并勾选。T0.6 仍不放行，未批准平台缺席、整体生产路线或实验发布；Windows 生产构建子决策见下。
>
> **2026-12-06 T0.6 Windows 子决策**：用户选定 Windows 生产构建路线为固定版本源码离线交叉构建（官方 1.0.2 源码 + 离线依赖 + Zig 0.17.1，产物 DLL + COFF import library），见 [phase0-windows-route.md](phase0-windows-route.md)。该选择只确定 Windows 路线，不是 T0.6 整体完成；G3/G5 仍开放，T0.6/G6 不放行，T2.1 仍阻塞。T0.3 保持未勾选。
>
> **2026-12-05 T3.1 已验收**：[设置持久化报告](phase3-settings-persistence.md) 记录 Windows 设置定向 28 passed、全库复验 413 passed / 0 failed / 5 既有 ignored，T3.1 已勾选。
>
> **2026-12-05 T3.2 已验收**：当时用户仅恢复 RuntimeService 包装与异步设置动作；[设置动作报告](phase3-settings-actions.md) 记录真实保存、summary、成功/失败反馈及既有 pane/PTY 无副作用验证，Windows runtime 415 passed / 0 failed / 5 既有 ignored、桌面 binary 321 passed / 0 failed / 0 ignored。T3.2 已勾选，G9/Phase 3 尚未完成；当时 T3.3–T3.6、Phase 2/4/5 继续暂停，T0.6 不放行。
>
> **2026-12-05 T3.3 历史单项验收**：当时仅恢复设置 UI、四语和 Windows 原生验证；[设置 UI 报告](phase3-settings-ui.md) 记录真实 Win32 窗口四态（可用态为明确隔离预览，非 Ghostty 引擎）、真实保存/失败、4 语 48 词条。Windows 定向 6 passed、desktop binary 全量 325 passed / 0 failed / 0 ignored，原生与既有真实 pane/PTY 无副作用测试通过。**T3.3 已勾选**，Alacritty 仍为默认且唯一接入后端，G9/Phase 3 尚未完成；当时 T3.4–T3.6、Phase 2/4/5 继续暂停，T0.6 不放行，无 Ghostty 集成/发布授权。
>
> **2026-12-06 T3.4 验收状态**：用户已恢复 T3.4 及后续全部非阻断暂停；[创建路径接线报告](phase3-creation-wiring.md) 记录真实新宿主与桌面本地/hosted 渲染 screen 的 Ghostty 请求 → Alacritty 回退、同 identity 复用、设置偏好保留及 serde/stdio/实际远端 create 隔离。Windows runtime-live 328 passed / 0 failed / 1 既有 ignored、core 142 passed / 0 failed / 0 ignored、desktop binary 325 passed / 0 failed / 0 ignored，远端/宿主定向及 agent 编译检查通过。**T3.4 已勾选**。T3.6 后继执行状态见下，T3.5 仍依赖 T2.1；G9/Phase 3 不关闭。G3/G4/G5/G6、T0.6、Phase 2/4/5 原依赖及发布确认门槛不变。
> 
> 总门槛：任何阶段 Alacritty 默认行为不得退化；feature 关闭的构建必须始终可发布。PoC 任务（Phase 0）的产物是验证记录与决策，不是生产代码；PoC 通过不等于发布门槛通过。

> **2026-12-06 T3.6 当前状态**：本地检查部分完成，[生命周期回归报告](phase3-lifecycle-regression.md) 已记录 D5 全表、失败与复验、agent smoke/stdio；后继 Windows 原生窗口夹具正式 split/双项目切换/两次独立进程磁盘结构恢复及受控关闭通过，历史严格磁盘 output_tail RED（marker 0 vs 1，保留；见报告 §5）。用户 v12 已确认不新增生产输出或输入历史落盘，[修订重启合同 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验) 的本机原生布局/身份、创建时引擎/安全回退、独立内存 tail 安全 replay 定向通过；下文历史磁盘二选一不再待决，不称磁盘 replay 修复。后继 [严格 loopback smoke 报告](phase3-loopback-smoke.md) 中两个显式 feature-on 命令最终退出 0（原默认联网命令未执行），保留 wildcard 停止及 serve 失败复验。T3.6 保持未勾选；T3.5 仍因 T2.1 阻塞；G9/Phase 3 开放，T0.6、Phase 2/4/5 原门槛不变。
>
> **此前增量**：[独立历史合同静态核查](phase3-lifecycle-regression.md#6-独立历史合同核查) 已完成，当时磁盘 RED 等待用户二选一且不阻断本机联调（现已选择不新增落盘，见生命周期 §13）；[实际 hosted 联调](phase3-hosted-loopback-reconnect.md) 严格 loopback、新 screen baseline/live 与旧 session/live 复用已验证，旧 screen 断链 GAP=0 vs 1，严格驱动 exit 101（11/12 true）。两条 RED 不关闭，未扩大任何阶段验收。

> **历史 hosted 实施增量（当时 RED，后继 D5/D8 已覆盖）**：[专项报告](phase3-hosted-loopback-reconnect.md) 历史/live 分流、真实 PTY alt 新 screen reattach、历史颜色查询无输入（35→35）已修复并验证；最终严格父驱动 101（13/15 true），旧 GAP 及重连 BOUNDARY 仍 RED。既有协议缺少可按绝对 raw watermark 协调的原子历史增量，当时提出待确认的 absolute raw 增量合同（仅历史备选，非现行 D5/D8 基线恢复审批门槛），未擅改 wire。磁盘 RED 独立待决，T3.6/G9/Phase 3 未关闭，所有原门槛不变。


> **2026-12-06 T3.6 最新限定增量**：[隐藏 primary 与同会话重试](phase3-hosted-loopback-reconnect.md#隐藏-primary-恢复与同会话有界重试2026-12-06) 完整宿主保留窗口的两项缺口已通过，最终 Windows C/D 28/28 true、严格父/子 0；原 20 项不降低，新增 8 项。未改正式 wire、无新安全层决策；超留存/绝对行身份衔接、完整产品与跨平台/跨引擎仍开放；T3.6、G9、Phase 3 不勾选，历史 raw 备选非当前审批门槛。
>
> **2026-12-06 T3.6 超留存既存产物核验**：[超留存专项报告](phase3-retention-boundary.md)。line 组重复行 + 2k 行窗口截断被错误接受（`accepted-truncated`，旧 BASE 消失、旧历史行身份被同形新行替代，父 101）；unicode/alt 组安全拒绝（父 0），但 unicode 缺当前 reflow 证据、alt raw 不完整。三组 28/28 不含 retention，运行早于当前 reflow/ack/attempts 源码与驱动，当前二进制已被覆盖、build5 无成功记录；模型级重复行测试仍 FAILED 101。T3.6 保持未勾选，G9/Phase 3 开放；下一有界 AFK 为完成 build5、用当前二进制/驱动重跑三组，并先把 line 转为安全拒绝。

## Phase 0 历史调查与 PoC（不改生产代码）

- [x] **T0.1 调查 v1.9.0 迁离 Ghostty 的动机**
  - 依赖：无。
  - 内容：考古 v1.9.0（2026-06-18，CHANGELOG.md:450）前后的提交、分支与相关记录，整理迁离原因清单；对照 libghostty-vt 1.0.2 现状逐条评估是否已解决。
  - 验收：产出书面结论（原因 × 1.0.2 对策矩阵），归档到本变更目录的补充记录或 design.md U1 更新；存在无法对策的根因时提交用户决策，不擅自继续。
  - 回滚：纯调查，无代码回滚。
  - **执行状态（2026-12-06 定案）**。已完成调查并勾选。迁离原因与 1.0.2 对策矩阵齐备，U1 有条件放行，保留正常启动及回调生命周期回归。[历史调查](phase0-history.md)

- [x] **T0.2 Linux x86_64 最小 PoC + 绑定路线对比**
  - 依赖：T0.1 无阻塞结论。
  - 内容：在隔离目录/分支验证两条路线（官方 1.0.2 C ABI + 手写薄 FFI；`ghostty-vt-rs-sys 0.3.1` + 安全层）：feed 字节 → 快照读回 → WRITE_PTY 应答 → resize；记录 Zig 0.17 构建耗时、Debian 10 基线兼容性（U5）、线程模型实测。
  - 验收：至少一条路线产出可复现的最小验证记录（构建步骤、版本 pin、快照/应答正确性）；不合并进主构建。
  - 回滚：删除 PoC 目录/分支。
  - **执行状态（2026-12-06 定案）**。路线 A 已在 Linux 完成 feed、快照、DA1/CPR 应答和 resize，达到至少一条路线的验收标准。B 只有静态比较。Debian 10 与完整 agent 链接另列 G3 待测试。[Linux PoC §14](phase0-linux-poc.md) · [链接基线](phase0-linux-debian10-linkage.md)

- [x] **T0.3 Windows x86_64 MSVC PoC**
  - 依赖：T0.2 选定候选路线。
  - 内容：验证 windows-gnu ABI DLL + import library 在 `x86_64-pc-windows-msvc` 下链接与运行；若失败，评估自建 MSVC 静态归档（Paneflow 先例）并实测 `/MD` 应用链接 `/MT` 归档的 CRT 兼容性（U3）；验证 DLL 随 exe 部署（参照 conpty.dll 模式）。T0.3 实际使用本地官方 1.0.2 源码离线交叉构建的 DLL + import library，见后继说明。
  - **2026-12-06 路线选择后继说明**：用户已选定固定版本源码离线交叉构建为 Windows 生产路线；官方预编译 zip 不再是本路线前提。输入 pin、构建与分发约定见 [phase0-windows-route.md](phase0-windows-route.md)。本任务保持未勾选，原验收范围不变。
  - 验收：feature 开启的最小 Rust 程序在 Windows 完成 feed→快照→应答；记录链接方式与分发结论。
  - 回滚：删除 PoC 产物。
  - **执行状态（2026-12-06 定案）**。按最小程序范围勾选。独立 MSVC Rust PoC 直接链接 import library，加载同目录 DLL 并完成 feed→快照→应答。G4 受控复现比对 PASS。产品级 feature 集成与打包仍属 T2.1/T4.4。[Windows PoC](phase0-windows-poc.md) · [固定源码路线](phase0-windows-route.md) · [复现比对](phase0-windows-reproduction.md)

- [ ] **T0.4 macOS 双架构 PoC**
  - 依赖：T0.2。
  - 内容：arm64 与 x86_64 分别用官方 XCFramework 静态库构建最小验证程序；签名/公证冒烟（U4）。
  - 验收：两架构均产出可运行验证记录。
  - 回滚：删除 PoC 产物。
  - **执行状态（2026-12-06 定案）**。待测试，保留未勾选。可信 XCFramework 本体待核验，macOS arm64、x86_64 原生运行 0/2。用户安排环境后重启测试。[macOS 核查](phase0-macos-poc.md)

- [x] **T0.5 安全公告核验**
  - 依赖：无（可与 T0.2 并行）。
  - 内容：核验 GHSA-jqr7-69mm-v35h 的 affected/patched 版本与 1.0.2 的关系（U6）；确认 pin 版本已修复或给出缓解/等待策略。
  - 验收：书面核验结论；未修复则阻塞版本 pin 定案。
  - 回滚：无代码。
  - **执行状态（2026-12-06 定案）**。书面核验已完成。GHSA-jqr7-69mm-v35h 修复提交是所选库 tag 的祖先，U6 对此次 pin 放行。[版本安全核验](phase0-version-safety.md)

- [x] **T0.6 绑定路线与版本 pin 决策记录**
  - 依赖：T0.1–T0.5。
  - 内容：汇总 PoC 结果，定案绑定路线、native 版本 pin（1.0.2 或修复版）、平台缺席清单；更新 design.md D7/U2/U3/U4/U5/U6。
  - **2026-12-06 Windows 子决策（非 T0.6 完成）**：Windows 生产构建路线已选定为固定版本源码离线交叉构建，记录见 [phase0-windows-route.md](phase0-windows-route.md)。该选择只确定 Windows 路线；G3（Debian 10）、G5（macOS 双架构）仍开放，T0.6 未定案，本任务保持未勾选。
  - 验收：决策记录完整；任一主发布平台（Windows/macOS）不通过则实验后端不进入 Phase 2 之后的发布路径，Alacritty 不受影响。
  - 回滚：决策可推翻，PoC 产物不进入生产。
  - **执行状态（2026-12-06 定案）**。已定案并勾选。路线 A 和 vt-1.0.2 已固定。用户批准 G3、G5、T3.6 设备互操作及适用平台/WSL 实测延后，编码完成后登记待测试。Windows 测试完毕后即批准发布，实际执行仍按 T5.1 独立确认。[T0.6 定案记录](phase0-route-decision.md)

## Phase 1 现有 Alacritty 抽象重构（行为等价，无 Ghostty）

- [x] **T1.1 引入 `VtEngine` trait 并平移 Alacritty 实现**
  - 依赖：无（2026-12-04 用户批准纯 Alacritty 抽象重构独立先行，不依赖 T0.6；后续 Ghostty 集成门槛不变）。
  - 内容：在 `headless_screen.rs` 内提取私有 `VtEngine` trait；现有 alacritty 状态/操作平移为 `AlacrittyEngine`；worker 线程外壳、命令通道、拦截层（OSC 133/1337）保持。
  - 验收：`cargo test -p codux-terminal-core` 全绿（含内嵌 VT 测试）；快照 DTO、responder、keyframe 字节输出与重构前一致。
  - 回滚：单提交 revert，行为等价。

- [x] **T1.2 facade 新构造入口与诊断访问器**
  - 依赖：T1.1。
  - 内容：新增 `VtBackendKind`、`new_with_backend`、`backend_kind()`、`backend_fallback_reason()`；`new`/`new_with_responder` 委托 Alacritty；feature 关闭时 Ghostty 分支返回回退（reason="backend-unavailable"）。
  - 验收：新增单元测试覆盖「默认构造 = Alacritty」「feature 关闭选 Ghostty = 回退 + 原因」「偏好不被改写」；`cargo test -p codux-terminal-core` 全绿。
  - 回滚：revert；旧构造入口未变，无调用方受影响。

- [x] **T1.3 全量回归（抽象层无行为变化证明）**
  - 依赖：T1.2。
  - 内容：运行现有回归集：`cargo test -p codux-terminal-core -p codux-terminal-pty -p codux-runtime-live --lib`、`cargo test -p codux --bin codux`（桌面 terminal tests；技术勘误：该包无 lib target）、`cargo run -p codux-agent -- smoke pty`。
  - 验收：全部通过，无新增 ignore/skip；必需平台为 Windows——Windows 平台规定回归通过即视为本阶段通过，不再要求验证其他平台（2026-12-05 用户明确修订，适用于纯 Alacritty Phase 1/T1.3，不适用于 Ghostty native PoC、T0.6 技术路线或后续发布）。macOS 记为未执行，但已从本阶段必需验收范围移除，不视为通过。历史双平台标准（Windows 与 macOS 各跑一轮，现有 CI 矩阵）作为旧门槛由来保留于执行状态与 [phase1-regression.md](phase1-regression.md) §10。
  - 回滚：Phase 1 整体 revert。
  - **执行状态（2026-12-04）**：原独立复验 Windows 三库 472 passed / 0 failed / 1 既有 ignored；`codux --lib` 退出 101（无 lib target），实际 `--bin codux` 补验 319 passed / 0 failed / 0 ignored；agent `smoke pty` 两次退出 1，原失败历史见 [独立回归报告](phase1-regression.md) §5–7。主控已确认 B1 技术勘误，保留覆盖及原验收标准。B2 独立诊断修复仅限 smoke 入口/夹具；新增真实 PTY 输出回归 1 passed，原命令实测退出 0 且观察到 `codux-agent-pty-ok`，三库复验 472 passed / 0 failed / 1 既有 ignored，详见 [B2 补充报告](phase1-pty-smoke-followup.md)。Windows 规定回归现均有通过证据，无新增 ignore/skip；B3 macOS 原生回归仍未执行。**2026-12-05 标准修订后的当前状态**：用户明确“不验证其他平台，验证 windows 平台即认为通过”，本阶段必需平台改为仅 Windows；上述 Windows 规定回归（含 B1 勘误后的真实桌面 binary 入口与 B2 修复后的原 smoke 命令）均有通过证据，无新增 ignore/skip，**T1.3/G7 在 Windows-only 范围通过并勾选**。macOS 原生回归记为未执行（B3），已从本阶段必需验收范围移除，不伪记为通过；历史双平台标准及原“完整验收不通过”结论作为历史保留，见 [phase1-regression.md](phase1-regression.md) §10。本修订不改变 T0.6、Ghostty 集成及发布门槛：T2.1 仍因 T0.6 未定案而不得启动；当时 T3.1 的 T1.3 前置已满足，但后续实施按用户要求暂停，Phase 3 未启动；最新 T3.1 单项恢复与结果见本文件顶部和 T3.1。

## Phase 2 Ghostty 适配（feature 内，默认关闭）

> **2026-12-07 执行状态（v20）**：Phase 2/G8 以 completed-with-gaps 收口。T2.1–T2.7 各自验收，T2.6 按既有口径保留六条严格几何 RED；六项不计通过，选项 a 八项例外不扩大。解锁 T4.1 Windows 跨引擎矩阵。[收口记录](phase2-v20-settlement.md)。下列历史增量保留原文。

- [x] **T2.1 最小安全 FFI 层 + 版本校验**
  - 依赖：T1.3、T0.6。
  - 内容：按定案路线落地 feature-gated FFI 模块：版本 pin、编译期/运行期 ABI 校验、回调数据复制、匹配 destructor、panic 捕获；native 库加载失败归一为 capability 不可用。
  - 验收：`cargo check -p codux-terminal-core`（feature 开/关各一次）；版本不匹配/库缺失时返回明确错误而非崩溃的单元测试。
  - 回滚：关 feature；模块不参与默认构建。
  - **执行状态（2026-12-06 定案）**。依赖已满足、可启动。T1.3 已按 Windows 范围通过，T0.6 已定案。此项由后继工作实施并提交 feature 开/关及失败路径证据。[T0.6 定案记录](phase0-route-decision.md)
  - **执行状态（2026-12-06 实施）**。Windows 验收通过：feature 开/关 check exit 0；定向 5 passed，feature-on 全量 157 passed，默认及 feature-off 各 152 passed，均 0 failed / 0 ignored。缺库、版本不符、回调复制与 panic、配对析构、真实固定 DLL 与 exe 同目录回退已验证。Linux/macOS 源码已写，编译及 native 运行待测试。仅勾选 T2.1，GhosttyEngine 未实现、不构成发布授权。[FFI 层报告](phase2-ffi-layer.md)

- [x] **T2.2 GhosttyEngine 核心：feed/resize/快照**
  - 依赖：T2.1。
  - 内容：实现 `process`（64KiB 分块）、`resize`（含 cell 像素尺寸）、快照读回映射到 `TerminalScreenSnapshot`（SGR 4:x/58、OSC 8、宽字符、cursor、input_mode、wrapped_rows）；scrollback 上限按 Codex 设置配置；Windows ConPTY 下 `RESIZE_PULL_SCROLLBACK=false`。
  - 验收：headless_screen 内嵌 VT 测试夹具在 Ghostty 引擎下运行（`cargo test -p codux-terminal-core --features ghostty-vt`），快照字段逐项对齐。
  - 回滚：关 feature。
  - **执行状态（2026-12-06 实施）**。Windows 核心验收通过。feature 开关 check 均 exit 0，默认全量 152 passed、feature-on 全量 188 passed、Ghostty 核心定向 31 passed（其中 24 项复用原夹具），均 0 failed / 0 ignored。隔离部署缺 DLL 安全回退，存在固定 DLL 实际启用 Ghostty；保存偏好不变。native 整页裁剪留存差异及后续专项见报告。Linux/macOS 待测试；T2.3–T2.7 未做，不关闭 G8 或其他阶段，不构成发布授权。[核心报告](phase2-engine-core.md)

- [x] **T2.3 查询应答与事件**
  - 依赖：T2.2。
  - 内容：WRITE_PTY → 现有 `TerminalPtyResponder`；逐条对齐 DSR/CPR、DECRQM、DA、kitty、XTVERSION、OSC 10/11/4；`process_replay` 绝不应答；OSC 52 写入→ClipboardStore（读取拒绝）、BEL→Bell；effects 白名单按 design.md D11。
  - 验收：既有 responder/replay/事件测试（headless_screen.rs:2656-2762 等）在 Ghostty 引擎全绿；无重入/死锁。
  - 回滚：关 feature。
  - **执行状态（2026-12-06 实施）**。Windows 查询应答与事件验收通过；feature 开关 check 均 exit 0，默认全量 152、feature-on 全量 203、responder 定向 15（7 项复用原断言），均 0 failed / 0 ignored。逐字节对照、replay 无应答/事件、effects 白名单、20,000 条 live 查询及同量 replay 限时测试通过。Linux/macOS 待测试；T2.4–T2.7、G8 及 Phase 2 仍开放，不构成发布授权。[应答与事件报告](phase2-responder-events.md)

- [x] **T2.4 keyframe/baseline 与恢复**
  - 依赖：T2.2。
  - 内容：Codex keyframe 编解码、`replace_visible_with_keyframe`/`replace_with_keyframe`、parsed-history 基线在 Ghostty 引擎实现；不持久化 native snapshot（D8）。
  - 验收：keyframe 往返、alt-screen resize、基线保样式/换行、不污染 scrollback 等既有测试全绿；跨引擎（Alacritty 编码 → Ghostty 解码，反向亦然）往返测试新增并通过。
  - 回滚：关 feature。
  - **执行状态（2026-12-06 实施）**。Windows 核心恢复验收通过。feature 开关 check 均 exit 0；默认全量 152、feature-on 216、定向恢复 13（复用 8 项原夹具），均 0 failed / 0 ignored。跨引擎双向 keyframe 与 parsed-history baseline 逐字段相等；主/备用屏、样式、软换行、宽字、预算和不污染历史断言通过。Ghostty origin 仍为 false，隐藏主屏不可读/未证明历史仍安全拒绝，500/2000/200k 与无新增历史落盘合同不变。Linux/macOS 待测试；T2.5–T2.7、G8、G9、Phase 2 仍开放，不构成发布授权。[恢复报告](phase2-keyframe-recovery.md)

- [x] **T2.5 拦截层：OSC 133 / OSC 1337**
  - 依赖：T2.2。
  - 内容：OSC 1337 共享拦截层在 Ghostty 路径复用；OSC 133 按 U7 验证结果选原生 semantic prompt 或共享拦截；prompt_marks 绝对行坐标合同保持。
  - 验收：OSC 133 跨 chunk、OSC 1337 图片锚定既有测试全绿；prompt_marks 差分一致。
  - 回滚：关 feature。
  - **执行状态（2026-12-07 实施）**。Windows 核心拦截验收通过。feature 开关 check 均 exit 0；默认全量 152、feature-on 223、定向 7 passed（含 2 项原夹具），均 0 failed / 0 ignored。修正 Ghostty 缓冲绝对行；U7 同语料 native primary 行 505 条而共享 cap 500，保留共享拦截。两引擎 prompt_marks、图片锚定、分块与预算通过。Kitty 外部图片 medium 默认关闭。Linux/macOS 待测试；T2.6–T2.7、G8、G9、Phase 2 仍开放，不构成发布授权。[拦截报告](phase2-interception.md)

- [x] **T2.6 语料差分测试**

  - **执行状态：completed-with-gaps（v20 全选 c）**。按下列既有验收行收口。A1/V2/A3.3/A3.10/A3.12 的八项限定实验差异或限制已验证并经独立复审，A3.9 已修复，其余合同违反项清零。A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 六条几何严格 RED 保留为开放缺口，0/6/0、exit 1，不计通过，不凭 Core 通过判几何等价，不新增例外。G8/Phase 2 同为 completed-with-gaps，解锁 T4.1 Windows 矩阵。精确几何仍使用默认 Alacritty。[收口记录](phase2-v20-settlement.md)。下列状态批注为各自时点的历史原文。

  - **当前 Desktop 子缺口增量（2026-12-07）**：[专项报告](phase3-feature-on-desktop-integration.md)。原 feature-on 337/4/0 exit 101 重现，四条既有夹具 RED→GREEN；实际 Ghostty 与默认 Desktop 均 341/0/0，缺 DLL 定向 7/0/0；Core on 256/0/0、off 152/0/0、runtime-live 340/0/1，均 exit 0。四项为夹具 feature-awareness 缺口，生产接线已存在。测试名和默认覆盖不变，无新增 ignore/skip、未改选项 a 边界或 core。下列 v19 合同修订及独立复审中的四项 RED 为当时历史状态。T2.6 未勾选，G8/Phase 2 不关闭；剩余几何、负载、平台及发布门槛不变。
  - 依赖：T2.2–T2.5。
  - 内容：用 `CODUX_TERMINAL_CAPTURE` 录制的 `.ans/.idx` 语料（capture.rs:48-90）+ 真实负载（zsh/bash/pwsh、vim/tmux、Claude Code/Codex、CJK/emoji、SGR/OSC 8/52/133、alt-screen）对两引擎做快照差分；差异分类：合同违反（必须修复）vs 可接受语义差异（记录）。
  - 验收：差分报告归档；按 v19 选项 a 修订后的合同，A1/V2/A3.3/A3.10/A3.12 仅限实验 Ghostty 的文档化差异/有限恢复限制，逐项通过精确判据且清单经评审；其余合同违反项清零，A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 仍开放，不凭 Core 通过判为几何等价。默认 Alacritty 原合同及历史安全拒绝不变。
  - 回滚：关 feature；语料与报告保留。
  - **A3 几何分类增量（2026-12-07，Windows，未关闭）**。[专项报告](phase2-emoji-a3-geometry-fix.md)。A3.2/.4/.5/.6/.11 native 责任层，A3.8 native 宽度＋来源绝对 CUP＋共同 DTO spacer 投影；mode 2027 候选会改变既有 ZWJ/肤色等 cell，未实施。独立严格几何前后均 0/6/0 exit 1；修复 0 项、决策材料 6 项，六项保持开放，无新增接受差异。A3 定向 21/0/0、Core on 257/0/0（原 256 名完整）、off 152/0/0、runtime-live 340/0/1、Desktop 默认 341/0/0 均 exit 0；Desktop on 实际 runner 341/0/0 exit 0，本 Work 不计另 Work 负责的四条夹具为通过，仅核对其余 337 项。原判据、选项 a 例外、既有 ignore 数不变。T2.6 未勾选，G8/Phase 2 不关闭；其他环境待测试，U10/T4.3、T5.1 不变。
  - **当前执行状态（2026-12-07，v19 选项 a）**：[逐项修订报告](phase2-contract-revision-option-a.md)。A1×3/V2×2/A3.3/A3.10/A3.12 已修订为实验后端限定差异/限制，原 13 条 Core RED 实测重现后按新判据验证；A3 定向 20/0/0、Core feature-on 256/0/0、feature-off 152/0/0、runtime-live 340/0/1、Desktop 默认 341/0/0（均 exit 0）；Desktop 实际 feature-on 337/4/0（exit 101，原 4 条失败不变）。Core 通过不等于 A3 几何或完整历史恢复通过。P1-2 既有安全拒绝与短历史通过。保留开放几何、真实负载验证、差异清单独立复审；T2.6 未勾选，G8/Phase 2 未关闭。其他环境待测试，U10/T4.3 与 T5.1 不变。下列 RED 记录为修订前历史证据。
  - **选项 a 独立复审增量（2026-12-07）**。独立复审结论 ACCEPTED_WITH_LIMITS，无 blocking finding，原文见[复审归档](phase2-contract-revision-rereview.md)。完整性、实验后端限定范围、断言零未授权弱化、回归证据、门槛保留、一致性六项通过。限定范围：A3.10/A3.12 的安全拒绝证据只有 Core 原语判据；A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 几何仍开放；Desktop feature-on 四条既有 RED 未修改，也未计为通过；其他环境仍为待测试。A1/V2 用户决策门已关闭。T2.6 保持未勾选，G8/Phase 2 不关闭，不构成发布授权。
  - **2026-12-07 Windows 实测及后继修复（未关闭）**：[语料差分报告](phase2-corpus-diff.md) 和[留存修复报告](phase2-retention-fix.md)。独立评审 REJECTED。A1 实测 key 34 不限字节、key 35 = 500；完整页 573 行，500 档仅实留 24 行，仍为合同违反；2,000 行档达到页粒度下限。V1 普通行修复仍通过，V2 两条严格 RED 均未关闭。P1-2 新 pane 静默接受长历史短缺已复现，候选验证不一致则安全拒绝。A2 接受附记录，A3 emoji 布局和光标差异开放。Windows feature-on 完整验收未通过；其他环境待测试。不勾选 T2.6。
  - **复审增量（2026-12-07）**。独立复审 ACCEPTED（仅限分类、披露与台账纠正经独立复核成立）。A1/V2 仍为开放的合同违反，三条 A1 与两条 V2 严格 RED 保留；T2.6 不勾选，G8/Phase 2 不关闭。P1-2 安全拒绝闭合不等于长历史完整恢复通过，A3 仍开放。不构成发布授权。[独立复审归档](phase2-retention-rereview.md)
  - **A3 修复增量（2026-12-07，Windows x64，未关闭）**。[A3 修复报告](phase2-emoji-a3-fix.md)。A3.3 直接 C ABI 读出缺 VS16，adapter 无损传递，保留 RED；A3.9 紧边界 0→1 CUP 覆盖已在独立测试修复（完整及可见 keyframe，原历史不变）；A3.10 硬/软换行相同 keyframe 字节，试验编码破坏既有等价断言后撤回，设计缺口 RED；A3.12 同紧凑 ANSI 产生不同物理行分界，去 keycap 后仍双向重复/缺失，未找到安全最小修复，保留 RED。Core A3 定向 3/8/0、feature-on 234/13/0（均 exit 101）、feature-off 152/0/0 exit 0；runtime-live 340/0/1、Desktop 默认 341/0/0（均 exit 0）；Desktop 实际 feature-on 337/4/0 exit 101，既有 4 条失败不变。原 5 条 A1/V2 RED 不变，A3 几何仍开放，新增可接受差异 0 项，其余环境待测试。T2.6/G8/Phase 2 不勾选，不构成发布授权。

- [x] **T2.7 ConPTY / resize 专项回归**
  - 依赖：T2.2。
  - 内容：Windows vendored ConPTY 下 vim/tmux/PowerShell 反复 resize、窗口拖动突发收敛、老 Win10 内置 ConPTY 回退路径；macOS/Linux resize 对照（U9）。
  - 验收：无屏幕错位/历史丢失；`cargo test -p codux-terminal-pty`（含 Job 进程树回归）全绿。
  - 回滚：关 feature。

  - **执行状态（2026-12-07 实测，仅 Windows vendored PowerShell 范围）**。新增真实 ConPTY resize 夹具；两引擎各 37 次 resize（含 33 次连续突发），40 条历史哨兵完整，73 字符长行按软换行重建，最终八行一致。Ghostty 扩高不拉回历史，Job 关闭前 active=0、shell exit=0、无强杀。PTY feature 开关全量各 5 passed，core 开关 check 均 exit 0，core 默认 152、feature-on 223 passed，均 0 failed / 0 ignored。Vim 启动受限、tmux 未找到、旧 Win10 内置 ConPTY 及 Linux/macOS 待测试；本项不关闭 G8、G9、Phase 2 及发布执行确认。[专项报告](phase2-conpty-resize.md)

## Phase 3 设置持久化与创建路径接线

> G9/Phase 3：completed-with-gaps（v26 用户接受剩余缺口，参照 T2.6/G8）。T3.6 未勾选，完整 D5、origin 及真实设备、适用平台/WSL 等开放子项不计通过。[缺口台账](implementation-gaps.md) 保留全部证据。

- [x] **T3.1 设置键与归一**
  - 依赖：T1.3（可与 Phase 2 并行）。
  - 内容：`settings.json` 新键 `terminalVtBackend`；`SettingsSummary.terminal_vt_backend`、`default_summary.rs`、`summary_from_raw`、`AppSettings` serde default、`sanitize_settings` 未知值归一 `"alacritty"`；`SettingsService::set_terminal_vt_backend`。
  - 验收：`cargo test -p codux-runtime --lib` settings 测试新增覆盖：缺失键→默认、未知值→alacritty、大小写/空白归一、旧配置文件加载不触发迁移写回。
  - 回滚：revert；旧配置无此键时行为即现状。
  - **执行状态（2026-12-05）**：当时仅 T3.1 获准恢复。新增四组行为测试及真实隔离文件验证，缺失/非法值归一、旧配置无迁移写回及 Ghostty 偏好持久化均通过。Windows 定向 28 passed；全库首轮因 TEMP 位于 Git 工作树内有 5 项非设置测试失败，恢复原始隔离 TEMP 后同一代码全库复验退出 0（413 passed / 0 failed / 5 既有 ignored），保留首轮失败及复验证据，详见 [phase3-settings-persistence.md](phase3-settings-persistence.md)。当时 T3.2–T3.6 未启动，G9 不关闭；后续单项恢复 T3.2 见下条。

- [x] **T3.2 RuntimeService 包装与设置动作**
  - 依赖：T3.1。
  - 内容：`RuntimeService::set_terminal_vt_backend`（经 `update_settings_with_side_effects`，无既有会话副作用）；`settings_actions.rs::set_terminal_vt_backend`（save_settings_async + status_message）。
  - 验收：保存→summary 更新→状态栏反馈链路测试；确认不触发既有 pane 热更新或会话替换。
  - 回滚：revert。
  - **执行状态（2026-12-05）**：仅 T3.2 获准恢复。RuntimeService 包装、异步保存成功/失败反馈与跨窗口偏好 summary 同步已实现；真实目标不可写返回 Err、不变更缓存或广播成功事件。新增 2 个 runtime、2 个 desktop 测试（含 Windows headless 真实 pane/PTY），确认未调用热更新、会话实例/屏幕/配置不变。Windows 全量命令退出 0：runtime 415 passed / 0 failed / 5 既有 ignored；desktop binary 321 passed / 0 failed / 0 ignored。首轮 RED 及夹具隔离失败、回读证据见 [phase3-settings-actions.md](phase3-settings-actions.md)。不新增 ignore/skip，当时 T3.3–T3.6 继续暂停，G9 不关闭；后续单项恢复 T3.3 见下条。

- [x] **T3.3 设置 UI：选项、实验标注、禁用与偏好展示**
  - 依赖：T3.2。
  - 内容：General「Terminal Text」卡片新增行（Terminal Shell 之后）；Alacritty（默认·稳定）/Ghostty（实验）选项；capability 不可用时禁用 + 原因；偏好 Ghostty 但回退时展示「实际 Alacritty + 原因」且不改写保存值；i18n en/zh/ja/ko。
  - 验收：桌面原生窗口验收四种状态（可用/禁用/偏好回退/切回）；截图或可复现步骤归档；`cargo test --locked --offline -p codux --bin codux` 全绿（原 `--lib` 为与 B1 相同的技术笔误，该包无 lib target，覆盖要求不变）。
  - 回滚：revert UI 提交；设置键保留无副作用。
  - **执行状态（2026-12-05）**：仅 T3.3 单项恢复。General Terminal Text 行、默认/实验标注、真实 capability 禁用、偏好/实际本地实例报告、四语及行内保存反馈已实施；已保存 Ghostty 不自动写回，可切回 Alacritty。原生 Win32 独立测试窗口四态通过（可用态明确测试预览、不改变生产能力），附真实不可写失败。Windows 定向 6 passed、全量 325 passed / 0 failed / 0 ignored，core 双定向与 Windows manager identity 补验通过；原生测试首轮 Root 重入失败已定向修复并复验，不新增 ignore/skip。可复现步骤、实际日志和隔离配置回读见 [phase3-settings-ui.md](phase3-settings-ui.md)。T3.3 勾选，G9 保持开放；当时 T3.4–T3.6、Phase 2/4/5 继续暂停，无 Ghostty 引擎集成或发布授权。

- [x] **T3.4 创建路径接线**
  - 依赖：T3.1、T1.2（Ghostty 实际生效另需 Phase 2）。
  - 内容：`TerminalConfig.vt_backend` + `terminal_config_for_settings` 读取；`TerminalPtyConfig.vt_backend`（`#[serde(skip)]`）+ `terminal_pty_config_with_view` 组装；session.rs:137 与 model.rs:79 改用 `new_with_backend`；创建点 3（remote_pty/FFI）与测试夹具保持 Alacritty；确认后端字段不参与 `RequestedTerminalIdentity`。
  - 验收：`cargo test --locked --offline -p codux-runtime-live -p codux-terminal-core --lib` 及 `cargo test --locked --offline -p codux --bin codux` 全绿（原 desktop `--lib` 与 B1/T3.3 同为技术笔误，无 lib target，覆盖不变）；新增测试：设置切换后既有会话复用不变、新建实例用新偏好、远端 create 载荷不含后端字段（serde 往返测试）。
  - 回滚：revert 接线提交；facade 旧构造入口仍在。
  - **执行状态（2026-12-06）**：用户恢复本项与后续全部非阻断暂停；完成新建两 screen 接线、真实 PTY/pane/hosted renderer 测试、同 identity 复用、偏好保存值不变及远端 wire 隔离；保留两组 RED。最终两库全量（328 + 142 passed、1 既有 ignored）、desktop binary 325 passed，均 0 failed；远端实际载荷与 host plan 各 1 passed、agent Windows 编译检查通过。无新增 ignore/skip，无 Ghostty 实际引擎、native/feature、PTY 或协议 DTO 变更。详见 [phase3-creation-wiring.md](phase3-creation-wiring.md)。T3.6 由后继 Work 验证，不提前通过；T3.5 因 T2.1 未满足仍阻塞，G9 保持开放。

- [x] **T3.5 回退报告与诊断**
  - 依赖：T3.4、T2.1。
  - 内容：构造回退时 `runtime_log_line` 记录实际后端 + 原因；桌面创建回退状态提示；设置页偏好/实际差异展示联动。
  - 验收：feature 关闭构建中保存 Ghostty 偏好 → 新终端实际 Alacritty、日志与 UI 均含原因、保存值不变（可复现验收步骤）。
  - 回滚：revert；回退本身仍安全（只是少了报告）。
  - **执行状态（2026-12-06）**：T3.4、T2.1 依赖已满足，Windows feature-off 验收通过。原生隔离窗口内真实新宿主和桌面 screen 均为 Alacritty、原因 `backend-unavailable`；实际运行日志各一条，创建状态/提示及原设置行联动，Ghostty 保存值字节不变。RED 101，同命令 GREEN 0（1 passed）；runtime-live 340 passed / 1 既有 ignored，core 152 passed，desktop binary 339 passed，均 0 failed，无新增 ignore/skip。[回退报告](phase3-fallback-reporting.md)。Linux/macOS、设备及适用平台/WSL 实测仍待测试，T3.6、G9、Phase 3 保持开放，不构成发布授权。

- [ ] **T3.6 作用范围与生命周期回归**

  - **v26 收口注记**：G9/Phase 3 已带缺口收口；T3.6 保持部分完成、未勾选，不宣称完整 D5 通过。其他环境待用户安排后重启实测。

  - **Windows 实际 Ghostty 新建与生命周期增量（2026-12-07）**：[Desktop 专项报告](phase3-feature-on-desktop-integration.md)。四条既有夹具在固定 DLL 下通过；真实 UI 保存、host/pane 实际 Ghostty、新建 split、项目切回、双进程布局/身份恢复及独立内存 tail 一次 replay/零待发送输入均通过。默认和缺库安全回退保持严格；旧磁盘 marker 0/预期 1 失败证据不改，现合同不要求跨进程历史落盘。G9/T3.6/Phase 3 仍开放，真实设备、WSL、其他平台及完整产品场景待测试，T4.3/T5.1 未放行。

  - **当前定向修复（2026-12-06，[§13](phase3-retention-boundary.md#13-2026-12-06-live-与-unicode-定向诊断修复)）**：可解释 LIVE 游标覆盖及隐藏游标反例、独立 UTF-8 混合非法/半截 suffix 反例均 RED→GREEN；原始 cmd/type ingress 645 个合法编码 U+FFFD，改为隔离 Unicode 行输出后两次实际 native 目标字符精确序列、父/子0各28/28，FFFD0。新 pane 关联 baseline 水位8446→live8712，host/pane grid/wrap/cursor 相等；Unicode 超留存安全拒绝、hidden-primary/有界retry/历史无额外写入仍通过。首轮历史 LIVE 精确触发未捕获，§12 失败保留，不泛化字符/平台范围。无需新增用户签署；历史原点/真恢复及产品、跨设备/WSL/移动端/其他平台/跨引擎和发布门槛保持。T3.6 未勾选。

  - 前轮原生专项（2026-12-06，[§12](phase3-retention-boundary.md#12-2026-12-06-当前修复原生专项复验六个全新隔离夹具)）：当前两次 feature-on 成功构建、六个随机隔离夹具。最终 line/unicode/alt 父/子 0/0，各 28/28 完整窗口，专项均实际到边界、两次 ack Err、底部/primary/wrap/anchor/identity 无变化、输入安全及仅 loopback；Unicode 真 reflow。首轮 Unicode 完整窗口 LIVE=0、父101 保留；宿主 U+FFFD 已出现，后续局部稳定性/字符保真不能关闭。低于2k历史起点不可区分、独立磁盘 output_tail 0 vs1 及其合同二选一、完整产品与跨设备/WSL/移动端/平台/跨引擎门槛保持；不等于超留存恢复。已有隔离测试授权，无新增签署条件；T3.6 未勾选。
  - **前一轮限定验收（2026-12-06）**：[专项报告](phase3-hosted-loopback-reconnect.md#隐藏-primary-恢复与同会话有界重试2026-12-06)，完整保留窗口内旧 alt→normal 隐藏历史/anchor 与首次拒绝→同 session 有界重试完成。最终 C/D 两独立 Windows 真实 pane→controller→host→PTY，28/28 true、child/父 0；原 20 条保留，失败原画面/历史、旧 generation 隔离、四 marker、输入安全、viewport/nonce/engine/偏好、新 pane 与隔离通过。32/31 samples、60/59 rows 全 loopback、受控关闭 remaining={}。controller 9/core 144/desktop 16+8、feature-off 0。超留存衔接的具体反例及最小方案见 G9，磁盘 RED 独立二选一仍待决，其他平台/完整产品/跨引擎和原阶段/发布门槛保持；本任务未勾选。
  - **超留存核验（2026-12-06）**：[专项报告](phase3-retention-boundary.md) 已只读核验三组既存运行。line 组 `accepted-truncated`/`safe=false`，旧 BASE 消失、旧历史行身份被同形新行替代、父 101；unicode/alt 组 `rejected-unchanged`、父 0，但 unicode 缺当前 reflow 字段/文件，alt raw 不完整。三组 28/28 仅原 C/D 断言，不含 retention；三次运行早于当前 reflow/ack/attempts 源码与驱动，当前二进制已被覆盖、build5 无成功记录。模型级 `hosted_repeated_retention_boundary_requires_row_identity` 在当时源码 FAILED 101。当前有界修复已 RED→GREEN，见 [专项报告 §11](phase3-retention-boundary.md#11-2026-12-06-有界模型安全修复当前-work)：原断言和完整历史、锚点、无查询应答均通过，默认 feature-off 9 项 hosted、1 项重连、6 项内存 controller、1 项 host cap 通过，check/diff 0；低于 2k 的配置/字符留存身份仍不可区分，已有正式字段不改义，需要确认原子历史起点证明及真恢复合同。最新原生 reflow/ack/attempts 未运行，独立磁盘 marker 0 vs 1 及其 HITL、其他平台/跨设备/WSL/移动端/跨引擎/性能和发布门槛保留。T3.6 不勾选。
  - **后继实施（2026-12-06）**：[专项报告](phase3-hosted-loopback-reconnect.md) 历史/live 分流修复，定向 controller 4、desktop 42 passed，feature-off 0；严格 Windows 原生 child 0、父驱动 101（13/15 true），103 samples/201 rows 全 loopback。旧 GAP=0、重连 BOUNDARY 宿主 screen=1/旧=0，保留 RED；真实新 pane alt baseline 与历史 CSI ?996n 无 PTY 输入（35→35）通过，既存 screen alt 恢复仍未通过。保持原 session/PTY/创建时引擎/screen、viewport、偏好及隔离验证，未改 wire。历史 absolute raw resume 提案保留作增量方案备选；D5/D8 已批准的 baseline/keyframe 恢复可先行实施，不以 raw 合同审批阻断；需严格复验，磁盘合同独立，T3.6/G9/Phase 3 保持开放。
  - **本轮最新（2026-12-06）**：[宿主基线事务严格复验](phase3-hosted-loopback-reconnect.md#既有宿主基线恢复事务2026-12-06)：按 D5/D8 复用 requestId/chunk/bufferEnd/seq 实施，从历史 13/15 RED 转为两轮 20/20 true，严格父 0；旧 normal/alt screen、history/anchor、四 marker 各一次、同 session/PTY/engine/viewport、安全 replay、第二 PTY 隔离和偏好、新 pane reattach 均验证。未改 wire/持久化/依赖。保留窗口/隐藏 primary 转换和失败重试边界，以及独立磁盘 RED、其他完整场景仍开放，T3.6/G9/Phase 3 不勾选。

  - **此前 hosted 联调（2026-12-06）**：[专项报告](phase3-hosted-loopback-reconnect.md)。Windows 原生 pane + 真实 desktop host/controller/PTY，严格 loopback 99 samples/196 rows，feature-off check exit 0；同宿主 session/created_at/进程 nonce/Alacritty/viewport 连续，已存在 pane rebind 的 live 恢复；新 pane 真实 reattach 单次 baseline 和 live marker、第二 PTY 隔离、Ghostty 偏好安全回退/保存读回通过。严格驱动 exit 101（11/12 true），仅旧 screen 断线期间 GAP=0 vs 1：现有 list-only rebind 不取得 baseline，需独立补齐同 screen 缺帧恢复且去重，不擅改产品合同/协议。保留该 RED 及磁盘 RED；T3.6、G9、Phase 3 开放，其他原依赖和发布门槛不变。
  - **独立历史合同核查（2026-12-06，静态源码证据，无运行验证）**：已确认磁盘仅布局/身份、boot tail 为空、项目切换为进程内缓存；没有跨进程输出生产者。调试 `CODUX_TERMINAL_CAPTURE` 不能用于恢复，含输入历史的 runtime summary 不可整体落盘。保留严格 disk replay RED 0 vs 1（见 [生命周期报告 §6](phase3-lifecycle-regression.md#6-独立历史合同核查)）。需用户明确不新增落盘并收敛重启合同为结构/身份/创建时引擎及有 tail 时安全 replay，或另批受限输出持久化合同（内容、容量、保留/删除/清除、正常退出/崩溃、隐私，排除输入历史）；未选择、不阻断本机 hosted 联调。 后继用户 v12 已选择不新增落盘，旧二选一为历史记录；见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)。
  - 依赖：T3.4。
  - 内容：验证 design.md D5 全表：拆分视图、项目切换恢复、应用重启布局/身份/split tree 恢复及重建屏幕按创建时设置（必要安全回退先于恢复字节；已有非空 output_tail 时安全 replay 一次且不应答，不要求跨进程输出历史、不新增输出或输入历史落盘）、断线重连 reattach、远端 pane、WSL、agent、移动端固定 Alacritty；切换设置不销毁/重启任何既有会话与进程。
  - 验收：自动化（manager/viewport/恢复测试）+ 手动场景清单逐项记录；`cargo run -p codux-agent -- smoke pty|transport|serve` 通过。
  - 回滚：设置切回 Alacritty（用户级）或 revert 接线（实施级）。

  - **执行状态（2026-12-06）**：部分完成，详见 [phase3-lifecycle-regression.md](phase3-lifecycle-regression.md)。Windows 真实 pane 恢复刷新 RED → 最小修复，desktop 全量 325 passed；真实 manager reattach/viewport 专项 1 passed；baseline/replay/恢复定向与 agent pty、隔离 Windows stdio 已验证。transport/serve 预检发现外联风险未执行，后继 Work 新增原生窗口夹具实际正式 split、双项目切换/切回、受控关闭与独立进程磁盘结构恢复，普通定向 1 passed / 0 failed（非完整产品入口），严格 disk output_tail 同代码失败（0 vs 1，两个子进程均 0）；后继增加 smoke-only 工厂与 Windows 夹具，初版 wildcard 停止后禁 portmapper，serve 两次失败后修复夹具，最终两个显式 loopback smoke exit 0，所有原域断言、真实 terminal marker 和 3/42 次进程采样通过，默认 feature-off 检查通过，详见 [本机隔离烟测证据](phase3-loopback-smoke.md)；原默认命令未执行。旧磁盘 RED（0 vs 1）保留，现合同不要求跨进程输出历史；布局/身份恢复及独立内存 replay 已定向通过，见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)；低于留存上限的历史起点证明、超留存真实恢复、完整产品、跨设备、WSL、移动端及其他适用平台仍待补齐；两偏好均实为 Alacritty，不作跨引擎证据。T3.6 不勾选；G9/Phase 3 不关闭，原门槛不变。

  - **2026-12-06 修订重启分支**：旧磁盘 RED（0 vs 1）保留，现合同不要求跨进程输出历史；布局/身份恢复及独立内存 replay 已定向通过，见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)。原生定向 1 passed / 337 filtered，create/restore 子进程均 0；core replay 4、fallback 1、两项 desktop model 定向通过。两种偏好实际引擎均为 Alacritty；只改测试及 Spec/报告，不新增生产持久化。T3.6/G9/Phase 3 仍开放。

- [x] **T4.1 跨引擎组合矩阵**
  - **执行状态：completed-with-gaps（v23 选项 a，Windows 范围）**。依据[合同修订及回归记录](phase4-origin-contract-revision.md)及独立复审 ACCEPTED_WITH_LIMITS（无 blocking finding，`work_6e57105c-e7a1-448e-af84-9a980baa585d`），本项已勾选，T4.2/T4.3 解锁。Ghostty 宿主 origin 未证恢复缺口作为文档化开放限制保留，不计恢复通过。移动端两组及其他环境仍待测试；G10、T3.6/G9/Phase 3 不关闭。[收口记录](phase4-t41-settlement.md)。下列执行批注保留当时状态。
  - **2026-12-07 origin 证明缺口评估（开放）**：[责任分类与决策材料](phase4-origin-proof-gap.md)。直接致因是 adapter 恒返回 false，主要约束是固定 1.0.2 native ABI 无完备历史起点/驱逐完整性观测，core/runtime/协议和接收端正确拒绝。当前合同内无已证可落地的 T4.1 恢复路线，受限候选未获正式正证据；a（实验限制独立验收修订）/b（另行授权 native/协议调查）/c（保留 RED）均待用户决定，未实施、不改判据、不扩大 v19/v20 许可。T4.1 不勾选，T4.2/T4.3 不解锁；U10、T5.1 与其他环境待测试门槛不变。
  - **2026-12-07 Windows 定向实测**：[四组合矩阵](phase4-combination-matrix.md)。四条 Windows iroh controller 串行通过；原始 `controller` 过滤还选中待测试的 WSL 黑板用例，命令非零。已按 RED→GREEN 修复已接受 baseline 后 live 缺口的自动重同步及 ACK 竞态。四组实际 native 桌面模型已执行（无回退）；Alacritty 宿主两组分层恢复通过，Ghostty 宿主两组因 `primaryOriginComplete=false` 依现行 V1 合同安全拒绝，恢复缺口仍开放，不计通过。独立 live/viewport 分层结果见报告；移动端两组及其他环境待测试。**T4.1 不勾选**，不新增合同例外、不关闭后续门槛。
  - **v20 放行范围（2026-12-07）**：Phase 2/G8 已带缺口收口，用户批准继续 Windows 矩阵及后续测试、发布准备。六条几何 RED 随附，不计通过。T3.6 未勾选，G9/Phase 3 仍开放；其他环境（含移动端矩阵）待测试。本项仍须实际验收。[收口记录](phase2-v20-settlement.md)。
  - **2026-12-07 v23 选项 a 合同修订**（当前状态）：[修订及回归记录](phase4-origin-contract-revision.md)。依据 `t41-origin-option-a`，仅文档化实际固定 Ghostty 1.0.2 宿主 origin 未证的实验恢复限制；上述历史批注保留。V1 gate、成功候选判据、默认 Alacritty 及其他门槛不变。合同已修订，待独立复审；T4.1 未勾选，T4.2/T4.3 不解锁。
  - 依赖：Phase 2、T3.6。
  - 内容：宿主 {Alacritty, Ghostty} × 桌面渲染 {Alacritty, Ghostty} × 移动端 {Alacritty} 全组合：baseline/keyframe 恢复、live 流、viewport handoff、seq gap 重同步。逐组合、逐场景记录结果。实际固定 Ghostty 1.0.2 宿主的 V1 primary origin 未证时，初次及重连 baseline、seq gap 后重新 baseline 按实验限制记录：安全拒绝，恢复缺口开放，不计恢复通过。独立 live 与 viewport handoff 分别验证，不计为正式 hosted 会话恢复成功。
  - 验收：Windows 先使用有界过滤 `cargo test -p codux-runtime -- --ignored remote::controller::e2e`（iroh 往返/重连，以 `--test-threads=1` 串行验证四条 Windows iroh 用例）+ 手动矩阵记录。原全量过滤 `cargo test -p codux-runtime -- --ignored controller` 保留为历史/参考，其中 WSL 用例待测试，不作为 Windows 有界回归命令。Alacritty 宿主的两个桌面渲染组合维持原恢复判据（baseline/keyframe、live、viewport handoff、seq gap 重同步全部通过）。仅限 v23 选项 a 单独批准的实际固定 Ghostty 1.0.2 宿主 origin 未证限制，安全拒绝且原状态保留为合格保护行为，恢复仍开放、不计通过；独立 live 与 viewport 必须分别通过。其余原判据不变。经本条单独批准及回归独立复审后，方可在 Windows 范围按 completed-with-gaps 另行收口；移动端及其他环境仍待测试、不计通过。
  - 回滚：任一组合失败 → 实验后端不发布，定位修复后重跑。仅对 v23 选项 a 单独批准的实际固定 Ghostty 1.0.2 宿主 origin 未证且安全拒绝限制，经回归独立复审后，不以该限制单独阻断 Windows 后续测试与发布准备。除此之外仍按原回滚；非安全拒绝、错误接纳或画面改变、静默假成功及其他合同违反仍阻断。

- [ ] **T4.2 远端同步/恢复与 AI CLI 回归**
  - **执行状态：completed-with-gaps（v26，Windows）**。用户接受剩余开放缺口，本项带缺口收口，不勾选为 PASS。12 场景仍为 2 PASS、2 PARTIAL、1 DIFFERENCE、7 NOT_RUN；层85–88 共 0 新增产品 RED。OSC133 跳转、图片/共享 OSC1337 64 MiB 字节预算、Nerd Font 字形及选区子项保留通过；剪贴板 error5 根因 UNDETERMINED（观察驱动限制，非产品 RED）、通知 NOT_PROVEN、BEL NOT_RUN。七项真实会话及远端图片未计通过，详见[补充报告](phase4-t42-windows-interactive-supplement.md)和结构化证据 `target/t42-windows-interactive-supplement/final-status.json`。下列批注保留历史结果和原补测条件。
  - **层88定向诊断**：见[补充报告§8](phase4-t42-windows-interactive-supplement.md#8-层88剪贴板只读安全诊断与143帧全量候选区判读)及本页最新横幅；根因UNDETERMINED，通知全部143帧候选角区已读图但HWND外toast未覆盖，计数不变。释放条件为获准通道实际合成marker回读／用户核验，以及toast可见观察表面和真实前台时序；不重放旧发送、不改任务框。
  - **追加补测（2026-12-08，当前）**：见[报告§7](phase4-t42-windows-interactive-supplement.md)。2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN不变；交互会话内剪贴板两项仍error5，通知及时采样未证、BEL无音频通道；仅共享OSC1337 GUI字节预算子项新增PASS（35×3MiB输入，留21图/63MiB）。场景5/8/9不升级，远端/复杂TUI未测；真实关闭0/Data元数据差异0。下条为前批次历史，所有任务框不变。
  - **执行增量（2026-12-08 Windows，仍未勾选）**：[补充报告](phase4-t42-windows-interactive-supplement.md)；2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN（9项仍未完整通过，局部进展不计通过）。原marks/effects不重放；图片、字体补充WGC和runtime证据已落盘。OSC52及选区剪贴板回读为观察驱动error5限制，BEL/通知未证；复杂TUI/IME/真实AI/编辑器/WSL/SSH/U14等精确门槛见报告§2–4。无新增合同例外，六条A3 RED与origin缺口不改判，T5.1条件未达。
  - **历史执行状态（2026-12-07 Windows）**：[真实负载报告](phase4-realworkload-regression.md)，12 场景 = 1 通过 + 1 已知差异 + 10 待测试；新增合同违反 0、例外 0。未勾选，U14 真实应用与其他环境待测试。
  - 依赖：T4.1。
  - 内容：既有手动回归清单（源码调研报告 §10）在 Ghostty 宿主下重跑：Claude Code alt-screen handoff、codex 标题 spinner/OSC 9;4、OSC 133 跳转、DEC 2026/2031、OSC 52/BEL/通知、kitty 应用（nvim/helix）、IME、宽字符/Nerd Font、内联图片、租约过期移交、WSL/SSH/agent 终端；复验 `TERM_PROGRAM=ghostty` wrapper 兼容（U14）。
  - 验收：清单逐项记录通过/差异；合同违反项清零。
  - 回滚：同上。

- [x] **T4.3 性能与资源对比**
  - **执行状态（2026-12-07 v25，Windows）**：验收判据已满足：[性能对比报告](phase4-performance-comparison.md) 18 组基准均 exit 0，[选项 B 补测](phase4-u10-option-b-supplement.md) 已归档。显著劣化项已提交用户决策，v25 选择 A 接受已量化的 Windows 差异，仅限实验 Ghostty 后端。本项已勾选。证据：`work_result:partner_run:action_b7cef293-7f25-45ba-8a42-a83020264ca7:COMPLETED`、`work_result:partner_run:action_4f67ba76-d71e-4210-b6ee-98cb45f853b7:COMPLETED`。不新增合同例外、不关闭原开放缺口；Desktop 整机端到端和长期真实 TUI 仍为 `NOT_RUN`，不宣称整机性能等价。
  - 依赖：T4.1。
  - 内容：真实语料下 1/10/100 终端的 RSS、输出吞吐、快照延迟、resize 耗时对比（两后端同机同语料）；Ghostty page 开销与图片存储上限实测（U10）。
  - 验收：对比报告归档；显著劣化项提交用户决策，不擅自放行。
  - 回滚：数据保留；决策可否定实验发布。

- [ ] **T4.4 打包、许可证与 CI**
  - **执行状态：completed-with-gaps（v26，Windows）**。G10/Phase 4 同步带缺口收口，参照 T2.6/G8；本项未勾选、不计 PASS。off/on 真机安装、启动、卸载、残留核查及稳定版恢复已完成；七项实装功能 7 PASS，见[第三轮报告](phase4-windows-real-install-functional-r2.md)和 `target/t44-real-install-functional-r2/final-status.json`。恢复版真实 GUI、正式 CI 均 NOT_RUN；许可证用户材料门槛已按 v25 签署收口，Rust 68 项上游原文＋4 项辅助证据仍为 72 开放，3 项无声明单列，uucode 2 份引用原文仍缺。其他环境待测试。所有开放子项不计通过，原证据及未来补测条件保留；下列执行批注为历史。
  - **第三轮实装功能（2026-12-07，当前：七项 7 PASS，整体 completed-with-gaps）**：[逐项报告](phase4-windows-real-install-functional-r2.md) §1–6，`target/t44-real-install-functional-r2/final-status.json`。Active 图形会话、release runtime/输出通道及工具哈希核验后，真实隔离 off/on 包通过七项功能链；用 live screen 诊断与模块变化证明实际引擎，不凭偏好推断。切回时旧 T01、T02 依次 UI 关闭，仅存新 T03 的诊断为 Alacritty。各项独立 check 配对真实 exit 0；图像内容为 WGC 视觉回读，不声称 OCR。off/on 及恢复目标退出均 0，卸载残留空，稳定 529 文件/登记/快捷方式通过，Data 594 文件元数据差异 0、最终无实例。七项无剩余环境门，不再因 UIA 无控件要求新用户/VM；恢复真实 GUI 仍 NOT_RUN。T4.4 不勾选、G10 不关闭，T5.1 条件未达、不发布，其他门槛不变。
  - **实装功能补测（2026-12-07，历史，completed-with-gaps）**：[逐项报告](phase4-windows-real-install-functional.md) §1–5；`target/t44-real-install-functional/final-status.json`。首次 UIA 守卫驱动 exit 1（时间转换，FromHandle 前停止）保留；正确时间核验后两轮查询均只返回 1 个根 Window，能力不可用 exit 2。无 Invoke/Value/SelectionItem 应用控件，原生对话框入口不可达；功能链全部 NOT_RUN，on UIA 依赖项跳过，可靠交互转为隔离 Windows 用户/VM 用户门。独立 off/on 安装/主窗口/正常关闭/卸载完成，安装器、卸载器及两应用真实退出码均 0，残留空。稳定恢复安装器真实 0、529 文件匹配、登记/快捷方式正确、用户 Data 594 文件全程元数据差异 0；恢复 CLI 新进程真实退出码 0、版本 codux 2.1.5。历史原应用关闭退出码 UNKNOWN 不改；恢复 GUI NOT_RUN。上游许可证原文、三平台冒烟/正式 CI 仍开放，T4.4 不勾选、G10 不关闭、T5.1 条件未达，不请求发布。
  - **执行状态（2026-12-07 Windows 正式段，当前）**：[正式构建报告](phase4-windows-release-smoke.md) §1、§5。当前 2.1.5 工作树，Windows x64 MSVC，固定 Ghostty 1.0.2。feature-off/on release 构建分别耗时 4 分 41 秒、3 分 31 秒，均 exit 0；正式 NSIS 3.12 打包、7z 实际包解包、逐文件哈希比对均 exit 0。off/on 的 payload 分别为 529/541 个文件，与 staging 全部一致，SBOM 分别为 882/888 项。off 无 Ghostty 材料；on 包含固定 DLL、主 LICENSE、已有 5 个 linked 依赖许可证材料及清单，两包均无 import library。日志见 `target/t44-release-smoke/`。本轮未签名、未触发正式 CI、未发布，不将解包计作安装冒烟。
  - **实装冒烟（v25，历史 completed-with-gaps；CLI 新取证见上条）**：[真机实装冒烟报告](phase4-windows-real-install-smoke.md) §1、§3–6；`work_result:partner_run:action_282af74f-9a6f-4feb-bee5-78c8c41b9f4f:COMPLETED`。off/on 安装、布局核对、正常关闭（应用真实退出）及卸载均 exit 0；off 首次启动驱动 exit 1（焦点断言），随后窗口回读和捕获均 exit 0；on 启动控制命令 exit 0。两套卸载残留清单均为空，空父目录和隔离证据保留。off 终端命令、on 默认实际后端及 Ghostty 切换/新实例/诊断/命令/切回均 NOT_RUN。原位置以同版本 off 包恢复，安装器 exit 0，529 个文件匹配，登记和快捷方式正确，Data 安装前后元数据差异 0。恢复 CLI 输出 codux 2.1.5，真实退出码 UNKNOWN；原应用关闭真实退出码 UNKNOWN，恢复版 GUI NOT_RUN。 首次基线 exit 1、补齐基线 exit 0；恢复前检查、原应用关闭控制命令及恢复验证控制命令均 exit 0，不替代原应用和 CLI 的真实退出码。同版本恢复有 4 个更新文件、2 个新增文件，非逐字节回滚。未完成子项不计通过。
  - **许可证原文核验（缺口开放）**：报告 §3–4 及附录。off/on 的离线 Cargo metadata 均 exit 0，Rust 第三方清单相同，共 881 项。800 项为 `MARKERS_ALL`，其余 81 项为 `REVIEW` 68、`NO_TEXT` 8、`ROOT_CANDIDATE` 2、`UNDECLARED` 3。逐项记录见 `rust-license-audit.json`，待原文补齐及清单复核；这不是法律合规或最终二进制链接清单结论。uucode 的 `LICENSE.md` 已在包内，引用的 `licenses/LICENSE_Bjoern_Hoehrmann`、`licenses/LICENSE_unicode` 仍未找到。须获得可核验的固定来源原文，不以其他包许可证代替。
  - **2026-12-07 许可证复核增量（事实计数，缺口仍开放）**：上一段原 81 项例外的逐项离线复核已完成，不再待复核。10 可确认一致（6 强＋4 辅助）／0 实质差异／68 确需上游（原 REVIEW 64＋NO_TEXT 4）／3 无声明。严格包内口径 6 闭合／72 开放（68 确需上游＋4 辅助证据，另有 3 无声明·不可推断，单列且不计通过）。4 项辅助证据（asn1-rs-impl、zune-core、zune-inflate、zune-jpeg）来自同仓库或同 crate 其他版本原文，不计强闭合。68 项须取得对应版本/tag/commit 上游原文或上游书面确认后再核验，取得前不计通过。uucode 两份原文未搜索、未下载、未替代，原独立用户材料门槛见下条 v25 书面签署；Rust 81 与 uucode 2 分栏，不合并计数。本结论仅限清单级原文特征，不代表法律合规或最终链接清单通过。证据：`work_result:partner_run:action_ed9544b1-3cf4-48b7-8e81-0ef2686279a5:COMPLETED`；[用户决策包](phase4-user-decision-pack.md) §2。T4.4 不勾选，G10/Phase 4 不关闭，不构成发布授权。
  - **许可证用户书面签署（v25，brycen）**：原文“许可证材料我此条可认为签署，同意—brycen”。按[用户决策包](phase4-user-decision-pack.md) §2、§7，用户已书面接受两栏现状，材料用户门槛收口。Rust 严格包内 6 闭合／72 开放／3 无声明、uucode 2 份原文缺失，事实计数不变；上游原文仍未取得，未证项不计通过，不代表上游核验或法律合规。不替代发布本人签署。T4.4 仍不勾选，三平台构建冒烟及正式 CI 门槛保留。
  - **剩余门槛（v25）**：保留 [G10 遗留缺口清单](implementation-gaps.md#g10--t44--windows-正式构建与许可证核验遗留缺口2026-12-07)。T4.2 尚有 10 个完整场景待测试；T4.3 已按 v25 U10=A 勾选。实装终端及后端切换七项已由第三轮坐标/键盘/焦点/WGC 实测通过，UIA 缺失不再作为这七项的环境门，见[第三轮报告](phase4-windows-real-install-functional-r2.md)；恢复版真实 GUI（离线安全条件）和许可证上游原文核验仍开放。恢复 CLI 新进程真实退出码已补取为 0，历史原应用关闭仍 UNKNOWN。Linux/Debian 10、macOS 双架构、真实设备互操作及适用平台/WSL 仍待测试，签名公证和 Linux agent 包待验证。按 v16，其他环境待用户安排后重启测试，不阻断当前 Windows 测试与发布准备。正式 CI 未运行，feature-on job 仍为草案。v20 六条严格几何 RED、v23 Ghostty 宿主 origin 恢复限制仍开放，不计通过。T4.2/T4.4 不勾选，G9/Phase 3、G10/Phase 4 不关闭。Windows 收口后按 v16 和 T5.1 独立确认执行发布；当前条件未达，不请求发布。以下批注为前轮记录。
  - **执行状态（2026-12-07 Windows 子项）**：[部署、许可证清单与打包验证](phase4-packaging-windows.md)。固定 1.0.2 DLL 与 import library 已核验复制；显式 feature-on 部署、映射占用替换、包内容与卸载清单已验证；离线 notices/SBOM 已生成，G13 修正已核实。Linux CI 草案未启用。三平台正式 feature 开/关产物构建冒烟、macOS 签名公证、Linux agent 包、正式 CI 及许可证最终核验待测试。未勾选，G10 不关闭。
  - 依赖：T0.3/T0.4、T3.6。
  - 内容：Windows DLL 部署（参照 conpty 模式）、macOS 双架构签名/公证、Linux agent 包；第三方 notices/SBOM（MIT）；CI 增加 feature 开启 job（先 Linux）且 feature 关闭矩阵保持全绿；修正过期文档（codux-terminal-core/README.md:12、apps/mobile/README.md:69 的 libghostty 表述）。
  - 验收：三平台 feature 开/关产物各一轮构建+冒烟；发布包内含许可证清单；现有 CI 全绿。
  - 回滚：发布渠道撤回实验构建；feature 关闭产物即现状。

- [x] **T4.5 安全姿态审查**
  - 依赖：T2.3。
  - 内容：核对 effects 白名单（D11）：TITLE_REPORT/XT_CHECKSUM_REPORT/file/shm 图片加载关闭；OSC 52 接现有剪贴板授权；确认无 native snapshot 持久化/wire 路径（U12）。
  - 验收：审查记录归档；代码审查确认默认关闭项未被意外开启。
  - 回滚：收紧白名单即可，无需回滚引擎。
  - **执行状态（2026-12-07 只读审查）**。Windows 范围未发现阻断项，D11 默认关闭项、OSC 52 引擎侧授权（fail-closed、读拒绝、replay 无事件）、U12 无 native snapshot 持久化/wire 路径三项通过。非阻断观察及范围外健壮性提示登记为后续改进，不阻断 T4.5；保留审查时点限定，未重新构建或测试。[安全姿态审查归档](phase4-security-posture.md)。本勾选不构成发布授权，Phase 4 其余任务仍开放。

## Phase 5 受控实验发布与决策

- [ ] **T5.1 实验构建发布**
  - **执行状态（v26）：Windows 测试收口口径已满足（completed-with-gaps，v26），待用户独立确认。** v16 的条件性发布决定已满足 Windows 测试前提；T5.1 未勾选、未实施发布，不得将带缺口收口视为全量 PASS 或发布授权。发布建议、开放缺口及确认选项见[决策包](phase4-user-decision-pack.md)。T5.2 尚未开始。
  - 依赖：原判据为 Phase 4 全部通过、U1–U10/U14 放行条件满足、用户另行明确确认受控实验发布。按 v16/v26，Windows 测试以 completed-with-gaps 收口并满足进入 T5.1 独立确认的前提；未通过项及其他环境待测试保持开放，不新增合同例外。实际发布仍须用户独立确认。
  - 内容：仅在 feature 开启的实验构建中提供 Ghostty 选项；默认值保持 Alacritty；发布说明标注实验状态、已知差异与回滚方法（设置切回 Alacritty）。
  - 验收：稳定渠道产物 feature 关闭且行为与现状一致；实验渠道默认新建终端仍为 Alacritty。
  - 回滚：停发实验构建；用户设置切回 Alacritty 即回滚，已运行实例自然结束。
  - **执行批注（2026-12-08 v31 暂缓发布）**：用户选择 `defer-release`，答复原文「暂缓发布，按 completed-with-gaps 收口本目标（推荐）」；`TIMEOUT_DEFAULT`（超时应用展示默认选项）按用户主动选择同等处理。本目标按 completed-with-gaps 收口，T5.1 保持未勾选、发布门槛保留开放、不计发布通过，未发布。此为现有权限内任务决策，不替代本人签署、不构成发布授权；未来实际发布仍须独立确认并具备签名/发布凭据与环境。Windows v26 带缺口收口及 v16 测试前提满足不变，T4.2/T4.4 未勾选、T4.3 已勾选（v25 U10=A），G9/Phase 3、G10/Phase 4 带缺口收口；全部开放缺口及不变约束保持，不改判任何测试。详见[发布确认包 §8](phase4-t51-release-confirmation.md#8-v31-用户决定记录2026-12-08暂缓发布)，其 §3 选项 2 已被选择、§4 执行确认边界继续适用；上列 v26 执行状态保留历史。

- [ ] **T5.2 反馈收集与 go/no-go 决策点**
  - 依赖：T5.1。
  - 内容：收集实验反馈与崩溃/差异报告；形成「转正 / 继续实验 / 放弃」决策材料（含 U10 性能结论）。转正或移除 Alacritty 属独立后续变更，不在本包范围。
  - 验收：决策记录归档；用户明确拍板。
  - 回滚：放弃时关闭 feature 发布，保留抽象层（Alacritty 单引擎）或整体 revert，另行决策。

## 后续范围（本包不实施，仅登记）

- 移动端设置界面 + FFI 后端参数通道 + Android/iOS native 集成（U11）。
- agent/WSL 宿主侧后端配置接口与远端配置同步（U13）。
- libghostty render state / input encoder 接入评估（本轮明确不做）。
- Ghostty 转正与 Alacritty 移除的独立决策。
