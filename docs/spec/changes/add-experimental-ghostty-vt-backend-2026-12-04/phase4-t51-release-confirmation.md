# T5.1 发布独立确认提交包

日期：2026-12-08（Asia/Shanghai）。交付类型：单一发布决策材料，非发布产物。

> **2026-12-08 v31 决定更新**：用户已选择「暂缓发布」（defer-release，超时默认按用户选择同等处理），本目标按 completed-with-gaps 收口；T5.1 不勾选、发布门槛保留开放，未发布，不构成发布授权或本人签署。以下 USER_APPROVAL 引文及原决策材料保留历史口径，当前决定详见 §8，§4 执行确认边界继续适用。

> **2026-12-08 v32 决定更新**：用户决定测试仅按 Windows 当前版本，其他系统与缓做门禁事项撤销不做（OUT_OF_SCOPE），目标按 completed-with-gaps（撤销范围）收口。§6 开放缺口清单中的对应项按此更新，行内容保留历史；当前状态见 §9 与 [Windows 测试汇总](windows-test-summary-v32-final.md)。T5.1 仍未勾选，未发布，不构成发布授权。

> **USER_APPROVAL：待用户独立确认。** 本包交由宿主在目标收口时呈交发布批准卡，不在本 Work 中代选或执行。Windows 测试为 **completed-with-gaps**，不是全部通过；T5.1 未勾选、尚未获得实际发布授权。本包不构成本人签署，v27 超时回退不构成批准。v25 的许可证材料签署仅适用于其原范围，不是发布签署；不新增签署要求。

## 1. 结论先行

- **可行性**：libghostty 是 VT 仿真库，**不能替换系统 PTY**。已实施方案为「保留系统 PTY + 双 VT 仿真后端」：Alacritty 默认、Ghostty 实验，`ghostty-vt` feature 默认关闭，Ghostty 经设置 opt-in。
- **设置合同**：`terminalVtBackend` 持久化用户偏好，仅影响新建实例，不热切换已有 pane/PTY，不重启现有会话；偏好与实际后端分开报告，后端字段不上 wire。默认 Alacritty 的原行为、精确留存和 origin 证明保证不变。
- **实施验收**：实施与分阶段验收已按确认 Spec 及用户后续决定完成当前 Windows 范围的收口；不表示全部任务或跨平台测试均 PASS。T2.6/G8/Phase 2（v20）、G9/Phase 3、G10/Phase 4（v26）为 completed-with-gaps，开放子缺口保留、不计通过。
- **Windows 前提**：用户 v26 选择 `accept-gaps`，接受剩余 Windows 缺口，Windows 测试以 completed-with-gaps 收口。v16「Windows 测试完毕即批准发布」的测试前提按此口径满足，但不替代 T5.1 独立确认，不自动授权实际发布动作。
- **当前决策边界**：T4.3 按 v25 U10=A 接受已量化差异并已勾选；T4.2/T4.4、T3.6、T5.1 仍未勾选，T5.2 未开始。本包将建议范围、证据、缺口和选项集中供用户确认，未执行发布。

依据：[任务台账](tasks.md) 顶部 v26 精确验收横幅及 Phase 2–5；[缺口台账](implementation-gaps.md) §0 v26 决定记录、§3–4；[原决策包](phase4-user-decision-pack.md) 文末「T5.1 发布独立确认（v26 后进入待确认）」。

## 2. 建议发布范围（待确认）

| 范围 | 建议及限制 |
|---|---|
| 平台与格式 | 仅 **Windows x64 NSIS**，不将 Linux/macOS/移动端或真实设备待测项计为通过或纳入本次发布承诺。 |
| 稳定渠道 | feature off，保持 Alacritty 默认与原行为，不含 Ghostty native 材料。 |
| 实验渠道 | feature on，默认仍 Alacritty；Ghostty 仅经设置 opt-in。切换仅影响新建实例、不重启或热切换已有会话，不转正 Ghostty、不移除 Alacritty。 |
| notices/SBOM | 两渠道均随包提供；披露许可证原文缺失与清单级核验限制，不声称完成上游核验或法律合规。 |
| 已接受缺口 | 第 6 节开放缺口随包披露，保留开放、不计通过。不得把阶段收口写成全量测试通过。 |
| 安全回退 | 要求精确几何或完整恢复时使用默认 Alacritty。设置切回只影响新建实例，已运行实例自然结束；必要时停发实验构建，稳定 feature-off 路线保留。 |

### import library 特别说明：建议不等于现有包体事实

[正式构建报告](phase4-windows-release-smoke.md) §5 的实际包体结果为：

- **现有 feature-on 正式 NSIS 包已核验含固定 Ghostty 1.0.2 DLL**；feature-off 包无 Ghostty native 材料。
- **两套安装包均不含 import library**。on 包 DLL 的存在不能证明 import library 随包，更不能证明运行中的实例使用 Ghostty。
- 实验包随包提供固定 **Ghostty 1.0.2 DLL + COFF import library** 是原决策包提出的**待确认发布建议**。[打包报告](phase4-packaging-windows.md) 将 import library 留作构建材料、不入安装包。若用户确认随包建议，仍需另行确认相关实现/正式构建及实际包体核验；本 Work 不改包、不改打包实现或 Spec，不能宣称现有包已满足该建议。

### 不变约束

系统 PTY 保留；500/2000/200k 逻辑留存策略不变；固定 Ghostty 1.0.2 源码离线交叉构建路线不变；无新增输出/输入历史落盘；v19 八项实验例外不扩大；v20 六条严格几何 RED 保留，不计几何等价。不虚构 cell，不改写 TUI 字节，不伪造 origin proof 或恢复成功。

## 3. 三项用户选择（均未代选）

供宿主按 **USER_APPROVAL** 合同呈交批准卡；必须以用户的真实选择收口，不以超时回退推定发布批准。

1. **按上述范围确认发布**：确认第 2 节 Windows x64 稳定/实验双渠道建议、import library 待确认建议及第 6 节已披露开放缺口与回退方式。范围确认不等于执行授权，实际动作仍按第 4 节逐项独立确认。
2. **暂缓发布**：保留 Windows completed-with-gaps 收口事实和全部证据，T5.1 不勾选，不执行发布，待后续决定。
3. **有条件发布（注明条件）**：请列明渠道、产物、import library 处置、待补测试/材料及其他条件；条件满足并取得对应动作确认后才能执行获准动作。

本包不记录已选择的选项，不宣布 T5.1 通过，不把许可证用户签署或 v16/v26 条件性决定扩张为发布授权。

## 4. 确认范围 ≠ 执行发布

| 实际动作 | 独立确认内容与当前边界 |
|---|---|
| commit | 拟提交文件、变更范围、版本与发布说明逐项核对并独立确认；本 Work 未提交、未暂存。 |
| push | 目标远端、分支和权限独立确认；本 Work 未推送。 |
| tag | tag/版本及对应提交独立确认；本 Work 未打 tag。 |
| 正式构建 | Windows x64 off/on 配置、固定 native 输入、notices/SBOM、import library 处置与最终包体核验独立确认；本 Work 不构建、不触发正式 CI。历史成功构建不替代未来发布包体核验。 |
| 签名/公证 | 当前缺凭据及相应环境；如需执行，须另行具备凭据/环境并独立确认，**不可 AFK**。不读取或索取凭据内容用于本包。 |
| 安装包发布 | 稳定/实验渠道、目标版本、包体身份、发布说明及远端权限独立确认；当前无远端发布凭据，**不可 AFK** 上传或发布。 |

本 Work 不执行上述任何动作，不因填写本包而扩大权限或新增签署要求。实际执行如发现未经接受的合同违反、安全问题或包体核验失败，应停止并另行处理。

## 5. 已验收结果摘要（以 Windows 为准）

### 5.1 阶段状态与证据对应

下表是对既有报告的只读核验与引用，**本 Work 未重跑产品测试、安装或构建**，不将历史回执冒充本轮实测。

| 项目 | 已有结果及范围限制 | 对应材料/运行证据入口 |
|---|---|---|
| Phase 0/1 与双 VT 接入 | 路线 A、固定 vt-1.0.2 已定案；Alacritty 抽象重构按 Windows-only 范围验收。T1.3 三库 472 passed、桌面 binary 319 passed、修复后的 agent PTY smoke exit 0；历史失败及既有 ignored 保留，不重复累计。 | [tasks.md](tasks.md) T0.6、T1.3；[implementation-gaps.md](implementation-gaps.md) §0、§4 所引回归报告。 |
| Phase 2 | FFI、核心、查询应答、keyframe、拦截及 Windows ConPTY 的已验子项保留；T2.6/G8/Phase 2 completed-with-gaps，六条 A3 几何 RED 不计通过。 | [tasks.md](tasks.md) Phase 2 各任务及 v20 收口记录链接；[implementation-gaps.md](implementation-gaps.md) §4。 |
| Phase 3/矩阵 | 设置持久化、UI、创建路径与诊断已有 Windows 验收；G9/Phase 3 按 v26 带缺口收口，T3.6 完整 D5 未完成；T4.1 按 v23 Windows completed-with-gaps，Ghostty origin 安全拒绝不计完整恢复。 | [tasks.md](tasks.md) Phase 3、T4.1；[implementation-gaps.md](implementation-gaps.md) §0、§3–4。 |
| Windows release/NSIS | off/on release 构建 exit 0（4m41s/3m31s）；NSIS 3.12 正式打包、7z 实际解包与逐文件哈希核验均 exit 0；payload 为 529/541 文件，SBOM 为 882/888 项。on 含固定 DLL，两个包均无 import library。 | [正式构建报告](phase4-windows-release-smoke.md) §1、§5；历史日志 `target/t44-release-smoke/` 的 `build-{off,on}`、`package-{off,on}`、`extract-{off,on}`、`check-package-{off,on}` 配对日志与退出码。 |
| 真机安装/卸载与恢复 | 首轮安装、布局、正常关闭、卸载及稳定恢复有实测；首次 off 启动驱动 exit 1（焦点断言），随后窗口回读正常，不能省略失败。恢复不是原二进制逐字节回滚；原应用关闭真实退出码 UNKNOWN 保留。 | [真机实装冒烟报告](phase4-windows-real-install-smoke.md) §1、§4–6；`target/t44-real-install-smoke/final-status.json` 及同名命令/退出码/日志。 |
| 七项实装功能 | 第三轮 **7 PASS / 0 NOT_RUN / 0 RED**：off echo、on 缺省实际 Alacritty、UI 切 Ghostty并保存、新建实际 Ghostty、诊断表面、Ghostty echo、切回后新建实际 Alacritty。由 live screen 诊断、实例身份、模块变化与 WGC 图像交叉证明，不凭偏好/DLL 存在推断。该轮未诱发失败回退，不声称重测该分支。 | [实装功能第三轮报告](phase4-windows-real-install-functional-r2.md) §1–2；`target/t44-real-install-functional-r2/` 的七组 `check-<id>.command/.exit/.log`（均真实 0）、`final-status.json`、`visual-observations-hashed.json`。 |
| 第三轮收尾 | off/on 安装、应用正常退出、卸载及稳定 off 恢复安装目标真实退出码均 0；529/541 文件匹配，卸载残留清单空，稳定恢复 529 文件/登记/快捷方式通过。594 个用户 Data 文件元数据差异 0 是历史报告观察，不是内容哈希审计或本 Work 读取所得。恢复版 GUI 仍 NOT_RUN。 | [实装功能第三轮报告](phase4-windows-real-install-functional-r2.md) §4–6；`*-process-exit.json`、`data-diff.json`、`final-state.json`。 |
| T4.3/U10 | 原 18 组基准 exit 0，选项 B 补测 Core 60/60 exit 0；v25 U10=A 已接受限定 Windows 差异，T4.3 已勾选。100 屏图片压力 5/5、真实 CLI 本地帮助 20 子场景通过，不替代长期真实会话。 | [性能对比报告](phase4-performance-comparison.md) §6–7；[选项 B 补测](phase4-u10-option-b-supplement.md)；[原决策包](phase4-user-decision-pack.md) §1、§7。 |
| Phase 4/Windows 总收口 | T4.2 十二场景 2 PASS/2 PARTIAL/1 DIFFERENCE/7 NOT_RUN，0 新增产品 RED；T4.2/T4.4 未勾选，G10/Phase 4 及 Windows 按 v26 completed-with-gaps 收口，T5.1 待确认。 | [tasks.md](tasks.md) v26 横幅及 T4.2–T5.1；[implementation-gaps.md](implementation-gaps.md) §0 v26；[原决策包](phase4-user-decision-pack.md) 文末 T5.1。 |

### 5.2 材料存在性、一致性与历史口径

本 Work 已只读核对全部七份指定材料：`phase4-user-decision-pack.md`、`implementation-gaps.md`、`tasks.md`、`phase4-windows-release-smoke.md`、`phase4-windows-real-install-smoke.md`、`phase4-windows-real-install-functional-r2.md`、`phase4-performance-comparison.md`，均存在。当前阶段状态以 v26 台账和决策包文末为准，U10 以性能报告 §7 的 v25 决定为准；历史材料未改写。

需明确区分的时间差异，不隐瞒或倒写：

- 正式构建报告记录当时安装尚未执行、U10 待决定；后续真机实装与第三轮功能报告补足对应结果，v25/v26 更新当前决定。它的旧统计不是现在全部待测的依据。
- 首轮实装报告中的七项功能 NOT_RUN 已有第三轮 7 PASS 的新证据；首轮失败仍保留，不倒写为从未失败。七项功能无需再以 UIA 根节点为由一概要求新用户/VM，恢复版真实 GUI 的离线安全条件则仍未解除。
- 首轮恢复 CLI 真实退出码 UNKNOWN，后续台账与第三轮报告引用补取的真实 exit 0；这不改变**原应用历史关闭退出码 UNKNOWN**，也不证明恢复版 GUI 通过。
- 第三轮报告仍保留当时「T5.1 条件未达/G10 开放/真实负载待测」文字；v26 仅将 Windows 前提及阶段状态改为 completed-with-gaps，不把未测项改判 PASS。
- 性能原始基线的 10 屏 RSS 为 −53.7%（历史 A/G=500/131 行），已接受的**等历史 131 行**组为 −53.3%；本包引用后者，不能混淆条件。补测报告当时「U10 待复审」已由性能报告 §7 v25=A 更新。
- 许可证旧「81 项例外待复核」已被逐项复核结果更新；当前严格 6 闭合/72 开放/3 无声明单列。用户材料签署已收口，不等于取得全部上游原文。
- 包体事实与建议一致地分开：on 已有 DLL，两包无 import library；随包 import library 仍为待确认建议，未发现可据以宣称现包已满足的材料。

本次一致性结论只覆盖文件记录与当前决定的整合，不是重新核验安装包二进制、重新执行产品验收或法律合规审查。

## 6. 开放缺口清单：均保留开放、不计通过

已接受 Windows 缺口仅允许按约定收口和继续准备，不消除缺口。其他环境按 v16 延后，不阻断本包提交；不得因本包完成而自动关闭。每项解除仍需满足原判据并留存新证据。

| 缺口 | 当前事实、影响与回退 | 解除所需（决策/材料/环境/凭据） |
|---|---|---|
| T5.1 批准及执行凭据 | USER_APPROVAL 待用户独立确认；T5.1 未勾选、未发布。签名/远端发布缺凭据，不可 AFK。 | 用户真实选择第 3 节选项；逐项独立确认实际动作，提供或安排安全可用的签名/发布环境、目标与凭据。范围确认不自动授予执行权限。 |
| 其他环境 | Debian 10/Linux 基线、完整 agent 链接与 Linux agent 包；macOS arm64/x86_64 双架构原生运行与可信 XCFramework、签名公证；真实新新/新旧设备互操作、移动端/适用平台/WSL 均待测试。不能宣称跨平台通过。v16 已批准延后。 | 用户安排获准基线机/容器、双架构原生环境与 SDK/可信固定材料、设备/远端权限，签名公证环境与凭据另行确认，再按原矩阵重启测试。 |
| Rust 许可证上游原文 | 81 项例外严格口径 **6 闭合/72 开放**，72=68 需上游原文＋4 辅助证据；另 **3 无声明**单列、不推断。v25 brycen 的用户材料签署不替代上游核验，不代表法律合规或最终链接清单通过。 | 提供对应版本/tag/commit 的可核验上游原文或上游书面确认；4 项辅助补强、3 项保持声明事实并核验适用关系。按原清单复核，不用其他包同名许可证替代。 |
| uucode 引用原文 | 两份原文 `licenses/LICENSE_Bjoern_Hoehrmann`、`licenses/LICENSE_unicode` 缺失；包中已有 `LICENSE.md` 不能代替。与 Rust 分栏，不合并计数。 | 用户提供固定来源的可核验原文，或另行授权取得；核验适用关系、notices/SBOM 及实际包体。本 Work 不下载。 |
| 恢复版真实 GUI/历史退出码 | 恢复版 GUI **NOT_RUN**：真实 Data 开启 update/remote，离线安全方案未定；**原应用历史关闭退出码 UNKNOWN**。后续恢复 CLI 真实 0 不替代 GUI，不能补造旧进程退出码。 | 用户确认离线安全方案（如隔离用户/VM 或获准临时设置方案）并提供可观察 GUI 环境。历史 UNKNOWN 保留，除非取得原始可信退出证据；新测试不倒写旧值。本 Work 不读写真实 Data。 |
| 正式 CI | **NOT_RUN**，feature-on job 仍为草案。本机 release/NSIS 通过不等于正式 CI 全绿。 | 用户授权正式/外部 CI 执行并具备 runner、固定离线材料及所需权限；归档实际 off/on 结果，失败不得跳过或伪记通过。 |
| T4.2 观察门 | 总计 **2 PASS/2 PARTIAL/1 DIFFERENCE/7 NOT_RUN**，0 新增产品 RED。OSC52/选区两项回读 error5，根因 **UNDETERMINED**、DRIVER_LIMITATION（非产品 RED）；通知 **NOT_PROVEN**：143 帧判读不能排除 HWND 外系统 toast；BEL **NOT_RUN**。不承诺效果有效。 | 获准通道实际合成 marker 回读或用户可核验回读；toast 可见观察表面与真实前台归属/发送时序；可靠音频观察。不得读取无关剪贴板文本、绕权或以消息发送成功冒充效果通过。 |
| T4.2 真实会话/远端图片 | 七项 NOT_RUN：Claude Code alt-screen handoff、Codex 标题 spinner/OSC 9;4、DEC 2026/2031、kitty nvim/helix、IME、WSL/SSH/agent、U14 wrapper（含相关 Kimi/zsh 环境）。远端图片仍 NOT_RUN，复杂 TUI 连续编辑/reflow 未证。场景 3/10 PASS、5/9 PARTIAL、8 DIFFERENCE；局部图片/字体通过不升级完整场景。 | 用户提供真实 CLI 凭据、TUI/编辑器安装材料或另行下载授权、IME 与 WSL/SSH/agent/远端离线目标及权限，按原场景补测。需要可靠几何/交互优先用默认 Alacritty，实际效果仍须验证。 |
| 六条 A3 几何严格 RED | **A3.2** 国旗 RI 宽度、**A3.4** 绝对列编辑、**A3.5** 表格边框错列、**A3.6** reflow 行/光标、**A3.8** keyframe 绝对 CUP 命中宽 cell 延续列、**A3.11** baseline 宽区列差异。严格结果 **0/6（原记录 0/6/0），exit 1**；v20 全选 c，保留原合同，不计几何等价，不扩大 v19 八项例外。 | 当前无自动解除：保留开放。若后续用户授权解决路线，须按原合同取得六项严格通过证据；不虚构 cell、不改写 TUI 字节。要求精确几何时使用默认 Alacritty。 |
| Ghostty 宿主 origin 恢复 | 固定 1.0.2 的完整 origin 证明未获得；adapter 保守 false、V1 安全拒绝为 v23 接受的合格保护行为，**完整恢复未证**。不把独立 live/viewport 通过计作恢复成功。 | 用户另行授权原证明缺口的调查/解决路线，具备可验证的完整起点/驱逐证据并按原恢复判据补测；未具备前维持拒绝、原状态和有界重试。要求完整恢复用默认 Alacritty。 |
| G9/T3.6 完整 D5 生命周期 | G9/Phase 3 completed-with-gaps，T3.6 未勾选。已有布局/身份、创建时引擎与独立内存 replay 证据不代表全部产品场景或真实设备恢复；旧磁盘 marker RED 保留，现合同不要求跨进程输出历史。 | 用户提供完整产品/真实设备/适用平台环境及权限，按 D5 清单补齐原判据；保持不新增输出/输入历史落盘，不以磁盘 replay 作为已修复事实。 |
| 性能未测项与接受范围 | **Desktop 整机端到端＋长期真实 TUI NOT_RUN**。U10=A 仅接受已量化 Windows 差异：等历史 131 行时 RSS 1/10/100 终端分别 **−19.1%/−53.3%/−66.1%**；P1 单屏吞吐、P2 十屏快照 p95 退化不稳定；P3 单屏快照 p50 **+25%～38%**。100 屏 native 图片 5/5、真实 CLI 帮助 20 子场景通过不证明整机性能等价，不作统计显著性承诺。 | 用户安排可验证的隔离采样环境及不新增历史落盘的整机测量入口，提供长期真实 TUI 环境/权限后补测；是否追加接受须另行决策。实际性能不适可切回默认 Alacritty。 |

> **v32 撤销批注（2026-12-08）**：上表保留历史。按用户 v32 决定，下列项已撤销不做（OUT_OF_SCOPE）：`其他环境` 整行；`Rust 许可证上游原文` 与 `uucode 引用原文` 的上游原文核验；`恢复版真实 GUI/历史退出码` 中的恢复版真实 GUI（原应用历史关闭退出码 UNKNOWN 保留）；`正式 CI`；`T4.2 观察门`；`T4.2 真实会话/远端图片`；`性能未测项与接受范围` 中的 Desktop 整机端到端与长期真实 TUI；`Ghostty 宿主 origin 恢复` 的完整恢复证明（V1 安全拒绝保留）。`T5.1 批准及执行凭据`、`六条 A3 几何严格 RED` 与 `G9/T3.6 完整 D5 生命周期` 不在撤销范围，保持原记录。

来源：[缺口台账](implementation-gaps.md) §0 v26、§3–4；[原决策包](phase4-user-decision-pack.md) §2、§5–7、文末 T5.1；[性能报告](phase4-performance-comparison.md) §7；[实装功能第三轮报告](phase4-windows-real-install-functional-r2.md) §4–5。六条 RED 和 origin 缺口均不因 Windows 带缺口收口改判。

## 7. 边界、自检与下一步

### 本 Work 的边界

- **仅新建本 Markdown**：`docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/phase4-t51-release-confirmation.md`。不修改任何既有文件（包括 tasks.md、implementation-gaps.md、phase4-user-decision-pack.md、产品代码/测试/构建/CI/Spec），不勾选 T5.1。
- 离线、不下载；不读写用户真实 Data，不启动产品或操作安装，不读取凭据。历史报告中的 Data 元数据观察只作为引用，不在本 Work 重做。
- **未执行任何发布/commit/push/tag/构建/签名**，未执行公证或正式 CI。历史构建与测试结果属于既有回执，不属于本 Work 的执行动作。

### 写后自检及验收对应

自检只检查交付文档，不声称验证方接受或产品全量通过。运行结果在本 Work 回执中呈交，不另建日志文件。

| 验收项 | 可运行检查及对应内容 |
|---|---|
| FILE_EXISTS | 指定相对路径为文件。 |
| BODY_PRESENT | UTF-8 可读、正文非空，七个主章节齐全。 |
| 内容完整 | 第 1–7 节逐项检查可行性、建议范围、三选项、独立执行确认、验收回执、全部开放缺口与解除所需、边界与下一步。 |
| 一致性 | 对七份指定材料核对当前状态、七项实装 7 PASS、T4.2 计数、许可证分类和 U10 数字；按第 5.2 节区分历史与当前口径。 |
| 包体不夸大 | 第 2 节明确 on 包 DLL 已有、两套均无 import library、随包仅待确认建议；本 Work 不重验包体。 |
| 既有台账保持 | 写前/写后比较本目录既有顶层 Markdown 的文件数与内容 SHA-256 聚合值，另外比较七份指定材料哈希；T5.1 仍为未勾选。 |

下一步由宿主在收口时按 USER_APPROVAL 呈交本包，等待用户 T5.1 真实选择。选择确认范围或有条件发布后，也只可在条件、凭据/环境/材料及各动作独立确认均满足时执行获准动作；选择暂缓则保留全部收口事实与缺口。缺少真实确认前不自动发布，不把 v27 超时回退解释为批准，不把本包交付完成解释为 T5.1 发布完成。

## 8. v31 用户决定记录（2026-12-08）：暂缓发布

- **答复原文**：「暂缓发布，按 completed-with-gaps 收口本目标（推荐）」。结构化选择：`defer-release`，对应 §3 选项 2（暂缓发布），为本次被选项。
- **来源与处理**：2026-12-08 用户 v31 答复 T5.1 发布独立确认阻断问题；答复类型为 `TIMEOUT_DEFAULT`（超时应用展示默认选项），按目标规则与用户主动选择同等处理。这是现有权限内任务决策，不替代本人签署、不构成发布授权，亦不将历史 v27 超时回退解释为发布批准。
- **决定效力**：本目标按 **completed-with-gaps** 收口；T5.1 保持未勾选，发布门槛保留开放、不计发布通过，未发布。未来实际发布仍须独立确认，并具备相应签名/发布凭据与环境；§4 执行确认边界继续适用，不因本决定授权 commit、push、tag、正式构建、签名、公证、正式 CI 或安装包发布，不新增签署要求。
- **既有收口不变**：Windows 测试按 v26 `accept-gaps` 以 completed-with-gaps 收口，v16 的「Windows 测试完毕」前提按该口径已满足；T4.2/T4.4 未勾选，G9/Phase 3、G10/Phase 4 带缺口收口，T4.3 已勾选（v25 U10=A）。v26 已接受开放缺口及 §6 全部缺口保留开放、不计通过，其他环境保持待测试。
- **不变约束**：默认 Alacritty、Ghostty 实验 opt-in 且 feature 默认关闭；系统 PTY 保留；500/2000/200k 留存策略、固定 Ghostty 1.0.2 源码路线、无新增输出/输入历史落盘均保持；v19 八项例外不扩大，v20 六条几何严格 RED 保留、不计通过。

§1–7、顶部原 USER_APPROVAL 引文及原选项均保留为历史材料；当前决定以本节为准，§4 边界继续适用。待用户未来另行确认实际发布及其凭据/环境后，再按获准范围推进；本次仅同步四份 Markdown，不改判任何既有测试或关闭缺口。

## 9. v32 用户决定记录（2026-12-08）：撤销范围与目标收口

- **答复原文**（sourceRevision=32）：「按 Windows 当前版本测试即可，汇总测试情况，其他系统和缓做门禁事项均可撤销不做了，Windows 冒烟完毕即收尾」。
- **测试范围**：仅 Windows 当前版本。Windows 实装冒烟七项功能 7/7 PASS，off/on 安装、应用正常退出、卸载与稳定 off 恢复的真实退出码均 0，冒烟完毕，收口条件满足。
- **撤销效力**：§6 中的其他环境、许可证上游原文、恢复版真实 GUI、正式 CI、T4.2 观察门与真实会话/远端图片、Desktop 整机端到端与长期真实 TUI、Ghostty 宿主 origin 完整恢复证明，均由用户撤销不做，状态记为 OUT_OF_SCOPE，不再作为待办或发布门槛。历史缺口行与证据保留，不改判任何测试结果。
- **保留**：v19 八项文档化例外、v20 六条 A3 几何严格 RED（0/6/0、exit 1）和 origin 的 V1 安全拒绝保持原记录，不计通过；原应用历史关闭退出码 UNKNOWN 保留。
- **发布状态**：目标按 completed-with-gaps（撤销范围）收口；T5.1 不勾选，发布门槛不计通过，未发布，不构成发布授权或本人签署。未来实际发布仍须独立确认，并具备签名和发布凭据与环境。

汇总见 [Windows 测试汇总](windows-test-summary-v32-final.md)。本次仅同步四份 Markdown 并新建一份汇总，未重测、构建、安装，未执行发布、commit/push/tag、签名、公证或正式 CI，未读写用户真实 Data。
