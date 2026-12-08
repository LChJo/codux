# T2.6 A3 几何差异责任层分类（Windows）

日期：2026-12-07。范围：Windows x64，固定 libghostty-vt 1.0.2。

**结论：六项全部定位，六项严格几何差分仍为 RED。合同内生产修复 0 项，决策材料 6 项，新增可接受差异 0 项。** A3.2/A3.4/A3.5/A3.6/A3.11 的差异已在 native 公开 ABI 边界复现；A3.8 是原生宽度与来源绝对 CUP 组合，DTO 的宽字符光标投影进一步显现差异，但投影遵循现有共同规则。没有可同时维持原网格、绝对列及原生编辑状态的安全最小修复。本轮只增加责任层探针及验证材料，不更改生产引擎或合同。

输入：[A3 原始证据](phase2-emoji-a3-evidence.md)、[差分报告](phase2-corpus-diff.md)、[A3.9 修复模式](phase2-emoji-a3-fix.md)、[选项 a](phase2-contract-revision-option-a.md)、[Spec](specs/terminal-vt-backend/spec.md) 的跨后端终端语义合同及实验后端文档化可接受差异与限制。附件结果 `work_result:partner_run:action_20406b3a-beee-4a50-807b-1f58cefbfb0f:COMPLETED` 和 `work_result:partner_run:action_ab55efa5-1ad0-4cfd-87d3-eda8275747f7:COMPLETED`。A1×3/V2×2/A3.3/A3.10/A3.12 是 v19 唯一实验例外，六项本轮差异不在其中。A2 既有接受范围不变。

## 1. 复现、严格判据与探针

日志目录：`target/t26-a3-geometry/`。`focused-before.log/.exit` 是改动前原有 A3 20/0/0、exit 0 的真实运行。原夹具检查完整字符、合法 cell、同引擎往返等，部分跨引擎几何只打印观察值；不能把这 20 项的 GREEN 当成六项几何等价。为同时保留原 256 项 Core 回归集及未放行的几何判据，本轮在其 stdout 上增加独立严格对照 `strict_geometry.py`。它读取实际 cell 坐标、cursor、totalLines 和 wrappedRows，六项逐项做相等比较，不改任何既有断言或测试名，不把不同数值设为允许值。`strict-before.log/.exit` 与 `strict-final.log/.exit` 都是 0 passed / 6 failed、exit 1；独立对照不并入 Cargo 计数，不是 ignore/skip。

新增 `ghostty_ffi::core::tests::ghostty_corpus_a3_native_geometry_probe`，位于 `crates/codux-terminal-core/src/ghostty_ffi/core.rs` 的测试模块。每次 mutation 后重新获取 grid reference，通过 `ghostty_grid_ref_cell` / `ghostty_cell_get`（WIDE）、`ghostty_grid_ref_graphemes`、row/row_get（WRAP）和 terminal_get 的 X/Y 字段读取状态，逐个断言返回成功且与 Rust FFI 的宽度、码点、wrap、光标一致。使用全屏坐标（含历史）观察 resize，不经过 Rust adapter、共享 DTO 或 ANSI 编码。A3.8/A3.11 的字节来自实际 Alacritty facade 导出的 keyframe/compact baseline。另用独立 raw grid 测试公开 DEC grapheme cluster mode 2027；不修改生产模式。探针通过仅证明读数完整、责任层可核对，不等于几何通过。

以下引用 `focused-final.log`（L 从 1 开始）。常规 facade 坐标为十进制、零基；native 日志的 grid 内部元组为十六进制 `(row,wrap,[(col,wide,codepoints)])`，raw `wide=0` 为单列，`1` 为双列头，`2` 为尾 spacer，`3` 为首 spacer。size、history、cursor 以十进制打印。引擎 0/1 分别为 Alacritty/Ghostty。所有用例为已有合成语料或其直接派生，不录制用户输入/输出。

## 2. 逐项分类表

| ID / 既有夹具（前缀 `ghostty_corpus_a3_`） | 责任层及 Windows 原始证据 | 合同内处置 / 决策材料 |
|---|---|---|
| A3.2 `sequences` | **native 宽度/聚类策略。** 两对国旗各 RI U+1F1E8、U+1F1F3、U+1F1FA、U+1F1F8。Alacritty 单列头在 1/2/3/4，R=5，cursor=6；Ghostty 头在 1/3/5/7、各双列且有尾 spacer，R=9，cursor=10（L7、257–258）。Ghostty FFI 与 raw 码点和 wide 格式完全一致。 | 开放。不能在 DTO 中把 2 改为 1：实际空间、查询、覆盖仍按原生双列处理。见 §3 A3.2。 |
| A3.4 `boundary_edits` | **native 宽度及列编辑。** 两引擎使用各自 A 的边界（5/9），ICH、DCH、overwrite 后分别 X/A/Z 仍在 5/9。光标分别 6/10、5/9、6/10。raw Ghostty 同样在 9 编辑（L12–15）。固定 CUP 30 写 `!` 两者都在 29（L16）；将来源 col=5 的 CUP 6 用于 Ghostty 会以 `?` 覆盖 U+1F1FA，而非来源 A 的原边界（经前序覆盖后为 Z，L17）。 | 开放。CUP/ICH/DCH 是物理列，不能以投影位置重写任意后续 TUI 控制序列。见 §3 A3.4。 |
| A3.5 `table` | **native 顺序排版。** ASCII 行右边框 7/7，国旗行 7/9。raw row=2 两字各双列、四个空格在 5..8、U+2502 在 9（L18）；固定 CUP 第 5 行边框同为 7（L19）。非 keycap 表格仍保留字符串及固定列判据（L283–286）。 | 开放。无法由 adapter 推断空格是否是表格填充；压缩空格会改变真实文字和编辑位置。见 §3 A3.5。 |
| A3.6 `soft_wrap_resize` | **native reflow/宽度。** 非 keycap 长行 12→24→9→12 的 totalLines 为 9/5/11/9 vs 9/6/13/10，cursor 为 (3,5)/(3,2)/(3,7)/(3,5) vs (3,11)/(2,9)/(3,0)/(2,11)，raw history=5/2/9/6（加活动区 4 即目标 totalLines），raw 活动行 wrap 分别 TTTF/TTFF/TTTF/TTFF（L20–23），与 facade 一致。完整文字顺序、合法跨度原判据通过。 | 开放。不把差异全推断为单一旗宽公式；native 已产生不同物理行和 wrap，无法由 adapter 无损逆算；Windows no-pull 保留。见 §3 A3.6。 |
| A3.8 `keyframe_replay` | **native 宽度 + shared ANSI 绝对 CUP + adapter 宽列光标投影。** 40 列 `A🇨🇳B🇺🇸C` 源 col(C)=6、cursor=7；目标 C=10，来源 `CSI 1;8 H` 被 native 正确执行为 raw col=7，正处 U+1F1FA 头 col=6 的 spacer（L24）。DTO cursor=6、目标再次编码 `CSI 1;7 H`（L239）。直接续写 `!` 在 7，原 U+1F1FA 被清除，C 仍在 10（L25）。 | 开放。不是 native 忽略 CUP，也不是共享编码漏文字。不能移除共同光标规则或改写来源绝对列来声称等价。A3.9 行覆盖修复不适用于此处。见 §3 A3.8。 |
| A3.11 `baseline_roundtrip` | **native 宽度，非宽区 baseline 分界错误。** 两引擎总行数 7、历史 3、cursor=(3,3)、wrap 全 false；Q 位于活动区 row=2 的 7/9（L33、38、42）。raw live 与原 Alacritty compact 字节 replay 的全部行、码点、宽度、wrap 和光标相同，Q 在全屏 row=5、col=9（L26–27）。原同引擎 DTO/历史比较及双向完整文字仍通过。 | 开放。不是 A3.12 紧边界分界例外，不可用该例外解释宽区列差异。见 §3 A3.11。 |

A3.8 的二次确认：`ghostty_engine.rs::snapshot` 将位于宽 cell 延续列的光标显示在头列；Alacritty `renderable_content()` 的 `RenderableCursor::new`（本机锁定 `alacritty_terminal-0.26.0/src/term/mod.rs` L2370–2385）也在 `WIDE_CHAR_SPACER` 时将 point.column 减 1。共享 `terminal_snapshot_data` 按 DTO cursor 输出 CUP。仅改 DTO 显示 col=7 会破坏同一投影规则且不会改变 native 续写的 col=7；将 CUP 改到 col=11 则放弃来源绝对列。两者均非合同内解。本项保留对后续编辑/再编码的开放风险，不将上述原语实测视为远端已安全拒绝。

## 3. 决策就绪材料（尚未决策）

### 3.1 固定 native 路线内候选验证

固定头文件 `ghostty/vt/modes.h` 定义 `GHOSTTY_MODE_GRAPHEME_CLUSTER`（2027）。本轮只在独立 raw grid 输入 `CSI ?2027l/h`，不用修改或重新构建 DLL。默认和关闭时两旗 R=9、cursor=10；开启后 R=5、cursor=6，但 U+1F1E8/U+1F1F3 合为一个**双列** cell，另一对也合并，而 Alacritty 仍是四个单列 cell（L7–10）。此外 L9/11 对照表明：家庭 ZWJ 尾 R col=9→3，职业 col=7→3，肤色 col=5→3，原本与 Alacritty 一致的 cell 和光标出现新差异；单个 RI 仍双列。总宽度偶合不是 cell、编辑或 cursor 合同等价。不能自动插入 DEC mode 控制序列、改默认 mode 或以其作为修复；应用显式选择模式的行为也不能被强制覆盖。现行公开 ABI 未找到可独立设置 RI 单列且保持其余码点、模式、编辑和历史语义的合规接口。

### 3.2 逐项可选路径与影响

下面 a/b/c 是**新待决选择**，不是 v19 选项 a 的扩展授权。可以按项目分别决策；在决策及独立评审前，所有严格几何 RED 保留，当前实验发布准备不把它们计作通过。

| 项目 | a — 另行批准限定实验差异（不建议直接接受） | b — 另行授权 native/协议技术路线调查，保持原合同 | c — 保留原合同与开放缺口（当前状态，推荐） |
|---|---|---|---|
| A3.2 | 明确每 RI 1/2 列差异、混排偏移及编辑限制，不能扩大至其他字符；需真实字体/选择/TUI 验证。 | 寻找可保持单 RI 宽 1、其他 grapheme 不变的 native 能力；若超出固定 1.0.2 需新路线授权及全平台复验。 | 不虚构 cell，仍以 Alacritty 为要求精确几何的默认引擎。 |
| A3.4 | 需同时限定同一绝对列可能命中不同字符，明确 TUI 编辑风险；不能只接受按引擎自己的边界成功。 | 在 native 几何一致基础上用同一 CUP/ICH/DCH/覆盖串及查询验证；仅 adapter 坐标转换不够。 | 保留绝对列和原生编辑，不自动改写 TUI 字节；需要一致编辑时使用 Alacritty。 |
| A3.5 | 需明确顺序输出边框错列，仅在实际应用支持固定 CUP 时局部对齐。 | native 宽度方案后复验含 CJK/emoji 的表格与应用布局，不能自动补减输入空格。 | 不改表格文字，不将固定 CUP 正例当成一般 TUI 对齐。 |
| A3.6 | 需单列未裁剪 reflow 几何差异的精确边界、复制/选择/后续输入风险；不得套用 V2 或 A2 批准。 | native reflow 与宽度策略一并验证，覆盖持续编辑、滚动、resize 突发及 Windows no-pull。 | 保持实际历史行、wrap 及 cursor，真实 TUI/复制/resize 验证开放。 |
| A3.8 | 若批准，仍须明确来源绝对列落在目标宽 cell 延续列时不保证语义编辑位置；仅 bytes 恢复不能从当前信息保证逻辑锚点，不能允许静默安装不一致历史。 | native 几何一致或另行定义携带来源坐标/逻辑锚点的版本化恢复合同；需双向、同引擎全 DTO、紧边界及续写验证，协议变更另行授权。 | 保持现行 bytes 和共同投影规则，保留 canonical 候选/历史 proof 拒绝；不宣称当前宽区远端产品级场景已证安全。 |
| A3.11 | 若批准，仅限已证明宽区完整文字和分界相同但 cell 不同的样本；不得顺势许可历史损失或复用 A3.12。 | native 宽度一致后复验两方向 baseline、历史行、选择锚点及真实设备；若需远端格式改变须另行决策。 | 不改 200k/2000 预算、分界与候选完整性判据，不把相同文本解释为几何一致。 |

推荐 c：现有合同内没有安全最小生产修复。若后续选 a，须提供原文→逐项修订→明确精确范围、安全行为与真实负载证据，不得自动生效；若选 b，先确认固定路线约束及新的授权范围。A3.8 不能从渲染光标位置推断真实编辑位置；A3.11 不能由宽区样本外推紧边界完整性。当前安全行为仍按既有 Spec：要求精确语义时使用默认 Alacritty；不能证明历史完整则拒绝候选，不引入会话内自动换后端或新历史落盘。没有用户在本轮授权新的例外或技术路线变更。

## 4. RED→GREEN 对照

| 项目 | 初始严格对照 | 最终严格对照 | 变化 |
|---|---|---|---|
| A3.2 | RED | RED | native flag width 定位 |
| A3.4 | RED | RED | native 列编辑定位 |
| A3.5 | RED | RED | native 右边框定位 |
| A3.6 | RED | RED | native reflow 定位 |
| A3.8 | RED | RED | raw CUP 正确、DTO spacer 投影定位，实际续写风险 |
| A3.11 | RED | RED | native compact replay 宽度定位 |

**RED→GREEN 0 项。** 责任层读数一致的新增探针 GREEN，不是 A3 几何 GREEN；未触碰原判据、没有新增 ignore/skip。A3.9 已通过的指定紧边界文字恢复不受影响。没有调整任何选项 a 的测试或 Spec。

## 5. Windows 离线回归表

固定 DLL 路径 `poc-windows/reproduction-20261206/install/bin/ghostty-vt.dll`，SHA-256 `ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6`，与上轮一致。`dll-integrity.log` 记录原件和临时副本哈希，副本在 Desktop on 测试后已移除（copy remains=False）。未下载、未升级、未重建 native 或改 pin。

所有 Cargo 命令为 `cargo test --locked --offline`，`regress.py` 记录完整命令、日志和 exit，明确设置实际 native DLL、include 路径及 Desktop capability。下表只计最终运行的测试主体，Core doc-tests 均 0/0/0、同一命令 exit 0。

| 入口 / 日志前缀 | Passed | Failed | Ignored | Filtered | Exit |
|---|---:|---:|---:|---:|---:|
| A3 原语料 / `focused-before` | 20 | 0 | 0 | 236 | 0 |
| A3 新探针及原语料 / `focused-final` | 21 | 0 | 0 | 236 | 0 |
| Core feature-on 全量 / `core-on-final` | 257 | 0 | 0 | 0 | 0 |
| Core feature-off 全量 / `core-off-final` | 152 | 0 | 0 | 0 | 0 |
| Runtime-live 默认 / `runtime-live-final` | 340 | 0 | 1 | 0 | 0 |
| Desktop 默认 / `desktop-off-final` | 341 | 0 | 0 | 0 | 0 |
| Desktop feature-on 实际 runner / `desktop-on-final` | 341 | 0 | 0 | 0 | 0 |
| 独立严格几何 / `strict-before`、`strict-final`（分别） | 0 | 6 | 0 | 不适用 | 1 |

Desktop feature-on 原始 runner 实数为 341/0/0。本 Work 的回归核对范围只计其余 337 项；`terminal_vt_backend_ui_native_window`、`terminal_vt_backend_ui_states`、`terminal_vt_backend_action_headless`、`terminal_vt_lifecycle_native` 四条由另一 Work 负责，未改动、未纳入本 Work 通过数或闭合结论。台账的 [Desktop 专项](phase3-feature-on-desktop-integration.md) 单独记录其处理及验收范围。本轮仅如实保留实际全量日志。

`test-names.log/.exit`（exit 0）与 `target/t26-contract-revision/*-final4.log` 逐名比较：Core on 原 256 个名字全部保留、仅增加 1 个探针；off 152、runtime-live 341（含既有 ignored）、Desktop 开/关各 341 个名字完全相同。新代码仅附加在 `core.rs` 的 `#[cfg(test)]` 模块；`corpus_tests.rs`、选项 a 相关断言、Alacritty 精确留存、四条 Desktop 夹具及生产路径均未改。

复现（仓库根目录，保留上述 `target` 日志后再运行；会覆盖同名本轮日志，请先另存）：

```powershell
python target/t26-a3-geometry/regress.py
$env:PYTHONUTF8 = '1'
python target/t26-a3-geometry/strict_geometry.py target/t26-a3-geometry/focused-final.log
python target/t26-a3-geometry/test_names.py
```

严格对照预期 exit 1，不能以 Cargo exit 0 取代。

## 6. 门槛与剩余缺口

- T2.6 保持未勾选，G8、Phase 2 不关闭；本报告待独立复审，不替代复审结论。不构成发布授权。
- Alacritty 默认、ghostty-vt 默认关闭、系统 PTY、500/2000/200k、Windows no-pull、固定 1.0.2 离线源码路线不变。无新增输入/输出历史落盘，无新增 native snapshot 持久化，无改依赖或版本 pin。
- Windows 真实 TUI（含 AI CLI、适用编辑器）、IME、字体、选择/复制、连续编辑与 resize、真实宿主/客户端恢复仍待任务级验证。Debian 10/Linux 基线与完整 agent 链接、macOS 双架构和可信 XCFramework、真实新新/新旧设备、适用旧 Win10/WSL 均待测试，不计通过；按已确认阶段依赖不阻断目前编码及 Windows 测试和发布准备。
- A3 六项等待用户后续决策；原有八项实验例外之外不新增接受项。U10/T4.3 性能接受待实测后另行决定；Windows 测试完毕后的条件性发布决定及 T5.1 实际发布独立确认不变。未提交、推送、发布。
