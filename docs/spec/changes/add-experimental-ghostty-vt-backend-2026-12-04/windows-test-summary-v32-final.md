# Windows 测试汇总（v32 最终收口）

日期：2026-12-08（Asia/Shanghai）。测试范围：仅 Windows 当前版本。目标状态：completed-with-gaps（撤销范围）。发布状态：未发布，T5.1 未勾选，不构成发布授权。

## 1. 结论

- Windows 实装冒烟七项功能 7/7 PASS。off/on 安装、应用正常退出、卸载和稳定 off 恢复的真实退出码均为 0。Windows 冒烟已完成，收口条件满足。
- 用户 v32 决定测试仅按 Windows 当前版本进行。其他系统待测试项和缓做门禁事项已撤销不做，状态记为 OUT_OF_SCOPE，不再保留为待办。
- 本目标按 completed-with-gaps（撤销范围）收口。T5.1 未勾选，未发布。本汇总不构成发布授权或本人签署。
- v19 八项文档化例外和 v20 六条 A3 几何严格 RED 属于已定案的文档化差异，保持原记录，不计通过。要求精确几何或完整恢复时使用默认 Alacritty。

## 2. Windows 实装冒烟与七项功能

七项功能全部通过，计数为 7 PASS／0 NOT_RUN／0 RED。判定依据是 live screen 诊断、实例身份、模块变化和 WGC 图像，不依据设置偏好或 DLL 是否存在推断。

| 序号 | 功能 | 结果 |
|---|---|---|
| 1 | feature off 构建的终端 echo | PASS |
| 2 | feature on 构建的默认实际后端为 Alacritty | PASS |
| 3 | 在设置界面切到 Ghostty 并写盘保存 | PASS |
| 4 | 新建实例实际使用 Ghostty | PASS |
| 5 | 诊断报告显示实际后端 | PASS |
| 6 | Ghostty 实例的终端 echo | PASS |
| 7 | 切回后新建实例实际使用 Alacritty | PASS |

同一轮的安装与清理结果：

- off/on 安装、应用正常退出、卸载、稳定 off 恢复安装，目标真实退出码均为 0。
- 稳定 off 恢复后 529 个文件匹配，登记项和快捷方式匹配。
- 594 个用户 Data 文件的元数据差异为 0。该结论只覆盖元数据，未读取内容，未修改或删除文件。
- 最终没有残留的 Codux 进程。该轮交付自检覆盖七项状态、原始证据配对、任务勾选不变、Data 元数据差异 0、无残留实例和稳定安装登记，均通过（见报告 §6）。

来源：[实装功能第三轮报告](phase4-windows-real-install-functional-r2.md)，结构化证据 `target/t44-real-install-functional-r2/final-status.json`。

## 3. Windows 构建与包体

- feature off/on 的 release 构建均 exit 0，耗时分别为 4 分 41 秒和 3 分 31 秒。
- NSIS 3.12 正式打包、7z 实际解包和逐文件哈希核验均 exit 0。off/on 的 payload 分别为 529 和 541 个文件，SBOM 分别为 882 和 888 项。
- on 包含固定 Ghostty 1.0.2 DLL；off 包不含 Ghostty native 材料。两套安装包均不含 import library。
- 包体核验不等于正式 CI 通过。正式 CI 按 v32 撤销不做。

来源：[正式构建报告](phase4-windows-release-smoke.md) §1、§5。

## 4. T4.2 Windows 离线交互

12 个场景的计数为 2 PASS／2 PARTIAL／1 DIFFERENCE／7 NOT_RUN，新增产品 RED 为 0。

| 场景 | 结果 | 说明 |
|---|---|---|
| 场景 3 OSC 133 跳转 | PASS | 跨历史上下跳转通过 |
| 场景 10 租约过期移交 | PASS | 保留前证 |
| 场景 5 OSC 52、BEL 与通知 | PARTIAL | 真实发送已证；剪贴板回读受观察驱动限制 |
| 场景 9 内联图片 | PARTIAL | 本地显示、滚动锚定、32 图数量预算通过；远端图片未测 |
| 场景 8 字体与选区 | DIFFERENCE | Nerd Font 字形、禁合字策略、选区高亮通过；复制回读受限，六条几何 RED 不变 |
| 其余 7 个场景 | NOT_RUN | 真实 AI/TUI、编辑器、IME、WSL/SSH/agent、U14 等 |

通过子项还包括共享 OSC 1337 GUI 字节预算：105 MiB 输入，保留 21 张图片共 63 MiB，旧图按序驱逐。

剪贴板两项回读均为 error 5，根因 UNDETERMINED，分类为 DRIVER_LIMITATION，不是产品 RED。通知 NOT_PROVEN，BEL NOT_RUN。这三项和 7 个 NOT_RUN 场景按 v32 撤销不做，不再作为待办。历史记录保留。

来源：[T4.2 交互补充报告](phase4-t42-windows-interactive-supplement.md)，证据 `target/t42-windows-interactive-supplement/final-status.json`。

## 5. T4.3 性能

用户 v25 选择 U10=A，接受已量化的 Windows 差异，T4.3 已勾选。接受范围仅限实验 Ghostty 后端。

| 项目 | 结果 |
|---|---|
| 等历史 131 行对照的 RSS | 1／10／100 终端分别降低 19.1%、53.3% 和 66.1% |
| P1 单屏吞吐、P2 十屏快照 p95 | 退化方向不稳定，未稳定复现 |
| P3 单屏快照 p50 | 增加约 25%～38% |
| 100 屏图片压力 | 5/5 通过 |
| 真实 CLI 本地帮助 | 5 轮共 20 个子场景通过 |
| 基准与补测 | 18 组基准 exit 0；Core 补测 60/60 exit 0 |

Desktop 整机端到端和长期真实 TUI 原为 NOT_RUN，按 v32 撤销不做。本汇总不宣称整机性能等价。

来源：[性能对比报告](phase4-performance-comparison.md)，[选项 B 补测](phase4-u10-option-b-supplement.md)。

## 6. 已撤销事项

用户 v32 原文（2026-12-08）：「按 Windows 当前版本测试即可，汇总测试情况，其他系统和缓做门禁事项均可撤销不做了，Windows 冒烟完毕即收尾」。

以下事项状态为用户 v32 撤销不做（OUT_OF_SCOPE），不再作为待办或发布门槛：

| 类别 | 撤销项 |
|---|---|
| 其他环境 | Linux/Debian 10 基线与完整 agent 链接、Linux agent 包；macOS 双架构原生运行、可信 XCFramework、签名公证；真实新新/新旧设备互操作；移动端、适用平台、WSL 覆盖 |
| T4.2 观察门 | OSC 52 与选区剪贴板回读 error 5、通知 NOT_PROVEN、BEL NOT_RUN |
| T4.2 真实会话 | 7 个 NOT_RUN 场景 |
| T4.4 | 恢复版真实 GUI、正式 CI |
| 许可证 | 上游原文核验：Rust 68 项和 uucode 2 份 |
| 性能 | Desktop 整机端到端、长期真实 TUI |
| 恢复证明 | Ghostty 宿主 origin 完整恢复证明 |

撤销只改变这些事项的待办状态。历史测试结果不改写，未测项不改判为通过。相关缺口行和证据在各台账中保留为历史记录。

## 7. 保留的文档化限制

以下三项是已定案的文档化差异，不在 v32 撤销范围内，保持原记录：

- **v19 八项文档化例外**：范围不扩大。
- **v20 六条 A3 几何严格 RED**：A3.2 国旗 RI 宽度、A3.4 绝对列编辑、A3.5 表格边框错列、A3.6 reflow 行/光标、A3.8 keyframe 绝对 CUP 命中宽 cell 延续列、A3.11 baseline 宽区列差异。严格结果 0/6，exit 1，不计几何等价。
- **Ghostty 宿主 origin 的 V1 安全拒绝**：origin 未证时安全拒绝是合格保护行为。完整恢复证明按 v32 撤销不做，安全拒绝行为和原状态保留。

另有两条历史事实保留：原应用历史关闭退出码为 UNKNOWN；恢复版真实 GUI 未运行。这两条不因撤销而改写。

## 8. 不变约束

- 默认后端为 Alacritty。Ghostty 仅作实验后端，经设置 opt-in，`ghostty-vt` feature 默认关闭。
- 系统 PTY 保留。libghostty-vt 只替换 VT 状态引擎层。
- 留存策略为 500/2000/200k。
- 固定 Ghostty 1.0.2 源码离线交叉构建路线。
- 无新增输出或输入历史落盘。
- 设置 `terminalVtBackend` 只影响新建实例，不热切换已有会话。

## 9. 发布状态

- v26：用户接受剩余 Windows 缺口，Windows 测试按 completed-with-gaps 收口。
- v31：用户选择暂缓发布（defer-release），T5.1 未勾选。
- v32：目标按 completed-with-gaps（撤销范围）收口，其他系统与缓做门禁事项撤销不做。
- 当前未发布。T5.1 未勾选，发布门槛不计通过。本汇总和本次台账同步不构成发布授权或本人签署。未来实际发布仍须独立确认，并具备签名和发布凭据与环境。

## 10. 证据索引

| 内容 | 报告 | 结构化证据 |
|---|---|---|
| 实装冒烟七项功能 | phase4-windows-real-install-functional-r2.md | target/t44-real-install-functional-r2/final-status.json |
| 首轮真机实装 | phase4-windows-real-install-smoke.md | target/t44-real-install-smoke/final-status.json |
| 正式构建与包体 | phase4-windows-release-smoke.md | target/t44-release-smoke/ |
| T4.2 离线交互 | phase4-t42-windows-interactive-supplement.md | target/t42-windows-interactive-supplement/final-status.json |
| T4.3 性能 | phase4-performance-comparison.md、phase4-u10-option-b-supplement.md | 见报告 |
| 任务与缺口台账 | tasks.md、implementation-gaps.md | 无 |

## 11. 本次同步范围

本次只修改四份台账并新建本汇总：`tasks.md`、`implementation-gaps.md`、`phase4-user-decision-pack.md`、`phase4-t51-release-confirmation.md`。四份台账只新增 v32 横幅、决定记录和撤销批注，既有横幅、批注、缺口行、统计和复选框保留历史。

本次未重跑测试、构建或安装，未读写用户真实 Data，未执行发布、commit、push、tag、签名、公证或正式 CI。
