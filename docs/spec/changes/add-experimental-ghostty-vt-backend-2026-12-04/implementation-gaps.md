# 双 VT 后端实施缺口台账（Implementation Gaps）

> **2026-12-08 v32 最终收口（当前状态）**：用户决定（sourceRevision=32）「按 Windows 当前版本测试即可，汇总测试情况，其他系统和缓做门禁事项均可撤销不做了，Windows 冒烟完毕即收尾」。测试范围仅限 Windows 当前版本。其他环境待测试项（Linux/Debian 10 基线与完整 agent 链接、Linux agent 包、macOS 双架构原生运行、可信 XCFramework、签名公证、真实新新/新旧设备互操作、移动端/适用平台/WSL 覆盖）与缓做门禁事项（T4.2 剩余观察门及 7 个 NOT_RUN 真实会话场景、T4.4 恢复版真实 GUI、正式 CI、许可证上游原文 68 Rust＋2 uucode、Desktop 整机端到端与长期真实 TUI、Ghostty origin 完整恢复证明）均按用户 v32 撤销不做，状态记为 OUT_OF_SCOPE，不再保留为待办。Windows 实装冒烟七项功能 **7/7 PASS（0 NOT_RUN／0 RED）**，off/on 安装、应用正常退出、卸载及稳定 off 恢复的真实退出码均 0（[第三轮报告](phase4-windows-real-install-functional-r2.md)）。目标按 **completed-with-gaps（撤销范围）** 收口；v19 八项文档化例外与 v20 六条 A3 几何严格 RED 为已定案文档化差异，保持原记录、不计通过。T5.1 不勾选、未发布，不构成发布授权或本人签署。Windows 测试汇总见 [windows-test-summary-v32-final.md](windows-test-summary-v32-final.md)。以下所有既有横幅、批注、缺口行和复选框逐字保留历史。

> **2026-12-08 v31 当前状态**：T5.1 用户已决定暂缓发布（defer-release），目标按 completed-with-gaps 收口；T5.1 不勾选、发布门槛保留开放，未发布。v26 已接受开放缺口与全部不变约束保持。以下旧横幅保留历史。

> **2026-12-08 v26 当前状态**：Windows 测试 completed-with-gaps（accept-gaps）。T4.2/T4.4 未勾选、不计 PASS；G9/Phase 3、G10/Phase 4 带缺口收口，开放子缺口不计通过。T4.2 仍为 2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN；T4.4 七项实装功能 7 PASS，恢复版真实 GUI、正式 CI、许可证上游原文仍开放。T4.3 已勾选。v16 的 Windows 测试前提已满足，T5.1 待用户独立确认，未发布。见下文 v26 决定记录及 §4；以下 v26 前的横幅、状态批注和统计保留历史，以本条和 v26 小节为准。

> **2026-12-08 层88（当前T4.2根因补查，completed-with-gaps）**：[补充报告§8](phase4-t42-windows-interactive-supplement.md#8-层88剪贴板只读安全诊断与143帧全量候选区判读)。`target/t42-windows-interactive-supplement/clipboard-rootcause-r3.json`：根因 **UNDETERMINED**；观察者/Codux无job，PowerShell及helper UI限制0，SID/IL/logon/session一致，WinSta0 DACL检查允许。未确定父链远端job或旧error5执行策略来源，两回读仍DRIVER_LIMITATION、非产品RED；仅获准通道实际合成marker回读或用户可核验回读可解除观察门。`notification-fullframe-r3.json`：143帧扫描、141标记帧/138组候选实际读图无toast；**HWND-only不是屏幕捕获**，系统toast及历史前台owner仍未覆盖，不重发，通知NOT_PROVEN、BEL无音频NOT_RUN。12场景 **2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**不变。真实退出0，无Codux进程，541release/DLL及594用户Data元数据无变化、无邻接Data；T4.2/T4.4未勾选，G9/G10开放，T5.1条件未达，未发布。A3六条RED/origin/其他环境待测试/v25均不变，以下保留历史。

> **2026-12-08 层87（当前T4.2增量，completed-with-gaps）**：[补充报告§7](phase4-t42-windows-interactive-supplement.md)，证据 `target/t42-windows-interactive-supplement/effects-observation-r2.json`。12场景 **2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**。当前观察者与交互PTY helper同为session1/WinSta0/Default，否定本轮session0假设；两项剪贴板回读仍error5，未读文本、不判产品RED。通知6.5秒及时WGC采样仍NOT_PROVEN，BEL环境限NOT_RUN；共享OSC1337 GUI字节预算子项PASS（105MiB输入、保留15–35共21图/63MiB）。真实退出0，无Codux进程；541release/DLL不变、594用户Data元数据差异0。T4.2/T4.4未勾选，G9/G10开放，T5.1条件未达，未发布；六条A3 RED/origin/v25/其他门槛不变。以下旧横幅保留历史，当前以本增量为准。

> **2026-12-08 层85补充收口（T4.2 当前状态，completed-with-gaps）**：[交互补充报告](phase4-t42-windows-interactive-supplement.md)，结构化证据 `target/t42-windows-interactive-supplement/final-status.json`。12场景：**2 PASS、2 PARTIAL、1 DIFFERENCE、7 NOT_RUN**；仅场景3新增Windows完整通过，场景10保留前证。场景5真实发送已证，但OSC52观察驱动10次退避仍error5，BEL/通知未证；场景8字形/禁合字策略/选区高亮通过但复制回读受限，几何差异不变；场景9本地图像/滚动锚定/32图数量预算通过，远端及GUI总字节阈值未测。正常关闭真实exit0，无Codux进程；594个用户Data文件元数据差异0，仅取元数据。T4.2/T4.4未勾选，G9/G10开放，T5.1条件未达，未发布。U10 v25=A、六条A3 RED、origin、其他环境/正式CI/许可证原文缺口均保留，下列旧批注是历史记录。

> **2026-12-07 T4.4 第三轮当前状态（整体 completed-with-gaps，七项功能 7 PASS）**：[第三轮报告](phase4-windows-real-install-functional-r2.md)，证据 `target/t44-real-install-functional-r2/final-status.json`。Phase A `drive_feasible=true`；session=1 / Active(0)、input_desktop=Default、remote_session=false、DWM=true；release 日志及 WGC 可用。身份核验＋坐标/键盘＋焦点断言＋WGC 已验证 off echo、on 默认实际 Alacritty、UI 切 Ghostty/保存、新建实际 Ghostty、诊断表面、Ghostty echo、切回新建实际 Alacritty，**7 PASS / 0 NOT_RUN / 0 RED**。UIA 根节点不是这些功能的环境门；前轮“必须隔离用户/VM”推论不再适用。off/on 安装、应用正常退出、卸载及稳定 off 恢复的目标真实退出码均 0；529/541 布局、卸载残留空、恢复 529 文件/登记/快捷方式通过；594 个用户 Data 文件各次元数据差异 0，未读内容/修改/删除，最终无实例。恢复版真实 GUI 仍 NOT_RUN（离线安全用户门），历史原应用关闭 UNKNOWN 保留，前轮恢复 CLI 真实 0 本轮未重跑。T4.4 未勾选、G10 开放、T5.1 条件未达、不发布；T4.3/v25、六条 A3 RED、origin、其他环境、许可证上游原文和正式 CI 门槛不变。以下旧横幅保留历史，不作为当前交互可行性结论。

> **2026-12-07 T4.4 实装功能补测（历史，completed-with-gaps）**：[补测报告](phase4-windows-real-install-functional.md)，证据 `target/t44-real-install-functional/`。两轮 UIA 仅有 Zed::Window 根节点、无可操作应用控件；off echo 与 on 默认实际后端/切换/新建/诊断/echo/切回均 `NOT_RUN`，转为**隔离 Windows 用户/VM 的可靠交互用户门**，不再重复无效驱动，不判产品缺陷。off/on 重装、529/541 文件布局、欢迎页、应用真实退出 0、卸载真实退出 0 且残留清单空。稳定 off 恢复安装器真实退出 0，529 文件匹配，登记/快捷方式正确；恢复 CLI 本次真实退出码 **0**、输出 `codux 2.1.5`。594 个用户 Data 文件全程及恢复前后元数据差异 0。原应用历史关闭退出码仍 **UNKNOWN**，恢复版 GUI **NOT_RUN（用户门）**。T4.4 未勾选、G10 开放、T5.1 条件未达，不请求发布；T4.3/v25 及其他门不变。以下旧批注保留历史，CLI 新取证以本条为准。

> **2026-12-07 v25 收口（当前状态）**
>
> U10=A 已接受，仅限实验 Ghostty 后端已量化的 Windows 差异。T4.3 按对比报告归档、显著劣化项提交用户决策的判据勾选；Desktop 整机端到端和长期真实 TUI 仍为 `NOT_RUN`，不宣称整机性能等价。许可证用户书面签署已记录（brycen），严格包内 Rust 6 闭合／72 开放／3 无声明、uucode 2 份原文仍缺，未证项不计通过。[真机实装冒烟报告](phase4-windows-real-install-smoke.md)：off/on 实装、窗口观察、正常退出和卸载已执行；终端及后端切换、恢复版 GUI 未验证，结果为 completed-with-gaps。
>
> T4.2/T4.4 未勾选，G9/Phase 3、G10/Phase 4 开放。六条 A3 几何 RED、Ghostty 宿主 origin 恢复缺口、其他环境待测试及正式 CI 门槛均保留。T5.1 条件未达，未请求发布；本次决定不替代发布本人签署，不构成发布授权。[v25 决定记录](phase4-user-decision-pack.md#7-v25-用户决定记录2026-12-07)。下列旧横幅保留为历史记录，以本横幅为当前状态。

> **2026-12-07 v24 U10 当前状态**：按选项 B 完成 Windows 离线补测（[补充报告](phase4-u10-option-b-supplement.md)）。Core 正式 60/60 exit 0，等历史每屏均 131 行；native 图片 10/100 终端各五轮通过；真实 CLI 帮助五轮通过；Desktop 整机及长期真实 TUI 未测。U10 暂缓接受，待复审；T4.3 保持未勾选，G10 保持开放。既有判据及发布门槛不变，本轮不构成发布授权。以下旧状态保留原文。

> **2026-12-07 许可证复核收口（当前状态）**：81 项 Rust 例外离线复核完成——10 可确认一致（6 强＋4 辅助）／0 实质差异／68 确需上游／3 无声明。严格包内口径 6 闭合／72 开放（68 确需上游＋4 辅助证据，另有 3 无声明·不可推断，单列且不计通过）。4 项辅助证据（asn1-rs-impl、zune-core、zune-inflate、zune-jpeg）来自同仓库或同 crate 其他版本原文，不计强闭合。uucode 2 份原文仍缺，是独立用户材料门槛。Rust 81 项与 uucode 2 份原文分两栏，不合并计数。以下旧横幅、初始分类及待复核记载为历史，以本注记为准。T4.4 不勾选，G10/Phase 4 不关闭；U10 待复审，T5.1 条件未达，不构成发布授权。[用户决策包](phase4-user-decision-pack.md)。

> **2026-12-07 Phase 4 Windows 正式构建当前状态**：[正式构建、安装包与许可证核验报告](phase4-windows-release-smoke.md) §2–6。Windows feature-off/on 的两套 release 构建、正式 NSIS 打包、实际包解包和包体逐文件哈希核验通过。安装、启动和卸载冒烟均为 `NOT_RUN`，待隔离环境实测。Rust 881 项清单已核验，81 项原文/声明例外待复核；uucode 两个引用原文仍缺。T4.2 为 1 通过、1 已知差异、10 待测试；T4.3 的 18 组基准均 exit 0，U10（A/B/C）待用户决定。T4.2/T4.3/T4.4 仍不勾选，G10/Phase 4 仍开放。六条 A3 几何 RED 和 Ghostty 宿主 origin 恢复缺口不计通过，其他环境及正式 CI 待测试。Windows 收口后提交 U10 与 T5.1 决策包给用户；v16 条件性发布决定与 T5.1 独立确认门槛不变。本轮不构成发布授权。下列旧横幅及批注保留原文，反映当时状态。

> **2026-12-07 Phase 4 Windows 当前状态**：T4.2/T4.3 Windows 已实测、未勾选（10 场景待测试；U10 待用户决策）；T4.4 Windows 部署及打包定向子项实施和验证、G13 修正已核实，CI 仅草案。G10/Phase 4 开放，T4.4 未勾选。六条几何 RED 与 origin 恢复缺口不计通过，其他环境待测试。U10/T5.1 门槛不变，不构成发布授权。[Windows 打包报告](phase4-packaging-windows.md)。下列旧批注保留原文。

> **2026-12-07 v23 当前状态**：T4.1 已独立复审并在 Windows 范围以 completed-with-gaps 收口，T4.2/T4.3 解锁。Ghostty 宿主 origin 未证恢复缺口仍开放，不计恢复通过。G10 整体仍开放，六条几何 RED、T3.6/G9/Phase 3 及其他环境待测试状态不变。见下文 G10/T4.1 专项及 [v23 收口记录](phase4-t41-settlement.md)。以下 v20 及早期批注保留当时状态。

> **2026-12-07 v20 收口（当前状态）**：T2.6/G8/Phase 2 以 completed-with-gaps 收口，六条严格几何 RED 仍开放、不计通过。用户批准按已知开放缺口继续 Windows 测试与发布准备，解锁 T4.1；G3/G5/G9 其他环境待测试，U10/T4.3、T5.1 门槛不变。[v20 收口记录](phase2-v20-settlement.md)。下列早期状态批注及历史增量保留原文。

> **2026-12-06 T2.1 实施状态**：feature-gated 最小安全 FFI 与版本校验完成 Windows 验收，T2.1 已勾选。[FFI 层报告](phase2-ffi-layer.md) 保留 RED、同命令复验、真实固定 DLL 运行及缺库回退；默认 Alacritty 全量 152 passed，feature-on 157 passed，均 0 failed / 0 ignored。Linux/macOS 源码完成，check/native 链接和运行待测试（非通过）。T2.1 依赖已满足，不再作为后续任务的阻断项；T2.2+ 功能、G3/G5/G8/G9、产品测试及发布执行确认仍按原门槛。下文相关旧批次状态为历史记录。

> **2026-12-06 最新状态（v16 答复后）**。G3、G5 和 G9/T3.6 的设备与适用平台/WSL 子项列为待测试。G6 已定案，T2.1 可启动。上述四项以各条首段及[T0.6 定案记录](phase0-route-decision.md)为准，§0、§4 与其他历史批次保留当时判断。

> 日期：2026-12-04（初建于 T0.2 中断恢复核对；保留 Windows、macOS 与供应链核查的已验收报告，追加 Phase 1 用户决策、实施与独立回归证据）；2026-12-05 按 Windows-only 新标准收口 Phase 1/T1.3 验收与缺口台账。
> 定位：本文件是**实施阶段缺口台账**，逐项登记未决问题、证据、影响、补齐方法、所需用户确认与放行条件。它是 [design.md](design.md) §7「未验证事项与发布阻塞（U1–U14）」的执行态补充，**不替代 design.md / [tasks.md](tasks.md) / [specs/terminal-vt-backend/spec.md](specs/terminal-vt-backend/spec.md)**；已按本轮批准同步 tasks/design/proposal 阶段依赖，行为规范不变。
> 证据等级与核对方法见 [phase0-linux-poc.md](phase0-linux-poc.md) §0/§1（独立核验 / 日志声称 / 引用已验收 / 推断 / 未知）。
> 需求映射：用户级需求 `objective`（libghostty 可行性调查）、`dual-vt-spec`（Spec 方案）、`backend-default`（Alacritty 默认）、`backend-setting`（设置可改默认后端）、`implement-spec`（按 Spec 实施含测试/兼容性/分阶段门槛/发布用户确认）；规范级需求为 spec.md 的 10 个 Requirement（按名称引用）。

---

## 0. 当前状态总览

### v26 决定记录（2026-12-08）

用户原文：“接受剩余缺口，Windows 测试按 completed-with-gaps 收口，进入 T5.1 发布独立确认”。

来源：v26 阻断问题答复，结构化选择 `accept-gaps`；超时默认 applied，按用户选择同等处理。此决定为现有权限内任务决策，不替代本人签署，不构成发布授权。按 v16，Windows 测试完毕前提已满足。T4.2/T4.4 未勾选，G9/G10 及 Phase 3/4 参照 T2.6/G8 以 completed-with-gaps 收口。T5.1 进入待用户独立确认，不勾选。T4.3（v25 U10=A）保持已勾选。

| 分类 | 用户已接受、保留开放（不计通过） | 证据与后续 |
|---|---|---|
| T4.2 观察门 | OSC52 和选区剪贴板回读 error5，根因 UNDETERMINED、DRIVER_LIMITATION（非产品 RED）；通知 143 帧全量判读仍 NOT_PROVEN（窗口捕获不覆盖系统 toast）；BEL 无音频通道，NOT_RUN。 | [层85–88 补充报告](phase4-t42-windows-interactive-supplement.md)，`target/t42-windows-interactive-supplement/final-status.json`、`clipboard-rootcause-r3.json`、`notification-fullframe-r3.json`。后续仍需获准合成 marker 回读、toast 可见表面及前台时序、音频观察。 |
| T4.2 真实会话 | 七项 NOT_RUN：Claude Code alt-screen handoff、Codex 标题 spinner/OSC 9;4、DEC 2026/2031、kitty 应用 nvim/helix、IME、WSL/SSH/agent、U14 wrapper；场景 9 远端图片仍 NOT_RUN，场景 8 复杂 TUI 连续编辑/reflow 未证。 | 12 场景计数不变：2 PASS（3/10），2 PARTIAL（5/9），1 DIFFERENCE（8），7 NOT_RUN；共 9 项未完整通过，差异项另列。OSC133 跳转、内联图片显示/锚定/32 图数量及共享 OSC1337 64 MiB 字节预算、Nerd Font 字形/选区子项通过，0 新增产品 RED。参见补充报告及[原真实负载报告](phase4-realworkload-regression.md)。 |
| T4.4 恢复版真实 GUI | NOT_RUN；用户真实 Data 开启 update/remote，离线安全方案未定。历史原应用关闭退出码 UNKNOWN。 | [第三轮实装报告](phase4-windows-real-install-functional-r2.md)，`target/t44-real-install-functional-r2/final-status.json`；off/on 安装、启动、卸载、残留核查及稳定版恢复已执行，七项功能 7 PASS，恢复 CLI 真实退出 0 保留前证，不替代恢复版 GUI。 |
| T4.4 正式 CI | NOT_RUN；feature-on job 仅草案，未触发正式 CI。 | [CI 草案](phase4-ghostty-ci-draft.md)、[正式构建报告](phase4-windows-release-smoke.md)。本地 release/NSIS 核验不等于正式 CI 通过。 |
| T4.4 许可证上游原文 | v25 用户材料门槛已书面签署（brycen）；Rust 严格包内 6 闭合／72 开放（68 确需上游＋4 辅助证据），3 无声明单列、不推断；uucode 2 份引用原文仍缺，独立计数。 | [决策包 §2、§7](phase4-user-decision-pack.md)，原文未取得，不虚构上游核验或法律合规结论。 |

其他既有开放缺口不变：

- v19 八项文档化例外不扩大；v20 六条 A3 几何严格 RED（A3.2／4／5／6／8／11）原合同保留，0/6/0、exit 1，不计几何等价。要求精确几何时使用默认 Alacritty。
- v23 Ghostty 宿主 origin 恢复证明缺口仍开放；V1 安全拒绝合格，但不计完整恢复通过。要求完整恢复时使用默认 Alacritty，拒绝时保留原状态，不虚构 proof。
- U10=A 接受已量化的 Windows 性能差异；Desktop 整机端到端及长期真实 TUI 仍 NOT_RUN，不宣称整机性能等价。
- v16 其他环境待测试：Debian 10/Linux 基线与完整 agent 链接、Linux agent 包、macOS 双架构原生运行与可信 XCFramework、签名公证、真实新新/新旧设备互操作及移动端/适用平台/WSL 覆盖。用户安排环境后再重启测试，不计通过。

默认 Alacritty、Ghostty feature 默认关闭、系统 PTY、500/2000/200k 留存策略、固定 Ghostty 1.0.2 源码路线、无新增输出/输入历史落盘均不变。本次仅同步三份 Markdown，未重测、构建、安装或读写用户真实 Data，未 commit/push/tag/签名/发布。以下 §0 旧阶段条目保留历史；当前以 v26 记录为准。

### v31 决定记录（2026-12-08）：暂缓发布

用户答复原文：「暂缓发布，按 completed-with-gaps 收口本目标（推荐）」。结构化选择 `defer-release`；答复类型 `TIMEOUT_DEFAULT`（超时应用展示默认选项），按目标规则与用户主动选择同等处理，属现有权限内任务决策，不替代本人签署、不构成发布授权。

目标按 **completed-with-gaps** 收口；T5.1 用户已决定暂缓发布，门槛保留开放，保持未勾选、不计发布通过，未发布；T5.2 未开始。未来实际发布仍须独立确认，并具备签名/发布凭据与环境，不新增签署要求。[发布确认包 §8](phase4-t51-release-confirmation.md#8-v31-用户决定记录2026-12-08暂缓发布)记录 §3 选项 2（暂缓发布）为被选项，§4 执行确认边界继续适用；此前待确认材料和横幅均保留为历史口径。

Windows 测试按 v26 `accept-gaps` 以 completed-with-gaps 收口、v16 测试前提已满足；T4.2/T4.4 未勾选，G9/Phase 3、G10/Phase 4 带缺口收口，T4.3 已勾选（v25 U10=A）。v26 已接受开放缺口及其他既有缺口全部保留、不计通过，其他环境仍待测试。默认 Alacritty、Ghostty 实验 opt-in 且 feature 默认关闭、系统 PTY、500/2000/200k 留存策略、固定 Ghostty 1.0.2 源码路线、无新增输出/输入历史落盘均保持；v19 八项例外不扩大，v20 六条几何 RED 不计通过。本次仅同步四份 Markdown，未重测、构建、发布或执行 commit/push/tag/签名，未读写用户真实 Data。

### v32 决定记录（2026-12-08）：撤销其他系统与缓做门禁事项，目标收口

用户原文（sourceRevision=32）：「按 Windows 当前版本测试即可，汇总测试情况，其他系统和缓做门禁事项均可撤销不做了，Windows 冒烟完毕即收尾」。

- **测试范围**：仅 Windows 当前版本。Windows 实装冒烟七项功能 7/7 PASS，off/on 安装、应用正常退出、卸载与稳定 off 恢复的真实退出码均 0，冒烟完毕，收口条件满足。
- **撤销范围**：其他环境待测试项与缓做门禁事项由用户撤销不做，状态记为 OUT_OF_SCOPE，不再作为待办或发布门槛。逐项清单见 [Windows 测试汇总 §6](windows-test-summary-v32-final.md)。
- **保留的文档化限制**：v19 八项文档化例外、v20 六条 A3 几何严格 RED（A3.2／4／5／6／8／11，0/6/0、exit 1）和 Ghostty 宿主 origin 的 V1 安全拒绝保持原记录，不计通过。origin 完整恢复证明按 v32 撤销不做，安全拒绝行为不变。
- **收口状态**：目标按 completed-with-gaps（撤销范围）收口。T5.1 不勾选，未发布，不构成发布授权或本人签署。
- **不变约束**：默认 Alacritty、Ghostty feature 默认关闭、系统 PTY、500/2000/200k 留存策略、固定 Ghostty 1.0.2 源码路线、无新增输出/输入历史落盘均不变。

历史缺口行、统计与证据保留，不改判任何测试结果。本次仅同步四份 Markdown 并新建一份汇总，未重测、构建、安装或读写用户真实 Data，未执行发布、commit/push/tag/签名。

### v26 前阶段证据（历史）

- **v23 当前阶段状态（2026-12-07）**：T4.1 Windows completed-with-gaps，T4.2/T4.3 解锁；origin 未证恢复仍为开放缺口，不计通过。G10 整体不关闭，U10/T4.3 与 T5.1 门槛不变。下列 v20 状态为历史。

- **v20 当前阶段状态（2026-12-07）**：T2.6/G8/Phase 2 completed-with-gaps，六条严格几何 RED 保持开放；可继续 T4.1 Windows 矩阵、后续 Windows 测试与发布准备。G3/G5/G9 其他环境待测试，T3.6/G9/Phase 3 未关闭。下列历史阶段记录保留。

- **阶段**：Phase 0 历史调查与 PoC（未改生产代码）仍有未闭合条件；Phase 1 纯 Alacritty 重构已按用户授权独立推进，T1.1/T1.2 本地独立复验通过，T1.3 在 2026-12-05 用户修订为 Windows-only 验收后判定通过（G7 关闭）；T3.1、T3.2、T3.3 先后单独获准恢复并通过 Windows 验收；2026-12-06 T3.4 获准恢复并通过 Windows 验收、后续非阻断暂停已解除，G9 部分完成；T3.3 的可用态仅为原生 UI 隔离预览，尚无 Ghostty 产品功能验收。
- **已验收**：Spec 文档包、两份调研、T0.1、T0.5（§1）。T0.2 路线 A 最低功能门槛满足：Linux x86_64 普通功能实际运行成功；Rust PoC 链接基线已定向修正至 ≤GLIBC_2.28（静态+Ubuntu，2026-12-06）；U5（Debian 10）仍未真实验证。路线 B 未实测，不另作选择路线 A 的强制门槛。
- **G4 后继实测（2026-12-06）**：[phase0-windows-reproduction.md](phase0-windows-reproduction.md) 受控复现比对 PASS：固定输入重算一致，全新解压、一次隔离构建 385 秒、exit 0；209 个导出及序号、421 个公共符号、8 项依赖、36 份头文件一致；同一 MSVC PoC 两种 cwd 功能逐行一致（仅归一化部署路径），均 exit 0。新 DLL 仅 20 B 构建身份差异，import library 字节相同。**G4 已按离线适配构建路线闭合**；G3/G5 仍开放，T0.6/G6 不放行，T2.1 不启动。产品级验证归属 T2.1/T4.4。
- **最新证据**：Windows x86_64 MSVC 普通功能及正常启动实测通过（本地官方源码离线交叉构建 DLL，非官方预编译 zip）；macOS 双架构环境及材料核查完成但原生运行 0/2；路线 A 现存源码及依赖、工具链材料完整性独立核验闭合（§1、G4/G5/G14）；2026-12-06 用户选定 Windows 生产构建路线为固定版本源码离线交叉构建，见 [phase0-windows-route.md](phase0-windows-route.md)，该选择不是 T0.6 整体完成。
- **Phase 1 最新实测**：[phase1-regression.md](phase1-regression.md) 历史三库 472 项、桌面实际 binary 319 项通过（0 单测失败，1 既有 ignored），原 `codux --lib` 无 target（101，B1 已勘误）、agent smoke 两次失败（1）。[phase1-pty-smoke-followup.md](phase1-pty-smoke-followup.md)：B2 smoke-only 修复后原命令真实文本通过（0），新增定向测试 1 passed，三库复验 472 passed / 0 failed / 1 既有 ignored；Windows 规定回归均有通过证据，无新增 ignore/skip。**2026-12-05 用户明确修订 Phase 1/T1.3 平台验收范围：仅验收 Windows，Windows 规定回归通过即视为本阶段通过，不再要求验证其他平台；B3 macOS 原生回归记为未执行并已从本阶段必需验收范围移除（非通过），历史双平台标准保留于 G7 与 [phase1-regression.md](phase1-regression.md) §10。**
- **T3.1 最新实测**：[phase3-settings-persistence.md](phase3-settings-persistence.md)：设置持久化与归一新增 4 个测试，Windows 定向 28 passed / 0 failed；全库首轮 408 passed / 5 failed / 5 既有 ignored（TEMP 位于 Git 工作树内），恢复原始隔离 TEMP 后全库退出 0、413 passed / 0 failed / 5 既有 ignored。旧配置无迁移写回，合法 ghostty 偏好保留；无引擎接线。
- **T3.2 最新实测**：[phase3-settings-actions.md](phase3-settings-actions.md)：RuntimeService 包装、异步保存/summary/状态反馈、跨窗口偏好事件及无现存 pane/PTY 副作用新增 4 个测试。Windows runtime 415 passed / 0 failed / 5 既有 ignored；桌面 binary 321 passed / 0 failed / 0 ignored，两命令退出 0。真实写失败不更新 summary、不广播成功；首轮 RED 和 HOME/USERPROFILE 隔离修正均保留证据。
- **T3.3 最新实测**：[phase3-settings-ui.md](phase3-settings-ui.md)：4 个新增 desktop 测试，Windows VT 定向 6 passed / 0 failed / 0 ignored，desktop binary 全量 325 passed / 0 failed / 0 ignored；真实 Win32 原生窗口四态及故意不可写失败、4 语 48 词条、既有真实 pane/PTY 无副作用均验证，可用态明确为隔离 UI 夹具，生产仍仅 Alacritty；首轮 RED 和 native Root 重入失败及复验证据保留。
- **T3.4 最新实测**：[phase3-creation-wiring.md](phase3-creation-wiring.md)：真实新宿主与本地/hosted pane 渲染 screen 使用当前保存偏好，Ghostty 请求安全回退 Alacritty，既有实例及同 identity 复用不变；serde/实际 stdio 帧/远端 create 载荷与 host plan 隔离。Windows runtime-live 328 passed / 0 failed / 1 既有 ignored、core 142 passed / 0 failed / 0 ignored、desktop binary 325 passed / 0 failed / 0 ignored，远端/host 定向各 1 passed，agent Windows 编译检查通过。
- **T3.6 最新实测**：[phase3-lifecycle-regression.md](phase3-lifecycle-regression.md)：Windows manager/core/恢复/viewport 定向，桌面旧 pane 配置刷新 RED → GREEN 325 passed，真实 PTY reattach 1 passed、agent pty 与隔离 stdio 实测通过。后继 Windows 原生夹具正式 split/双项目切换及两次独立进程磁盘布局恢复、受控关闭均通过；普通定向 1 passed，严格同代码 101（磁盘 output_tail marker=0 vs 1），见报告 §5。后继 [本机 loopback smoke 报告](phase3-loopback-smoke.md) 中两个显式 feature-on 命令均最终退出 0，原域断言和真实 marker 通过；严格本机 hosted 后继部分实测，历史/live 分流及新 pane alt/query 安全回放通过，旧 screen GAP/BOUNDARY 的历史 RED 已转绿，本轮 D5/D8 基线事务已实测转绿（旧 normal/alt 可保留窗口，20/20）（[专项报告](phase3-hosted-loopback-reconnect.md)）；旧磁盘 RED（0 vs 1）保留，现合同不要求跨进程输出历史；布局/身份恢复及独立内存 replay 已定向通过，见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)；T3.6 不勾选，G9 不关闭。
- **阻塞链**：G3（Debian 10 基线）、G5（macOS 双架构及签名公证）→ T0.6（G6，仍阻塞）；G4 已按离线适配构建路线闭合（受控复现比对 PASS，2026-12-06）；产品级集成/打包/回归按 T2.1/T4.4 原任务执行。独立链 T1.1 → T1.2 → T1.3（G7，B1 桌面入口已勘误、B2 Windows agent smoke 已实测通过；2026-12-05 按 Windows-only 新标准关闭，B3 macOS 记为未执行且不再属于本阶段必需范围）。T2.1 必须同时依赖 T1.3 与 T0.6，Phase 2 后续依各任务；Phase 3（G9）保留各任务原依赖（T3.1←T1.3，T3.2←T3.1，T3.3←T3.2，T3.4←T3.1/T1.2，T3.5←T3.4/T2.1，T3.6←T3.4）。Phase 4（G10）→ Phase 5（G11，**另行用户确认**）。
- **tasks.md 勾选状态**：T1.1/T1.2 因本地验收通过而勾选；T1.3 按 2026-12-05 Windows-only 修订验收通过并勾选；T3.1、T3.2、T3.3、T3.4 分别按各自 Work 用户授权实施并通过 Windows 验收，均已勾选；Phase 0/2/4/5、T3.5/T3.6 原有任务框保持原状。已完成报告与有限 PoC 不等同于完整产品验收。
- **当前决策**：推荐路线 A + `vt-1.0.2` 作为 T0.6 候选，尚未定案。G14 对路线 A 的现存材料不再是阻塞项；G4 的 Windows 路线选择已由用户确认为固定版本源码离线交叉构建（2026-12-06），不再需要用户二选一；G3 的 Rust 链接基线子项已通过（静态+Ubuntu，2026-12-06），Debian 10 真机仍需补齐；G5 仍需补齐，G4 的受控复现比对已通过并按离线适配构建路线闭合（2026-12-06），产品级集成/打包/回归按 T2.1/T4.4 未执行。2026-12-04 用户明确“批准 Phase 1 先行”，只解除 T1.1 对 T0.6 的依赖，当时不批准平台缺席、Windows 生产路线或 Ghostty 发布。2026-12-05 用户明确修订 Phase 1/T1.3 平台验收范围为仅 Windows（Windows 规定回归通过即视为通过，不验证其他平台）；该修订不适用于 Ghostty native PoC、T0.6 技术路线或后续发布，也不构成对平台缺席、Windows 生产路线或 Ghostty 发布的批准。2026-12-06 用户已选定 Windows 生产构建路线（见 [phase0-windows-route.md](phase0-windows-route.md)），该选择仍不批准平台缺席或 Ghostty 发布。**当前不放行 T0.6；T3.1–T3.4 已验收。用户已恢复后续全部非阻断暂停；T3.6 本地回归部分完成（[生命周期报告 §5](phase3-lifecycle-regression.md#5-后继-work隔离-windows-正式动作与双进程磁盘恢复)）：Windows 原生窗口夹具正式 split、双项目切换/切回和两次独立进程的磁盘结构恢复及受控关闭已通过；旧磁盘 RED（0 vs 1）保留，现合同不要求跨进程输出历史；布局/身份恢复及独立内存 replay 已定向通过，见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)；Windows 完整空 profile 入口启动/初始化/有界运行/WM_CLOSE 与清理已有限实测通过（[生命周期 §14](phase3-lifecycle-regression.md#14-2026-12-06-完整-windows-主入口隔离有界实测)），完整产品场景仍待验收；严格本机 hosted 已通过普通保留窗口的旧 normal/alt 恢复（历史 GAP RED 已转绿），其余 D5 缺口见专项报告；本机隔离 transport/serve 已通过（[报告](phase3-loopback-smoke.md)），T3.5 因 T2.1 未满足仍阻塞。Phase 2/4/5 依原门槛，不代表放行或发布批准。** 不重复已经验收的 PoC、不下载或安装、不触发远程 CI/签名公证、不进行漏洞复现。

## 1. 已验收保留项（不重复、不推翻）

| 项 | 验收载体 | 结论 | 对本台账的约束 |
|---|---|---|---|
| Spec 文档包（proposal/design/tasks/spec delta） | Workbench PASSED（4 文件程序化校验） | 方案已确认落盘 | 实施按 tasks.md 合同；本台账不改 Spec |
| Codux PTY/VT 架构调研 | Workbench PASSED | libghostty-vt 不能替换系统 PTY；可行边界=VT 引擎层（headless_screen.rs） | `objective` 的可行性结论已定；**系统 PTY/portable-pty 保留**为不变约束 |
| libghostty-vt 上游调研 | Workbench PASSED | 1.0.2 稳定 C ABI、MIT、平台矩阵、Rust 绑定分裂、ConPTY resize 约束 | G2/G4/G5/G8 的事实基线 |
| **T0.1 历史迁离调查** | [phase0-history.md](phase0-history.md)（PASSED） | U1 **有条件放行**；R1–R6 无「无法对策的根因」 | 附带条件强制进入后续任务：T0.3 启动 TLS 冒烟必测（G4）、T2.1 回调生命周期回归必测（G8）；PoC 复现根因且无对策 → 回到 U1 用户决策 |
| **T0.5 安全版本核验** | [phase0-version-safety.md](phase0-version-safety.md)（PASSED） | U6 **放行**：GHSA-jqr7-69mm-v35h 修复是 vt-1.0.2 祖先 | pin 候选 `vt-1.0.2`（peeled `573c4a21e023…`）不被该公告阻塞；其他公告不在背书范围；升级需重核 |
| **T0.2 Linux 普通功能** | [phase0-linux-poc.md](phase0-linux-poc.md) §14 | 路线 A 功能实测成功，T0.2 最低运行门槛满足 | 非 Debian 10 验收；不声明 `test-lib-vt` 套件通过 |
| **T0.3 Windows PoC** | [phase0-windows-poc.md](phase0-windows-poc.md)（报告 PASSED）；[phase0-windows-route.md](phase0-windows-route.md)（路线选择）；[phase0-windows-reproduction.md](phase0-windows-reproduction.md)（2026-12-06） | MSVC 正常启动、核心功能及受控复现比对 PASS；G4 按固定源码离线适配构建路线闭合 | 本地 DLL 不是官方预编译产物；产品级集成/打包/回归仍归属 T2.1/T4.4；T0.6 不放行 |
| **T0.4 macOS 核查** | [phase0-macos-poc.md](phase0-macos-poc.md)（报告 PASSED） | 可行性核查完成；G5/U4 **不放行** | 无获准原生双架构环境、XCFramework 本体；原生运行 0/2 |
| **G14 本地完整性核验** | [phase0-supply-integrity.md](phase0-supply-integrity.md)（PASSED） | 路线 A 现存材料完整性闭合 | 仅覆盖实际核验材料；未来取得的预编译物仍需核验；路线 B 未核验 |

## 2. 缺口台账

### G1 — T0.2 准备态：Rust 工具链布局修复与 sanity（**已完成**，2026-12-04）

- **关联**：tasks T0.2；design U2/U5 前置；`implement-spec`。
- **证据**【独立核验】：核对报告 §14.2–§14.4——guest 只读探测无冲突（无构建进程/残留锁；`/root/.rustup` 无 toolchains）；以正确内层路径合并 rust-std，解包并合并 cargo；sanity 输出 **zig 0.17.1 / rustc 1.97.0 (2d8144b78 2026-07-07) / cargo 1.97.0 (c980f4866 2026-06-30)**；合并前缀含目标 std 库。6 个 tarball 哈希已重算闭合（§14.3）。
- **影响**：已解除；T0.2 运行验证的前置已满足。
- **已完成动作**：`prepare-toolchain.sh`（幂等）+ `evidence/toolchain-prep.log`。
- **需要用户**：已由用户授权并执行；无遗留。
- **放行条件**：**已满足**。

### G2 — T0.2 验证态：两条绑定路线最小运行证据（**部分完成：路线 A 已实测，路线 B 未实测**）

- **关联**：tasks T0.2 验收原文；design U2、D2/D7；spec「跨后端终端语义合同」「Ghostty native 集成与版本 pin」；`implement-spec`。
- **历史证据**：Linux 报告 §7/§8 为中断时的静态对比，路线 A 当时尚无实测；路线 B 仅元数据。
- **2026-12-04 续步结果**【实测】：路线 A 已完成离线构建（默认 target 298 s；glibc 2.28 target 323 s）与最小 Rust FFI PoC：版本 1.0.2、feed→快照、DA1/CPR 应答、resize 100×30、同线程创建/释放、库未新增线程，`run_exit=0`（Linux 报告 §14.5–§14.7）。G14 已独立核验实际本地材料。路线 B 因 crate/预编译归档不在本地且无下载授权，**未运行**。`test-lib-vt` 日志与退出码存在不一致，不声明该套件通过。
- **影响**：路线 A 已满足 T0.2 至少一条路线最低运行验收；路线 B 缺失不额外阻塞 A。正式定案仍属 T0.6（2026-12-04 用户已解除 T1.1 对 T0.6 的阶段依赖，T2.1 仍依赖 T0.6）。
- **推荐补齐**：保留 A 的实际结果和 B 的静态比较。后续按 Spec 验证普通功能、兼容性和防御性生命周期；不重复已通过的最小 PoC。只有未来需要采用 B 时，才补足 B 的可信材料、完整性与运行证据。
- **需要用户**：若改变候选路线为 B，需确认供应链策略及所需材料/下载授权；选择 A 不另需 C4。
- **放行条件**：**最低运行门槛已满足（路线 A）**；两路线比较结论作为 T0.6 输入，U5 另见 G3。不合并进主构建。

### G3 — Debian 10 基线兼容性（U5，agent 平台）

> **2026-12-06 定案注记**。**待测试（用户批准延后）**。Rust PoC 已修正至 GLIBC_2.28 并在 Ubuntu 运行。Debian 10 真实基线与完整 agent 离线链接尚未执行。guest 缺 Cargo 缓存、vendor 和 Linux 产物且禁止下载。编码完毕后登记待测试，用户安排基线环境和离线材料后重启。保留以下历史证据。[链接基线](phase0-linux-debian10-linkage.md)

- **关联**：tasks T0.2 附带验证；design U5/D10；spec「Ghostty native 集成与版本 pin」。
- **证据**【独立核验】：宿主 `docker: command not found`（核对报告 §3）；guest 为 Ubuntu 24.04（glibc 2.39），非 Debian 10；上游调研：Linux 无官方预编译，agent 在 Debian 10 基线 Docker 构建。路线 B 预编译归档的 glibc 基线/CPU 目标未知（核对报告 §7）。
- **2026-12-04 续步线索**【独立核验】：以官方 `-Dtarget=x86_64-linux-gnu.2.28` 构建成功（323 s），`libghostty-vt.so.1.0.2` 最高仅需 **GLIBC_2.27**；但链接 Rust 1.97 std 的 PoC 二进制仍需 **GLIBC_2.34**。这只是静态 ABI 线索，**不是 Debian 10 真实验证**。
- **2026-12-06 G3 链接基线子项**【实测】：用现有 Zig 0.17.1 作为最终链接器、显式 `x86_64-linux-gnu.2.28`，复用同一 `libghostty-vt.a` 与未修改 PoC 源码重新链接；新二进制最高 **GLIBC_2.28**、**GLIBC_2.34 符号 0 个**（旧为 13 个），Ubuntu 24.04 普通功能 PoC 一次通过（版本 1.0.2、feed→快照、DA1/CPR、resize、同线程创建/释放、exit 0），功能输出与旧二进制逐行一致。**Debian 10 真机/容器运行仍未验证；agent 完整链接未验证**，因此 G3 整体仍开放。详见 [phase0-linux-debian10-linkage.md](phase0-linux-debian10-linkage.md)。
- **影响**：agent（Linux）能否启用实验后端未知；CI feature 开启 job（先 Linux）的基线选择未知。
- **推荐补齐**：在 Debian 10 基线容器内用 Zig 0.17 源构建（路线 A）并记录耗时/glibc 兼容；路线 B 若走预编译，验证归档在基线的可链接性/可运行性。
- **需要用户**：**C3 基线环境来源**——提供获准使用的 Debian 10 容器或基线机及普通功能验证条件（远程操作若有需要另获授权）；或明确接受 U5 降级路径（记录「Linux 实验后端缺席」并获认可，agent 保持 Alacritty）。
- **放行条件**：基线构建通过；**或**缺席降级被明确记录并获用户认可（U5 放行条件的二选一）。

### G4 — T0.3 Windows x86_64 MSVC PoC（U3，主发布平台；**已按离线适配构建路线闭合**，2026-12-06）

- **关联**：tasks T0.3/T0.6；design U3/D10；spec「Ghostty native 集成与版本 pin」；T0.1 附带条件；[phase0-windows-route.md](phase0-windows-route.md)。
- **证据**【实测】：[phase0-windows-poc.md](phase0-windows-poc.md) 记录本机 MSVC、SDK、Rust 目标齐备。路线 A 用已核验的官方 1.0.2 源码和本地 Zig 离线交叉构建 DLL/import library，耗时 428 s；MSVC Rust 程序实际从 exe 同目录加载 DLL，正常启动、版本、feed→快照→应答、resize、正常释放通过，退出码 0。未混链 GNU 静态库；未主动复现历史缺陷。
- **路线选择（2026-12-06 用户确认）**：Windows 生产构建采用固定版本源码离线交叉构建，交付 DLL 与 COFF import library；输入 pin、构建参数和分发约定见 [phase0-windows-route.md](phase0-windows-route.md)。官方预编译 Windows zip 不再是该路线的前提；本地 DLL 不是官方预编译资产。
- **证据边界**：官方预编译 Windows zip 仍只有签名清单中的期望哈希，本体未取得、未核验；本地生成的 DLL 不是官方预编译产物。Codex feature 集成、打包和真实 PTY 回归未执行。
- **受控复现比对（2026-12-06）**【实测】：[phase0-windows-reproduction.md](phase0-windows-reproduction.md) 记录固定三包哈希及原 DLL/import library 身份重算一致；新源码/deps 树、guest-local 缓存、一次构建 385 秒、exit 0；原/新 209 个导出及序号、421 个公共符号（418 个函数相关）、8 项依赖、36 份安装头文件全同。新 import library 仍为 COFF x64 import library；同一未修改 MSVC PoC 消费新 import library，exe/父目录两种 cwd 实际加载新 DLL，功能输出除部署路径外逐行一致，均 exit 0。DLL 等长，仅 PE/buildid 的 20 B 身份差异；import library 字节相同，不要求 bit-for-bit。
- **影响**：原条件 B 第 3 步满足，**G4 已按离线适配构建路线闭合**；官方 zip 不再是前提，本地 DLL 不是官方预编译资产。产品级验证仍缺，U3 的产品剩余项继续归属 T2.1/T4.4；不放行 T0.6/G6。
- **剩余动作**：Codux feature 开启的产品级构建、集成、打包和回归按 T2.1/T4.4 执行，不作为 G4 的新增闭合门槛。继续禁止 GNU 静态归档混链 MSVC；不开始 Ghostty 集成或发布。
- **需要用户**：路线选择及本受控复现步骤均已完成，无新增用户决策。若未来改用官方预编译 zip，再按 `SHA256SUMS` 核验并重跑同一 PoC。
- **放行条件**：**本子项已满足**，G4 闭合；G3 Debian 10、G5 macOS 双架构及 T0.6/G6 的独立门槛不变。原脚本/产物/日志、tasks 勾选及 design 决策未改，收尾 Ubuntu 恢复 Stopped。

### G5 — T0.4 macOS 双架构 PoC（U4，主发布平台；**待测试，用户批准延后**）

> **2026-12-06 定案注记**。**待测试（用户批准延后）**。可信 XCFramework 本体待核验，arm64 与 x86_64 原生运行 0/2。编码完毕后登记待测试，用户安排双架构环境及可信材料后重启，分别归档运行结果。T0.4 保留未勾选。[macOS 核查](phase0-macos-poc.md)

- **关联**：tasks T0.4；design U4/D10；spec「Ghostty native 集成与版本 pin」。
- **证据**：[phase0-macos-poc.md](phase0-macos-poc.md) 记录当前可观察范围未发现获准 Apple Silicon arm64 或 Intel x86_64 原生环境、相应 SDK/linker/Rust 工具链，官方 `ghostty-vt-1.0.2.xcframework.zip` 仅有期望哈希，未发现本体。源码目标 macOS 13 与 Codux 14 方向兼容仅为静态线索；现有 runner 标签不证明 Intel 原生能力。原生运行 **0/2**，签名/公证未执行。
- **影响**：两架构的实际链接、运行与发布签名链未知；主发布平台验收未完成，不能由静态分析、交叉产物或其他平台结果替代。
- **推荐补齐**：先核验实际官方 XCFramework 的完整性及架构切片，再在获准的两架构原生环境运行普通功能最小验证程序；签名/公证冒烟另行获得授权。
- **需要用户**：提供或明确授权使用 Apple Silicon 与 Intel 原生环境、SDK/linker/Rust 工具链，以及官方固定版本 XCFramework（或明确下载授权）；外部 CI、远程操作、签名公证均不能自行触发，不访问凭据。
- **放行条件**：两架构均产出可运行验证记录（tasks T0.4 验收），保留 U4 签名/公证未决条件。

### G6 — T0.6 绑定路线与版本 pin 决策记录（**已定案，含延后清单**）

> **2026-12-06 定案注记**。**已定案（含用户批准的延后清单）**。选定官方 1.0.2 C ABI + 手写薄 FFI，pin 为 vt-1.0.2。G4 固定源码离线交叉构建比对已通过。G3、G5、T3.6 真实新新/新旧设备与适用平台/WSL 编码完毕后待测试，用户安排环境后重启。T1.3 已通过，T2.1 依赖已满足、可启动。Windows 测试完毕后即批准发布，实际执行仍须按 T5.1 独立确认。以下候选及阻断判断为定案前记录。[T0.6 定案记录](phase0-route-decision.md)

- **关联**：tasks T0.6；design D7/U2/U3/U4/U5/U6；`dual-vt-spec`→`implement-spec` 衔接。
- **证据**：T0.1/U1 有条件放行，T0.5/U6 放行；T0.2 路线 A 功能通过，G14 现存材料校验链已闭合；T0.3 核心功能通过，Windows 生产构建路线已选定（固定源码离线交叉构建）；T0.4 原生运行 0/2；U5 仍未定案（G3）。
- **推荐候选（非最终 pin）**：路线 A＝官方 `libghostty-vt` C ABI + Rust 薄 FFI，版本 `vt-1.0.2`。Linux 源构建与 Windows DLL/import library 已有普通功能实测；Windows 生产构建路线已选定为固定源码离线交叉构建；macOS 计划采用官方 XCFramework，但尚无实测。指定安全公告不阻塞该版本，不能据此宣称完整安全审查通过。路线 B 无需作为 A 的额外放行门槛。
- **影响**：T0.6 依赖未齐备（G3/G5；G4 已按离线适配构建路线闭合），Phase 2 FFI 模块及平台缺席清单尚不能正式定稿。用户已批准 Phase 1 纯 Alacritty 抽象及普通功能回归先行；T2.1 仍需 T1.3 与 T0.6，Phase 3 保留 tasks.md 各任务原依赖。
- **所需最小补充条件**：① G3：获准 Debian 10 真实基线环境，或明确接受 Spec 的 Linux 实验后端缺席、agent 保持 Alacritty；② G4：Windows 路线已选定并记录于 [phase0-windows-route.md](phase0-windows-route.md)，受控复现比对已通过并闭合（[报告](phase0-windows-reproduction.md)），不再要求官方 zip 或重复二选一；产品级集成/打包/回归按 T2.1/T4.4 执行；③ G5：获准 macOS 双架构原生运行条件和可信 XCFramework，签名/公证另需授权。调整主发布平台范围仍需用户明确决策；Phase 1 先行批准不是同意平台缺席、生产路线或发布。
- **正式定案动作**：条件满足后汇总 T0.1–T0.5、G14 及平台缺席清单，正式确定绑定路线和版本 pin，更新 design.md D7/U2–U6（决策内容本轮未改）。保留 U1 根因无对策、U10 显著性能差异及 Phase 5 发布的用户决策要求。
- **放行条件**：按已确认 tasks T0.6 完成决策记录；主发布平台未通过时实验后端不进入 Phase 2 之后的发布路径，Alacritty 不受影响。当前权限下独立可行的平台/完整性核查均已完成，缺少上述条件不能定案 T0.6 或开始 T2.1；不阻塞用户已批准的纯 Alacritty Phase 1。

### G7 — Phase 1：Alacritty 抽象重构（T1.1/T1.2 本地通过；T1.3 按 2026-12-05 Windows-only 标准验收通过，G7 关闭）

- **关联**：tasks T1.1–T1.3；design D1/D2/D3；spec「VT 后端抽象与引擎隔离」「默认后端与编译期能力门」；`backend-default`、`implement-spec`、`phase1-decoupled`。
- **既有证据**：2026-12-04 用户批准 T1.1 独立先行，T1.2→T1.1、T1.3→T1.2 依赖不变。见 [phase1-implementation.md](phase1-implementation.md)：旧实现 138 项全绿，固定表征夹具通过，T1.1 139 项、T1.2 142 项均通过，0 failed/ignored；固定快照 DTO、responder、keyframe/baseline 字节与旧实现一致。
- **独立复验**：[phase1-regression.md](phase1-regression.md) §3–5，实际 Git/源码对比、原 138 测试代码保留且新增 4 项，当前 core 142/142 两轮通过；Windows 组合回归 core 142、pty 4、runtime-live 326 通过（1 个既有 ignored），桌面 `--bin codux` 319 项通过；无新增 ignore/skip、无 native 依赖、无 PTY/wire/manifest/CI 变更。未发现 Phase 1 抽象新增的实质性合同违反；前后固定夹具相同不等于所有输入穷尽。
- **已实施**：私有 `VtEngine` + `AlacrittyEngine`、线程内独占、共享 OSC 133/1337 拦截、facade 新构造入口与只读诊断；无 Ghostty native 或 feature 占位，选择 Ghostty 在构造期回退，原因 `backend-unavailable`，不改写偏好（core 构造值，真实设置链仍属 Phase 3）。
- **B1/B2/B3 状态**：B1 原 `cargo test -p codux --lib` 退出 101（无 lib target），实际 319 项 binary 测试通过不能冒充原命令成功；主控已确认正确入口 `cargo test -p codux --bin codux`，同步 T1.3 技术勘误，既有 Windows 桌面补验满足这一测试项（B1 关闭，历史退出码保留，覆盖及平台标准不变）。B2 原 `cargo run -p codux-agent -- smoke pty` 两次退出 1，只收到启动/查询控制序列、无目标文本，原链不使用新 VT 引擎；隔离构建的未重构 HEAD 亦实际退出 1、无目标文本；[B2 补充报告](phase1-pty-smoke-followup.md) 记录 red/green 定向实证：改为 Windows 原生命令仍失败，接入已有终端 responder 后通过；最终保留真实 PTY/RingHistory 与原 3s 文本判据，原命令真实文本、退出 0，新增定向测试 1 passed，三库复验 472 passed / 0 failed / 1 既有 ignored。仅 smoke.rs 改动，无生产路径/依赖变动；B2 本地关闭。B3 无获准 macOS 原生环境，规定回归未执行；**2026-12-05 用户明确修订 Phase 1/T1.3 仅验收 Windows，B3 记为未执行并已从本阶段必需验收范围移除（非通过），不再阻塞 G7。**
- **影响**：Windows T1.3 规定回归已有通过证据（桌面为前轮已勘误的真实 binary 补验、三库及 agent smoke 为本轮复验），T1.3 已按 Windows-only 标准通过；T2.1 仍同时依赖 T1.3 与未定案的 T0.6，不得启动；T3.1 的 T1.3 前置已满足，当时后续实施按用户要求暂停，Phase 3 未启动；最新 T3.1/T3.2 单项恢复验收见 G9。G3/G4/G5/G6 独立于本轮 Phase 1 回归，不被关闭。
- **推荐补齐**：B1 已完成技术勘误；B2 本机已修复并复验，保留历史真实失败及新证据。macOS 原生回归按 2026-12-05 修订不再属于本阶段必需验收范围；如后续另行要求双平台证据，可在获准 macOS 原生环境执行 T1.3 三组验证（正确桌面 binary 入口，含真实 PTY 改动后的 smoke），但不作为本阶段放行条件。
- **需要用户**：Phase 1 已获批准；B1/B2 本机无需额外生产代码变更决策。2026-12-05 平台范围修订已由用户明确给出，本阶段不再需要 macOS 环境；如未来另行要求双平台证据，再提供或授权使用 macOS 原生环境/现有可信依赖（外部执行须另行授权）。G5 的 Ghostty 双架构/签名公证仍有独立条件，不要求为纯 Alacritty 回归提前取得 native 库。
- **放行条件**：T1.1–T1.3 验收全绿，无新增 ignore/skip；快照 DTO/responder/keyframe 字节输出与重构前一致；必需平台为 Windows（2026-12-05 用户修订），Windows 规定回归实测通过即视为本阶段通过，不再要求 macOS 实测。**已满足，T1.3 勾选，G7 关闭。** 历史双平台条件（Windows、macOS 均按 Spec 实测）作为旧标准保留于本条修订记录与 [phase1-regression.md](phase1-regression.md) §10。

### G8 — Phase 2：Ghostty 适配（feature 内，默认关闭）

> **2026-12-07 v20 收口增量（completed-with-gaps）**。用户原文：“六项全部 c，并批准按已知开放缺口继续 Windows 测试与发布准备（推荐）”。T2.6/G8/Phase 2 按既有 T2.6 验收口径带缺口收口，T2.6 已勾选。v19 八项实验差异/限制已验证并经独立复审，A3.9 已修复，除六项开放几何外，其余合同违反项清零。六条严格 RED 0/6/0、exit 1，不计通过；不新增合同例外、不扩大选项 a，Ghostty 实验后端不计几何等价。精确几何使用默认 Alacritty，不虚构 cell、不改写 TUI 字节。按 T2.1–T2.7 各自验收口径解锁 T4.1 Windows 跨引擎矩阵，随后推进 T4.2/T4.3、Windows 测试和发布准备。[收口记录](phase2-v20-settlement.md)。U10 性能接受仍待 T4.3 实测后另行决策；G3/G5/G9 其他环境保持待测试，T3.6/G9/Phase 3 仍开放。发布仍须 Windows 测试完毕后按 v16 批准并经 T5.1 独立确认；本决定不构成发布授权或本人签署。以下历史增量保留原文。

| A3 几何缺口 | v20 决策 | 当前判定 |
|---|---|---|
| A3.2 国旗 RI 宽度 | c：保留原合同与开放缺口 | 严格 RED，不计通过 |
| A3.4 绝对列编辑 | c：保留原合同与开放缺口 | 严格 RED，不计通过 |
| A3.5 表格边框错列 | c：保留原合同与开放缺口 | 严格 RED，不计通过 |
| A3.6 reflow 行/光标 | c：保留原合同与开放缺口 | 严格 RED，不计通过 |
| A3.8 keyframe 绝对 CUP 命中宽 cell 延续列 | c：保留原合同与开放缺口 | 严格 RED，不计通过 |
| A3.11 baseline 宽区列差异 | c：保留原合同与开放缺口 | 严格 RED，不计通过 |

分类证据见 [A3 几何报告](phase2-emoji-a3-geometry-fix.md)，独立复审 ACCEPTED_WITH_LIMITS（仅责任分类、证据及门槛保留，无 blocking finding）。原合同与严格判据不变。

> **2026-12-07 A3 几何责任层分类增量（未关闭）**。[专项报告](phase2-emoji-a3-geometry-fix.md)。A3.2/A3.4/A3.5/A3.6/A3.11 已在固定 1.0.2 公开 ABI 复现；A3.8 为 native 旗宽与来源绝对 CUP 组合，DTO 延续列光标投影符合现有共同规则，但续写可能清除原 RI。公开 mode 2027 开启虽使旗总宽碰巧一致，仍改变 cell 聚类、ZWJ/肤色布局；无合同内安全最小修复。独立严格几何 0/6/0 exit 1（前后相同）；新增责任层探针通过，未弱化或改名原测试。修复 0 项、决策材料 6 项、新增例外 0 项，仍待评审与用户决策。Windows A3 定向 21/0/0、Core on 257/0/0（原 256 名全部保留）、off 152/0/0、runtime-live 340/0/1、Desktop 默认 341/0/0，均 exit 0。实际 Desktop feature-on runner 341/0/0 exit 0，本 Work 仅核对其余 337 项，四夹具归独立专项，不计本 Work 通过。T2.6/G8/Phase 2 不关闭；选项 a 限定范围、真实负载/其他环境待测试、U10/T4.3、T5.1 不变，不构成发布授权。

> **2026-12-07 Desktop feature-on 四夹具当前状态（子缺口关闭，G8 未关闭）**。[Windows 专项报告](phase3-feature-on-desktop-integration.md)。原实际 feature-on 337/4/0（exit 101）已重现；四项均为现有夹具固定 feature-off 期望，未发现生产接线缺失。最终实际 Ghostty 341/0/0、默认 341/0/0、缺 DLL 定向 7/0/0，均 exit 0；Core on 256/0/0、off 152/0/0、runtime-live 340/0/1，均 exit 0。保留同一 341 个 Desktop 测试名及原 feature-off 断言，新增内存 replay 无待发送输入检查。只关闭本子缺口；下列 v19 修订、独立复审与 RED 为各自时点历史，限实验后端的合同例外不变。A3 几何、真实负载、设备及平台待测试、U10/T4.3 和 T5.1 均保留；T2.6 未勾选，G8/G9 和 Phase 2/3/4 不关闭，不构成发布授权。

> **当前状态：2026-12-07 v19 选项 a 合同修订（未关闭）**。[逐项修订报告](phase2-contract-revision-option-a.md)。A1 三条、V2 两条原 RED，以及 A3.3/A3.10/A3.12 改列为仅实验 Ghostty 1.0.2 的文档化可接受差异/有限恢复限制；现象未修复。原 Core 严格全量 234/13/0 exit 101；修订后 A3 定向 20/0/0、Core feature-on 256/0/0、feature-off 152/0/0、runtime-live 340/0/1、Desktop 默认 341/0/0 均 exit 0；实际 feature-on Desktop 337/4/0 exit 101（既有四项失败不变）。P1-2 安全拒绝仍通过；A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 几何、真实负载验证及差异清单独立复审仍开放。T2.6 未勾选，G8/Phase 2 不关闭。其他环境待测试，U10/T4.3、T5.1 及 G3/G5/G9 不变；下文为修订前历史证据。

> **2026-12-07 v19 选项 a 独立复审增量（未关闭）**。独立复审结论 ACCEPTED_WITH_LIMITS，无 blocking finding，原文见[复审归档](phase2-contract-revision-rereview.md)。完整性、实验后端限定范围、断言零未授权弱化、回归证据、门槛保留、一致性六项通过。限定范围有四项。A3.10/A3.12 的安全拒绝证据只有 Core 原语判据，真实设备可用时应补专项拒绝用例。A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 跨引擎几何仍开放。Desktop feature-on 四条既有 native window/lifecycle 夹具 RED 未修改，也未计为通过。Debian 10、macOS 双架构、真实设备/WSL 等其他环境仍为待测试。A1/V2 用户决策门已随 v19 选项 a 关闭，方案 B 通用路径保持 gated off。T2.6 未勾选，G8/Phase 2 仍未关闭；T4.3/T5.1 门槛不变，不构成发布授权或本人签署。本次只归档复审原文并同步台账，未改代码、测试或 Spec 行为文本。

> **2026-12-07 T2.6 修复后独立复审增量（未关闭）**。独立复审 ACCEPTED，仅限修复报告的分类、披露与台账纠正经独立复核成立。[复审归档](phase2-retention-rereview.md)。A1/V2 仍为合同违反，未清零（三条 A1、两条 V2 严格 RED）。500 档实留 24 行、完整页 573 行；2,000 档实留 1,451 行，达到页粒度下限 1,428。P1-2 按安全优先、有限恢复闭合，长历史完整互通仍开放；A3 保持开放。T2.6 不勾选，G8/Phase 2 不关闭，不构成发布授权。下文保留历史 REJECTED 及全部历史增量。

> **2026-12-07 A3 紧边界修复增量（Windows x64，未关闭）**。[专项报告](phase2-emoji-a3-fix.md) 复用 [A3 证据](phase2-emoji-a3-evidence.md)，A3.9 的 0→1 紧边界文字覆盖独立测试通过，完整与可见 keyframe 均保留 🇳 和 Z。A3.3 固定 1.0.2 C ABI 已缺 VS16；A3.10 相同 keyframe data 对应不同 wrappedRows，试验编码使 4 个既有等价测试失败后撤回；A3.12 去掉 keycap 后仍发生历史/活动区分界漂移，未找到现行合同内安全最小修复。三项严格 RED 保留。A3 定向 3/8/0，Core native 234/13/0（exit 101）、默认 152/0/0（exit 0）；runtime-live 340/0/1、Desktop 默认 341/0/0（exit 0），Desktop native 337/4/0（exit 101，原 4 条失败不变）。原 A1/V2 五条 RED 保留，无新增可接受差异。A3.2/A3.4/A3.5/A3.6/A3.8 几何仍开放，不外推其他平台。

> **2026-12-07 T2.6 独立评审及修复复验（未关闭）**。[独立评审结果](phase2-corpus-diff.md#4-分类清单独立评审-rejected-后复验) 为 REJECTED（work_result:partner_run:action_90accab2-df8f-4d5e-b3a9-3c5eeb895803:COMPLETED）。[留存修复报告](phase2-retention-fix.md) 记录 A1：实际 key 34 不限字节、key 35 = 500，整页跨度 573 行，500 cap 仍只留 24 行，严格 RED；2,000 cap 达到页粒度下限。V1 已修复证据成立；V2 两条软换行 RED 保持；P1-2 宿主长历史恢复的静默裁剪改为安装前安全拒绝，完整恢复仍开放；A2 接受附记录，A3 emoji 几何开放。默认后端及 500/2000/200k 策略不变。T2.6、G8、Phase 2 与实际发布确认均不关闭。下文保留历史增量。

> **2026-12-07 T2.7 实测增量（Windows vendored PowerShell）**。本机可执行范围通过，勾选 T2.7 并保留待测试项。两引擎通过真实 `LocalPtyProcessHandle::resize` 各 37 次 resize（含 33 次连续突发），尺寸哨兵与网格相符，历史 + 活动区的 40 条编号哨兵完整，73 字符长行按软换行重建，最终八行一致。Ghostty 扩高前后完整历史相等；Job 关闭前 active=0、shell exit=0、无强杀。PTY feature 开关全量各 5、core 默认 152、feature-on 223 passed，均 0 failed / 0 ignored；core 开关 check 均 exit 0。Vim 启动受限、tmux 未找到、旧 Win10 fallback 与 Linux/macOS 待测试。未改生产 PTY、依赖版本或默认后端。[专项报告](phase2-conpty-resize.md)。T2.6 的语料及整页裁剪分类仍独立验收；G8、G9、Phase 2 和实际发布确认不关闭。下文保留历史增量。

> **2026-12-07 T2.5 实施增量**。Windows 核心拦截范围通过，勾选 T2.5。feature 开关 check 均 exit 0；默认全量 152、feature-on 223、拦截定向 7 passed（含 2 项原夹具），均 0 failed / 0 ignored。Ghostty 光标映射采用保留历史加活动屏行，OSC 133/1337 复用共享拦截；U7 native 505 条与共享 cap 500 不等价，保留共享实现。两引擎 prompt_marks 差分一致，图片分块、锚点、32 张/64 MiB 预算通过，外部图片 medium 保持关闭。[拦截报告](phase2-interception.md)。Linux/macOS 及其他环境待测试；T2.6–T2.7、G8、G9、Phase 2 和实际发布确认仍开放。下文为历史增量。

> **2026-12-06 T2.4 实施增量**。Windows 核心恢复范围通过，勾选 T2.4。feature 开关 check 均 exit 0；默认全量 152、feature-on 216、恢复定向 13 passed（复用 8 项原夹具），均 0 failed / 0 ignored。跨引擎双向 keyframe/baseline 完整 DTO 比较及原 alt-screen resize、样式、绕回、历史预算、不污染 scrollback 合同通过。保留 false origin、隐藏主屏不可读的安全拒绝及 500/2000/200k 策略；不新增落盘、不使用 native snapshot 作跨引擎状态。[恢复报告](phase2-keyframe-recovery.md)。Linux/macOS、真实新旧设备等实测待测试；T2.5–T2.7 仍未验收。G8、G9、Phase 2 和发布门槛不关闭；下文为历史增量。

> **2026-12-06 T2.3 实施增量**。Windows T2.3 查询应答与事件验收通过。feature 开关 check 均 exit 0；默认全量 152、feature-on 203、responder 定向 15 passed，均 0 failed / 0 ignored。复用 7 项原合同，DA/DSR/CPR/DECRQM/kitty/XTVERSION/OSC 10/11/4 等逐字节对照通过；replay 与内部 feed 丢弃 effects，OSC 52 接已有授权事件路径，BEL 与 20,000 条 live 查询限时回归通过。[应答与事件报告](phase2-responder-events.md)。Linux/macOS 待测试；U8 的库级合同 Windows 已验证，真实 ConPTY 随 T2.7 验收。T2.4–T2.7、G8、Phase 2 及其余实测、发布门槛仍开放。下文旧记录仅为历史。

> **历史：2026-12-06 T2.2 实施增量**。T2.1 和 T2.2 已完成 Windows 当前范围验收；Ghostty 请求在固定 DLL 可用时实际使用 GhosttyEngine，缺库仍在首字节前回退。默认全量 152、feature-on 全量 188、核心定向 31 passed，均 0 failed / 0 ignored；原 24 个 VT 夹具复用断言通过。native 整页留存的差异见[核心报告](phase2-engine-core.md)，Linux/macOS 待测试。T2.3–T2.7 未做，G8 及 Phase 2 仍开放；下文旧状态保留为历史记录，G3/G5/G9 和发布门槛不变。

- **关联**：tasks T2.1–T2.7；design D2/D7/D8/D9/D11、U7/U8/U9；spec「跨后端终端语义合同」「初始化失败的安全回退」「Ghostty native 集成与版本 pin」；T0.1 附带条件（回调生命周期回归必测）。
- **证据**：依赖 T1.3 + T0.6（T1.3 已按 2026-12-05 Windows-only 标准通过；T0.6 未放行）；上游机制存在（WRITE_PTY 覆盖 DA/DSR/DECRQM/XTWINOPS/OSC 10/11/4；semantic prompt；ConPTY `RESIZE_PULL_SCROLLBACK=false`）但逐条等价性未实测（引用已验收）。
- **影响**：实验后端的核心功能与安全面；历史 R3（FFI 生命周期 bug）与 R6（语义差异）在此收敛。
- **推荐补齐**：最小安全 FFI（版本双校验、回调复制、userdata 地址固定、匹配 destructor、panic 捕获、**move 后回调回归**）；GhosttyEngine feed/resize/快照映射；responder/replay 逐条对齐；keyframe/baseline 跨引擎往返；OSC 133/1337 拦截层去留按 U7 差分定；`CODUX_TERMINAL_CAPTURE` 语料差分（合同违反清零）；ConPTY/resize 专项回归。
- **需要用户**：无预先判断；U7 若不等价则保留共享拦截层（设计已定）。
- **放行条件**：T2.1–T2.7 各自验收（既有测试在 Ghostty 引擎按修订后合同全绿 + 差分报告归档 + 可接受差异清单经评审 + 其余合同违反项清零）。选项 a 仅限明确列出的实验后端差异，原未修订判据及其他门槛不变。
- **v20 放行状态**：completed-with-gaps。按 [T2.6 既有验收](tasks.md) 与用户决策，将六条严格几何 RED 随附为开放缺口，不视为通过或合同例外。G8/Phase 2 已收口，解锁 T4.1 Windows 矩阵；其余验收与发布门槛不变。详见[收口记录](phase2-v20-settlement.md)。

#### A1/V2 及关联 A3 解决取舍决策（v19 已答复：a，逐项修订完成）

**历史背景（v17/v18 决策前）**：固定 1.0.2 源码路线的 Windows 实测显示，A1 的 500 行档仅留约 24 行（完整页 573 行）；V2 扩宽时可能重现已裁剪内容。当时两项仍为合同违反，严格 RED 不弱化。依据[留存修复报告](phase2-retention-fix.md)与[独立复审归档](phase2-retention-rereview.md)，原四个待选方案如下：

| 选项 | 方案 | 影响与后续条件 |
|---|---|---|
| a) | 接受实验后端文档化差异（合同修订） | 明确接受 500 档实留约 24 行，以及 V2 扩宽可能重现已裁剪内容；需经用户批准修订合同、验收判据与实验发布说明。默认 Alacritty 不受影响。 |
| b) | 授权评估 native 版本升级/新 ABI | 改变用户选定的 1.0.2 固定源码路线；需重新核验供应链、版本 pin、离线构建及兼容性，并重新构建验证 A1/V2 和既有合同。授权评估不等于批准升级。 |
| c) | 授权 Spec D8 修订设计评估 | 评估 Rust 侧精确留存层/native 预算余量 + 逻辑裁剪，改变内存特性；需论证精确留存和 reflow 语义、历史恢复及无新增落盘合同，并通过 T4.3 性能与资源评估。授权评估不等于批准实施。 |
| d) | 维持现状 | Ghostty 不发布，等待上游能力；保留固定版本和严格 RED，默认 Alacritty 稳定路径不变。 |

**历史决策边界（用户选择前）**：以上为原决策材料。1.0.2 固定源码路线、500/2000/200k 留存策略、默认 Alacritty（Ghostty feature 默认关闭）与发布门槛均不变。T2.6/G8/Phase 2 保持开放；其他环境实测仍按现行决定待测试（非通过，不阻断当前编码、Windows 测试与发布准备）。实际发布仍须 T5.1 独立确认。

**A3 增量材料（不改变四选项）**：A3.3 的 native 码点探针将 keycap VS16 缺失定位在 1.0.2 公开 ABI，选项 b 可评估新版本/能力，不能在 Rust 层补造码点。A3.10 的独立 keyframe 缺少可唯一恢复的 wrap 表达，选项 c 可评估兼容格式和跨引擎行映射。A3.12 的源/目标物理历史分界不一致是独立恢复缺口，不是 A1 cap；选项 c 可评估可证明的源分界与重建方案。a 若涉及这些合同违反须明确逐项批准修订；d 保留 RED。未批准任何一项，也未将 A3.9 定向通过等同于几何或完整 baseline 合同通过。

**2026-12-07 v17 决策记录（以上四选项及答复前材料保留）**：已答复 c（`TIMEOUT_DEFAULT` 应用推荐项，按用户选择同等处理），仅授权 Spec D8 修订设计评估，不等于批准 D8 修订、产品实施、测试变更或发布。[设计评估文档](phase2-d8-retention-design-evaluation.md)已完成，推荐先论证有界 native 预算余量 + Rust 精确逻辑裁剪 + 可验证重建事务。A1 产品侧有条件可行，原生 500 行严格断言仍无法由 adapter 原样转绿；V2 通用安全重建未证，A3.10 需确认兼容格式，A3.12 需可证明源分界和行映射，A3.3 需另行决策。D8 修订与分阶段实施仍须用户确认，T4.3 性能与资源实测、显著劣化决策尚未完成。本轮不改 Spec 原文、代码、测试，不重跑实验；1.0.2 固定路线、500/2000/200k、无新增历史落盘、五条严格 RED、T2.6/G8/Phase 2 开放和其他环境待测试状态均保持。Windows 测试完毕后的条件性发布决定不变，实际发布仍须 T5.1 独立确认。

**2026-12-07 v18 决策及 E0 裁定（历史记录）**：用户批准方案 B 的 D8 修订设计与分阶段论证、实施（`TIMEOUT_DEFAULT` 按用户选择同等处理），含 T4.3 性能实测安排；V2 通用安全解、A3.3 native VS16 缺失须另行决策。第一阶段 E0 已完成，工作证据 `work_result:partner_run:action_08abdd2d-c3de-4c72-8240-149f08020c33:COMPLETED` 的验收状态为 PASSED。[E0 报告](phase2-e0-provability.md) 的技术裁定是通用前提不成立：单页保守界 65,535 成立，但固定 1.0.2 公开 ABI 无法证明跨 mutation 内容身份、无损历史交接或完整状态重建。依停止条件，停止通用 E1/E2/E5 和 D8 通用修订，不将 E0 交付通过解释为通用产品放行。

**post-E0 用户决策门（v19 已答复：a）**：用户选择实验后端文档化差异及逐项合同修订（`contract-revision-option-a`）。已按[逐项修订报告](phase2-contract-revision-option-a.md)修改 Spec/D8 与限定测试判据，A1/V2 五条原 RED 及 A3.3/A3.10/A3.12 不再按原合同判为违反，现象与安全限制仍在。方案 B 的通用 D8/E1/E2/E5 gated off，受限 E1 不接入产品。不接受 A3 其余几何差异。固定 1.0.2、Alacritty 默认、500/2000/200k、无新增落盘不变；不构成发布授权或本人签署。U10/T4.3 和 T5.1 仍按原门槛。

**2026-12-07 受限 E1 Windows x64 实测增量**：[报告](phase2-e1-restricted-proto.md)，仅固定 80×4、编号短行 + CR LF、默认样式和单一宽字、无编辑/切屏/resize/特殊序列。500/2,000 档分别以 N=1,072/2,572（采样 P=573）以及 N=66,034/67,534（全局上界）验证 80,000 次写入；逻辑尾部均精确为 500/2,000 行，下降、升回、零档、历史清除无旧编号复活，统一映射验证 cell、offset/overscan、导出、选择复制及活动输入坐标。原生 500 cap 反例仍只留 24；有限 byte cap 反例只留 586/2,000，均拒绝投影。最终隔离 5 项单元测试及 7 个 native 采集子进程 exit 0；反例 exit 0 是采集完成。全局预算 feed 后 RSS 比几何候选多约 43 MiB，非 T4.3 验收。573 不外推，通用身份、V2、A3.3、A3.10/A3.12 仍未证；原五条严格 RED 原样保留（归档 234 passed/13 failed、exit 101，不重跑）。仅新增隔离脚本/日志、报告及本台账增量，无产品/D8/Spec/native/依赖/PTY/DTO/wire/设置变更，无新增历史落盘或 native snapshot 持久化/传输。Alacritty 默认、Ghostty feature 默认关闭、Windows no-pull、500/2000/200k 均不变。T2.6/G8/Phase 2 不关闭，V2/A3.3/T4.3 不放行，其他环境待测试（非通过）。未提交、推送或发布，不构成发布授权或本人签署；实际发布仍须 T5.1 独立确认。

### G9 — Phase 3：设置持久化与创建路径接线（`backend-setting` 需求落地点）

> **v26 当前状态：completed-with-gaps**。按 T2.6/G8 先例带缺口收口 G9/Phase 3，T3.6 未勾选，完整 D5、origin、真实设备、移动端/适用平台/WSL 等开放子项不计通过。以下历史证据和补测条件保留。

> **2026-12-07 Desktop 实际 Ghostty 集成增量（G9 仍开放）**。[专项报告](phase3-feature-on-desktop-integration.md)。实际菜单可选 Ghostty、真实保存和失败反馈、双 screen 实际后端、新建/拆分/项目切回、双进程布局和身份恢复均通过。feature-off 与缺 DLL 回退仍分别报告精确原因；已有 tail replay 一次且待发送输入为 0。旧磁盘 marker 0/预期 1 证据保留，现合同不要求跨进程输出历史落盘。T3.6 未勾选，完整 D5、设备及其他环境覆盖仍待测试，不关闭 G9。

> **2026-12-06 T3.5 验收增量**。T3.4、T2.1 已完成，T3.5 的 Windows feature-off 验收通过并勾选。真实新终端的宿主和桌面 screen 回退为 Alacritty；日志、创建提示与原设置行均显示 `backend-unavailable`，保存 Ghostty 偏好不变。RED 101、GREEN 0；runtime-live 340、core 152、desktop 339 passed，均 0 failed，仅 runtime-live 1 既有 ignored。[回退报告](phase3-fallback-reporting.md)。**G9 仍开放，T3.6、Phase 3 不关闭。** T3.6 设备/平台覆盖待测试清单及原放行条件不变；以下早期 T3.5 依赖阻塞记录为历史状态。

> **2026-12-06 定案注记**。**T3.6 部分完成，整体开放。** 真实新新/新旧设备互操作及适用平台/WSL 覆盖由用户批准延后。对应编码完毕后登记待测试，用户安排真实 host、设备、版本组合和目标环境后重启。本机正式网络和重启显示的通过结果仅覆盖各自子项，历史 RED 原样保留。上述环境缺席不阻断编码、Windows 测试与发布准备。[T0.6 定案记录](phase0-route-decision.md)

#### 当前 T3.6 历史完整性证明（2026-12-06，合同已批准；中断已对账，移动功能有限通过，原回归仍有31项RED）

- **关联需求**：`implement-spec`、`continue-nonblocking`、`bounded-safe-history-recovery`。用户已经选择安全优先、有限恢复（缺失/false/不匹配和旧 peer 拒绝，允许长会话/混用不能恢复，不改 500/2000/200k，不新增历史落盘），以下早期“需确认 proof/旧端/留存取舍”均为历史状态，本次选择不再待决，不代表签署完整恢复或发布。
- **实施与证据**：[历史证明专项报告 §7](phase3-history-proof.md#7-2026-12-06-中断对账与移动直接补验增量)、[中断对账与移动补验](phase3-history-proof-reconciliation.md)。旧r51外层状态不证明整体成功；34项日志已解码/核定，最终controller应看held-green的9项而非早期8项，部分原exit/运行时源hash仍缺。runtime原子baseline→V1→desktop/agent host gate→消费者已接线；本轮不重跑Rust大矩阵。当前FFI locked/offline仅构建所需库exit0，DLL `c7e1998e…`、features=[]。`target/t36-proof-reconcile/proof-combined-final.log/json` **17 passed/exit0**：实际Dart/新FFI及Home widget合法V1正例、新旧pane拒绝保画面、失败无mark/ack、loading/retry终结与5轮/25秒迟到事件不循环；`analyze-final2` **exit0/No issues found**。旧同形窗口/淘汰及磁盘marker0/预期1 RED保持。
- **影响/仍缺**：当前Pi已实际运行Flutter3.41.9/Dart3.11.5分析器/tester，SDK/Pub/项目输入使用target内离线实体副本，外部SDK/Pub不写；不再以旧通道权限作为当前阻断。原必跑两文件 **19 passed/1 failed，exit1**，直接影响8文件 **54 passed/30 failed，exit1**；binding1/output controller29/home runtime1项RED保留（`required`/`affected`/`red-test-index.json`）。多数旧成功fixture缺V1，部分截断/held/stale ack断言与安全合同不同，不能一律补true proof。验收职责未改生产或仓内测试，此迁移交付仍缺。补充GREEN不替代31项RED。真实设备/PTY互操作、完整selection/geometry、长会话、跨平台/跨引擎仍未验；widget不是像素/设备证据，V1不保护旧旧部署。
- **推荐补救及释放条件**：由有限实施迁移上述3个测试的合法V1成功fixture及合同化拒绝断言，保留负例、不新增skip/ignore、不放宽消费者；复用现成离线SDK/新FFI，重跑受改动测试和analyze。当前无需用户提供SDK、ACL、签署或重新批准有限恢复；未证实Rust/协议实质缺陷，不扩张实现。真实新新/新旧设备/PTY/live/生命周期仍按原Spec环境补验，不重复已通过真实入口/跨进程结构恢复，重启像素/实际几何仍需活动图形会话。若要求窗口外成功才另议可校验来源/身份/reflow与资源。**T3.6/G9/Phase3开放**，T0.6/G3–G6/T2.1/T3.5/Phase2/4/5及发布门槛保持。


#### Harness r52 复核：迁移原回归夹具，保持其余证据缺口（2026-12-06）

- **当前判断**：目标不能收口。主控直接核对仓内 binding `_cache` 仍缺 request/V1/keyframe，output controller 的部分旧截断、held/stale ack 断言仍在；与既有 `red-test-index.json` 的31项失败相符。17项新增探针不替代原回归。下一 AFK 工作由实施搭档修改 binding、output controller、home runtime 三个测试文件，按已批准的有限恢复合同区分合法完整正例与拒绝负例；仅在确证生产缺陷时最小修复 Dart 接线。复用现成离线材料，保留旧RED，定向测试及分析后再判定，不新增验收门槛。
- **独立缺口和环境观察**：真实 host 证明生成、真实新新/新旧设备和 PTY/live/selection/viewport 仍待实证，原补救和平台/发布条件不变。主控本次 `query session` 可见当前会话1为 `Disc`、console为 `Conn`，未列出 `Active`；命令退出1，因此只记录所列局部状态，不当作图形捕获试验或完整环境诊断。重启像素/实际双pane几何缺口继续保留，不盲跑产品、不连接会话、不切换桌面或更改权限；它不阻断移动测试迁移。当前实施层无需用户补SDK、签署或再次批准有限恢复。

#### Harness r52 后继：三文件 V1 夹具迁移（2026-12-06）

- **本轮原回归子范围**：已实际修改 binding、output controller、home runtime 三个仓内测试并同步离线副本，189 个 repo/副本文件哈希匹配；仅这三个测试相对 r52 inventory 改变，生产未改。新 FFI SHA 与 r52 一致。现成 Flutter 前端编译器和 flutter_tester 直接执行三文件 12+53+2=67 PASS/0 FAIL，原 31 RED 逐项对应 PASS；实际 analysis server 三文件 diagnostics=[]/exit 0。常规 CLI 本通道启动 where/vswhere/分析子进程拒绝访问的原始失败保留，不伪称 CLI 合跑。详见 [专项报告](phase3-history-proof-fixture-migration.md) 与 `target/t36-proof-reconcile/fixture-migration-final-readback.json`；复用 r52 未变其他必跑/影响测试 60 PASS、17 探针，非本轮重复运行。
- **保留及影响**：真实 host 生成完整性证明、真实新新/新旧设备的有限恢复与长会话/PTy/live/selection/viewport 仍待原 Spec 的隔离互操作实证；不将合成 V1、直接 Flutter 测试或既有 widget 证据当作真实互操作。重启像素/实际 pane 几何仍需活动 Windows 图形会话（如 RDP Active）。旧 Rust 源码/exit 证据限制、旧同形/500 淘汰及跨进程 marker RED 保留；批准的重启合同不要求新增历史落盘。
- **补救及条件**：无需再补 SDK/权限/签署或批准有限恢复才能完成本次三文件迁移；若需常规 CLI 同次合跑，在已有可用 Pi 通道复验。真实互操作需原 Spec 获准 host/设备与隔离测试环境；真实图形需活动会话；Debian 10、Windows 生产构建路线、macOS 双架构、T0.6/G3–G6/T2.1/T3.5/Phase 2/4/5 和 Ghostty 集成发布材料及用户确认仍依各原条目。仅释放 31 项本地回归夹具缺口，不关闭 T3.6/G9/Phase 3，不改 tasks 勾选。

#### Harness r53 复核：真实 host → 证明响应 → 消费端纵向补证待执行（2026-12-06）

- **当前结论与证据**：三文件 67 PASS/0 FAIL、analysis 零诊断及原 31 RED 对应迁移通过仅关闭夹具缺口；r52 的 17 项探针仍限 fake transport/widget/真实 FFI。主控已读取 r53/r52 完整结果、当前 host `terminal_buffer.rs` 与 missing-session 捕获测试：生产路径为 `baseline_snapshot → into_history_window → protect_terminal_history → terminal_buffer_payloads → send_terminal_data`，现有 missing-session 测试不证明实际 PTY 成功证明生成。当前无本目标运行中 Work；旧 UNKNOWN 为终态不确定证据，不重放或认定为成功。
- **关联及影响**：`implement-spec`、`bounded-safe-history-recovery`、`continue-nonblocking`；缺少当前源码身份下真实 host 响应到消费者的纵向实证，T3.6/G9/Phase 3 不能关闭。不得以手填 true proof、模型窗口或三文件测试冒充真实 host 生成证明。
- **下一独立 AFK 层**：复用已核定的本地 PTY/NoProfile、完整替换环境、自有 Job/PID 清理和 target 内离线 Flutter/FFI 材料，在全新合成根先核隔离与构建身份；优先捕获生产 host 实际发送的 envelope，避免无必要的图形或网络入口，再送现有 desktop/FFI/Dart 消费路径。定向核验短完整历史、未知/旧请求/失效事务安全拒绝和 live/resize 衔接；负例派生需标明扰动，不得手工制造成功 proof。仅实证缺陷才最小修复和复验，不重跑已通过入口矩阵。
- **边界与用户条件**：本层不需要用户补 SDK、权限、签署或再次批准有限恢复；不连接真实账户/私网，不启动默认联网产品入口，不改 500/2000/200k、生产历史持久化、默认后端或阶段门槛。不把本地新旧协议模拟称为实际旧设备互操作。真实设备互操作仍需获准设备/隔离环境，重启像素/实际双 pane 几何仍需活动图形会话；G3–G6/T0.6、T2.1/T3.5、Phase 2/4/5 与发布确认独立保留。
- **释放条件**：新根的真实 host 原子响应、消费者效果、源/二进制身份、实际退出与自有清理有可回读证据，仅解除所证实子范围；若本地链路实际受阻，按已观察原因记录具体剩余覆盖、补救及真正必要的用户条件，不升级历史 UNKNOWN，也不直接放行整体。

#### r53 后继：真实 host 证明消费本地分段补证（2026-12-06，局部通过，整体保留缺口）

- **关联需求及新证据**：`implement-spec`、`bounded-safe-history-recovery`、`continue-nonblocking`。见 [host→消费专项报告](phase3-host-proof-consumption.md)；新根 `target/t36-host-proof-20261206/verification.json` / `verify.log` 实际回读 exit0。真实 NoProfile shell/ConPTY 经生产host原子baseline/gate/serializer/send、CapturingTransport捕获4块同次完整V1（80×24、end54），正式live推进end75/seq1。实际viewport resize到100×28/generation2后origin=false，host显式失败而非强行恢复；独立layout epoch不在proof中。
- **实际消费与结果**：4个Rust定向用例（host1/controller2/独立desktop model1）、mobile真实FFI/Dart20项、Home widget3项全部实际通过；两新Dart入口analysis diagnostics=[]。原始成功proof未改；扰动负例/旧未知能力模拟及Home仅改绑负例request有单独记录。旧画面/cache/selection保护、无成功mark/ack、晚到事务/旧几何拒绝、marker/live各一次，Home失败后25秒测试时钟不增baseline/ack。不是实际旧二进制/设备互操作。前序67 PASS、r52的17探针和旧31 RED/UNKNOWN仍按原身份保留。
- **隔离及清理**：无生产或仓内测试修改，478原输入哈希不变；600源码/插件副本对账成立，测试模块只追加于target副本。host-observer SHA `d45f6580…`；FFI仍为`c7e1998e…`。完整替换环境、自有Job和固定合成shell；shell/wrapper退出记录0，正式manager收尾，Job关闭前total4/active0/terminated0、四个PID原身份均消失。保留Cargo重复参数失败、观察器RED、0-tests和未完成widget日志；不把tester自身exit0冒称全部通过。
- **仍缺及影响**：desktop controller的ack观察门与实际model为分段检查，尚非产品同次`drain_pending_output`/ack回调全联动；本轮mobile阅读位置为当前offset0，非零anchor未验。这些本地补验不需用户补SDK、签署或新权限。真实设备新新/新旧互操作、重启像素/实际双pane几何、跨平台/跨引擎/WSL及原发布路线材料仍独立保留；分别按原Spec提供获准设备/隔离环境、活动可观测图形会话和原台账材料或决策。
- **Harness r54 复核与下一补救（历史计划；下列后继实测仅关闭已证实子项）**：已核读完整结果、handoff、专项报告及当前`model.rs`：正式消费是`enqueue_output → drain_pending_output → recovery_ack.apply → apply_verified_hosted_baseline`，前轮分段观察不能证明这次提交接缝。当前无本目标活动Work；历史终态UNKNOWN既非活跃执行也非成功，不重放。下一AFK仅补实际model安装结果与controller确认/held-live释放的联动，以及桌面/移动非零阅读位置在成功或拒绝时的合同保护；复用未变的真实host envelope和离线材料，确需滚动数据才新建隔离合成短会话。GPUI测试上下文是可替换的验证方法，不新增像素或签署门槛；不以手填proof或预先`Ok(())`代替实际安装。仅确证生产违反当前合同才最小修复并定向复验，原专项和本G9按实测增量更新；不扩大resize穷举或重跑已过矩阵。此层释放条件为实际回调/阅读位置效果、源与产物身份及自有清理可回读，只关闭所覆盖子范围，其余独立环境和发布缺口保持。
- **前轮判定**：未确证违反有限恢复合同的生产缺陷，未做生产修复或放宽消费者。不关闭T3.6/G9/Phase3，不改500/2000/200k、不新增生产历史落盘、不改变默认Alacritty/实验Ghostty/系统PTY；G3–G6/T0.6/T2.1/T3.5/Phase2/4/5及发布用户确认不放行。
- **Harness r54 后继实际补验（2026-12-06，部分通过，selection RED）**：关联 `implement-spec`、`bounded-safe-history-recovery`、`continue-nonblocking`；增量见原[专项 §7](phase3-host-proof-consumption.md#7-r54-后继实际提交held-live-与非零阅读位置2026-12-06部分通过selection-red)。新根 `target/t36-commit-anchor-20261206/verification.json`/`verify.log` exit0（仅证据核验，不是功能全绿）；478个原输入和111个r54顶层证据哈希未变，600个副本对账成立，5文件仅原文后追加观察器。FFI仍为 `c7e1998e…`；新headless desktop `fc05d34e…`，生产及仓内测试未修改。固定NoProfile新滚动PTY走正式host产生37块V1成功证明（80×24，origin=true，length832/end850，live end871/seq1）；自有Job total4/active0/terminated0，shell/wrapper退出0、正式manager收尾、本次原身份全部消失。
- **已释放的实际子范围**：真实controller frame/ack经`enqueue_output → drain_pending_output → ack.apply → apply_verified_hosted_baseline`同次安装；headless GPUI **5个完成场景**（Windows quit提前退出libtest，不能称libtest汇总通过）。安装前ack=null/held1，成功后ack=Ok/held仍1，poll后live恰1/held0；失败/取消释放0、旧screen/history/selection保留。桌面成功offset12→23→24、可见锚点及非空ROW020 selection不变；真实model resize拒绝8→8、host失效/取消12→12。mobile真实controller/FFI **4 PASS**，成功offset12→24、anchor相同、mark1/ack2、marker各一，拒绝不动screen/cache/position且无成功mark/ack。widget拒绝 **1 PASS**，offset12/row4/ROW020/cache不变。analysis三个入口零诊断。原r54分段边界仅在这些已测方面被补足，不升级旧UNKNOWN。
- **历史缺口①：移动成功恢复selection合同失败（原 RED；当前状态见下条实施更新）**。需求：`bounded-safe-history-recovery`下已有非零阅读位置的selection应保持正确历史身份。实际同一真实host成功响应进入widget，阅读anchor正确且offset12→23，但lfb端点31未随新增11行迁移，selection视觉row4→15、文本 `T36-ROW-020`→`T36-ROW-031`；旧callback仍是ROW020。`mobile-home-test.log`实际 **1 PASS/1 FAIL**（tester exit0不等于绿），`widget-success.json`/`widget-refusal.json`保留前后值。影响：可能选中/复制另一历史行，原移动成功selection子项不能验收。原推荐补救：实施职责对 `apps/mobile/lib/widgets/components/self_drawn_terminal_view.dart::_refresh/_rowToLfb/_lfbToRow/_captureSelectionCells` 作最小绝对行身份/端点与selection缓存重定位修复，保持拒绝原状，复用本轮响应重跑这两项及直接影响检查。**释放条件**：成功后仍选ROW020/视觉row4且阅读锚点正确，拒绝仍无变化、无成功mark/ack；不需新SDK、ACL、签署或用户重批有限恢复。原Work验收角色未直接改生产代码，RED保留，不以报告存在关项。
- **本轮实施更新①（2026-12-06，移动成功 selection 子缺口已释放）**：见原[专项 §7.6](phase3-host-proof-consumption.md#76-后继实施移动成功恢复-selection-修复2026-12-06子项-pass)，新根 `target/t36-selection-fix-20261206/`。保留上条历史 RED 及原 `widget-success.json`；仓内同一未修改真实 host 成功 envelope 在原 widget/FFI 上实际 RED（offset12→23、row4→15、ROW020→ROW031）；最终 10 个实际 widget 场景 **10 PASS/0 FAIL**：同样总行52→63、offset12→23、前后阅读 ANSI 相同、两个端点仍 row4、复制 callback ROW020；普通滚动及 live 后 offset24/row4/ROW020，屏外缓存 -8→-20 仍复制 ROW020，拒绝/取消 offset12/row4/copy/cache 保留且无成功 mark/ack；同 ID 重建、会话切换、清屏后增长、未证明的旧 live viewport 和容量不明均清除选区，不猜测映射。实际 parser 本地 selection epoch + proven rebuild 序号通过 FFI render JSON 暴露，widget 同源增长时同步 lfb 端点和缓存键，并保持 copy 通知一致。未改 wire/proof/gate。原 FFI `c7e1998e…` 保留；有意重建当前 `1dbed772…`；直接受影响 widget 7/0（原无 proof fixture RED 先复现后迁移、原断言不弱化）、pane 5/0；Rust router 22、history integrity 7、FFI proof 2 项均通过；analysis 5 文件零诊断。完整 argv/exit/身份见专项。未重跑旧桌面/host/67 项迁移及平台矩阵。仅关闭①，不新增输出/输入历史落盘、留存变化或用户确认要求。
- **剩余实质缺口②：网络与真实端互操作**。需求：完整 dispatcher/能力协商/授权往返，以及真实新新/新旧 host/设备。r56 时的历史证明证据为内存 CapturingTransport、真实消费者及 headless widget，不证明网络互操作。2026-12-06 Harness r56 复核已读取已通过的 `phase3-loopback-smoke.md` 对应 Work 全文，并核对当前 `iroh_link.rs` 的 Minimal/禁 relay、地址发现、portmapper、探测及 127.0.0.1 门控，以及 `apps/agent/src/host.rs` 的正式 pairing/authorization/dispatcher；旧 loopback 成功不代表新增 proof 已走过该链。
  - **当前可独立推进（AFK）**：全新 target 合成根内复用显式 `smoke-loopback` 通道，仅补正式 serve 配对和授权、host.info 能力、terminal.buffer/subscribe 到真实恢复 controller 的短完整 V1 往返，含不支持能力的拒绝、成功安装后 held-live 去重及未授权不泄露历史。不得用恒 true 授权、手填成功 proof 或 CapturingTransport 替代待验网络链；先检查实际隔离与源码/二进制身份，隔离不成立即停。仅确证当前合同缺陷才最小修复并定向复验。不启动默认联网产品、不接真实账户/私网、不重放 UNKNOWN 或操作旧 PID；无需新增用户材料/权限/签署。结果只能释放实际验证的本机网络子范围。
  - **本轮 AFK 增量（2026-12-06，部分 PASS）**：[专项报告](phase3-history-proof-loopback.md) 与 [最终读回](../../../../target/t36-history-proof-loopback-20261206/verification.json)。三次独立 exact 1 passed / 0 failed / exit0；真实 serve pairing/凭据激活、实际 host.info V1、严格 127.0.0.1 transport 和正式授权/dispatcher 已补证。未配对新设备请求已有真实 PTY 历史，确收 requestId=unpaired/device_unauthorized、handler 未进入；随后配对同会话 V1 requestId 进入 handler，真实 proof 完整且实际接收并调用现行生产 Rust core 安装，mark1/ack1；安装后 live 实际更新一次，受控重复不更新。无版本/99 正式 host 安全失败，缺失/false/不匹配 proof 扰动 validator 拒绝，旧安装 screen 未改。所有三个探针 Job active0/terminated0，两个真实 NoProfile PTY shell/wrapper/terminal.closed 0，进程身份逐项消失；身份见原记录，不外推为真实设备。**仅释放所测本机配对、能力输出、授权和 dispatcher/V1 真实网络及 core 安装子范围**。现行 desktop controller 的同次网络驱动准备但未运行：offline locked smoke feature runtime 首轮缺 INCLUDE exit101、补齐既有环境后 native 依赖重编译180s超时。仍缺实际 controller 按当前能力发起关联请求、真实 model/headless 安装后 ack 才释放 held-live 及完整消费者失败/新窗格拒绝，不能以先前分段或本次手工测试客户端/core seam 替代。推荐后继 AFK 复用可核当前构建缓存与完整 MSVC 环境和已准备驱动，实际网络捕获/确认/拒绝闭环，释放条件为真实同次 assert 与自然退出；无需新 SDK/ACL/用户授权/签署。当前 FFI 1dbed772… 不变，前轮①/RED/UNKNOWN保留，无生产修改、无改 tasks。
  - **Harness r57 复核与下一层**：主控完整核读权威结果、结论与私有缺口，并直接检查本专项、当前 `vertical/controller_probe.rs`、构建参数和结果；驱动仍未运行，`runtime-build-result.json` 的 exit101 不证明当前 feature-on runtime 构建通过。本机剩余项继续按 AFK 推进：先观察相关构建残留与源码/缓存/产物身份，不操作旧未知 PID；完整导入现有 MSVC/SDK，以实际进展选择有界离线补构建，不重复同一180秒超时方法。只补真实 controller 同次关联请求、实际安装回调、ack 后 held-live 唯一释放及完整消费者拒绝，复用已过配对/授权/传输证据；不把准备的驱动、文件存在或旧 core seam 计为成功。影响、所需证据和释放条件仍为上条所列；本机层不需新权限、SDK、用户签署或重批合同，旧 RED/UNKNOWN 保留。
  - **Harness r57 后继本机 controller 同次复验（2026-12-06，本子范围 PASS；implement-spec / bounded-safe-history-recovery / continue-nonblocking）**：当前 controller 同次严格本机网络补证见 [历史证明专项 §5](phase3-history-proof-loopback.md#5-后继当前-desktop-controller-同次严格本机网络安装及安全拒绝2026-12-06本子范围-pass) 与 [verification.json](../../../../target/t36-controller-loopback-20261206/verification.json)。当前 runtime smoke-loopback offline locked exit0（100.13s，构建 Job 另有收尾）；最终同次真实短 PTY、V1 按实际 controller 关联请求经正式授权 dispatcher、wire live 先到未交付、生产 headless 实际安装于 recovery_ack.apply 内、controller poll 成功再唯一释放；两 marker 各一次，mark/ack 效果各1。5类受控响应差异×旧/新 headless=10场均明确拒绝，前后画面相同、无成功 ack/mark、各2次有界失败；非真实旧端、非 GPUI loading/显示验收。最终 libtest 1 PASS/0 FAIL/exit0，observer exit0；42个自有 socket 样本及实际双向127.0.0.1路径，shell/wrapper/terminal.closed 0、Job total6 active0 terminated0、6身份消失。首轮 functional 1 PASS 但 conhost active1、observer RED 及二轮 preflight RED 原样保留。无生产代码/依赖/FFI/留存变化、不重跑旧矩阵；只释放本机 controller/headless 子项，真实设备、像素几何、平台与阶段门槛独立保留，T3.6/G9/Phase3 不关闭。
  - **独立仍缺（环境/HITL 条件）**：真实新新/新旧二进制及设备互操作仍需获准 host/设备和隔离环境，本机成功不能替代。后继 Work 增量更新原专项和本 G9 的证据、影响、补救及释放条件；不关闭 T3.6/G9/Phase 3，也不阻断其他已获准分支。
- **剩余实质缺口③：重启像素/实际双pane几何**。需求：`restart-recovery-contract`剩余可见效果；结构/身份恢复前证据保持，本次无产品main/像素。影响：不能以headless逻辑断言替代显示验收。推荐独立最小补验；释放需活动可观测Windows图形会话，保持不新增终端历史落盘，旧marker0/预期1证据不覆盖。
- **剩余实质缺口④：平台/引擎及阶段门槛**。本次仅Windows Alacritty feature-off、系统PTY，未补跨平台/跨引擎/WSL。推荐按各原G3–G6/T0.6及后续任务材料与环境实施；释放仍需Debian10、Windows生产路线、macOS双架构等原构建材料/路线决定、设备及Spec发布确认。本地①已通过，不新增resize穷举门槛。**当前总判定：部分通过，生产移动 selection 子缺口已修复并定向通过；T3.6/G9/Phase3保持开放，不放行Ghostty集成、T2.1/T3.5、Phase2/4/5或发布。**

#### Harness r49 后继：真实主程序跨进程重启补证（功能子范围 PASS；可见像素/实际窗格几何受断开会话限制）

- **关联需求**：`implement-spec`、`restart-recovery-contract`、`backend-setting`、`continue-nonblocking`。
- **实测证据**：[真实重启专项报告](phase3-product-restart.md)、[独立回读](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/verification.json)、[驱动日志](../../../../target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/drive.log)。当前 worktree offline locked 构建 exit 0（`features=[]`，`fresh=true`，exe `24812417...`，session.rs `86dc4aa2...`，Cargo.lock `288fddfe...`）。全新根 `target/t36-product-restart-fcf3b458-1208-44e6-aa63-0604fd9e90c3/` 完成完整环境替换、固定 Git 元数据、43-byte/attrs33 malformed `.git` 哨兵及同链 libgit2 `discover/open` 均 malformed、实际 Rust parser 前后门控。第一次真实无参数 main PID71108/HWND304485492，正式“+”拆分出 A1 PID111036 / A2 PID82276；A1 拆分后 PID/creation 与 capture 前缀不变且仍接受 live ACK；WM_CLOSE 自然 exit0，Job 关闭前 total7 active0 terminated0、7/7 PID 消失。生产 `state-cache.redb` 副本只读回读到 2 个 top pane、2 个 terminal ID、`Split(Horizontal, ratios=[0.5,0.5], leaves=[0,1])`、top_grid 两列 0.5、bottom_ratio 0.24；两 ID 与首次 `pty_attach` 集合一致。两次启动之间只改 `terminalVtBackend` 为 `ghostty`，`after-first` 与 `before-second` 的 redb 字节哈希相同（`0329e192...`），未注入布局/身份。第二次真实 main PID101496/HWND33165982 从同一 profile 恢复相同项目、2 pane、2 terminal ID 与 split tree；两个 pane 分别创建新 shell PID12232/PID101972（新 creation/nonce），新 live ACK `T36-ACK-a2172c5f4858` / `T36-ACK-4af24002c2e0` 各恰一次；第二次 WM_CLOSE 自然 exit0，Job total7 active0、7/7 PID 消失；settings 仍 ghostty、parser 前后 0、哨兵不变。
- **证据等级与限制**：本次直接观察保存偏好 ghostty、feature-off 构建、两次新 PTY live、settings 未被改写；实际 Alacritty 由当前源码路径（`terminal_state.rs:1266` → `session.rs:226` → `headless_screen.rs:299-304`，feature-off 返回 `backend-unavailable`）及 §13 既有定向测试保证，**未直接观测产品内部 engine 值**，未新增生产 seam。可见 marker/双 pane 像素/实际窗格几何未验证：执行会话 `connect_state=4`（disconnected）、`input_desktop=null`，WGC 对新 HWND 均 `frames=0`/exit4，`PrintWindow` 仅静态 7 色帧；两轮均为 `initial_layout_timeout`，故不把 107/51 列作为验收，也不新增 128ms 门槛。capture 按 terminal ID 复用并跨进程追加，仅调试输出，不是恢复来源；不主张跨进程输出历史恢复。
- **影响/释放**：只释放 Windows 真实 main 的“正式拆分→生产保存→跨进程布局/两个 terminal ID/split tree 恢复→创建偏好保留→新 PTY live→自然关闭/清理”功能子范围。可见像素/实际几何仍开放；不证明完整 D5、真实 Ghostty、跨引擎、跨设备/WSL/移动端/其他平台/性能/发布。保留 [3 个驱动侧 RED](phase3-product-restart.md#11-保留的驱动-red)，未发现可归因产品缺陷。
- **推荐补救与用户条件**：功能子范围无需新增材料、授权、签署或 VM。若需补可见像素/实际窗格几何，需在活动的 Windows 图形会话（例如 RDP Active）以同一驱动重跑；这是环境条件，不是新签署/VM/产品合同门槛。正式 history proof/旧 peer、留存取舍、G3–G6/T0.6、T2.1/T3.5、Phase 2/4/5 与发布确认独立保留。
- **释放条件**：上述功能子范围及原始证据回读成立，只释放该子范围；T3.6/G9/Phase 3 仍开放，执行者更新本条状态，不另建缺口总账。

- **2026-12-06 后继通道复核（重启显示子项仍受阻；`implement-spec` / `restart-recovery-contract` / T3.6）**：按“先核当前图形通道、只有自有窗口取帧正例才启动产品”的约束，只读复核当前执行上下文：Session 1 / `WinSta0` / ThreadDesktop `Default` / **WTSDisconnected(4)** / `input_desktop=null` / DWM enabled，`qwinsta` Session 1 为 `Disc`；与 §8 上次 WGC 0 帧的断开会话完全一致，详见[重启报告 §13](phase3-product-restart.md#13-restart-display-recheck)。因此未启动产品、未创建合成 profile、未取帧、未连接/解锁 RDP、未切桌面或改显示/隐私/系统权限；未重跑 PTY/项目切换/hosted/移动矩阵，未重放历史 UNKNOWN。只读核对：HEAD `fe7606f8...`、工作树 96 个既有 dirty 条目保留；`target/debug/codux.exe` SHA-256 `24812417...` 与上次重启构建相同，Cargo.lock `288fddfe...` 未变，无 cargo/rustc/link 进程，`.cargo-lock` 未清理；上次 14 个自有 PID 全部不存在。新根证据：[observation.json](../../../../target/t36-restart-display-baacd58c-9354-4166-9ddc-a8025636a896/observation.json)、[verification.json](../../../../target/t36-restart-display-baacd58c-9354-4166-9ddc-a8025636a896/verification.json)。**影响/释放**：本子范围受阻，不释放重启可见效果/实际双 pane 几何；功能子范围 PASS 与所有旧 RED（marker 0/预期 1、WGC 0 帧、PrintWindow 静态帧、`initial_layout_timeout`、CodexSandboxDesktop 观测 RED）保持。**用户条件**：需要活动的 Windows 图形会话（例如 RDP Active，`input_desktop=Default`）；非新增签署/VM/产品合同门槛。T3.6/G9/Phase 3 仍开放，其他平台/设备/WSL/跨引擎/发布门槛不变。

- **2026-12-06 活动会话重启显示补验（重启显示子项 PASS，仅释放该子范围；`implement-spec` / `restart-recovery-contract` / T3.6）**：在同一授权执行环境实测 Session 1 / `WinSta0` / `Default` / InputDesktop `Default` / **WTSActive(0)** / DWM enabled；先以自有 HWND 完成 WGC 正例（GDI、DComp、DComp+NoRedir 红/蓝均 100%，`probe.exe` exit 0），再以全新合成根重跑既有隔离驱动。因 `session.rs` 自上次构建身份后变化，定向重建一次（`cargo build --locked --offline -p codux --bin codux --message-format=json` exit 0，`features=[]`，exe `7865e141...`）。第一次真实 main PID102860/HWND251794414 正式拆分、双 pane marker 14360 像素（左 7202/右 7158）、自然 exit 0；第二次真实 main PID120856/HWND246156322 在任何输入前即呈现两个恢复 pane（marker 0、窗格边框与有内容时相同），启动新 PTY 后双 pane marker 14090/14078/14090 像素。实测几何：左 pane 52×32、cell 7.7115×21、grid 430,107→831,779 落在内容区 419..845×62..781；右 pane 51×32、cell 7.7059×21、grid 864,107→1257,779 落在 853..1270×62..781；左右内容区 427/418（比例 0.5053/0.4947）与持久化 `Horizontal ratios=[0.5,0.5]` 一致；pane 内控制台尺寸 52×32、51×32 与 `initial_layout_ready` 完全一致，本次无 `initial_layout_timeout`；换行余量 8 px/格独立印证格宽；`live` 帧差异 8115 px 全部落在右 pane。两次自然 exit 0、Job active 0、14/14 自有 PID 消失，settings 仍 ghostty，哨兵不变。详见[重启报告 §14](phase3-product-restart.md#14-active-session-restart-display)、[verification.json](../../../../target/t36-restart-display-active-session-20261206/verification.json)。**影响/释放**：只释放“重启后双 pane 可见效果与实际几何”子范围；T3.6/G9/Phase 3、设备/WSL/macOS/Debian 10、T0.6/T2.1/T3.5、Ghostty 集成及 Phase 2/4/5 发布门槛独立保留；Ghostty 实际 engine 仍未直接观测。**用户条件**：无需；本次环境已满足，不构成新增签署/VM 门槛。

- **2026-12-06 当前 T3.6 真实入口普通本地 PTY（有限子范围 PASS，关联 `implement-spec` / `continue-nonblocking` / `backend-default` / `backend-setting`）**：[专项报告](phase3-product-pty-lifecycle.md)、[生命周期 §14.8](phase3-lifecycle-regression.md#148-真实入口选中项目及普通本地-pty)。§14.5 实际预检 RED（null ceiling native 0/exit101 关联合成父 Git，产品未启动）、§14.6 同版本 malformed 哨兵六原生探针 GREEN/初始化元数据方法阻塞（产品未启动）、§14.7 固定安装元数据只读核定及释放条件原样保留；不再要求 VM 或签署，非生产 Git 策略变化。新根实际固定四项、本地候选/哨兵 43 bytes/attrs33/hash、完整环境、实际 Rust 前后门控均通过。首次真实 main PID32180、projects1、ordinary click 后 33 bytes raw，驱动漏列 bundled OpenConsole 报 RED exit1；产品 WM_CLOSE 自然0、Job total4 active0、已知 PID 消失；[RED 日志](../../../../target/t36-product-pty-1a249465ab8/drive.jsonl) 保留，核定镜像与仓库资源 hash 并修复驱动后全新根再验。最终 feature-off 产品 PID123292/HWND89726330，selected=`04c8ebba-347a-4342-9988-4314b1c65269`、runtime-ready projects1，PTY `attach_pending ok=1 total=1 error=none`、70 bytes raw 含唯一 marker `T36-PTY-1c5f879ed88b4c24 PID=112268` 一次；产品→wrapper102960→PowerShell112268，另 bundled OpenConsole89148，镜像、creation time、parent/cwd 实测；WM_CLOSE 同秒自然 exit0、Job 关闭前 total4 active0 terminated0、无强杀，四身份及两个 parser PID 均消失；parser 前后0、state/settings 语义相同、哨兵不变，最终驱动及独立回读0（[JSONL](../../../../target/t36-product-pty-1a2494a95b6/drive.jsonl)、[回读](../../../../target/t36-product-pty-1a2494a95b6/verification.json)）。**影响/覆盖**：关闭本次限定 Windows 真实入口选中项目/普通 attach/raw marker/身份链/正常关闭/清理与前后门控子范围；PrintWindow 黑底、实际 initial_layout_timeout，像素及初始布局时限仍未验证，capture 不等于渲染，不是 OS 网络/文件 trace（死代理/Job 非隔离证明）。不新增生产历史落盘、不改 wire、identity、500/2000/200k 策略、不重开 Phase1 Windows-only 或已确认无落盘重启合同，旧 marker0/预期1 RED 保留。**推荐补救（Harness r45 后继）**：先定向核查 `pending.wait_for_initial_layout`→视图布局/GPUI 呈现与 HWND 取图失败原因，再用现有本地组件、仅针对本次自有 PID/HWND 的局部观测补证；先验证观测可用性，确有需要才在全新合成根做一次有界真实入口 marker 显示验收，不重复已通过的完整 PTY 矩阵。不把 PrintWindow 黑底直接判为产品缺陷，也不新增 128ms 验收硬门槛；仅修自有观察夹具，若证实产品缺陷则列出最小修复证据。释放条件是实际显示/布局有充分观察，或明确不可替代的具体环境缺失及影响。独立推进 core→runtime 内部原子快照完整性元数据透传和定向测试，不改正式 wire、消费者接受/拒绝、旧 peer 策略或 500/2000/200k 留存政策；此准备层不能替代正式 history proof 的端到端验收。正式 history proof/旧 peer、超留存与绝对行身份/reflow/alt raw、跨设备/WSL/移动端/平台/跨引擎、G3–G6/T0.6、T2.1/T3.5、Phase2/4/5 独立依原 Spec 继续。**用户条件**：本层无需材料、授权、签署或 VM；真实合同取舍、实际设备/平台环境和发布确认按原条件，非阻断工作继续。T3.6/G9/Phase 3 仍开放。

- **2026-12-06 后继实测：完整 Windows 空 profile 入口（有限子范围 PASS，`implement-spec` / T3.6）**：[生命周期报告 §14](phase3-lifecycle-regression.md#14-2026-12-06-完整-windows-主入口隔离有界实测) 已实际执行 offline locked debug 构建 exit 0、当前 feature-off 产品 hash 核验，新增外部驱动与实际 Rust 设置语义检查（无生产 seam）。发现顶层 `memory` 不生效，保留 parser RED 101；正确 `ai.memory` 两自动开关与 update/remote/WSL/pet 门控全部 false，Alacritty、空 provider/device、sleep off，启动前/退出后 parser 0。全新 target 隔离根、空 HOME/CWD、完整环境替换及 Job kill-on-close，先 suspend/assign 再 resume 真实无参数 `codux.exe`。最终 PID 94400 / HWND 165746266 `Codux Dev` 可见，实际 `startup`/零项目 `app_runtime_ready`/后台初始化 start/finish，保持 65.168s，两次 `scheduled_refresh=true`；PID 匹配 WM_CLOSE 后自然 exit 0，Job total=1 active=0，父驱动 exit 0，71 次 PID socket samples 0 rows；保留之前身份文件解析/负例 Job 计数错误及首轮产品窗口枚举驱动错误、强制清理证据，不把失败当正常退出。**影响/覆盖**：只释放 Windows 空入口的启动、初始化、所见定时活动、保持、关闭及本 Job 清理子范围；60s power sync、所有具体 tick、绝无外联/全机写入未验证，代理/采样非网络隔离。已有 profile、真实项目/PTY、完整生命周期及跨设备/WSL/其他平台/Ghostty 仍未覆盖。**推荐下一步与具体释放条件**：按下列 core/正式原子历史 proof 及旧 peer 兼容、500/2000/200k 留存取舍与绝对行身份/reflow/alt raw 合同和实际适用环境继续定向接线及严格验证；完整产品场景、跨设备/WSL/平台需原 Spec 相应环境和授权下的实测，不能从空入口外推；未观测 power/全部 tick 只列证据边界，不新增人为门槛。**用户条件**：本次有限 AFK 层无新增用户材料、授权或签署需求；后续真实产品合同取舍与平台/发布条件按原 Spec，不复索已确认重启合同。保留旧磁盘 marker 0/1 RED、不新增生产历史落盘，不改 wire、identity、留存策略或 feature；T3.6 未勾选，G9/Phase 3 仍开放，T3.5←T2.1、G3–G6/T0.6、Phase 2/4/5 与用户发布确认不变。

- **2026-12-06 Harness 后继：完整 Windows 产品入口（前序隔离核查，当时有限实测待执行，`implement-spec` / T3.6）**：已完整核读只读结果 `work_result:partner_run:action_708c6fd9-1a77-4847-b0f8-8f10d64cefaf:COMPLETED`（验收 PASSED），并复核当前 `apps/desktop/src/main.rs` 与既有原生夹具；后者绕过完整 runtime event loop，不能替代真实入口。源码核查确认 main 与 `CoduxApp::new` 均加载状态，更新缺省开启，须显式关闭；空 profile 配合 remote/WSL/pet/memory 门控及 `env_clear` 后 APPDATA/HOME/USERPROFILE/LOCALAPPDATA/TEMP/TMP 重定向，支持现有权限内的一次有限离线实测。HOME 未隔离会触及真实 CLI hook 配置，必须隔离。**剩余缺口与影响**：尚无真实 main 主窗口启动、后台初始化/有界保持、WM_CLOSE 正常退出及自有进程清理实证，因此 T3.6/G9/Phase 3 仍开放；源码推断、死代理或日志无记录不证明运行时绝无外联，存活时长也不单独证明具体定时任务执行。**推荐补救**：单 writer 离线 locked 构建 debug，在工作区 target 下全新空 profile 语义读回全部关闭门控，使用自有进程树约束后无参数启动真实入口，观测 PID 匹配窗口与 startup/runtime-ready/background initialization 日志、有界保持后 WM_CLOSE，记录退出码及清理；强杀只算失败清理，不算正常退出。仅按实际结果增量更新本台账与生命周期报告，不改生产入口或新增生产历史落盘，不重放历史 UNKNOWN。**用户条件与释放条件**：当前有限 AFK 层无需新增授权或签署；只有实际缺环境/权限或真实产品合同取舍才列具体条件。有限启动退出实证只释放该子范围；正式历史 proof/旧 peer/500 行策略、G3–G6/T0.6、T3.5、跨设备/WSL/其他平台与发布门槛独立保留。

- **2026-12-06 core 历史完整性准备层（`implement-spec` / T3.6 D5/D8）**：[超留存报告 §14](phase3-retention-boundary.md#14-2026-12-06-core-内部历史起点与导出完整性跟踪) 已实现纯内存、保守且单调的 primary/hidden-primary 起点状态和独立行数/字符预算截断标志，在同一 worker baseline 命令中与 keyframe 采样；旧接口投影原文本，alt 仍为 None/raw。新模型同时构造 24 行同形 compact/keyframe 的完整与真实淘汰窗口，内部状态分别为 true/false；500 行 idle shrink 真实淘汰后恢复 2000 不恢复证明。新增 7 项定向通过、core 全库 152 passed / 0 failed / 0 ignored、默认 feature-off check 0；保留初次缺接口 RED 101 与扩展测试 RED 101（空预算提前返回溢出、wrap 反例行数不足）及最终 GREEN。**影响**：core 现可区分所测反例，但 wire 与既有消费者接受/拒绝仍不变，低于 2k 起点歧义仍为产品缺口；保守判定可能误拒绝。**补救与释放条件**：§14.4 逐项登记正式原子 proof/capability 与旧 peer 安全/兼容策略、500 行 idle 内存与恢复可用性取舍、真恢复的绝对行身份/reflow 映射及缺失数据/alt raw 边界、后续真实验收环境。Harness r45 后继先在现有授权内完成独立的 runtime 内部准备层：`TerminalPtySession::baseline_snapshot` 消费同一 worker 的 `snapshot_with_integrity`，把起点状态、行/字符截断及同次 geometry 与既有 raw 水位一起保留，维持旧数据投影；用定向反例验证原子性、失效状态与默认 feature-off 兼容。不得向正式协议、消费者或留存策略接线，不把内部通过称为产品缺口关闭。正式行为合同改变及必要环境再按原门槛处理，不为内部实现细节新增签署门槛。重启子项已通过且不授权生产历史持久化；旧 RED、既有原生证据、T3.5←T2.1、G3–G6/T0.6、Phase 2/4/5 及发布确认均保留。**T3.6/G9/Phase 3 仍开放。**

- **2026-12-06 Harness r45 后继：runtime 内部原子快照完整性准备层（定向 PASS，非正式恢复验收；`implement-spec` / T3.6 D5/D8）**：[超留存报告 §15](phase3-retention-boundary.md#15-2026-12-06-runtime-内部原子快照完整性透传14-后继) 已落实独立 AFK 项，私有 queue/finish 在原 output_commit 内采 raw 水位并排队同一 worker 请求、锁外消费 snapshot_with_integrity，crate 内部 metadata 保留 primary 起点与 Some 独立 line/char 截断或 None（alt raw/worker 失败）；同次 screen geometry 原样保留（viewport rows 可含 overscan，非物理 PTY size）。false=未证明，不一定实际丢失；alt hidden-primary true 不证明 raw；无绝对行身份/整体恢复证明。旧五字段逐值不变，normal/alt、offset 恢复与 overlap、查询不应答定向验证。缺 API RED 101、首轮 oracle 把 viewport 8 行误预期物理 4 行 RED 101（5/6）保留，修正测试后最终 runtime 7/7、core 定向 7/7、capture 24/24、默认 feature-off check 0；复用 core 152 已通过记录，无 PTY/产品启动或矩阵，无新增 ignore/skip。**影响/补救**：低于 2k 同形窗口现仅内部可区分，正式 wire/旧 host-client/消费者仍不变；需确认 additive proof/capability 与 session/布局代次/geometry/raw 水位绑定、false/未知/不匹配对已有历史及新 pane 的行为；旧 host+新 client 及新 host+旧 client 兼容优先还是安全拒绝/升级（推荐保留旧画面不静默覆盖），随后四组合/模型与真实隔离链路验收。500 idle shrink 实测淘汰后扩2000不恢复，严格 proof 会影响普通长会话恢复；需选择提高 idle 下限换可用性、维持 shrink + raw-origin 重建或显式有限恢复范围，并测内存/正常恢复/超限拒绝；本轮 500/2000/200k 不变。真超留存仍缺可校验行身份、reflow 映射、获权缺失数据、alt raw 完整性合同；推荐窗口外安全拒绝，若要求成功恢复需另行确认产品/资源/数据边界。上述是实际待决合同，不是内部签署前置；不重开无落盘重启合同、不新增生产输出/输入历史持久化。**r45 原普通 PTY 通过及显示/初始布局独立补证记录保留**，不修改其专项报告；G3–G6/T0.6、T2.1/T3.5、适用平台、Phase 2/4/5 与发布确认门槛不变。**T3.6/G9/Phase 3 仍开放。**

- **2026-12-06 r45 后继显示/初始布局独立补证（观测通道 RED，产品像素/初始实际布局未验证；`implement-spec` / `continue-nonblocking` / T3.6）**：[专项 §6](phase3-product-pty-lifecycle.md#6-2026-12-06-显示初始布局补证独立-afk)、[生命周期 §14.8.1](phase3-lifecycle-regression.md#1481-真实入口显示初始布局专项后继补证)。旧原始两 PNG file hash 相同/RGB 差分为空，四本次产品/子身份和两 parser PID 当前全部不存在，旧 raw/attach/自然关闭 PASS 保留，不操作旧 PID/HWND。原 feature-off exe hash 不变但独立 runtime §15 源码增量发生于旧构建之后；如再次实跑须 offline locked 重建并核建构身份。本次仅自有窗口观测预检；旧配置 wait 120ms、实测128ms，后台每 terminal thread wait，prepaint record/resize 通知、last_resize/claim/debounce 有收敛路径，不能从 timeout 或 raw 推断 GPUI 像素/最终 layout RED。PrintWindow GDI 对 DirectComposition 无有效帧证明。**实际限制**：WGC 支持及硬件 D3D11/own CreateForWindow 均成功，但独立 GPU 窗口 Present OCCLUDED (0x087a0001)、WGC size0×0/framepool 0x80070057 exit5；普通非最小化窗口对照 client384×221 仍 0×0 exit7。两色实际帧 oracle 未通过，[原始回读](../../../../target/t36-display-observe-20261206/verification.json) exit0 验证限制/九 PID 消失，不是显示 PASS。**影响/补救及实际用户条件**：本机 CodexSandboxDesktop 的所测局部 GPU 捕获不成立，不启动产品、不重跑 PTY 矩阵；只需能够获取新自有 HWND 非零、随已知 GPU 像素变化帧的授权 Windows 图形 runner/会话（非 VM 或签署要求，不抓全桌面、不改系统设置/权限）。先通道正例，随后新根完整 §14.7/14.8 门控与最小真实 main 实测 marker/实际布局收敛及自然关闭；无具体产品缺陷证据，不增 128ms 门槛、不加 seam、不改生产代码。独立 runtime §15 完整性准备层及正式 proof/旧 peer、500/2000/200k、超留存等后继合同均保持；旧 RED/无落盘重启/Phase1 Windows-only、G3–G6/T0.6/T2.1/T3.5/跨设备/WSL/平台/跨引擎/发布门槛不变。**T3.6/G9/Phase3 仍开放。**

- **2026-12-06 后继：Pi/RDP 显示通道正例与最小真实入口显示/布局补验（本子范围 PASS；`implement-spec` / `continue-nonblocking` / T3.6）**：[专项 §7](phase3-product-pty-lifecycle.md#7-2026-12-06-pirdp-显示通道正例与最小真实入口显示布局补验)、[生命周期 §14.8.1](phase3-lifecycle-regression.md#1481-真实入口显示初始布局专项后继补证)。本 Work 的实际上下文为 Session 1 / `WinSta0\Default` / RDP Active / DWM enabled（前序 §6 为 `CodexSandboxDesktop-...`）；GDI、DComp、DComp+`WS_EX_NOREDIRECTIONBITMAP` 三类自有 HWND 的 WGC 红/蓝帧均 100%，Present 均 0；[probe 回读](../../../../target/t36-pi-gpu-probe-20261206/probe-verification.json) exit0。随后 offline locked 重建当前 worktree feature-off exe（`B20838C3...`，features []，parser `C1E232AF...`），新根完整 §14.7/14.8 门控通过；一次真实无参数 main PID100828/HWND39720796，1280×820@96，`initial_layout_ready cols=107 rows=32 wait_ms=34`（本轮无 timeout），普通 attach ok、raw 139 bytes 唯一 marker；WGC marker/settled 洋红 bbox 均 430,107,1068,127、文字 ink 430,112,691,127、settled1/2 raw 字节相同，pane 边框与 107×32 grid 几何一致；WM_CLOSE 自然0、Job total4 active0、无强杀、PID/parser/哨兵前后通过；[verify](../../../../target/t36-pi-display-20261206/verification.json) exit0。**影响/释放**：所测 Pi/RDP 通道及本次 marker 可见像素/初始布局/viewport 收敛子范围已释放，未发现产品缺陷；不关闭 T3.6/G9/Phase3，不重开旧 CodexSandboxDesktop RED、Phase1 Windows-only 或 §13 重启合同；其他平台/完整产品/Ghostty/正式 history proof/旧 peer/500/2000/200k/发布门槛保持。**用户条件**：本子范围无新增材料/签署/VM；其他缺口按原条件。未改生产代码、wire/identity/留存/FFI/system PTY，未提交/推送/发布。

- **当前重启分支（2026-12-06）**：旧磁盘 RED（0 vs 1）保留，现合同不要求跨进程输出历史；布局/身份恢复及独立内存 replay 已定向通过，见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)。以下历次磁盘二选一/待决描述仅为当时状态，已由本次合同选择取代；其余门槛不变。

- **2026-12-06 当前定向修复（implement-spec / T3.6 D5/D8）**：[§13 LIVE 与 Unicode](phase3-retention-boundary.md#13-2026-12-06-live-与-unicode-定向诊断修复) 已取代 §12.4 两项待定位动作。**LIVE**：实际 attach 受控反例证明 compact replay 丢实际游标，后续清行覆盖 LIVE；接入复用已有 request/ack/held/live 水位事务；另补 hidden cursor keyframe 位置丢失反例，两条 101→0。真实历史首轮精确触发序列缺失，保留原 27/28/父101；两次修复后新 Windows 原生正例均 28/28、父/子0，底部 cells/wrap/cursor 与宿主相等，四 marker 恰一，关联 baseline end8446→live8712，原 seed 未重复。**Unicode**：新诊断原始 ingress 已有 645 个 literal EF BF BD（非解码器生成），cmd/type→ConPTY 层确认；换成按 Unicode 行写的隔离夹具，严判完整目标字符序列、retained 后缀与 read 解码。两次真实原生 exact GREEN（各界/語27390、FFFD0）；独立非法字节+跨 read 合法 suffix decoder 缺陷亦 101→0。最终 feature-off binding9/model9/controller6/capture24/core42、check0；Unicode 实际超字符边界两代 Err、旧状态原子不变。**影响/释放条件**：两个可复现问题的定向修复和本机样本验收完成；历史精确触发无法倒推、未来新 LIVE 复现用同一水位/游标 trace 排查，任意 shell/其他 Unicode 字符不外推。无需新用户材料或签署。其余历史起点证明/绝对行身份/reflow/缺失数据/alt raw 合同仍需按其实际条件处理（独立磁盘重启合同已确认，见下）；其他平台/设备/WSL/完整产品/跨引擎、G3–G6/T0.6、T2.1/T3.5、Phase2/4/5 与发布门槛不变。**T3.6/G9/Phase3 仍开放**。

- **2026-12-06 前轮原生证据（T3.6/D5/D8，implement-spec，局部后继见上）**：[专项报告 §12](phase3-retention-boundary.md#12-2026-12-06-当前修复原生专项复验六个全新隔离夹具)。本层已完成当前 feature-on 两次离线 locked 成功构建及六个全新隔离原生夹具，最新三组父/子 0/0、各 28/28 完整窗口；line 重复行 2k 饱和、unicode 200k + 实际 widen/restore（2→3→4）、alt raw 不足均两代独立 ack Err、原旧 screen/底部/完整 primary（alt 隐藏 anchor=74）逐值不变，输入只增加主动字节，held/live 未越界，loopback/自有清理通过。原 line RED 的具体 2k 情形已转原生安全拒绝；低于上限历史原点的合同缺口未释放，不称恢复成功。**新实质问题 1**：首轮 Unicode 的完整窗口 normal reattach 后 LIVE=0，父101（专项仍安全拒绝），加强轮绿不能解释间歇性丢失。影响 implement-spec/T3.6/D5 完整窗口连续性；推荐采集宿主/新 pane 底部 grid 与实时帧顺序、复现失败后最小修复；现有本机测试授权，无新用户决定，释放条件为保留 strict oracle 解释并消除丢失、稳定复验。**新实质问题 2**：同两轮 Unicode 生成文件无 U+FFFD、宿主 wide/capped/raw 已有 645/156/291 个替换字符，reflow 前/宽/恢复 12/18/12（宽字符 width=2/列边界合法、前/恢复 cells/wrap 相等）。影响 implement-spec 的字符保真，不能用拒绝不变冒充生成→宿主无损；推荐对实际 PTY→解码→VT→export 定向取证，明确替换来源并作失败测试，释放条件为无意外替换或证明其来源及真实语义；不需新授权，若需扩大合同另行确认。**剩余用户决策**：低于2k历史原点证明/明确拒绝范围、真实超留存恢复的绝对行身份/reflow映射/缺失数据/alt raw；独立磁盘 output_tail marker0 vs1 及受限持久化/验收二选一不代选。G3–G6/T0.6、T2.1/T3.5、产品/跨设备/WSL/移动端/其他平台/跨引擎、后续阶段和发布门槛保留，Phase1 Windows-only 不外推。T3.6/G9/Phase3 均未关闭。现有开发测试授权已涵盖隔离程序化入口，外部环境/完整联网入口仍依原条件。


- **2026-12-06 前一 Work 有界模型安全修复（原生后继见上，T3.6/D5/D8，`implement-spec`）**：[专项报告 §11](phase3-retention-boundary.md#11-2026-12-06-有界模型安全修复当前-work)。原模型 RED 实际复现 101（102→2000 行、anchor 80→1978），修复后原 ignored 精确过滤 0（Err、102→102、80→80）；转常规纯模型测试，最终 feature-off hosted 9/9、重连错误可见性 1/1、内存 controller 6/6、host cap 1/1、feature-off check 与 diff check 均 0。旧 screen、全量 primary history/wrap/anchor、隐藏 primary、无查询应答和独立完整窗口再应用均验证。仅既有 2k export 与 pane 自身容量饱和时拒绝已有历史，合法未饱和完整窗口重复行/Unicode/wrap 和 alt→normal 仍通过；不等于超留存恢复成功。**剩余影响与证据**：低于 2k 的实际宿主容量/早期淘汰、200k 字符预算整行截断、reflow/clear 均可造成继续不可区分的行身份；测试构造 24 行完全同 compact 与 keyframe、同 raw 字符水位的全保留/已淘汰 host，不能在现行合同下证明全部合法正例和安全拒绝。hasPrevious/truncated 的公开分页/保留偏移语义不变。**推荐补救/需要用户**：确认与 session/布局代次绑定的原子历史起点完整证明（缺失/未知则对已有历史拒绝）；真恢复另需绝对行身份、reflow 映射与缺失历史数据来源，alt raw 不足需明确拒绝或恢复边界，200k 常量变化另行确认。**释放条件**：最新原生三组真实验证及所确认的合同/安全范围验收，不能用纯模型或旧 28/28 替代。既存产物对账已完成，不再待做；未执行 build5 后原生 reflow/ack/attempts 检查、没有新原生通过证据。独立磁盘 marker 0 vs 1、其他平台/设备/WSL/移动端/跨引擎/性能及发布门槛不变。T3.6/G9/Phase3 均开放。

- **2026-12-06 前一 Work 超留存既存产物核验（T3.6/D5/D8，历史）**：**受影响需求**：`implement-spec`（T3.6/D5/D8 生命周期恢复）。[超留存专项报告](phase3-retention-boundary.md)。三组既存运行已完成只读对账：line 组 `accepted-truncated`、`safe=false`、旧 `T36-RET-BASE` 消失/旧历史行身份被同形新行替代、严格父 101（`retention history continuity`）；unicode/alt 组 `rejected-unchanged`、父 0，但 unicode 缺当前 reflow 字段/文件，alt 为 raw 不完整安全拒绝。三组 28/28 仅原 C/D 断言，不含 retention。三次运行早于当前 reflow/ack/attempts 源码与驱动，当前二进制已被覆盖、build5 无成功记录；最新代码无运行证据。模型级 `hosted_repeated_retention_boundary_requires_row_identity` 在当时源码上 FAILED 101；本轮已转绿，见上。**需要用户**：本层核验、安全拒绝与测试重跑无需新决策；绝对行身份/reflow/alt raw/200k 合同变化需确认具体范围。**释放条件**：line 转为 `rejected-unchanged` 或可验证恢复；unicode/alt 用当前二进制/驱动重跑并产生 reflow/ack/attempts。T3.6/G9/Phase 3 不勾选。
- **2026-12-06 最新增量（T3.6/D5/D8，限定完整保留窗口）**：[隐藏 primary + 同 session retry 严格报告](phase3-hosted-loopback-reconnect.md#隐藏-primary-恢复与同会话有界重试2026-12-06)。旧 alt→normal 原拒绝与「model 拒绝而 controller 释放 held」边界已修复。实际 VTE dispatch 留存隐藏 primary Grid，顺序只读历史/wrap/offset；同 screen 锁内验证，内部 acceptance gate 确认后才释放整批 held，失败一次新代 requestId、最长各 10 秒，失败后保持旧画面与可见错误、无旧代越界重放。最终 C/D 28/28、child/父 0（原 20 + 新 8），总行数 87→93、anchor cells/wrap 连续、失败画面不变、四 marker 各一、新 pane、nonce/identity/viewport/engine/偏好/隔离、输入增加仅主动命令；32/31 samples、60/59 rows 全 loopback，remaining={}。controller 9、core 144、desktop 16+8、默认 feature-off 0。未改 wire、生产持久化、Cargo.lock，不需用户新决策；T3.6/G9/Phase 3 仍开放。
- **前一 Work 超留存问题（T3.6、D5/D8、生命周期/恢复；本轮原生结果见上）**：超出宿主 200k chars/2k lines compact tail 或 alt raw 留存不足，缺完整可验证衔接；缺前缀、不完整 alt raw 继续显式拒绝（一次安全重试后暂停）。证据：[超留存专项报告](phase3-retention-boundary.md)、[core 定向及源码反例](phase3-hosted-loopback-reconnect.md#四剩余边界及最小后继)。line 组已实测复现：宿主 2k 行窗口不包含旧 `BASE`（raw ring 仍含），候选 `hasPrevious=false/truncated=false`，旧行与候选行均为 `RPT`，位置比较通过，模型 `accepted-truncated`，旧历史行身份/锚点丢失（父 101）。unicode/alt 组为安全拒绝，但 unicode 缺当前 reflow 证据；不能概括为“超限一律安全拒绝”。影响：重复行 + 行窗口截断时可能错误接受并丢失旧本地历史/阅读锚点。推荐：本轮已封住 2k 饱和模型错误接受且保留完整窗口正例；低于上限的淘汰不能借用现有 tail 字段，需要确认上方的历史起点证明、绝对行身份/reflow/alt raw 合同。**需要用户**：安全拒绝、元数据真实性和测试重跑无需新决策；绝对行身份、reflow 产品合同、alt raw 恢复边界及 200k 协议常量变更需要确认具体范围。**释放条件**：line 组在当前代码上转为 `rejected-unchanged` 或可验证恢复；unicode/alt 用当前二进制/驱动重跑并产生 reflow/ack/attempts；在明确合同/保留界限内以实际超限、重复行、Unicode、reflow 反例严格证明无重不漏，或按确认的拒绝/恢复策略验收，不能以 28/28 覆盖超留存。
- **独立未决**：下文磁盘 `output_tail` RED 与用户二选一保持；完整产品/跨设备/WSL/移动端/其他平台/跨引擎及 Phase 4 性能矩阵仍需原条件与证据。Phase 1 Windows-only 不外推。G3–G6/T0.6、T2.1/T3.5、Phase 2/4/5 与发布确认不变。

- **2026-12-06 上一轮历史验收**：[既有宿主基线恢复事务与严格证据](phase3-hosted-loopback-reconnect.md#既有宿主基线恢复事务2026-12-06)：原 GAP=0/BOUNDARY=0 的两项 RED 已转绿。严格同次构建两独立 Windows 原生运行 20/20 true、child/父 0；旧 normal/alt pane、四 marker 恰一次、旧 screen/session/PTY/引擎/viewport、已有历史 58→64 行与 anchor cells 连续、新 pane reattach、查询 35→35/36→36、第二会话隔离及偏好均通过。最终 E/F 两轮 24/23 samples、45/43 socket rows，绑定和 QUIC 对端仅 loopback，进程树清理 remaining={}。历史 101 不删除。
- **上一轮历史缺口（T3.6/D5/D8；本轮完整窗口的 alt→normal 与安全重试已覆盖，超留存仍未解决）**：宿主 compact tail 上限 200k 字符/2k 行；若候选缺旧历史前缀（内容不同）则拒绝覆盖，alt raw 不完整或旧 alt→normal 隐藏 primary 无法验证也拒绝，保留原 screen，错误可见。历史 line 组实测为错误接受；本轮模型级饱和保护已通过，低于已知上限时仍不可概括为“超限一律安全拒绝”。影响：未覆盖超留存及该转换，失败后暂停 live、需新连接；无绝对行身份可校验跨截断重复行。推荐：内部 primary/保留行身份验证及安全重试；宿主留存不足时另明确如何保留本地历史并校验衔接，必要时才确认合同变化；无需为普通基线恢复再审批 raw cursor。独立磁盘 RED、完整产品/WSL/移动端/其他平台及跨引擎条件同下，仍不开整阶段。


- **上一轮历史实施（2026-12-06）**：[hosted 回放专项报告](phase3-hosted-loopback-reconnect.md) 记录历史/live 分流修复，新增内部 replay frame、同队列分块保留类型、model 历史绕过实时查询/通知且走 process_replay，独立 screenData 保护不变。定向 controller 3+1、desktop model/binding/render/viewport 12+7+10+13 项均通过，feature-off check 0；最终原生严格 manifest 13 true/2 false，父驱动 101（child 0），103 次 socket 采样/201 rows 仅 loopback，实际 PTY alt-screen 新 pane reattach 及 raw CSI ?996n replay 时实际输入计数 35→35 通过。未改 wire/PTY/identity/引擎，未关闭 G9。
- **上一轮既存 screen RED（T3.6、D5/D6、生命周期；已由上方本轮普通基线事务复验覆盖）**：旧 BASE=1/GAP=0/LIVE=1，重连期间 BOUNDARY 在宿主 screen=1、旧 screen=0；[最终严格日志](../../../../target/t36-replay-native3.log)。影响：旧 screen 同身份/会话与 live 保留但离线、注册窗口输出不完整，既存 screen normal/alt 恢复与无重不漏未通过。正式 [协议](../../../protocol.md#baseline-output) 的 normal tail 是 compact ANSI、raw offset 页无原子绝对水位、flush seq 无 viewer 时不累积；旧 raw 增量方法无法在不扩展合同情况下证明恢复区间/保留边界及并发 live 重叠；这不否定宿主原子基线重建。**推荐补救及用户所需条件**：按 D5/D8 接通既有基线事务，完整组装后按原子 bufferEnd 与 seq 协调 live；该候选已在本轮 desktop 普通可保留窗口通过严格复验，无需新增 raw 合同审批。此前 raw 增量提案保留于专项报告；仅实质合同冲突才需要新决策。
- **剩余验证条件**：旧 screen alt 可完整 raw tail 的恢复与新 pane alt reattach 历史颜色查询无 PTY 写入已实测，未实测全部真实查询类型、跨设备/完整产品场景（空 profile 入口有限实测见 §14）/WSL/移动端/其他适用平台（D5、T3.6），需相应环境及联网完整入口授权，阶段平台范围未经用户另行修订不得移除。独立磁盘 RED 0 vs 1 及下文二选一合同条件仍保留，不新增落盘。T3.5←T2.1、G3–G6/T0.6、Phase 2/4/5 和发布确认保持。

- **此前 T3.6 Windows 桌面 hosted 联调（2026-12-06，部分通过，严格 RED）**：[专项报告](phase3-hosted-loopback-reconnect.md) 真实 GPUI 原生 pane、desktop controller/host、Win32 PTY 和严格 loopback transport：99 次进程采样（196 rows），真实绑定/广告/ticket/QUIC 对端仅 127.0.0.1，默认 feature-off check exit 0。相同宿主 session/created_at/进程 nonce/Alacritty/viewport 连续；旧 pane/screen 重连后 live=1 且 BASE=1，离线 GAP=0（期望 1）；新 screen Ghostty 请求安全回退 Alacritty、设置读回 ghostty，真实 same-session reattach 得 BASE/GAP/LIVE 各一次、随后 AFTER 一次且 baseline 未重复，第二真实 PTY 输出未串入。最终 child exit 0、严格驱动 exit 101（12 项延迟断言 11 true/1 false）；保留首轮 nonce 失败、第二轮 GPUI 退出未执行断言、最终回读记录。非默认 fixture-only，不代表完整产品/远端设备/跨引擎通过。
- **此前发现：现有 hosted screen 断链期间输出缺失**（T3.6、D5/D6、宿主权威及生命周期要求；影响现有 pane 画面完整性，不影响已验证 session/live 复用）。证据：实际旧 rebind 仅 terminal.list/resize，`restore_hosted_session` 若 session 存在直接返回，未恢复 GAP；新 pane reattach host 唯一基线成功。直接重开/请求全尾可能重复既有 BASE；需独立补齐现存 screen 的 baseline/增量协调、无重复/无丢失、normal/alt 与 replay 不应答语义，优先评估现有协议 seq/baseline，保持宿主权威及同 screen identity。现阶段不擅改合同/协议。无需用户提供新测试网络/凭据或额外签署即可复现；若补救改变现有产品/协议合同，需确认具体变更，其他平台/移动端/WSL 仍按原环境条件。此 RED 与磁盘历史 HITL 相互独立。

- **当前状态（2026-12-06）**：部分完成，T3.1 设置层读写/归一已通过 Windows 验收并勾选，见 [phase3-settings-persistence.md](phase3-settings-persistence.md)；T3.2 RuntimeService 与异步设置动作已通过 Windows 验收并勾选，见 [phase3-settings-actions.md](phase3-settings-actions.md)。真实持久化成功后才更新 summary，失败不显示成功；既有 pane/PTY 会话及屏幕不受偏好改变影响。T3.2 当时未接线实际后端；T3.3 单项恢复后通过 Windows 原生四态（可用为隔离预览）及四语验收并勾选，见 [phase3-settings-ui.md](phase3-settings-ui.md)，desktop 独立 binary 325 passed / 0 failed / 0 ignored。生产 Ghostty 禁用并说明原因，保留保存偏好，实际本地会话依据只读诊断，切回与错误反馈经过真实文件验证。T3.4 本地接线已验收并勾选，见 [phase3-creation-wiring.md](phase3-creation-wiring.md)：真实新建两 screen Ghostty 请求回退 Alacritty，旧实例/同 identity 复用不变、保存值不变、协议隔离通过。T3.6 本地回归部分完成（[生命周期报告 §5](phase3-lifecycle-regression.md#5-后继-work隔离-windows-正式动作与双进程磁盘恢复)）：Windows 原生窗口夹具正式 split、双项目切换/切回和两次独立进程的磁盘结构恢复及受控关闭已通过；旧磁盘 RED（0 vs 1）保留，现合同不要求跨进程输出历史；布局/身份恢复及独立内存 replay 已定向通过，见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)；Windows 完整空 profile 入口启动/初始化/有界运行/WM_CLOSE 与清理已有限实测通过（[生命周期 §14](phase3-lifecycle-regression.md#14-2026-12-06-完整-windows-主入口隔离有界实测)），真实入口选中项目/普通本地 PTY 子范围已通过（[专项报告](phase3-product-pty-lifecycle.md)），真实入口跨进程重启的功能子范围（布局/两个终端 ID/split tree/创建偏好/新 PTY live/自然清理）已通过（[重启报告](phase3-product-restart.md)），可见像素/实际窗格几何因本次断开会话未验证，实际 VT 像素/初始布局时限及其他完整产品场景仍待验收；严格本机 hosted 已通过普通保留窗口的旧 normal/alt 恢复（历史 GAP RED 已转绿），其余 D5 缺口见专项报告；本机隔离 transport/serve 已通过（[报告](phase3-loopback-smoke.md)），T3.5 Windows feature-off 已通过，见 [回退报告](phase3-fallback-reporting.md)；G9 保持开放，Phase 3 未完成。

- **2026-12-06 Harness 复核及后继实测：Windows 本机隔离 smoke 支线通过（非阶段通过）**：transport/serve 只读核查结果 `work_result:partner_run:action_dab2111c-ba68-4d45-934f-fe66a1491f49:COMPLETED` 确认当前默认工厂依赖 N0 relay/DNS、`online()` 与 relay URL，现有配置不足以严格本机运行；现存 iroh 1.0.2 API 支持禁发现、禁 relay、仅 loopback 与纯地址 ticket，无需新依赖或改 lock。当时源码仍为默认路径，serve 有 Unix 夹具假设。后继在既有实施授权内增加显式 smoke-only 工厂和 Windows 夹具；初版 transport OS 观察出现 wildcard socket 立即停止，发现 iroh bind 后 portmapper 可能启动映射；显式禁用 portmapper/可选探测后复验。serve 首两轮分别因数据目录缺失及 envelope sessionId 夹具错误退出 1；修复后完整域断言通过。最终 `cargo run --locked --offline -p codux-agent --features smoke-loopback -- smoke transport` 与 `cargo run --locked --offline -p codux-agent --features smoke-loopback -- smoke serve` 均退出 0，分别 3/42 次采样只见 loopback；实际绑定、ticket、QUIC 对端和双向 blob 同路径验证，详见 [报告与日志](phase3-loopback-smoke.md)。默认 feature-off 检查通过，原默认联网 smoke 未执行。生产默认入口网络、PTY/wire/identity 不变；无外联授权需求，不将前一只读 Work 的权限误作用户永久只读限制。
- **重启合同子项（已选择并定向通过；`restart-recovery-contract`）**：静态调查 `work_result:partner_run:action_3fa16ad7-18ef-48b9-a336-f6617b36487e:COMPLETED` 确认磁盘仅布局/身份、boot runtime tail 为空、进程内缓存消费链完整；调试 capture 不是恢复来源，整个 `TerminalRuntimeSummary` 含 `input_history` 不得整体落盘。旧严格 RED 101（marker 0 vs 1）保留；用户 v12 已批准不新增输出/输入历史持久化。当前正式原生两次启动及独立非空内存 tail、core 与 model replay/回退定向通过（[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)）；这不是原跨进程历史功能修复。无新磁盘决策/签署要求，T3.6/G9/Phase 3 仍开放。
- **关联**：tasks T3.1–T3.6；design D4/D5/D6；spec「运行时后端设置与持久化」「设置界面与实验状态展示」「设置作用范围与会话生命周期」「宿主权威与远端作用范围」「初始化失败的安全回退」「回滚路径」；用户约束 `backend-default`/`backend-setting`/`restart-recovery-contract`。
- **证据**：T3.1 依赖 T1.3，之后可与 Phase 2 并行（不是与 Phase 1 并行）；其余依赖按 tasks.md。现有设置链锚点见 design §1.2/§5（settings.json camelCase、sanitize 先例、General「Terminal Text」卡片）。
- **影响**：用户可见的后端选择能力；偏好与实际后端分离、仅影响新实例、宿主权威（后端字段不上 wire）是硬合同。
- **推荐补齐**：`terminalVtBackend` 键 + 默认/归一（缺失/未知→alacritty，旧配置零迁移；T3.1 已完成）；RuntimeService/settings_actions 包装与反馈（T3.2 已完成）；UI 四态（可用/禁用+原因/偏好回退展示/切回）+ i18n en/zh/ja/ko（T3.3 Windows 已完成，可用态为隔离预览）；创建点 1/2 接线（T3.4 Windows 已完成，创建点 3 与通用测试夹具保持 Alacritty）；回退报告与诊断（T3.5 Windows feature-off 已完成，见 [回退报告](phase3-fallback-reporting.md)）；D5 全表生命周期回归（T3.6 部分完成；按[生命周期报告](phase3-lifecycle-regression.md)继续推进：Windows 原生夹具拆分/项目切换/结构恢复、transport/serve 已验证；旧磁盘 RED（0 vs 1）保留，现合同不要求跨进程输出历史；布局/身份恢复及独立内存 replay 已定向通过，见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)；本机 hosted 联调见[专项报告](phase3-hosted-loopback-reconnect.md)，WSL/移动端与其他适用平台依原条件补齐）。
- **需要用户**：无新人工签署要求；无磁盘 output_tail 决策待办；禁止新增落盘或把夹具内存 tail 当作磁盘恢复；T3.6 确需隔离测试宿主/网络、WSL 启动授权、移动端及其他适用平台环境时按[剩余缺口](phase3-lifecycle-regression.md#3-剩余缺口与补齐条件)补齐。T3.3 桌面原生窗口四态记录已通过（可复现步骤及日志归档）；用户已恢复全部非阻断暂停，后续任务仍须满足原依赖和放行条件，发布另需用户确认。
- **放行条件**：T3.1–T3.6 验收（settings 测试、四态验收、serde 往返不含后端字段、既有会话不因切换被替换、agent smoke 通过）。

- **2026-12-06 T3.6 真实 Windows 主入口拆分/双项目切回/会话复用（本子范围 PASS；`implement-spec` / `continue-nonblocking` / `backend-default` / `backend-setting`）**：[专项报告](phase3-product-split-switch.md)、[生命周期 §14.8.2](phase3-lifecycle-regression.md#1482-真实入口拆分双项目切回与会话复用本子范围-pass)。当前 worktree offline locked feature-off 重建 exit 0（`features=[]`，exe `24812417...`，parser `07422c...`）；全新根 `target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/` 完成双项目 malformed `.git` 哨兵（43 bytes/attrs33/同 SHA-256）及同链 libgit2 `discover/open` 四探针（均 malformed、无有效 repo）和实际 Rust 设置语义回读。真实无参数 main PID117056/HWND33563202，`projects=2 selected=A`；A1 PID80996、拆分 A2 PID121660、B1 PID84636，product + 3 wrapper + 3 shell + 3 OpenConsole = 10 个自有进程，父链与 creation 实测。A1→真实“+”拆分后 A1 PID/creation/capture 前缀不变且仍接受 live 输入；WGC `split1/2` 双 pane marker 各 6797/6874 px、两帧 raw 相同。A→B 后 WGC 无 A marker 泄漏，B1 pid/creation/nonce 与 cwd=project-b 独立；B→A 后 A1/A2 同 PID/creation/nonce，capture 前缀保留，WGC `return1/2` 双 marker 6797/6874 px、两帧 raw 相同；返回后 A2 live ACK `T36-ACK-6c26f39e1b61` 命中。WM_CLOSE 自然 exit 0；Job 关闭前 `total=10 active=0 terminated=0`、无强杀、10/10 PID 消失；parser 前后 0、设置门控/state selected A/双项目及双哨兵保持（[verify](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/verification.json) exit0）。**影响/覆盖**：只释放本机 Windows 真实 main 的拆分、A→B→A、既有 pane/PTY 复用、返回后 live 与自然关闭/清理子范围；不证明完整 D5、跨进程 split tree 重启、真实 Ghostty、跨设备/WSL/移动端/其他平台/跨引擎/性能/发布。左窗格 marker 在 resize 后位于 scrollback，滚轮回看后可见，不是输出丢失；WGC 是窗口合成帧，不是 backing texture 或内部 screen/engine 值；capture 仅调试数据。**用户条件**：本子范围无需新增材料、授权、签署或 VM；T0.6、G3–G6、T2.1/T3.5、Phase 2/4/5、其他平台/设备与发布确认按原 Spec，不因本报告新增门槛。未改生产代码、wire/identity/留存/FFI/system PTY，旧 RED（含 marker 0/预期1、CodexSandboxDesktop 观测 RED）原样保留。**T3.6/G9/Phase 3 仍开放。**

### G10 — Phase 4：兼容性、性能、打包与安全审查

> **v26 当前状态：completed-with-gaps**。按 T2.6/G8 先例带缺口收口 G10/Phase 4；T4.2/T4.4 未勾选，T4.1/T4.3/T4.5 的已有勾选不变。剩余 Windows 缺口归类为“用户已接受、保留开放（不计通过）”，见 §0 v26 决定记录。T5.1 已满足 Windows 测试前提，实际发布待用户独立确认。以下原门槛、证据及补测条件保留为历史及未来验证依据。

- **T4.4 第三轮最新补测（G10 开放）**：[第三轮报告](phase4-windows-real-install-functional-r2.md)，`target/t44-real-install-functional-r2/final-status.json`。Phase A 为 Active / drive_feasible=true，release runtime 与 WGC 可用；七项实装功能 7 PASS / 0 NOT_RUN / 0 RED，精确到当前七项无剩余环境门，UIA 无控件不再推出必须新用户/VM。off/on 及稳定恢复目标真实退出均 0，529/541 文件布局、残留空、恢复 529 文件/登记/快捷方式通过，Data 594 文件各次元数据差异 0、最终无实例。前轮 CLI 真实 0 保留，本轮未重跑；原应用历史关闭 UNKNOWN、恢复真实 GUI NOT_RUN（离线安全用户门）不变。T4.4 未勾选、T5.1 条件未达，不发布。下表为现行缺口。

- **v25 当前状态（G10 开放）**：T4.3 已勾选，U10=A 接受范围见[性能报告](phase4-performance-comparison.md)。许可证用户材料门槛已按书面签署收口，原文核验缺口仍开放。Windows 真机实装 completed-with-gaps，详见下表。T4.2/T4.4 未勾选；以下原批次证据为历史记录。

- **当前证据（Windows 正式段，仍开放）**：[正式构建报告](phase4-windows-release-smoke.md) §1、§5；work_result:partner_run:action_6c5cd6a2-4781-4b8a-b137-711cf09e5320:COMPLETED。2.1.5 的 feature-off/on release 构建各 exit 0（4 分 41 秒、3 分 31 秒），正式 NSIS 3.12 打包、实际安装包解包及逐文件哈希核验均 exit 0。off/on 分别核验 529/541 个 payload 文件，无差异。SBOM 为 882/888 项，与此前基线一致。off 不含 Ghostty 材料；on 含固定 1.0.2 DLL、主 LICENSE、已有 5 个 linked 依赖许可证材料及清单，两套均无 import library。包体核验通过不等于实际安装冒烟或许可证完整。本轮未签名、未触发正式 CI、未发布。原 Windows 子项批注及旧证据保留如下。

- **当前证据（Windows 子项，仍开放）**：[T4.2 真实负载](phase4-realworkload-regression.md) 1 通过、1 已知差异、10 待测试，新增合同违反及例外均为 0；[T4.3 性能](phase4-performance-comparison.md) 18/18 exit 0，U10 待用户决策；[T4.4 打包](phase4-packaging-windows.md) 固定 DLL 部署与占用替换、离线许可证清单、mock 包内容、G13 修正已验证，CI 草案未启用。T4.2/T4.3/T4.4 未勾选，其他环境及正式产物构建冒烟、签名公证、Linux agent 包、CI、最终许可证核验待测试。下列早期证据保留历史含义。

- **关联**：tasks T4.1–T4.5；design U10/U12/U14、D10/D11；spec「跨后端终端语义合同」「回滚路径」「Ghostty native 集成与版本 pin」。
- **证据**：依赖 Phase 2 + T3.6（未满足）；U12 设计已规避（不持久化 native snapshot）待代码审查确认；U14 `TERM_PROGRAM=ghostty` wrapper 兼容待复验；过期文档（`crates/codux-terminal-core/README.md:12`、`apps/mobile/README.md:69`）待修正（G13）。
- **影响**：跨引擎组合互通是发布门槛；性能/内存差异是**用户决策点**；打包/许可证/CI 决定可发布性。
- **推荐补齐**：跨引擎组合矩阵（宿主×渲染×移动）+ iroh 往返/重连测试；AI CLI 与手动回归清单重跑；1/10/100 终端 RSS/吞吐/快照延迟/resize 对比（同机同语料）；Windows DLL 部署/macOS 签名公证/Linux agent 包 + 第三方 notices/SBOM（MIT）+ CI feature 开启 job（先 Linux）且关闭矩阵全绿；effects 白名单审查（TITLE_REPORT/XT_CHECKSUM_REPORT/file/shm 图片关闭，OSC 52 接现有授权）。
- **需要用户**：U10 性能接受已由 v25 选择 A 决定；许可证材料用户书面签署已记录，原文核验仍开放。T5.1 实际发布仍需独立确认，当前条件未达。
- **放行条件**：T4.1–T4.5 验收（矩阵按 T4.1 修订后的判据验收、对比报告归档、三平台 feature 开/关构建+冒烟、审查记录、合同违反清零）。v23 选项 a 仅允许实际固定 Ghostty 1.0.2 宿主 origin 未证且安全拒绝的恢复限制在 Windows 回归及独立复审后随附收口，不计恢复通过；其余门槛不变。

#### G10 / T4.4 — Windows 正式构建与许可证核验遗留缺口（2026-12-07）

以下按 [正式构建报告](phase4-windows-release-smoke.md) §2–6 及附录、[真机实装冒烟报告](phase4-windows-real-install-smoke.md) 和 [v25 决定记录](phase4-user-decision-pack.md#7-v25-用户决定记录2026-12-07) 登记。原构建日志位于 `target/t44-release-smoke/`；历史实装日志位于 `target/t44-real-install-smoke/`；前轮[UIA 补测](phase4-windows-real-install-functional.md)日志位于 `target/t44-real-install-functional/`；最新[第三轮坐标/键盘补测](phase4-windows-real-install-functional-r2.md)日志位于 `target/t44-real-install-functional-r2/`。除已明确收口的用户决策和已验证子项外，缺口仍开放、不计通过。

| 遗留缺口 | 实际结果与证据 | 补齐及放行条件 |
|---|---|---|
| Windows 安装、启动和卸载冒烟（off/on） | **第三轮七项功能 7 PASS，T4.4 整体 completed-with-gaps**：[逐项报告](phase4-windows-real-install-functional-r2.md) §1–6；`target/t44-real-install-functional-r2/final-status.json`。Active 会话下经身份核验、坐标/键盘、焦点断言与 WGC，off echo、on 默认实际 Alacritty、切 Ghostty/保存、新实际 Ghostty、诊断表面、Ghostty echo、切回新实际 Alacritty 均通过；实际后端有 live screen 诊断与模块变化证据。off/on 安装/应用正常退出/卸载、稳定 off 恢复目标真实 exit 均 0；529/541 布局、卸载残留空、恢复 529 文件/登记/快捷方式正确；Data 594 文件各次元数据差异 0，最终无实例。恢复 CLI 前轮真实 0 本轮未重跑，原应用历史关闭 UNKNOWN 不改；恢复版真实 GUI NOT_RUN。前两轮失败/NOT_RUN 原样保留。 | **七项实装功能当前无剩余环境门**；UIA 缺失不是驱动必要条件，前轮必须隔离用户/VM 推论不再适用。将来若会话断开、WGC 无帧，需恢复 Active 图形会话与输入桌面，不一概要求新建用户/VM。恢复真实 GUI 仍需用户真实 Data 的离线安全条件，未启动/改设置。诊断表面 PASS 不声称本轮诱发失败回退；其余 T4.4 门槛按下行保留。 |
| Rust 原文及声明例外 | 两套离线 metadata 均 exit 0，第三方 Rust 集合相同，共 881 项。`MARKERS_ALL` 800，`REVIEW` 68，`NO_TEXT` 8，`ROOT_CANDIDATE` 2，`UNDECLARED` 3，共 81 项例外。见报告 §3、附录和 `rust-license-audit.json`。 | 补齐原文并复核文件与声明的适用关系；不推断三个无声明项，不用其他包原文替代。仅清单级原文特征核验，不代表法律合规或最终链接清单已通过。<br>**2026-12-07 复核结论（当前，以此覆盖原待复核状态）**：离线逐项复核已完成。10 可确认一致（6 强＋4 辅助）／0 实质差异／68 确需上游（原 REVIEW 64＋NO_TEXT 4）／3 无声明。严格包内口径 6 闭合／72 开放（68 确需上游＋4 辅助证据，另有 3 无声明·不可推断，单列且不计通过）。4 项辅助证据（asn1-rs-impl、zune-core、zune-inflate、zune-jpeg）来自同仓库或同 crate 其他版本原文，不计强闭合。68 项须取得对应版本/tag/commit 的上游许可证原文或上游书面确认后再核验，取得前不得计为通过。3 项无声明仍不可推断。证据：`work_result:partner_run:action_ed9544b1-3cf4-48b7-8e81-0ef2686279a5:COMPLETED`；[用户决策包](phase4-user-decision-pack.md) §2。<br>v25 用户已书面签署接受现状，材料用户门槛收口；上游原文核验缺口仍开放、不计通过。事实计数不变，不虚构上游核验。 |
| uucode 引用原文 | `LICENSE.md` 存在并入 on 包；`licenses/LICENSE_Bjoern_Hoehrmann` 与 `licenses/LICENSE_unicode` 仍缺。见报告 §4 及 `uucode-search.log`、`uucode-source.log`。 | 由用户提供可核验材料或另行授权取得固定来源原文，再补齐并复核 notices/SBOM 和实际包体。不得伪造或用其他组件许可证替代。<br>v25 用户已书面签署接受现状，材料用户门槛收口；上游原文核验缺口仍开放、不计通过。事实计数不变，不虚构上游核验。 |
| T4.2 真实负载剩余 9 项未完整通过 | 12场景：2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN（差异项另列）；场景3新增Windows通过，10保留前证；5/9部分、8已知差异。见[补充报告](phase4-t42-windows-interactive-supplement.md)与[逐项清单](phase4-realworkload-regression.md) §3。未新增合同例外，未确证新合同违反。 | 交互会话内OSC52/选区回读前证仍error5；层88只读根因UNDETERMINED（job UI0/身份匹配/DACL允许，旧策略来源未知），需获准观察通道实际合成marker回读或用户可核验回读，不笼统要求重装/VM。通知143帧候选全量判读无toast但仅限Codux HWND、未覆盖屏幕系统toast，历史前台owner缺失；需toast可见表面与前台/发送时序，仍NOT_PROVEN，BEL缺音频观测；GUI共享64MiB字节预算子项已PASS（105MiB输入，21图/63MiB保留），仅远端图片与复杂TUI/IME/真实AI/编辑器/WSL/SSH/U14等仍待测试。局部进展不计完整通过，T4.2未勾选，六条几何RED不重测、不改判。 |
| T4.3 / U10 | 已决：v25=A，仅接受实验 Ghostty 后端已量化的 Windows 差异（P1～P3，理解 P4～P5 与语料限制）。18 组基准 exit 0，[性能报告](phase4-performance-comparison.md) 与[选项 B 补测](phase4-u10-option-b-supplement.md) 已归档；T4.3 已勾选。 | Desktop 整机端到端及长期真实 TUI 仍 NOT_RUN，不宣称整机性能等价。原开放缺口保留，不新增合同例外，不自动发布。 |
| Linux/Debian 10 | Debian 10 基线与完整 agent 链接、Linux agent 包及对应构建冒烟仍待测试。[G3 证据](phase0-linux-debian10-linkage.md)、正式构建报告 §6。 | 用户安排环境后重启原基线、链接及包体验证，不以 PoC 代替。 |
| macOS | arm64/x86_64 原生运行、可信 XCFramework、双架构正式构建冒烟与签名公证仍待测试。[G5 证据](phase0-macos-poc.md)、正式构建报告 §6。 | 用户安排环境后按原双架构与签名公证门槛验证。 |
| 真实设备及适用平台/WSL | 新新/新旧设备互操作、移动端矩阵、适用平台/WSL 待测试。[T4.1 收口记录](phase4-t41-settlement.md)、[真实负载报告](phase4-realworkload-regression.md) §3、正式构建报告 §6。 | 用户安排环境后按 G9/T3.6、T4.1 和 T4.2 原判据实测。v16 允许其他环境延后，不计通过、不阻断 Windows 后续测试与发布准备。 |
| 正式 CI | Linux feature-on 仅有 [CI 草案](phase4-ghostty-ci-draft.md)，未启用。正式构建报告 §1 确认未调用远程 CI。 | 按 T4.4 实跑启用 job 与 feature-off 矩阵，保留 CI 证据；不凭本机 release 通过宣称 CI 全绿。 |
| 六条 A3 严格几何 RED | A3.2 国旗 RI 宽度、A3.4 绝对列编辑、A3.5 表格边框错列、A3.6 reflow 行/光标、A3.8 keyframe 绝对 CUP 命中宽 cell 延续列、A3.11 baseline 宽区列差异。0/6/0、exit 1，见 [v20 收口记录](phase2-v20-settlement.md)、G8 和正式构建报告 §6。 | v20 全选 c，按原合同保留开放缺口，不计几何等价。只有原严格判据通过才计通过；精确几何使用默认 Alacritty。允许随附继续 Windows 测试与发布准备，不扩大 v19 八项例外。 |
| Ghostty 宿主 origin 恢复 | 两组 V1 origin=false 安全拒绝，恢复未证，仍开放。见下文 G10/T4.1 专项、[v23 收口记录](phase4-t41-settlement.md) 和正式构建报告 §6。 | v23 选项 a 仅允许该实验限制随附 Windows 收口；安全拒绝为合格保护行为，不计恢复通过。完整恢复仍须可信同次 V1 正证据及原矩阵判据。 |

> **v32 撤销批注（2026-12-08）**：上表保留历史。按用户 v32 决定，下列行的事项已撤销不做（OUT_OF_SCOPE）：`Linux/Debian 10`、`macOS`、`真实设备及适用平台/WSL`、`正式 CI`；`T4.2 真实负载剩余 9 项未完整通过` 中的观察门与 7 个 NOT_RUN 场景；`T4.3 / U10` 中的 Desktop 整机端到端与长期真实 TUI；`Rust 原文及声明例外` 与 `uucode 引用原文` 的上游原文核验；`Ghostty 宿主 origin 恢复` 的完整恢复证明（V1 安全拒绝保留）；`Windows 安装、启动和卸载冒烟（off/on）` 中的恢复版真实 GUI。`六条 A3 严格几何 RED` 与 v19 八项例外不在撤销范围，保持原记录、不计通过。

**历史放行状态（v25，已由 §0 v26 决定记录更新）**：T4.1 Windows completed-with-gaps 不变，T4.3 已勾选；T4.2/T4.4 未勾选，G9/Phase 3、G10/Phase 4 当时仍开放。按 v16，其他环境待用户安排后重启测试，不计通过、不阻断当前编码、Windows 测试与发布准备。默认 Alacritty、系统 PTY、固定 1.0.2、500/2000/200k 留存及无新增历史落盘不变。v19 八项例外与 v20 六条 RED 不扩大。当时 Windows 测试尚未完毕，T5.1 条件未达，不请求发布。v26 已接受带缺口收口，实际发布仍须独立确认，不替代本人签署、不构成发布授权。

#### G10 / T4.1 — Ghostty 宿主 primary origin 证明缺口（开放，2026-12-07）

> **v23 选项 a 当前状态**：合同已按 `t41-origin-option-a` 修订，已独立复审 ACCEPTED_WITH_LIMITS、无 blocking finding。T4.1 已在 Windows 范围以 completed-with-gaps 收口并勾选，T4.2/T4.3 解锁；origin 未证恢复缺口仍开放，不计恢复通过。G10 整体仍开放。[合同修订及回归记录](phase4-origin-contract-revision.md)、[收口记录](phase4-t41-settlement.md)。下列评估内容保留历史结论。

- **来源**：[Windows 四组合矩阵](phase4-combination-matrix.md) §2、§4；[专项责任分类与可证性报告](phase4-origin-proof-gap.md)；work_result:partner_run:action_408ad9d0-3337-487a-bd59-36783bbba1b1:COMPLETED。固定 1.0.2 DLL 已核对 SHA-256。直接致因是 Ghostty adapter 恒返回 false，主要约束是 native ABI 缺少完备起点/驱逐完整性观测；core/runtime/协议与接收端正确传递和安全拒绝。
- **范围与影响**：Windows 两组 Ghostty 宿主的 hosted baseline/keyframe 初次恢复、重连和 seq-gap 重新 baseline 保持开放，不计恢复通过。独立 live/viewport 分层通过，不等于完整 hosted 会话通过；Alacritty 宿主两组分层恢复通过。移动端、其他环境和真实设备仍待测试。该缺口不属于 v20 六条 A3 几何 RED 或 v19 八项例外。
- **评估结果与补救**：当前合同内无已证可落地的 T4.1 成功恢复路线。tracked ref、行数、未截断导出及 raw 水位不足以证明完整起点；受限硬换行候选尚无正式 host V1 正例。报告 §5 提供 a（独立批准实验限制、修订验收）、b（另行授权 native/协议路线调查）、c（保留 RED 与现行验收）。历史评估结论：“本次未选、未实施。”后续 v23 已选择 a 并完成合同修订及独立复审。
- **释放条件**：原完整恢复仍须取得可信同次 V1 producer/consumer 正证据并满足原矩阵验收。用户已按 v23 选项 a 单独批准本缺口的验收调整，合同已修订，回归独立复审已通过（ACCEPTED_WITH_LIMITS），可按 Windows completed-with-gaps 收口，安全拒绝不计恢复通过。缺失/false/未知/不匹配仍安全拒绝，已有 pane 保留原状态，新 pane 不装载未知历史，重试有界；不伪造 proof、不跳 gate、不改写 TUI 字节。T4.1 已勾选，T4.2/T4.3 依赖解锁；当时 T4.2/T4.3/T4.4 尚未验收，G10 未关闭；v25 后 T4.3 已勾选，origin 恢复缺口不变。
- **用户决定**：v23 选择 a，仅文档化实验 Ghostty 宿主恢复限制，未授权新的 native/协议调查。合同修订后已由 `work_6e57105c-e7a1-448e-af84-9a980baa585d` 独立复审（ACCEPTED_WITH_LIMITS，无 blocking finding），本次按其限定范围收口，不构成发布授权。默认 Alacritty、系统 PTY、固定 1.0.2、500/2000/200k、无新增历史落盘和 v20 六条几何 RED 不变。当时 U10 待 T4.3 实测后另行决策，v25 已选 A；Windows 测试完毕后依 v16 及 T5.1 独立确认发布。本评估不构成发布授权或本人签署。

### G11 — Phase 5：受控实验发布与 go/no-go（**必须用户确认**）

> **v26 当前状态**：Windows 测试前提已按 completed-with-gaps 满足；G11/T5.1 待用户独立确认，未勾选、未发布，T5.2 尚未开始。其他开放缺口不计通过。[发布独立确认材料](phase4-user-decision-pack.md)。以下原判据保留。

- **关联**：tasks T5.1/T5.2；design §7 用户决策点汇总；`implement-spec`（发布决策遵循 Spec 用户确认要求）。
- **证据**：依赖 Phase 4 全部通过 + U1–U10/U14 放行条件满足（整体条件尚未满足，个别 Phase 0 条件见 §1）。
- **影响**：实验后端是否面向用户发布；转正/移除 Alacritty 属独立后续变更。
- **推荐补齐**：仅 feature 开启实验构建提供 Ghostty 选项；默认值保持 Alacritty；发布说明标注实验状态/已知差异/回滚方法；收集反馈形成「转正/继续实验/放弃」决策材料。
- **需要用户**：**明确拍板**——是否进入受控实验发布（T5.1 前）、以及 go/no-go（T5.2）；U1 根因无法对策时、U10 差异接受与否亦在此汇总决策。
- **放行条件**：稳定渠道产物 feature 关闭且行为与现状一致；实验渠道默认新建终端仍 Alacritty；决策记录归档且用户明确确认。

### G12 — 后续范围（本轮不实施，仅登记，不阻塞）

- **关联**：design U11/U13；tasks「后续范围」。
- **内容**：移动端设置界面 + FFI 后端参数通道 + Android/iOS native 集成（U11，Android 无官方预编译、NDK 交叉编译未验证）；agent/WSL 宿主侧后端配置接口与远端配置同步（U13）；libghostty render state / input encoder 接入评估（本轮明确不做）；Ghostty 转正与 Alacritty 移除独立决策。
- **本轮行为**：移动端/agent/WSL 宿主固定 Alacritty（D5），移动端构建 feature 关闭。
- **放行条件**：后续独立变更包；不阻塞本轮任何阶段。

### G13 — 文档漂移修正（并入 T4.4，单列防遗漏）

- **当前状态（文档修正子项已核实）**：三处 README 精确替换，明确默认 Alacritty、实验 Ghostty feature；中英文 CHANGELOG Unreleased 的不存在 crate 名称替换为现有 `codux-memory::transcript` 模块；旧 worker 注释在共同 responder 路径中已经修正，无需再改。见 [G13 核实](phase4-packaging-windows.md#3-g13-文档修正)。仅文档子项已完成，不勾选 T4.4 或关闭 G10。下列原证据保留历史含义。

- **关联**：tasks T4.4；T0.1 §8.4；源码架构调研 §11.3。
- **证据**【引用已验收】：`crates/codux-terminal-core/README.md:12`、`apps/mobile/README.md:69`（含中文版）仍称 libghostty-vt；`headless_screen.rs:2664` 测试注释仍描述 Ghostty worker；CHANGELOG Unreleased 提到的 `codux-handoff` crate 不在当前 workspace。
- **影响**：文档与代码不一致误导后续维护；不阻塞功能。
- **推荐补齐**：T4.4 修正时保持「默认 pure-Rust alacritty、Ghostty 仅实验 feature」准确定位（T0.1 R5 产品叙事约束）。
- **需要用户**：无。
- **放行条件**：T4.4 验收含文档修正项。

### G14 — 供应链与元数据复核补全（T0.6 决策输入；**路线 A 现存材料已闭合**）

- **关联**：tasks T0.6；design D7；T0.5 §5.2。
- **最新证据**【独立核验】：[phase0-supply-integrity.md](phase0-supply-integrity.md) 以 OpenSSL Ed25519 独立验证官方清单签名（替代旧日志声称），公钥与官方页面及签名源包记录一致；现存 6 份材料哈希闭合，5 包依赖 URL↔Zig 哈希映射闭合，版本为 1.0.2。
- **残余限制**：Ghostty 源码和依赖由官方签名清单覆盖；Zig/Rust 工具链哈希来自 HTTPS 官方索引/manifest，无更强独立信任链；公钥锚为单通道官方网页，tag archive 与官方 release 源包不做字节等价背书。GitHub 资产元数据不完整，但官方签名清单可作为资产依据。Windows zip、macOS XCFramework 仅有期望哈希，无实际本体验收；Windows 路线已改用固定源码离线交叉构建，官方 zip 不再是该路线前提，其本体仍未取得/核验。路线 B crate/预编译归档未取得未核验。
- **影响**：G14 不再阻塞路线 A 的候选 pin；不把未取得材料算作已经哈希核验。路线 B 若改为采用则需闭合其供应链。
- **推荐补齐**：在 T0.6 决策中引用已闭合证据及限制；如未来改用官方预编译物，按固定版本清单核验后再做正常功能验证；不重复现存材料核验。
- **需要用户**：路线 A 现存材料无需额外授权；Windows 路线已选定，不再需要 G4 的用户决策；若新增预编译材料或选择 B，按 G5/G2 提供材料或明确授权。
- **放行条件**：路线 A 的现存材料签名/清单/文件/版本链已满足；最终生产材料变化时重新核验。

### G15 — Linux 构建环境约束：Zig 缓存与 9p/drvfs（非阻塞，记录）

- **关联**：tasks T0.2/T4.4；核对报告 §14.5/§14.13。
- **证据**【独立核验】：Zig 编译缓存位于 `/mnt/i`（9p drvfs）时报 `failed to rename compilation results ... AccessDenied`；改到 guest `/tmp` 后构建成功（298 s / 323 s）。
- **影响**：Linux CI/PoC 的 Zig 缓存必须使用 guest-local 路径（或容器内路径），不能直接放在 9p 挂载的工作区；不影响库本身。
- **建议**：T4.4 的 Linux feature job 在容器内使用本地缓存目录；离线交叉构建也遵守该缓存约束，记录于构建文档。现有 PoC 成功不代表 CI 已通过。
- **需要用户**：无。
- **放行条件**：CI 脚本采用本地缓存并成功构建。

## 3. 不变约束（任何缺口补齐过程均不得违反）

1. **Alacritty 默认、稳定**；Ghostty 仅实验，`ghostty-vt` cargo feature **默认关闭**；feature 关闭产物与现状一致且始终可发布（`backend-default`）。
2. **设置持久化用户偏好**：`terminalVtBackend` 缺失/未知归一 alacritty；回退不改写保存值；偏好与实际后端分离展示（`backend-setting`）。
3. **系统 PTY 保留**：portable-pty / ConPTY / Job Object / killpg / spawn / resize / kill / wait 全部不变；libghostty-vt 仅替换 VT 状态引擎层（`objective` 结论）。
4. **仅影响新建实例**，无 live hot-swap；宿主权威（后端字段不上 wire）；跨引擎经 Codex keyframe/baseline 互通。
5. **不持久化/不上 wire native snapshot**（D8/U12）；effects 白名单最小化（D11）。
6. **Phase 5 发布必须用户确认**；U1 根因无法对策、U10 性能差异接受与否亦为用户决策点。
7. **PoC 产物不进入生产**；不改动生产代码/依赖/构建脚本直至对应阶段任务获授权执行；禁止攻击性输入/漏洞复现/安全边界规避。
8. **中断恢复纪律**：不能保证状态无冲突和来源完整时不得直接继续执行；旧产物不删除/不覆盖；历史日志与脚本当作数据。

## 4. 任务放行状态汇总（最新证据同步后）

> v26 当前汇总：Windows 测试 completed-with-gaps；G9/G10 带缺口收口，T4.2/T4.4 未勾选、不计通过，T4.3 已勾选。剩余 Windows 缺口及其他环境见 §0 v26 决定记录；T5.1 待用户独立确认。原阶段子项历史记录仍保留。

> v23 当前状态见下表及 [T4.1 收口记录](phase4-t41-settlement.md)：T4.1 Windows completed-with-gaps，T4.2/T4.3 解锁。origin 未证恢复缺口仍开放，不计恢复通过。v20 历史收口见 [收口记录](phase2-v20-settlement.md)：T2.6/G8/Phase 2 completed-with-gaps，随后解锁 T4.1 Windows 矩阵。六条严格几何 RED 仍开放，不计通过。下方历史阶段结论保留原文。

> **v32 撤销批注（2026-12-08）**：下表状态为 v26 及更早口径，保留历史。按用户 v32 决定，下列事项已撤销不做（OUT_OF_SCOPE），不再作为待办：T0.2/T0.6 的 Debian 10 基线与完整 agent 链接、Linux agent 包；T0.4/T0.6 的 macOS 双架构原生运行、可信 XCFramework 与签名公证；T2.1/T2.3/T2.5/T2.6/T2.7/T3.5 行的其他平台待测试；G9/Phase 3 行的真实设备与适用平台/WSL 子项；T4.1–T4.4 行的 Desktop 整机端到端、长期真实 TUI 与其他环境待测试；T4.1 origin 专项行的完整恢复证明。T4.2 剩余观察门与 7 个 NOT_RUN 场景、T4.4 恢复版真实 GUI、正式 CI、许可证上游原文同样撤销不做。v19 八项例外与 v20 六条 A3 RED 不在撤销范围，保持原记录。

| 任务 | 状态 | 开放缺口及后续门槛 |
|---|---|---|
| T0.1 | ✅ 报告已验收；U1 有条件放行 | 后续正常启动及防御性生命周期验证条件 |
| T0.2 | ✅ **最低功能门槛满足**（路线 A）；Rust PoC 链接基线已修正至 ≤GLIBC_2.28（静态+Ubuntu）；🟠 U5 未定案 | G3（Debian 10 真机仍缺）；路线 B 未实测但不阻塞 A |
| T0.3 | ✅ 核心功能/启动及受控复现比对 PASS；G4 已按固定源码离线适配构建路线闭合 | 本地 DLL 非官方预编译资产；产品级集成/打包/回归留 T2.1/T4.4；不改 tasks 勾选，不放行 T0.6 |
| T0.4 | ⛔ 可行性核查报告已验收，原生运行 0/2 | G5 双架构获准环境/可信实际 XCFramework，签名公证未决 |
| T0.5 | ✅ 报告已验收；U6 放行 | 仅对应指定公告 |
| G14 | ✅ 路线 A 现存材料完整性链闭合 | 未来新材料须核验；B 未核验 |
| T0.6 | ✅ v16 后已定案 | G6 路线 A 固定 vt-1.0.2；G3/G5 按用户决定待测试，不计通过，发布执行仍需确认 |
| T1.1/T1.2 | ✅ 本地独立复验通过，见实施与回归报告 | 不依赖 T0.6；无 Ghostty 集成 |
| T1.3 | ✅ Windows 规定回归均有通过证据，按 2026-12-05 Windows-only 标准验收通过 | G7 关闭：B1 桌面入口已勘误（binary 补验通过）、B2 Windows agent smoke 修复并实测通过、B3 macOS 未执行且不再属于本阶段必需范围 |
| T2.1 | ✅ Windows FFI 验收通过 | 固定 DLL、版本 pin、缺库回退；Linux/macOS 待测试 |
| T2.2 | ✅ 原 Windows 核心验收通过，留存缺口转 T2.6 | GhosttyEngine 接入，后继 A1 留存 RED 未关闭 |
| T2.3 | ✅ Windows 查询应答与事件验收通过 | replay/effects 白名单；其他平台待测试 |
| T2.4 | ✅ 原 Windows 核心恢复验收通过，长历史缺口转 T2.6 | 短基线往返；P1-2 长历史完整恢复不通过，安全拒绝 |
| T2.5 | ✅ Windows 拦截验收通过 | OSC 133/1337、预算及锚定；其他平台待测试 |
| T2.6 | completed-with-gaps（v20 全选 c），已勾选 | v19 八项限定差异经独立复审、A3.9 已修复，Desktop 四夹具转绿；A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 严格 RED（0/6/0、exit 1）仍开放，不计通过。G8/Phase 2 带缺口收口，解锁 T4.1 Windows 矩阵。真实负载与其他环境仍待测试，[收口记录](phase2-v20-settlement.md) |
| T2.7 | ✅ Windows vendored PowerShell ConPTY 验收通过 | 37 次 resize、40 条历史哨兵；Vim/tmux、旧 Win10 和其他平台待测试 |
| T3.1 | ✅ 设置持久化与归一 Windows 验收通过 | G9 部分完成；定向 28 passed、全库复验 413 passed / 0 failed / 5 既有 ignored，详见报告 |
| T3.2 | ✅ RuntimeService/异步设置动作 Windows 验收通过 | G9 部分完成；runtime 415 passed / 0 failed / 5 既有 ignored、desktop binary 321 passed / 0 failed / 0 ignored；真实失败及既有 pane/PTY 无副作用均验证，详见报告 |
| T3.3 | ✅ VT 后端设置 UI、四语及 Windows 原生四态通过 | G9 部分完成；定向 6 passed、desktop binary 325 passed / 0 failed / 0 ignored，真实不可用/偏好保留/切回及失败验证；可用态仅隔离 UI 预览，详见报告 |
| T3.4 | ✅ 创建路径接线 Windows 验收通过 | runtime-live 328 passed / 1 既有 ignored、core 142 passed、desktop binary 325 passed，均 0 failed；真实创建/复用/协议隔离见报告 |
| T3.5 | ✅ Windows feature-off 回退报告与诊断通过 | G9 部分完成；日志、创建提示、实际设置行及保存值回读通过；runtime-live 340 / core 152 / desktop 339 passed，0 failed，其他平台待测试，见 [回退报告](phase3-fallback-reporting.md) |
| T3.6 | 部分完成，未勾选 | 既有桌面/manager/pty/stdio、本机 transport/serve 通过；[真实 hosted 专项](phase3-hosted-loopback-reconnect.md) 同会话 live、新 screen baseline/live、偏好/viewport/隔离、后继新 screen alt replay/历史查询不写 PTY 通过；旧 screen GAP/BOUNDARY 历史 RED 101（13/15 true），本轮 D5/D8 基线事务转绿 0（20/20 true，两轮），保留窗口等边界仍开放；旧磁盘 RED（0 vs 1）保留，现合同不要求跨进程输出历史；布局/身份恢复及独立内存 replay 已定向通过，见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)，其他完整场景见[生命周期报告](phase3-lifecycle-regression.md) |
| G9/Phase 3 | completed-with-gaps（v26） | T3.6 仍未勾选；D5、真实设备与适用平台/WSL、origin 等开放子缺口不计通过。 |
| T4.1–T4.4 | T4.1 Windows completed-with-gaps、T4.3（U10 v25=A）已勾选；T4.2/T4.4 按 v26 completed-with-gaps 收口，未勾选、不计 PASS。G9/Phase 3、G10/Phase 4 带缺口收口。 | 用户已接受、保留开放（不计通过）：T4.2 仍 2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN，剪贴板 error5 根因 UNDETERMINED、通知 NOT_PROVEN、BEL NOT_RUN，远端图片及真实会话未证；T4.4 off/on 正式构建、NSIS 包体核验及真机实装七项 7 PASS，恢复版真实 GUI NOT_RUN、正式 CI NOT_RUN、Rust 严格 6 闭合／72 开放（68 上游＋4 辅助）／3 无声明，uucode 2 份原文缺失。Desktop 整机端到端、长期真实 TUI NOT_RUN、六条几何 RED、origin 和其他环境待测试均保留。见 §0 v26 决定记录、G10/T4.4 遗留清单及[决策包](phase4-user-decision-pack.md)。 |
| G10/Phase 4 | completed-with-gaps（v26） | T4.2/T4.4 未勾选；用户已接受剩余 Windows 开放缺口，不计通过；T5.1 进入独立确认。 |
| T4.1 origin 专项（2026-12-07） | 合同已按 v23 选项 a 修订，已独立复审 ACCEPTED_WITH_LIMITS、无 blocking finding；T4.1 Windows completed-with-gaps，已勾选 | Ghostty 宿主两组 V1 origin=false 安全拒绝，origin 恢复缺口仍开放，不计恢复通过；无已证合同内成功恢复路线。T4.2/T4.3 解锁；[专项评估](phase4-origin-proof-gap.md)、[修订记录](phase4-origin-contract-revision.md)、[收口记录](phase4-t41-settlement.md) |
| T4.5 | ✅ Windows 只读审查已完成，未发现阻断项，已勾选 | [安全姿态审查归档](phase4-security-posture.md)；work_result:partner_run:action_d6c44e8e-3a15-41e7-843c-e2bf28239616:COMPLETED；D11/OSC 52/U12 通过，非构建/运行复验；后续改进已登记，不关闭 G10 或发布门槛 |
| T5.1/T5.2 | T5.1 用户已决定暂缓发布，门槛保留开放，未勾选；T5.2 未开始 | v26 已满足 v16 的 Windows 测试完毕前提（completed-with-gaps），剩余缺口开放、不计通过。G11 实际发布须独立确认，未发布。 |

**历史阶段结论（v26 前，当前以 §0 v26 决定记录为准）**：已完成当前权限内的 Phase 0 独立平台核查、普通功能及材料核验，并按用户批准完成 T1.1/T1.2 纯 Alacritty 重构及本地独立复验；T1.3 Windows 原三库 472 项、桌面 binary 319 项通过，B1 技术勘误已确认（原失败保留）；B2 smoke-only 修复后原命令实测通过，新增定向测试 1 项通过，三库复验 472 项通过、1 既有 ignored（不重复累计）。2026-12-05 用户明确修订 Phase 1/T1.3 仅验收 Windows，Windows 规定回归通过即视为本阶段通过；B3 macOS 记为未执行并从本阶段必需验收范围移除（非通过），T1.3 勾选、G7 关闭。整体双 VT 实施目标仍未完成，G3/G5/G6 仍未闭合；G4 受控复现比对 PASS、已按离线适配构建路线闭合（2026-12-06），产品级集成/打包/回归按 T2.1/T4.4 未执行，T0.6 不放行；T2.1 仍需 T1.3（已通过）与 T0.6；T3.1 设置持久化、T3.2 RuntimeService/异步设置动作及 T3.3 UI/四语/原生四态分别获准恢复并通过 Windows 验收，G9 部分完成。2026-12-06 T3.4 创建路径接线已通过 Windows 验收；用户已恢复全部非阻断暂停。Phase 3 各原依赖不变，T3.5 依赖 T2.1 仍阻塞，T3.6 本地回归部分完成（[生命周期报告 §5](phase3-lifecycle-regression.md#5-后继-work隔离-windows-正式动作与双进程磁盘恢复)）：Windows 原生窗口夹具正式 split、双项目切换/切回和两次独立进程的磁盘结构恢复及受控关闭已通过；旧磁盘 RED（0 vs 1）保留，现合同不要求跨进程输出历史；布局/身份恢复及独立内存 replay 已定向通过，见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)；Windows 完整空 profile 入口启动/初始化/有界运行/WM_CLOSE 与清理已有限实测通过（[生命周期 §14](phase3-lifecycle-regression.md#14-2026-12-06-完整-windows-主入口隔离有界实测)），完整产品场景仍待验收；严格本机 hosted 已通过普通保留窗口的旧 normal/alt 恢复（历史 GAP RED 已转绿），其余 D5 缺口见专项报告；本机隔离 transport/serve 已通过（[报告](phase3-loopback-smoke.md)）；跨后端功能兼容性及发布验收尚无证据；T3.3 预览不等于真实 Ghostty 可用，Phase 5 须另行用户确认。

## 5. 本轮真实变更与合规声明

- **初次中断恢复核对的唯一写入**：新增本文件与 [phase0-linux-poc.md](phase0-linux-poc.md)（当时写入前均确认不存在，非覆盖）。
- **2026-12-04 续步更新**：按授权执行后，本文件更新了 §0、G1（已完成）、G2（部分完成）、G3（新增 ABI 线索）、G14、新增 G15、§4 状态表；核对报告追加 §14。未改动 tasks.md/design.md/proposal.md/specs/、两份已验收报告、生产代码/依赖/构建脚本/CI；未勾选任务框；未提交/推送/切分支。隔离目录 `poc-linux/` 内新增脚本、日志、`build/` 与 `poc/` 产物（清单见核对报告 §14.14）。
- **此前 Linux 续步实际执行**：启动 WSL Ubuntu、只读探测 guest、合并 rust-std、解包并合并 cargo、运行工具链 sanity、离线构建 libghostty-vt 1.0.2（两个 target）、编译并运行路线 A PoC、尝试 `test-lib-vt`。未运行旧脚本、未下载、未安装系统包、未改生产代码；未宣称 `test-lib-vt` 通过。
- **前轮（中断恢复核对）声明保留**：那一轮仅新增本文件与核对报告，未改动 tasks.md/design.md/proposal.md/specs/、两份已验收报告、poc-linux/ 既有产物、生产代码/依赖/构建脚本/CI；未勾选任务框；未提交/推送/切分支。已验收 T0.1/T0.5 结论原样保留并引用。
- **后续独立证据层**：新增 [phase0-windows-poc.md](phase0-windows-poc.md) 与隔离 `poc-windows/` 产物、[phase0-macos-poc.md](phase0-macos-poc.md)、[phase0-supply-integrity.md](phase0-supply-integrity.md)。Windows PoC 结束后 WSL 已恢复 Stopped；macOS 仅核查；供应链仅核验已有材料。三份报告文件均验收通过，不等同于三平台发布通过。
- **Phase 0 台账同步（历史缺口交付）**：仅更新现存 `implementation-gaps.md`，保留 G1–G15 及历史记录，合并上述验收证据。未重新执行环境准备、验证程序、构建、下载、安装、外部 CI、签名/公证；未修改其他报告、Spec、tasks、生产代码、依赖或 CI；未做发布操作。

- **2026-12-04 Phase 1 先行**：按用户明确批准调整 T1.1 依赖，完成纯 Alacritty T1.1/T1.2 与本地普通功能测试；新增 [phase1-implementation.md](phase1-implementation.md)。保留 Phase 0 已验收证据与产物，不复跑 PoC；未改系统 PTY、依赖、wire、设置、GPUI、remote/mobile/agent/CI，不执行发布或 Git 提交。T1.3 与 G3–G6 保持未闭合。
- **2026-12-04 T1.3 独立回归**：新增 [phase1-regression.md](phase1-regression.md)，在 Windows 实际运行三条规定命令、桌面 binary 补验、agent 定向复跑、core 全量及静态核对。仅更新本台账状态与 G7（含 G2 旧依赖描述同步）、tasks.md 状态注记；未改变任务勾选结果、依赖或验收标准，未修改生产代码、原 fixture、依赖、构建/CI、其他报告或 PoC。macOS 未执行；G3/G4/G5/G6 及其他独立未决条件保持，未触发外部执行或发布。


- **2026-12-04 B2 Windows 普通 PTY 后续复验**：新增 [phase1-pty-smoke-followup.md](phase1-pty-smoke-followup.md)，仅修改 apps/agent/src/smoke.rs 的 PTY smoke 夹具和新增回归测试；同步本台账 G7/摘要、tasks.md 执行状态及独立回归报告后续注记。原失败、B1 勘误、所有任务框/验收/依赖及 G1–G15 独立事项保留。未修改生产 PTY、引擎、wire、依赖、设置或发布路线；未触发外部执行。B2 本机通过，B3 仍未执行。
- **2026-12-05 Windows-only 验收标准修订**：按用户明确修订同步 tasks.md T1.3 验收条款与勾选状态、本台账 §0/G7/§4 及 [phase1-regression.md](phase1-regression.md) 当前结论与 §10、[phase1-pty-smoke-followup.md](phase1-pty-smoke-followup.md) 最新状态注记。B3 macOS 原生回归记为未执行并从本阶段必需验收范围移除，不伪记通过；原始失败、旧评审结论、命令/退出码/数量及 B1/B2 诊断事实全部保留。未修改生产代码、依赖、CI 或其他阶段验收；T0.6 与 G3/G4/G5/G6 未放行，Phase 2/3 未启动。
- **2026-12-05 T3.1 单项恢复与验收**：仅修改 codux-runtime 设置层及新增四个测试；新增 [phase3-settings-persistence.md](phase3-settings-persistence.md)，同步 tasks.md 与本台账 §0/G9/§4。记录 RED、Windows 定向通过、全库首轮环境失败及全库复验通过，未新增 ignore/skip。G1–G15 与历史原样保留，G9 不关闭，T0.6 不放行，其他实施继续暂停。
- **2026-12-05 T3.2 单项恢复与验收**：新增 [phase3-settings-actions.md](phase3-settings-actions.md)，定向修改 RuntimeService/settings_actions、VT 偏好确认写入、偏好事件分流和四个对应测试；同步 tasks.md 和本台账 §0/G9/§4。保留 RED 及首轮 headless 隔离失败记录，最终两套 Windows full 回归通过，T3.2 勾选。G3/G4/G5/G6 与 G9 保持开放，其余任务暂停；不修改引擎、PTY、创建路径、UI/i18n、发布门槛、依赖或协议，不执行提交、推送或外部动作。
- **2026-12-05 T3.3 单项恢复与验收**：新增 [phase3-settings-ui.md](phase3-settings-ui.md)；定向修改 General/选择器/四语/反馈及只读 capability、实际本地 session screen 报告，新增三个状态/词条/反馈测试和一个 cfg(test, windows) 原生窗口四态测试，并补既有真实 pane/PTY 报告断言。保留 RED、原生首轮 Root 重入失败及复验。最终 desktop binary 325 passed / 0 failed / 0 ignored，T3.3 勾选。G9 不关闭，G3/G4/G5/G6 与 T0.6 门槛不变；当时 T3.4–T3.6、Phase 2/4/5 暂停（历史单项停止记录）。不接入 Ghostty FFI/native/feature/依赖、创建路径、日志链、协议或 identity，不提交/推送/发布。

- **2026-12-06 T3.4 恢复与验收**：用户恢复 T3.4 与后续全部非阻断暂停。新增 [phase3-creation-wiring.md](phase3-creation-wiring.md)，同步 tasks.md 与本台账 §0/G9/§4；真实新终端偏好接线、同 identity 会话复用、保存值不变、协议隔离及两套规定 Windows 全量均通过（无新增 ignore/skip），T3.4 勾选。T3.6 待后继 Work；T3.5 仍依赖 T2.1；G9 与 G3/G4/G5/G6 保持开放。无 Ghostty native 创建、发布授权、T0.6 或 Phase 2/4/5 放行。

- **2026-12-06 T3.6 本地回归与缺口记录**：新增 [phase3-lifecycle-regression.md](phase3-lifecycle-regression.md)，定向同步本台账与 tasks.md；保留 RED、复验与零测试记录。T3.6 部分完成，未勾选；G9 / Phase 3 不关闭，所有原依赖、平台及发布条件不变。

- **2026-12-06 T3.6 Windows 正式动作原生窗口夹具增量**：详见 [生命周期报告 §5](phase3-lifecycle-regression.md#5-后继-work隔离-windows-正式动作与双进程磁盘恢复)。隔离测试入口两次独立进程均 0，普通新增定向 1 passed / 0 failed / 325 filtered，严格同代码 101（0 vs 1）；保留首轮编译及两轮 cmd prompt 失败、修正复验。已补齐 split、双项目切换/切回、同 pane/screen 与进程局部 nonce、磁盘布局与受控关闭；无完整产品入口启动、无 Ghostty 实际引擎。磁盘 output_tail 未存储/恢复，G9 与 T3.6 保持开放；其余阶段门槛原样。

- **2026-12-06 T3.6 后继 hosted 回放安全实施**：内部 frame 与有序 model 队列隔离 replay/live，保留正常 live、screenData 保护及协议。新增真实隔离 PTY alt 历史查询安全证据和边界 marker；严格父驱动 101（13/15 true，旧 GAP/BOUNDARY RED），定向 46 passed、feature-off 0。同步 [专项报告](phase3-hosted-loopback-reconnect.md)、生命周期与 tasks；历史正式增量恢复提案保留（非当前 D5/D8 基线方案审批前置），G9/T3.6 仍打开，独立磁盘及所有其他原门槛不变。

- **2026-12-06 T3.6 修订重启合同分支定向通过**：依据 `restart-recovery-contract`，同步 D5/D6、正式 delta、T3.6、本台账及 [生命周期报告 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)；仅修改原生测试夹具及规范/报告，独立两次启动和原生父驱动均 0，core 4+1、desktop model 1+1 全通过。旧严格 101/marker 0 vs 1 原日志保留，现合同不要求磁盘历史；有内存 tail 的单次安全 replay 另验。不再等待磁盘二选一、不新增生产持久化，不关闭其他缺口/T3.6/G9/Phase 3 或放行后续阶段。


- **2026-12-06 本机 history proof 网络专项补证**：新增 [phase3-history-proof-loopback.md](phase3-history-proof-loopback.md)，增量更新原 host proof、loopback smoke、G9 缺口②与现有项目模型说明；只写 target 探针/日志和文档/模型，无生产修改。三次定向 probe 及最终读回通过，真正 controller 同次构建超时保留，T3.6 未勾选，全部独立环境及阶段门槛不变。

- **2026-12-06 G4 受控复现比对**：新增 [phase0-windows-reproduction.md](phase0-windows-reproduction.md) 与隔离 `poc-windows/reproduction-20261206/` 脚本/新解压树/日志/产物；一次重建、符号/依赖/所覆盖 ABI 与两种 cwd 功能复验 PASS，G4 按离线适配构建路线闭合。增量更新本台账、Windows 路线与原 PoC §12；不改生产源码、Cargo/CI、tasks/design、原脚本/产物/evidence。G3/G5/G6 门槛、既有 RED/UNKNOWN 保留；T0.6 不放行，T2.1 不启动，未提交/推送/发布。
- **2026-12-06 T0.6 Windows 子决策**：按用户选择固化 Windows 生产构建路线为固定版本源码离线交叉构建，新增 [phase0-windows-route.md](phase0-windows-route.md)，同步 design.md D7/D10/U3、本台账 §0/G4/G6/G14/§4、[phase0-windows-poc.md](phase0-windows-poc.md) 后继说明和 tasks.md T0.3/T0.6 状态表述。未重跑构建、链接或功能测试，未修改生产代码、依赖、CI 或构建脚本，未提交、推送或发布。T0.6/G6 不放行，T2.1 仍阻塞。
- **2026-12-08 v32 最终收口**：按用户 v32 决定，仅同步 tasks.md、本台账、[用户决策包](phase4-user-decision-pack.md)、[发布确认包](phase4-t51-release-confirmation.md)，并新建 [Windows 测试汇总](windows-test-summary-v32-final.md)。本台账新增顶部 v32 横幅、§0 v32 决定记录、§4 与 G10/T4.4 表后的撤销批注；既有横幅、批注、缺口行、统计、证据与复选框逐字保留。未重测、构建、安装、发布，未执行 commit/push/tag/签名，未读写用户真实 Data。
