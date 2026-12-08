# T2.6 A3 复杂 emoji 差分证据（Windows）

日期：2026-12-07。范围：Windows x64、固定 libghostty-vt 1.0.2、本地离线 Core 实测。

**结论：A3 不放行。** 新增 7 项证据测试，1 项通过、6 项严格失败。除了国旗宽度差异，还观察到 keycap 的 VS16 丢失、紧边界 keyframe 丢字、软换行标志丢失和 baseline 历史重复或缺失。只扩大证据，不修改生产代码。原 A1/V2 的 5 条严格 RED 全部保留。

合同依据：[Spec 的跨后端终端语义合同](specs/terminal-vt-backend/spec.md)、[D8 Codex 格式](design.md)、[原差分 §4/§5/§7](phase2-corpus-diff.md)、[留存修复报告](phase2-retention-fix.md)。分类是本轮技术判断，不代替独立验收或用户决策。

## 1. 语料及测试入口

测试仅追加到 `crates/codux-terminal-core/src/headless_screen/corpus_tests.rs`，沿用 `pair`、`feed`、`diff` 和正式 `HeadlessTerminalScreen` facade。Ghostty 构造仍断言实际后端为 Ghostty、无初始化回退。所有输入均为内嵌合成语料，不录制用户会话，不新增生产历史落盘。

| 测试名（统一前缀 `ghostty_corpus_a3_`） | 场景及判据 | 结果 |
|---|---|---|
| `sequences` | 40×4；ZWJ 家庭 👨‍👩‍👧‍👦、职业 👩🏽‍💻、两对国旗 🇨🇳🇺🇸、心形 VS16 ❤️、肤色 👍🏽、keycap 1️⃣、中文混排；3 字节分块。比较原始字符序列、末尾 R 与光标、cell 合法性。 | RED，keycap |
| `boundary_edits` | 40×4；7 种序列后接 ABC，在各引擎实际 emoji 末端做 ICH（插入 X）、DCH（删除 X）、覆盖 Z；固定 CUP 30 后写 !，首 cell 覆盖 #。检查文字、绝对位置及合法跨度。 | RED，keycap |
| `table` | 20×5；box-drawing 表格，ASCII、国旗、keycap 加同样的空格填充，对比顺序输出的右边框，再以 CUP 固定第 5 行右边框。 | RED，keycap |
| `soft_wrap_resize` | 12×4，混合 emoji/CJK 长逻辑行重复 3 次，resize 12→24→9→12；对比全部可访问历史及活动区文字、cell/cursor、wrappedRows。 | RED，keycap |
| `clipped_wrap_observation` | 8×4，3 段 OLD😀123、6 段 KEEP👍12；cap 500→2→500，resize 8→16→8；记录 OLD/KEEP、历史行和 grid，严格检查几何合法性，不新增留存通过判据。 | PASS，仅几何观测；V2 现象仍在 |
| `keyframe_replay` | 40 列国旗、混合序列及 8 列国旗/keycap 紧边界；每个源引擎对两个目标引擎，共 16 组。原始 replay 与目标 live 快照比较并核对输入文字；Codex ANSI keyframe 恢复比较源文字，同引擎还要求全 DTO 相等。 | RED，文字及 wrappedRows |
| `baseline_roundtrip` | 40、8 列各 4 行活动区，7 条逻辑行含 emoji，有实际历史；源/目标四种组合各一次。按原 200,000 字符/2,000 行预算导出 Codex baseline、重建并比较完整可访问文字；同引擎要求快照及主屏历史相等。 | RED，文字缺失/重复 |

证据日志以 `engine=0` 表示 Alacritty，`engine=1` 表示 Ghostty；恢复方向 `0->1`、`1->0` 同理。坐标从 0 开始，CUP 参数从 1 开始。每个检查点输出 size、totalLines、cursor、wrappedRows、cell 的 (row, col, width, text)、ANSI data。恢复另输出全 DTO 差异字段、历史及重建文字。所有记录的可见 cell 均在网格内且不重叠（`valid=true`），这不等于文本或布局合同通过。

字符判据独立于 ANSI 编码器：按 cell 列坐标补齐 DTO 中省略的普通空格，宽 cell 的延续列不补空格；逐行去尾部空格。长行和 baseline 语料没有有意输入空格，通过逐 offset 的快照读取历史首行，再拼接活动区。该拼接用于检查字符顺序与完整性，不替代 wrappedRows 或全 DTO 比较，也不证明跨引擎逐物理行相等。没有做 Unicode 归一化或删除 VS16 来使测试通过。

## 2. Windows 实测与复现

沿用原 T2.6 已验证的 `poc-windows/reproduction-20261206/install` DLL 及头文件，不下载、不重建 native、不改版本、依赖或构建路线。全部 Cargo 命令从仓库根目录执行：

```powershell
$native = (Resolve-Path "docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install").Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
$cargo = "C:/Users/Bry/.cargo/bin/cargo.exe"
& $cargo test -p codux-terminal-core --locked --offline --features ghostty-vt ghostty_corpus_a3 -- --nocapture --test-threads=1
& $cargo test -p codux-terminal-core --locked --offline --features ghostty-vt -- --include-ignored --nocapture --test-threads=1
& $cargo test -p codux-terminal-core --locked --offline
```

最终日志与退出码分别位于新目录 `target/t26-a3-emoji/` 的 `.log`、`.exit` 文件。最终日志为直接捕获进程 stdout/stderr 的 UTF-8 文件，行号从 1 开始。下表只计最终运行，不累加中间读数。

| 入口 / 文件前缀 | Passed | Failed | Ignored | Filtered | Exit |
|---|---:|---:|---:|---:|---:|
| A3 定向 / `focused-final`（L290） | 1 | 6 | 0 | 236 | 101 |
| feature-on 全量 / `core-on-final`（L698） | 232 | 11 | 0 | 0 | 101 |
| feature-off 全量 / `core-off-final`（L159） | 152 | 0 | 0 | 0 | 0 |
| feature-off doc-tests（L165） | 0 | 0 | 0 | 0 | 同一命令 exit 0 |

初轮 `focused.log/.exit` 也是 1 passed、6 failed、exit 101。初轮表格辅助函数未还原稀疏 DTO 的普通空格，导致 ASCII/国旗表格被误判；最终修正的是测试读取器，不是断言或生产逻辑。最终表格仅 Ghostty keycap 文字失败。最终新增源输入文字判据及宽区国旗对照，未隐藏任何真实失败。

原 feature-on 基线 231 passed / 5 failed，此次增加 1 passed / 6 failed。全量失败清单（`core-on-final.log` L685～696）与历史 `target/t26-retention-fix/core-on-final2.log` 比较，原 5 条仍失败，未修改既有测试：

- A1：`ghostty_core_native_retention_limits`、`ghostty_corpus_page_retention`、`ghostty_core_capped_history_and_zero_limit`。
- V2：`ghostty_corpus_clipped_wrap_reflow`、`ghostty_corpus_user_cap_wrap_reflow`。

另外 6 条失败均为本次新增，见 §1。没有新增 ignore、skip 或回退到 Alacritty 来计数。Desktop 基线仍引用上一轮报告，本轮未重跑 desktop。

## 3. 逐项分类

“合同违反”用于已观察到字符缺失、重复或同引擎 keyframe 状态不一致的情形。“仍开放”用于原生列宽/坐标解释不同、尚不能证明产品行为等价的情形。“可接受语义差异”需要证明影响受限、符合合同并有相应评审依据，本轮没有新增可接受项。下表 L 均指 `focused-final.log` 的行号，测试名省略共同前缀。

| ID / 测试 | 快照及日志证据 | 分类与影响 |
|---|---|---|
| A3.1 `sequences` 家庭、职业、心形、肤色 | L233～236、239～242；末尾 cursor.col 分别为 10/10、8/8、3/3、6/6，原字符串完整。家庭由多个宽 2 cell 表示，不是单一宽 2 grapheme。 | 此批无引擎差异；真实字体合字、选择和渲染仍待测试，不宣称所有 ZWJ 布局一致。 |
| A3.2 `sequences` 国旗及混排 | L237～238、245～246：国旗的每个 regional indicator width=1/2。两对国旗光标列 6/10；混排列 14/16。 | 仍开放。无 cell 重叠且字符完整，但按原生宽度计算的布局不同，影响按列定位及 TUI。 |
| A3.3 `sequences`、`boundary_edits`、`table`、`soft_wrap_resize`、`keyframe_replay`、`baseline_roundtrip` keycap | L243～244、249：输入 `1\u{fe0f}\u{20e3}`，Ghostty cells.text 和 data 为 `1\u{20e3}`，宽度同为 1，cursor.col 同为 3。L138、231、269、277、49 分别记录编辑、replay/keyframe、reflow、表格和 baseline 严格失败。 | 合同违反（字符完整性，非单纯宽度差异）；变体选择符在输入后即缺失，编码、复制和恢复无法保留完整原字符串。未定位 native 或 adapter 的责任，不以“看起来一样”放行。 |
| A3.4 `boundary_edits` 边界 ICH/DCH/覆盖 | L76～87：国旗后 A 的列 5/9，插入 X 后光标 6/10，删除后 5/9，覆盖后 6/10。CUP 30 同样在 col=29 写 !、cursor.col=30，首列覆盖也保留 !。除 keycap 外其余序列编辑文字通过。 | 仍开放（原生宽度差异）。测试使用各引擎实际边界，不能证明 TUI 用同一套绝对列编辑同一字符。同一固定 CUP 位于非 emoji 的列时符合合同。 |
| A3.5 `table` box-drawing | L271～274：ASCII 右边框 col=7/7，国旗行右边框 7/9，keycap 行 6/6（但 VS16 缺失）；固定 CUP 第 5 行右边框 7/7。 | 仍开放（顺序排版差异）。不同宽度会造成表格错列；CUP 可放置指定网格列，但不能据此推断真实 TUI 会采用这种定位。keycap 内容违反单列 A3.3。 |
| A3.6 `soft_wrap_resize` 未裁剪长行 | L251～266：各宽度总行数 12 列 9/9，24 列 5/6，9 列 11/13，回到 12 列 9/10；最终 cursor=(3,5)/(2,11)，wrappedRows 分别 [true,true,true,false]/[true,true,false,false]。Ghostty 全 4 个检查点均少 3 个 VS16，其余字符保留且顺序不变。 | 仍开放（reflow 布局和活动区差异），不套用 A2 接受结论。字符损失按 A3.3 处理。缺少持续编辑后的收敛、copy 和渲染证据。 |
| A3.7 `clipped_wrap_observation` 裁剪跨界 | L140～155：初始两引擎 (OLD,KEEP)=(3,6)，缩 cap 后均 (0,6)；8→16 列为 (0,6)/(1,6)，Ghostty 历史有 `OLD😀123KEEP👍12`；缩回 8 列均 (0,6)。 | 已知 V2 合同违反的 emoji 补充现象，不更改 A1/V2 分类。几何检查通过不代表留存合同通过。 |
| A3.8 `keyframe_replay` 宽区国旗 | L157～174：原始 replay 对应 live，源 cursor.col=7/11；0→1 完整文字但目标 cursor.col=6（源 7），1→0 为 11；同引擎全 DTO 相等。0→1 的差异为 cells/cursor/data，1→0 为 cells。 | 仍开放：源绝对光标列落入目标宽 cell，恢复位置可能不同，后续编辑位置需要专项验证。没有将“字串完整”当作几何通过。 |
| A3.9 `keyframe_replay` 8 列国旗 | L193～212：原输入 `12345🇨🇳Z\r\nNEXT`，raw replay 两引擎均完整、布局不同；0→1 keyframe 目标首行仅 `12345🇨`、次行 NEXT，丢 🇳 和 Z；cells/data/wrappedRows 不同。1→0 保留内容，但按来源行恢复且 wrappedRows 不同。 | 合同违反（0→1 丢字）；1→0 行定位/换行语义仍开放，可能改变 copy、reflow。 |
| A3.10 `keyframe_replay` 同引擎紧边界 | L203～212：Ghostty 源 wrappedRows=[true,false,false,false]，1→1 恢复 [false,false,false,false]；其余 DTO 相同，cursor=(2,4)，严格全 DTO 失败。 | 合同违反（同引擎编解码不保留软换行）；影响逻辑行复制与后续 resize。 |
| A3.11 `baseline_roundtrip` 宽区 | L7～25：totalLines 均为 7，cursor=(3,3)；0→1 少 keycap VS16，1→0 继承源已缺失的 VS16；旗宽导致后方 Q 在 col=7/9。两个同引擎恢复相对源全 DTO 及历史一致。 | A3.3 字符违反；单纯宽区位置差异仍开放。源已缺失的字符不可用相对源一致性解释为输入完整。 |
| A3.12 `baseline_roundtrip` 紧边界 | L26～46：0→1 totalLines 从 8 到 9，历史/活动区重复 `H3👍🏽Z`，`12345🇺🇸Q` 变为 `12345🇺`；1→0 totalLines 从 9 到 8，少整条 `H3👍🏽Z`。同引擎相对源快照及历史相等，两个跨引擎方向都失败；cursor 均 (3,3)。 | 合同违反（历史重复、丢失和可见文字缺失）。不是显示宽度差异或 A1 cap 不足：本语料只有少量历史，未触发 A1 压力条件。 |

对可接受差异的裁定：本轮新增 0 项；A2 原独立接受记录不变。A3.1 的一致性证据和 A3.4/A3.5 的固定列成功为局部正例，不是可接受差异的审批。

## 4. 对后续门槛的影响

T2.6 不关闭。原 A1/V2 合同违反未清零，另有 A3 字符及恢复语义严格 RED。A3 继续开放，同时明确区分已知合同违反与仍待验证的几何差异。本轮不调整 D8、留存策略或生产 resize，不更改 A1/V2 的处置方式。

T4.2 手动回归应增加以下检查点。在现有依赖与验收门槛下执行，不把 Core 合成用例计为真实应用通过：

- 在真实 Windows TUI（Claude Code、Codex 及适用编辑器）混输国旗、keycap、ZWJ、肤色与 CJK，检查中/英文 IME 输入、光标移动、删除/覆盖和表格边框。
- 真实 GPUI/移动端渲染、字体合字与 fallback、选择复制、软换行、滚动和 resize 后继续输入。检查空白、宽字符延续列、选区锚点和两端光标。
- 在 8 列紧边界以及宽区验证宿主/客户端双向 keyframe 与 baseline，含下一次实时输出、重新连接及原位置。核对内容、历史行数量与顺序、wrappedRows 和 cursor，不能只比较可见画面。
- 单独验证桌面候选 canonical baseline 检查：可能安全拒绝不一致的 Ghostty 客户端候选。此次只测试 Core facade 的重建结果，未验证桌面是否接受或拒绝这些 emoji 样本，不能宣称线上静默损坏或已安全拒绝。P1-2 的原结论不变。

剩余缺口：keycap 选择符损失的发生层及修复方案；不同宽度下的共同坐标/光标规则；无裁剪的复杂 reflow 后持续编辑和复制；跨引擎恢复的文字、历史和软换行语义；真实 TUI、终端字体与设备渲染。Linux/Debian 10、macOS 双架构、适用旧 Win10/WSL 和真实跨设备互操作继续标记待测试，不外推 Windows Core 的结果。

Alacritty 仍为默认，Ghostty 为默认关闭的实验后端。本轮只增加测试、报告及对应的项目证据索引，不改 `tasks.md`、`implementation-gaps.md`、原 5 条 RED、生产代码或 native 材料。不勾选 T2.6、G8、Phase 2，不构成发布授权。
