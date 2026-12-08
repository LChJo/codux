# Phase 2 v20 用户决策与带缺口收口

日期：2026-12-07。决策来源：v20 阻断问题答复（sourceRevision 22）。

## 1. 用户决定

原文：

> 六项全部 c，并批准按已知开放缺口继续 Windows 测试与发布准备（推荐）

六项均选择 c，即保留原合同与开放缺口。六条严格 RED 不计为通过，不新增合同例外。v19 选项 a 的八项实验后端例外不扩大。Ghostty 实验后端不计几何等价；需要精确几何时使用默认 Alacritty。不得虚构 cell 或改写 TUI 字节。

用户批准按这些已知开放缺口继续 Windows 测试与发布准备。这是任务决策，不是发布授权或本人签署。

## 2. T2.6 验收与收口

[tasks.md](tasks.md) T2.6 既有验收原文明确规定：

> 其余合同违反项清零，A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 仍开放，不凭 Core 通过判为几何等价。

本次沿用该口径，以 completed-with-gaps 收口并勾选 T2.6。除六项保留的几何缺口外，既有差分范围内其余合同违反项已清零。证据及其限定如下。

| 验收项 | 现行结论 | 证据 |
|---|---|---|
| 差分报告归档 | 已归档；保留历史 RED、原分类与后继修订 | [语料差分报告](phase2-corpus-diff.md) |
| v19 选项 a（八项） | A1 三项、V2 两项、A3.3、A3.10 和 A3.12 按修订后的精确判据验证。仅为实验 Ghostty 的文档化差异或有限恢复限制，现象未修复 | [逐项修订](phase2-contract-revision-option-a.md)；[独立复审](phase2-contract-revision-rereview.md)：ACCEPTED_WITH_LIMITS，无 blocking finding |
| 留存与安全拒绝 | V1 已修复；P1-2 候选不一致时安装前安全拒绝，保留原画面。不得视为跨引擎长历史完整恢复通过 | [留存复审](phase2-retention-rereview.md)：ACCEPTED，仅限分类、披露及台账纠正；A1/V2 后续按 v19 修订 |
| A2、A3.9 | A2 既有接受记录不变；A3.9 紧边界文字覆盖已修复，完整与可见 keyframe 两个断言通过 | [语料差分](phase2-corpus-diff.md)；[A3 修复报告](phase2-emoji-a3-fix.md) |
| Desktop feature-on 四条既有失败夹具 | 四条全部 RED→GREEN，实际 Ghostty 与默认 Desktop 均 341/0/0（exit 0）；保留原测试名和 feature-off 断言 | [Desktop 专项](phase3-feature-on-desktop-integration.md) |
| A3 六条严格几何差分 | 0 passed / 6 failed / 0 ignored，exit 1（修复链前后相同）。合同内生产修复 0 项，新增例外 0 项 | [几何责任层分类](phase2-emoji-a3-geometry-fix.md)；独立只读复审 ACCEPTED_WITH_LIMITS，无 blocking finding（`work_result:partner_run:action_abb34fe1-6ff7-43ae-b333-3db3387f92f1:COMPLETED`） |

A3.10 和 A3.12 的安全拒绝证据仅限 Core 原语判据。真实设备恢复仍待专项验证。Core feature-on 257/0/0、feature-off 152/0/0、runtime-live 340/0/1（仅 1 项既有 ignored）是既有普通回归证据，不能抵消六条独立严格 RED。几何链的 Desktop runner 含并行专项四夹具；四夹具通过归 Desktop 专项，不重复计算。

### 六条开放几何缺口

| 项目 | 责任层与已知影响 | v20 决策与状态 |
|---|---|---|
| A3.2 国旗 RI 宽度 | native 宽度/聚类；光标列 6/10 | c，保留原合同；严格 RED，开放，不计通过 |
| A3.4 绝对列编辑 | native 宽度与 ICH/DCH/覆盖；相同绝对 CUP 可能编辑不同字符 | c，保留原合同；严格 RED，开放，不计通过 |
| A3.5 表格边框错列 | native 顺序排版；右边框列 7/9 | c，保留原合同；严格 RED，开放，不计通过 |
| A3.6 reflow 行/光标 | native reflow/宽度；总行数、wrap 和光标不同 | c，保留原合同；严格 RED，开放，不计通过 |
| A3.8 keyframe 绝对 CUP 命中宽 cell 延续列 | native 宽度、共享绝对 CUP 与共同 DTO spacer 投影；续写可能清除原 RI | c，保留原合同；严格 RED，开放，不计通过 |
| A3.11 baseline 宽区列差异 | native 宽度；Q 列 7/9，与 A3.12 源分界问题不同 | c，保留原合同；严格 RED，开放，不计通过 |

以上差异不属于 v19 选项 a 的八项例外。要求精确几何时使用默认 Alacritty，Ghostty 不宣称几何等价。

## 3. G8 与 Phase 2 放行

[缺口台账 §G8](implementation-gaps.md) 的放行条件为 T2.1–T2.7 各自验收：既有测试按修订后合同通过、差分报告归档、可接受差异清单经评审、其余合同违反项清零。按既有 T2.6 口径及 v20 决策，六条几何 RED 随阶段收口保留为开放缺口。因此 G8、Phase 2 均以 completed-with-gaps 收口，不是全绿或几何等价通过。

T2.1–T2.5 和 T2.7 已在各自 Windows 验收范围内勾选，证据见 [tasks.md](tasks.md)：

- T2.1：[FFI 层](phase2-ffi-layer.md)，固定 DLL、版本及缺库回退。
- T2.2：[核心引擎](phase2-engine-core.md)，feed、resize 和快照。
- T2.3：[查询应答与事件](phase2-responder-events.md)，含 replay 和 effects 白名单。
- T2.4：[keyframe/baseline 恢复](phase2-keyframe-recovery.md)，保留安全拒绝限制。
- T2.5：[拦截层](phase2-interception.md)，OSC 133/1337 及共享拦截。
- T2.7：[ConPTY/resize 专项](phase2-conpty-resize.md)，仅 Windows vendored PowerShell 范围通过。Vim、tmux、旧 Win10 及其他适用平台仍待测试。

T2.6 已按上述既有验收口径收口。由此解锁 T4.1 的 Windows 跨引擎组合矩阵，随后推进 T4.2/T4.3、Windows 测试及发布准备。T4.1–T4.4、T5.1 和 T5.2 均仍开放，须按各自验收推进。T3.6/G9/Phase 3 未关闭；真实负载、适用设备和平台等剩余验证不计通过。移动端矩阵及真实设备测试保留待测试。

## 4. 不变门槛

- Alacritty 为默认 VT 仿真后端，原行为及精确留存保证不变。Ghostty 为实验后端，feature 默认关闭。
- 保留系统 PTY、500/2000/200k 配置策略、Windows no-pull；固定 libghostty 1.0.2 源码离线交叉构建路线，Windows 交付 DLL 与 import library。
- 不新增输出或输入历史落盘，不扩大 v19 例外，不更改现行合同和测试判据。方案 B 的通用 D8/E1/E2/E5 仍 gated off。
- U10 性能接受须待 T4.3 实测后由用户另行决策，不凭本次收口放行。
- G3（Debian 10/Linux 基线及完整 agent 链接）、G5（macOS 双架构原生运行及可信 XCFramework）和 G9（真实新新/新旧设备互操作、适用平台/WSL 等）保持待测试，而非通过。用户安排环境后重启测试。真实 Windows TUI、IME、字体、选择/复制、连续编辑与 resize、真实宿主/客户端恢复仍须按后续任务验证。
- 发布仍须 Windows 环境测试完毕后按 v16 条件性批准，并经 T5.1 独立确认实际发布执行。本次收口不构成发布授权或本人签署。

本次仅更新三份 Markdown 台账，复用已验收证据。未修改代码、测试、判据、native 版本与留存策略，未重跑全量测试，未提交、推送或发布。
