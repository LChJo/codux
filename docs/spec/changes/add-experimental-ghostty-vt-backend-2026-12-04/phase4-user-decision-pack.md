# Phase 4 用户决策包

日期：2026-12-08（v26 更新）。状态：Windows 测试 completed-with-gaps，T5.1 用户已决定暂缓发布（v31），目标按 completed-with-gaps 收口，发布门槛保留开放，未发布。

> **2026-12-08 v32 决定更新**：用户决定测试仅按 Windows 当前版本，其他系统与缓做门禁事项撤销不做（OUT_OF_SCOPE），目标按 completed-with-gaps（撤销范围）收口。上述 v31 状态行保留历史口径；当前待办与发布状态以文末 v32 记录及 [Windows 测试汇总](windows-test-summary-v32-final.md) 为准。T5.1 仍未勾选，未发布，不构成发布授权。

**结论：** v25 U10=A、许可证材料书面签署和实装冒烟决定均保留。v26 接受 Windows 剩余开放缺口，不计通过；T4.2/T4.4 未勾选，G9/Phase 3、G10/Phase 4 带缺口收口，T4.3 保持已勾选。Windows 测试完毕前提按 v16 已满足，T5.1 待用户独立确认。§1–4、§7 保留原决策材料和当时状态；当前发布建议见文末 T5.1 小节。本包不构成发布授权。

## 1. ① U10 性能接受复审（A/B/C）

历史状态：v24 已选择 B。补测完成，当时尚未接受性能差异；v25 已选择 A，见 §7。原 [性能报告 §5](phase4-performance-comparison.md#5-u10-决策材料) 与 [v24 补充报告](phase4-u10-option-b-supplement.md) 为本轮复审依据。

| 复审项目 | 实测结果与限制 |
|---|---|
| 等可访问历史 | 两后端每屏均为 131 行。60 组正式 Core 测量全部 exit 0。对照参数只用于测量 example，不改变产品留存。 |
| RSS（常驻工作集） | 等历史组 Ghostty 的 1/10/100 终端加载 RSS 分别降低 19.1%/53.3%/66.1%；优势仍在，不证明底层分配或精确历史语义等价。 |
| P1 单屏吞吐 | 基线 -30.7%，长采样 -4.2%，等历史 -35.3%。退化幅度不稳定。 |
| P2 10 屏快照 p95 | 基线 +26.2%，长采样 -8.8%，等历史 +1.4%。基线退化未稳定复现。 |
| P3 单屏快照 p50 | 基线 +31.9%，长采样 +25.2%，等历史 +38.0%。退化方向一致，约 +25%～38%。100 屏 p50 的方向随条件变化。 |
| 测量限制 | 背景 CPU 负载中位数 67.0%；不宣称统计显著或性能等价，也不将 Core 延迟视为 Desktop 端到端延迟。 |
| P5 图片压力 | 100 个 native 终端双屏实存 1,800 MB 像素，每轮 200 张旧图驱逐，5/5 通过；实测 RSS 中位 1,801.01 MiB，非 GPU 内存或 2,000 MB 满额实测。 |
| 真实 CLI | Claude Code、Codex 的本地帮助场景经真实 ConPTY 执行，5 轮共 20 个子场景通过；无分后端 CLI 性能计时。 |
| Desktop 整机、长期真实 TUI | 均为 `NOT_RUN`。缺少经过验证的隔离且不新增历史落盘的整机性能采样入口，以及长期真实交互录制；不以 Core 数据或 CLI 帮助替代。 |

补测证据：`work_result:partner_run:action_4f67ba76-d71e-4210-b6ee-98cb45f853b7:COMPLETED`。复审重点是单屏快照退化和真实 Desktop 使用时的整机性能（RSS、FPS、端到端交互延迟）；现有数据不支持宣布整机性能等价。

以下 A/B/C 逐字引用原性能报告 §5 的三个选项定义。均不自动发布，B 中已有实测见上表，未实测项仍开放。

- A（原选项 1）：**继续实验路线并接受已量化的 Windows 差异**：需要明确接受 P1～P3，理解 P4～P5 和语料范围限制；不新增合同例外、不关闭原开放缺口。是否另补等量历史/真实应用压力测试仍可独立决定。
- B（原选项 2）：**暂缓 U10 决定，补充性能测试后再判断（建议）**：重点测单终端持续输出、10 终端快照、等可访问历史容量对照、真实 CLI/TUI 与完整 Desktop UI 压力、100 屏图片组合；采用更长采样和隔离环境。不得为了性能改变既定 500/2,000/200k 留存、系统 PTY 或固定 native。
- C（原选项 3）：**不接受差异，维持实验后端不发布**：本轮全部测量保留，按 Spec 的 T4.3 回滚条件处理。

原决策规则：最终选择由用户决定。选择 A 不自动关闭其他门槛；选择 B 继续暂缓接受并针对剩余证据补测；选择 C 则维持实验后端不发布。v25 已由用户选 A，T4.3 按原判据勾选，G10 不关闭。

## 2. ② 许可证状态（两栏，不合并计数）

Rust 81 项与 uucode 2 份原文分两栏，不合并计数。Rust 复核是清单级声明与本地原文特征的比对，不是法律合规结论或最终二进制链接清单结论。

| Rust 81 项例外 | uucode 2 份原文 |
|---|---|
| 逐项离线复核已完成：10 可确认一致（6 强＋4 辅助）、0 实质差异、68 确需上游/用户材料、3 无声明·不可推断。 | `LICENSE.md` 已在 feature-on 安装包内；其引用的 `licenses/LICENSE_Bjoern_Hoehrmann`、`licenses/LICENSE_unicode` 仍缺。 |
| **现行保守计数：严格包内口径 6 闭合／72 开放**。72 = 68 确需上游＋4 辅助证据。另有 3 无声明单列、不计通过。按三类对账：6＋72＋3 = 81。 | 本次复核未搜索、未下载、未替代这 2 份原文，仍为独立用户材料门槛。 |
| 68 项需对应版本/tag/commit 的上游原文或上游书面确认。在取得材料并复核前不得计为通过；4 项辅助证据也不计强闭合。 | 请提供可核验固定来源材料，或另行授权取得原文。不得伪造或用其他组件许可证替代。取得后核验适用关系、notices/SBOM 及实际包体。 |

Rust 复核分类依据（原始 81 项来自 881 个 Rust 第三方组件，另 800 项原分类为 `MARKERS_ALL`）：

- 强证据 6 项：`iroh-metrics-derive`、`irpc-derive`、`n0-error-macros`、`sval_nested`、`gpui-component-assets`、`gpui-wry`。同 commit 仓库根、git 根或可由同 commit 根证实的符号链接指针满足严格口径。
- 辅助证据 4 项：`asn1-rs-impl`、`zune-core`、`zune-inflate`、`zune-jpeg`。证据仅来自同仓库或同 crate 其他版本原文，单列并退回严格开放计数。
- 确需上游 68 项：原 REVIEW 64＋NO_TEXT 4。包括包内仅 README 或无许可文件 58 项、仅部分分支原文 7 项、仅第三方衍生声明 2 项、仅短通知 1 项。不得以其他包同名许可证替代。
- 无声明 3 项：`gpui_shared_string`、`gpui_util`、`tree-sitter-graphql`。保持原始信息，不依据邻近原文推断 manifest 声明。

原分类 REVIEW 68、NO_TEXT 8、ROOT_CANDIDATE 2、UNDECLARED 3 留在 [正式构建报告](phase4-windows-release-smoke.md) §3–4 及附录；新分类以权威复核结果 `work_result:partner_run:action_ed9544b1-3cf4-48b7-8e81-0ef2686279a5:COMPLETED` 为准。该结果含逐项证据路径和 68 项材料清单。

原待用户处理事项：提供 Rust 对应上游材料或书面确认，支持逐项核验；uucode 材料单独提供或另行授权取得。v25 用户书面签署接受两栏现状，材料用户门槛已收口（见 §7）；原文核验缺口仍开放，未证项不计通过，T4.4 不勾选。

## 3. ③ Windows 实装冒烟（原决策材料，v25 结果见 §7）

[正式构建报告 §2](phase4-windows-release-smoke.md) 记录两套 feature-off/on 的 release 构建、NSIS 正式打包和实际包体逐文件哈希核验均通过。但现有安装共享 HKCU 登记键及快捷方式，仅换安装目录无法安全隔离。当时安装、启动和卸载冒烟均为 `NOT_RUN`。v25 真机授权后已执行，结果见 §7。

原备选环境及授权范围（v25 已选真机实装）：

- **推荐：提供或授权使用隔离 Windows 用户或 VM。** 在隔离环境对两套安装包实装，检查启动、窗口与终端行为、受控关闭、卸载、登记及残留。
- 明确批准真机实装冒烟，并接受对现有安装的影响（共享登记键和快捷方式可能被修改或移除）。仅在用户明确授权此范围后执行。

解包和包体哈希核验不替代真实安装、启动或卸载。缺少上述条件时保持 `NOT_RUN`，不伪记为通过。

## 4. ④ T5.1 发布确认（v26 前历史，条件当时未达）

以下为 v26 前的测试记录、观察结果和当时门槛；当前 Windows 测试前提已按 v26 带缺口收口，参见文末 T5.1 发布独立确认小节。

**2026-12-08 层88（当前根因补查，completed-with-gaps）**：[补充报告§8](phase4-t42-windows-interactive-supplement.md#8-层88剪贴板只读安全诊断与143帧全量候选区判读)，证据 `target/t42-windows-interactive-supplement/clipboard-rootcause-r3.json`、`notification-fullframe-r3.json`。剪贴板分类UNDETERMINED；观察者/Codux无job，PowerShell/helper UI限制0，SID/IL/logon/session一致、WinSta0 DACL允许，不足以确定旧error5策略。两回读仍DRIVER_LIMITATION，需获准通道实际合成marker回读或用户可核验回读，不要求无关文本/重装/绕权。143帧全量扫描、141标记帧/138组候选实际判读无toast；**HWND-only WGC不能排除窗口外系统toast**，需toast可见观察表面及真实前台owner/发送时序，通知NOT_PROVEN，BEL无音频NOT_RUN；不重发。计数仍 **2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**，未升级功能。真实退出0、无Codux进程、541release/DLL不变、无邻接Data、594用户Data元数据差异0。T4.2/T4.4未勾选、G9/G10开放、T5.1条件未达，未发布、不请求现在发布；六条A3 RED/origin/v25决定/其他环境门不变，不新增签署要求。以下历史增量保留。

**2026-12-08 层87（当前增量，completed-with-gaps）**：[补充报告§7](phase4-t42-windows-interactive-supplement.md)，证据 `target/t42-windows-interactive-supplement/effects-observation-r2.json`。当前12场景 **2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**；仅共享OSC1337 GUI字节预算子项PASS（105MiB输入、21图/63MiB保留），远端图片仍NOT_RUN。观察者与交互PTY helper同在session1/WinSta0/Default，否定本轮session0假设；两项剪贴板回读仍error5、未读取文本，非产品RED。通知补上6.5秒发送窗口WGC但未证显示；BEL无音频通道NOT_RUN。真实正常退出0、无进程，541release/DLL不变，594用户Data元数据差异0。T4.2/T4.4未勾选，G9/G10开放，T5.1条件未达，未发布。六条A3 RED/origin/v25决定/其他门不变；不新增用户签署要求，下条保留前批次历史。

**2026-12-08 层85补充收口（当前增量）**：[T4.2交互补充报告](phase4-t42-windows-interactive-supplement.md)，结构化结果 `target/t42-windows-interactive-supplement/final-status.json`。原marks/effects复用，不整体重放；当前12场景为 **2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN**。OSC133上下跨历史跳转通过；图片本地显示/锚定/32图数量预算、字体呈现/禁合字策略/选区高亮通过，均不替代完整远端/复杂TUI场景。OSC52及选区复制回读10次退避均error5，为观察驱动限制非产品RED；BEL/通知仍未证。应用正常退出真实0、无Codux进程，594个用户Data文件元数据差异0。T4.2/T4.4未勾选，G9/G10开放，六条A3 RED与origin不改判；T5.1条件未达，不请求发布，不新增签署要求，现有用户授权和v25决定不变。

v16 用户已决定：Windows 测试完毕后即批准发布，实际发布执行仍须按 T5.1 独立确认。当前 Windows 测试尚未完毕：

| 剩余门槛 | 当前状态 |
|---|---|
| 实装冒烟 | completed-with-gaps；层84 off/on七项终端/后端切换功能已PASS，不再受UIA门限制，见[第三轮报告](phase4-windows-real-install-functional-r2.md)；恢复版真实GUI仍NOT_RUN，其既有离线安全条件保留。 |
| U10 | v25=A 已接受限定 Windows 性能差异，T4.3 已勾选；整机端到端和长期真实 TUI NOT_RUN。 |
| T4.2 | 12场景为2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN，9项仍未完整通过（差异项另列），未勾选。见[补充报告](phase4-t42-windows-interactive-supplement.md)；GUI共享字节预算子项已追加PASS，不升级场景9；交互会话剪贴板error5保留，层88安全根因UNDETERMINED、需获准合成marker回读；通知143帧候选全量判读无toast但HWND-only不覆盖系统toast、历史前台owner缺失，仍未证；BEL无音频，真实AI/TUI/IME/编辑器/WSL/SSH/U14及远端图片等门槛仍保留。 |
| T4.4 | 许可证材料用户签署已记录，Rust 和 uucode 上游原文核验缺口仍开放；三平台冒烟门槛保留，正式 CI 未执行，feature-on job 仍为草案。T4.4 未勾选。 |

因此本包不请求现在发布，也不触发 T5.1。待 Windows 收口后，按 v16 和 Spec 的 T5.1 另行独立确认实际发布；现有其他环境延后安排不改变此条件。[任务台账](tasks.md)、[缺口台账](implementation-gaps.md) 记录原门槛。

## 5. ⑤ 保留的开放缺口（不阻断当前允许的推进，不计通过）

| 缺口 | 当前状态与后续 |
|---|---|
| 六条 A3 几何严格 RED | v20 全选 c：A3.2 国旗 RI 宽度、A3.4 绝对列编辑、A3.5 表格边框错列、A3.6 reflow 行/光标、A3.8 keyframe 绝对 CUP 命中宽 cell 延续列、A3.11 baseline 宽区列差异。均保留原合同、严格 RED 0/6/0（exit 1），不计几何等价。精确几何使用默认 Alacritty。[v20 收口记录](phase2-v20-settlement.md) |
| Ghostty 宿主 origin 恢复 | v23 选项 a：T4.1 Windows completed-with-gaps；未证 origin 时 V1 安全拒绝为合格保护行为，完整恢复仍开放、不计通过。[v23 收口记录](phase4-t41-settlement.md) |
| T4.2 剩余 9 项未完整通过 | 2 部分＋7 未运行，另 1 已知差异不改判。T4.2 按 v26 completed-with-gaps 收口、未勾选；用户已接受、保留开放（不计通过）。不以帮助或局部交互替代完整场景。见[补充报告](phase4-t42-windows-interactive-supplement.md)与[真实负载报告](phase4-realworkload-regression.md) §3。 |
| Linux/Debian 10 | Debian 10/Linux 基线、完整 agent 链接、Linux agent 包及构建冒烟待测试。 |
| macOS 双架构 | arm64/x86_64 原生运行、可信 XCFramework、构建冒烟及签名公证待测试。 |
| 真实设备和适用平台/WSL | 新新/新旧设备互操作、移动端矩阵、适用平台/WSL 待测试。 |

> **v32 撤销批注（2026-12-08）**：上表后三行（Linux/Debian 10、macOS 双架构、真实设备和适用平台/WSL）按用户 v32 决定撤销不做（OUT_OF_SCOPE），不再作为待办；行内容保留历史。六条 A3 RED 与 origin 安全拒绝不在撤销范围。

v20/v23 允许限定已知实验缺口随附继续 Windows 测试与发布准备。v16 批准其他环境实测延后，用户安排环境后再重启测试。v26 按 completed-with-gaps 收口 G9/Phase 3、G10/Phase 4，但开放子缺口不计通过；详见[缺口台账 §0](implementation-gaps.md) v26 决定记录。

## 6. ⑥ 不变门槛声明

- Alacritty 保持默认及原行为、精确留存和 origin 证明保证；Ghostty 仅实验，feature 默认关闭。
- 系统 PTY 保留；固定 Ghostty 1.0.2 源码离线交叉构建路线不变。
- 500/2000/200k 留存策略不变；无新增输出或输入历史落盘。
- v19 八项实验例外与 v20 六条 A3 几何 RED 不扩大；六条 RED 不计通过。不虚构 cell，不改写 TUI 字节。v23 Ghostty 宿主 origin 恢复缺口仍开放且不计恢复通过。
- 本包只整理 Markdown 证据和 v25/v26 决定记录。T4.3 保持勾选；T4.2/T4.4、T5.1 未勾选。G9/G10 带缺口收口，不变更 Spec 行为、既有证据或原子缺口的判定。不构成发布授权或本人签署。Windows 测试前提已按 v16/v26 满足，实际发布仍须 T5.1 独立确认。

## 7. v25 用户决定记录（2026-12-07）

以下原文来自用户 v25 答复，逐项对应本包的决策材料。

- §1 U10（结构化选择 `u10-a`）：“选择：A：接受已量化的 Windows 差异，继续实验路线”。按 §1 A 的原定义，接受 P1～P3 已量化差异，理解 P4～P5 和语料范围限制，仅适用于实验 Ghostty 后端。原报告 18 组基准 exit 0，选项 B 补测归档，故 T4.3 按判据勾选。等历史 131 行对照 RSS 1/10/100 终端分别降低 19.1%/53.3%/66.1%；P1 单屏吞吐和 P2 十屏快照 p95 退化不稳定，P3 单屏快照 p50 增加约 25%～38%；100 屏图片压力 5/5 通过，真实 CLI 帮助 20 子场景通过。Desktop 整机端到端及长期真实 TUI 仍 NOT_RUN，不宣称整机性能等价。不新增合同例外、不关闭原开放缺口。证据：`work_result:partner_run:action_b7cef293-7f25-45ba-8a42-a83020264ca7:COMPLETED`、`work_result:partner_run:action_4f67ba76-d71e-4210-b6ee-98cb45f853b7:COMPLETED`。
- §2 许可证材料（署名 brycen）：“许可证材料我此条可认为签署，同意—brycen”。用户书面接受两栏现状，材料用户门槛收口。Rust 严格包内口径 6 闭合／72 开放（68 确需上游＋4 辅助证据）／3 无声明；uucode 2 份引用原文仍缺，独立计数。未获得的上游原文仍未获得，不推断无声明项，不将未证项计为通过，不虚构上游核验或法律合规结论。
- §3 Windows 实装：“同意 windows 实装确认”。用户批准本机真实安装、启动、卸载及必要恢复/清理，接受对现有安装的影响。前置 Work 已执行，结论为 completed-with-gaps。off/on 安装、布局核对、正常关闭（应用真实退出）及卸载均 exit 0；off 首次启动驱动 exit 1（焦点断言），随后窗口回读和捕获均 exit 0；on 启动控制命令 exit 0。两套卸载残留清单均为空，空父目录和隔离证据保留。off 终端命令、on 默认实际后端及 Ghostty 切换/新实例/诊断/命令/切回均 NOT_RUN。原位置以同版本 off 包恢复，安装器 exit 0，529 个文件匹配，登记和快捷方式正确，Data 安装前后元数据差异 0。恢复 CLI 输出 codux 2.1.5，真实退出码 UNKNOWN；原应用关闭真实退出码 UNKNOWN，恢复版 GUI NOT_RUN。 详见[真机实装冒烟报告](phase4-windows-real-install-smoke.md) §1、§4–6；证据：`work_result:partner_run:action_282af74f-9a6f-4feb-bee5-78c8c41b9f4f:COMPLETED`。不重复执行已完成的实装操作，未验证的功能不计通过。

以上为 v25 当时的决定，不替代本人签署、不构成发布授权。当时 T5.1 条件未达、G9/G10 开放；v26 当前状态见下节。许可证签署只收口材料用户门槛，不是发布本人签署。§5、§6 的开放缺口及不变门槛保留。

## T5.1 发布独立确认（v26 后进入待确认）

### 决定及范围

2026-12-08，v26 阻断问题答复（结构化选择 `accept-gaps`，超时默认 applied，按用户选择同等处理）：“接受剩余缺口，Windows 测试按 completed-with-gaps 收口，进入 T5.1 发布独立确认”。

v16 的 Windows 测试完毕前提已满足。T4.2/T4.4、G9/Phase 3、G10/Phase 4 带缺口收口；T4.2/T4.4 仍未勾选，不计 PASS。T4.3 保持已勾选（U10=A），T5.1 未勾选、待用户独立确认，T5.2 未开始。v26 及本包均不构成发布授权或本人签署。

建议发布范围（待确认）：

- Windows x64 NSIS 稳定渠道安装包 feature off；实验渠道另提供 feature on 安装包，默认仍为 Alacritty，Ghostty 仅经设置 opt-in。切换设置不重启现有会话。不得据此转正或移除 Alacritty。
- 实验包建议随包提供固定 Ghostty 1.0.2 DLL 与 COFF import library；稳定包不含 Ghostty native 材料。注意：[现有正式构建报告](phase4-windows-release-smoke.md) 记录 on 包有 DLL、两套安装包均未含 import library；[打包报告](phase4-packaging-windows.md) 将 import library 留作构建材料、不入安装包。如确认上述随包建议，属于尚待独立确认和正式构建包体核验的发布范围，不能宣称现有包已满足，也不在本次 Markdown 工作中改包或修改 Spec。
- 两渠道 notices/SBOM 随包。许可证材料按 v25 用户书面签署（brycen）收口；未取得的上游原文如实披露，不声称已完成上游核验或法律合规。
- 保持系统 PTY、500/2000/200k 逻辑留存、固定 1.0.2 源码路线，不新增输出/输入历史落盘，不扩大 v19 八项例外。只建议发布 Windows x64，不将 Linux/macOS 或设备待测试项计为通过。

### 开放缺口、影响与回退

下表与[缺口台账](implementation-gaps.md) §0 v26 决定记录及 G9/G10 一致。接受剩余 Windows 缺口仅改变阶段收口状态，不改变测试结果。缺口仍开放，不计通过。

| 开放缺口 | 事实及用户可见影响 | 安全回退或限制 |
|---|---|---|
| T4.2 剪贴板/通知/BEL | 两项剪贴板回读 error5，根因 UNDETERMINED（DRIVER_LIMITATION，非产品 RED）；通知 143 帧全量判读仍 NOT_PROVEN，窗口捕获不能排除系统 toast；BEL 音频 NOT_RUN。效果未获证，不承诺复制内容、通知或铃声有效。 | 保持既有剪贴板授权及拒绝策略，不绕过观察限制、不重复发送；需要可靠交互时切回默认 Alacritty，实际效果仍须验证。 |
| T4.2 真实会话及图片 | 七项 NOT_RUN：Claude Code alt-screen handoff、Codex 标题 spinner/OSC 9;4、DEC 2026/2031、kitty nvim/helix、IME、WSL/SSH/agent、U14 wrapper；远端图片 NOT_RUN，复杂 TUI 连续编辑/reflow 未证。场景 3/10 PASS、5/9 PARTIAL、8 DIFFERENCE，合计 2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN。OSC133、内联图片显示/锚定/32 图数量及共享 OSC1337 64 MiB 字节预算、Nerd Font 字形/选区子项通过；0 新增产品 RED。 | 不承诺真实应用、远端图片及复杂终端完整兼容；使用默认 Alacritty，待环境具备按原判据补测。证据：[补充报告](phase4-t42-windows-interactive-supplement.md)及 `target/t42-windows-interactive-supplement/final-status.json`。 |
| T4.4 恢复版真实 GUI | off/on 安装、启动、卸载、残留核查与稳定版恢复已执行，层84 七项实装功能 7 PASS。恢复版真实 GUI NOT_RUN（真实 Data 开启 update/remote，离线安全方案待定），历史原应用关闭 UNKNOWN；恢复 CLI 真实 0 不替代 GUI。 | 不承诺恢复版真实 GUI 已通过。保留稳定 off 安装包和设置回退路径，不对真实 Data 执行额外操作；安排离线安全方案后再验证。见[第三轮报告](phase4-windows-real-install-functional-r2.md)。 |
| 正式 CI | NOT_RUN，feature-on job 仍为草案；本机 release/NSIS 核验不能代表正式 CI 全绿。 | 不宣称正式 CI 通过，发布执行中按获准范围核对正式构建及包体；发现阻断错误停止实际发布。 |
| 许可证上游原文 | Rust 严格包内 6 闭合／72 开放（68 需上游＋4 辅助证据），3 无声明单列；uucode 两份引用原文仍缺。用户已书面签署接受材料现状，原文未取得的事实仍开放。 | 披露缺失材料及清单级核验限制；不推断无声明、不用其他原文替代，不虚构法律合规。按 v25 签署范围收口用户材料门槛。 |
| 六条 A3 几何严格 RED | A3.2 国旗 RI 宽度、A3.4 绝对列编辑、A3.5 表格边框错列、A3.6 reflow 行/光标、A3.8 keyframe 绝对 CUP 命中宽 cell 延续列、A3.11 baseline 宽区列差异。v20 全选 c，0/6/0、exit 1。 | 要求精确几何时使用默认 Alacritty；不虚构 cell、不改写 TUI 字节，仍按原合同判定 RED。 |
| Ghostty 宿主 origin 恢复 | v23 选项 a，origin 未证导致 V1 安全拒绝，保持开放、不计完整恢复通过。 | 要求完整恢复时使用默认 Alacritty；保留 V1 安全拒绝、原画面及有界重试，不装载未知历史。 |
| G9/T3.6 生命周期 | 完整 D5 产品场景仍待测试，T3.6 未勾选；已有布局/身份、创建时引擎、独立内存 replay 和本地受控实测结论保留，不泛化至真实设备或完整远端恢复。 | 保留原有会话及安全拒绝策略；要求完整恢复使用默认 Alacritty，不新增历史落盘。见[生命周期报告](phase3-lifecycle-regression.md)。 |
| U10 未测性能 | v25 U10=A 仅接受已量化 Windows 差异。P1/P2 退化不稳定，P3 单屏快照 p50 约增加 25%～38%；Desktop 整机端到端及长期真实 TUI NOT_RUN。 | 不宣称整机性能等价；遇实际性能不适切回默认 Alacritty，保留补测计划。 |
| 其他环境待测试 | Debian 10/Linux 基线与完整 agent 链接、Linux agent 包、macOS 双架构原生运行与可信 XCFramework、签名公证、真实新新/新旧设备互操作、移动端/适用平台/WSL 覆盖待测试。 | Windows 范围外不作通过承诺；按 v16 待用户安排环境后重启测试。 |

### 实际发布动作（均待独立确认）

| 动作 | 确认内容及当前限制 |
|---|---|
| commit | 确认拟提交的变更范围、版本及发布说明；当前未提交。 |
| push | 确认远端与目标分支及权限；当前未推送。 |
| tag | 确认版本/tag 及与提交的对应关系；当前未打 tag。 |
| 正式构建 | 确认 Windows x64 feature-off/on 构建配置、固定 native 输入、notices/SBOM、实际包体及 import library 随包建议；本次不重跑构建、不触发正式 CI。 |
| 签名/公证 | 当前环境无签名、公证凭据；如发布范围需要，须另行确认并具备相应环境/凭据，不得 AFK 执行。 |
| 安装包发布 | 确认稳定与实验渠道、目标版本、包体和发布说明，披露上述已接受缺口和回退方法。当前无远端发布凭据，不得 AFK 上传或发布。 |

这些动作每项仍须独立确认。本次不执行任何动作，不读取凭据，不新增签署要求。实际发布如遇未经接受的合同违反、安全问题或包体核验失败，应停止执行并另行处理。

### T5.1 用户确认选项（建议）

- **按上述范围确认发布**：确认 Windows x64 稳定/实验渠道范围、已接受开放缺口及回退方式。实际动作按上表独立确认。
- **暂缓发布**：保留 completed-with-gaps 收口事实及全部证据，T5.1 不勾选，待后续决定。
- **有条件发布（注明条件）**：列明渠道、产物、待补测试或材料等条件，满足后再执行获准发布动作。

本包仅供独立确认，未选择任何发布选项。v26 不构成发布授权，既有 v25 签署仅适用于许可证材料；T5.1 仍待用户独立确认。

## v31 用户决定记录（2026-12-08）：暂缓发布

- **答复原文与选项**：「暂缓发布，按 completed-with-gaps 收口本目标（推荐）」。2026-12-08 用户 v31 答复 T5.1 发布独立确认阻断问题，结构化选择 `defer-release`，即[发布确认包](phase4-t51-release-confirmation.md) §3 选项 2（暂缓发布），为本次被选项。
- **TIMEOUT_DEFAULT**：超时应用展示默认选项，按目标规则与用户主动选择同等处理；此为现有权限内任务决策，不替代本人签署、不构成发布授权，不新增签署要求。
- **决定效力与后续**：本目标按 **completed-with-gaps** 收口；T5.1 保持未勾选，发布门槛保留开放、不计发布通过，未发布，T5.2 未开始。未来实际发布仍须独立确认，并具备相应签名/发布凭据与环境；发布确认包 §4 执行确认边界继续适用，不授权 commit、push、tag、正式构建、签名、公证、正式 CI 或安装包发布。
- **v26 事实与开放缺口保持**：Windows 测试按 `accept-gaps` 以 completed-with-gaps 收口，v16「Windows 测试完毕」前提按该口径已满足；T4.2/T4.4 未勾选，G9/Phase 3、G10/Phase 4 带缺口收口，T4.3 已勾选（v25 U10=A）。v26 已接受开放缺口与本包全部既有缺口继续保留开放、不计通过，其他环境保持待测试，不改判原统计或失败证据。
- **不变约束**：默认 Alacritty、Ghostty 实验 opt-in 且 feature 默认关闭；系统 PTY 保留；500/2000/200k 留存策略、固定 Ghostty 1.0.2 源码路线、无新增输出/输入历史落盘保持；v19 八项例外不扩大，v20 六条几何严格 RED 不计通过。

原「T5.1 发布独立确认（v26 后进入待确认）」小节、旧结论及原选项完整保留为历史口径；当前发布决定以本节及发布确认包 §8 为准。本次仅同步四份 Markdown，未执行发布、commit/push/tag、构建、签名、公证或正式 CI，未读写用户真实 Data。

## v32 用户决定记录（2026-12-08）：撤销其他系统与缓做门禁事项

- **答复原文**（sourceRevision=32）：「按 Windows 当前版本测试即可，汇总测试情况，其他系统和缓做门禁事项均可撤销不做了，Windows 冒烟完毕即收尾」。
- **测试范围**：仅 Windows 当前版本。Windows 实装冒烟七项功能 7/7 PASS，off/on 安装、应用正常退出、卸载与稳定 off 恢复的真实退出码均 0，冒烟完毕。
- **撤销事项**：§5 的 Linux/Debian 10、macOS 双架构、真实设备和适用平台/WSL 三行，以及 T5.1 小节开放缺口表中的 T4.2 剪贴板/通知/BEL、T4.2 真实会话及图片、T4.4 恢复版真实 GUI、正式 CI、许可证上游原文、U10 未测性能（Desktop 整机端到端与长期真实 TUI）、Ghostty 宿主 origin 完整恢复证明，均由用户撤销不做，状态记为 OUT_OF_SCOPE，不再作为待办。历史行保留。
- **保留**：v19 八项文档化例外、v20 六条 A3 几何严格 RED 和 origin 的 V1 安全拒绝保持原记录，不计通过。
- **发布状态**：目标按 completed-with-gaps（撤销范围）收口；T5.1 不勾选，未发布，不构成发布授权或本人签署。

汇总见 [Windows 测试汇总](windows-test-summary-v32-final.md)。本次仅同步四份 Markdown 并新建一份汇总，未重测、构建、安装，未执行发布、commit/push/tag、签名、公证或正式 CI，未读写用户真实 Data。
