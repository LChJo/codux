# T2.6 两引擎语料差分（Windows）

> **交叉引用（2026-12-07 归档时注记）**：本报告的 REJECTED 结论和“合同违反”表述是报告时点的状态。v19 选项 a 已将 A1/V2 及 A3.3/A3.10/A3.12 修订为仅限实验 Ghostty 1.0.2 的文档化差异/限制，见[逐项修订报告](phase2-contract-revision-option-a.md)。修订的独立复审结论为 ACCEPTED_WITH_LIMITS，见[复审归档](phase2-contract-revision-rereview.md)。本报告原文未改写。

日期：2026-12-07（UTC 12-06）。**本机差分已执行，独立评审 REJECTED；本轮复验仍有合同违反。T2.6 不勾选。** 后继读数、测试和处置见 [留存修复报告](phase2-retention-fix.md)。 Alacritty 仍为默认后端，Ghostty 为默认关闭的实验后端。

依据：[任务](tasks.md)、[D8、D9、D11 与 §4](design.md)、[跨后端终端语义合同](specs/terminal-vt-backend/spec.md)、[核心 §4](phase2-engine-core.md)、[T2.3 应答](phase2-responder-events.md)、[T2.4 恢复](phase2-keyframe-recovery.md)、[T2.5 拦截](phase2-interception.md)和[T2.7 ConPTY](phase2-conpty-resize.md)。

## 1. 结论

- A1：独立评审拒绝原可接受差异分类。固定库在 80×4 下处理 600 行只留 24 行；后继实测 key 34 不限字节、key 35 为 500，首次完整页为 573 行。500 行小于一个标准页，原下限公式失去约束力。保留 500 行档的严格 RED，不放行 A1。
- 非零上限降低后又调高，已不可见的旧行不应重新暴露。本轮用固定 ABI 的 tracked grid reference 修正普通硬换行历史及备用屏内设置变化的重现问题，定向测试通过。
- **未解决：跨裁剪边界的软换行 reflow 会重新暴露旧内容。** 即使采用应用可设置的 500 → 200 → 500 行上限，也能复现。两条严格测试继续失败；没有以允许差异、忽略测试或伪造历史的方式放行。
- A2：独立评审接受 Windows 禁止 resize 拉回历史的中间态差异，附记录。A3：复杂 emoji 宽度仍是开放差异，影响 TUI 布局、绝对光标列和跨引擎恢复。其他环境实测仍待安排。本报告不批准发布。

## 2. 语料与复现入口

测试入口：`crates/codux-terminal-core/src/headless_screen/corpus_tests.rs`（`ghostty_corpus_*`、feature 内）。固定语料存放在 `crates/codux-terminal-core/tests/fixtures/t26/`。使用相同的原始字节和相同的输入块边界分别调用正式 screen facade；Ghostty 测试构造断言实际后端为 Ghostty、无初始化回退。差分比较序列化 DTO 所有键（含可选键的存在性）、独立比较非序列化的 `images`，并比较 Codex ANSI `data` 的原文。发生差异时输出字段名、两边字段值或首个不同的 cell 和 cell 数量。

| ID | 来源与处理 |
|---|---|
| R1 | 复用真实 Windows PowerShell 5.1 产品调试录制。源为 `target/t36-pi-display-20261206/capture/terminal-gpui-term-d93b0dc1-b266-488c-942e-5cbe5bfef4f1-d13ae42f-8686-49ed-a3bc-f892c3b44e19.ans/.idx`，见 [T3.6 产品 PTY 报告](phase3-product-pty-lifecycle.md)（107×32，实际布局就绪、PowerShell 合成洋红背景哨兵、自然退出）。从现有 `CODUX_TERMINAL_CAPTURE` 录制直接按字节复制为 `powershell-marker.ans/.idx`，139 字节输出、4 个连续读块；索引逐项验证 offset/len，覆盖全部字节，无补造内容。 |
| R2 | 复用 T2.7 真实 vendored ConPTY PowerShell 会话的两引擎同字节流，源为 `target/t27-conpty-20261206/7271197b-ce83-48a8-b4f7-ead2b1943cbb/{alacritty,ghostty}/stream.ans`（703 字节）。复制 Alacritty 流为 `powershell-resize.ans`。按已记录的阶段哨兵边界重放五次尺寸变化；原始流没有 .idx，不伪造时间或逐读索引，也不声称离线重现 32 次中间 burst resize。 |
| R3 | 本轮重新执行原 T2.7 隔离真实 PTY 测试（两引擎），各 37 次 resize、40 个历史哨兵、73 字符长行及尺寸哨兵。源 `target/t27-conpty-20261206/5e33eef9-71c9-468f-b235-d8246aae6ff4/{alacritty,ghostty}/stream.ans`。两流 SHA-256 与 R2 一致。两次 shell exit=0、Job 关闭前 active=0、无强杀，见 `pty-resize.log/.exit`。 |
| S1 | 合成：中文、日文、单码点 emoji、组合重音，SGR 1/3/4:3/58/38/48、OSC 8/133、标题、输入模式、备用屏进入与退出、滚动。每段按 3 字节分块，跨 UTF-8/OSC/CSI 边界。 |
| S2 | 合成：跨块 OSC 52 写入、读取请求拒绝、BEL；live 和 replay 分别送入，不写系统剪贴板。 |
| S3 | 合成：80×4、500 cap、600 条编号硬换行，比较每个共同 offset、远端 overscan、零 cap；非零 cap 缩减/调高/新输出/resize/clear、备用屏和同块切换专项。 |
| S4 | 合成：ZWJ 女性程序员、国旗、VS16 心形、肤色 emoji 串，验证字符内容、cell 宽度与位置、同引擎 keyframe 往返及跨引擎文字保留。 |
| S5 | 合成：8 列长逻辑行，先缩 cap 再调高，扩宽到 16/80 列；另一组 255 个八字符段以实际设置范围 500 → 200 → 500 验证旧前缀不会重现。此项保留严格 RED。 |

R1、R2、R3 都来自隔离合成项目/哨兵的真实 PowerShell 进程，不是实际用户命令历史，不冒充交互式 AI CLI、Vim 或 tmux 录制。本轮没有新增生产输出/输入历史落盘。既有录制的支持入口仍为 `capture.rs`，离线重放不返回 PTY 查询，也不接触系统剪贴板。

### 2.1 固定材料与完整性

| 文件 | SHA-256 |
|---|---|
| powershell-marker.ans | `069f04d47e6491f325410da76ed614ff7f2e9cc59fed8ff52f647ea56b6643e2` |
| powershell-marker.idx | `e487f158a1f28bbb61488461ec8c29d21ae53ff585f8137f46b95317796f3fcd` |
| powershell-resize.ans | `291a8c458ed7779ee57f630922e7fcba882477d164bc58e12e55b9314a087913` |
| 固定 ghostty-vt.dll | `ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6` |

沿用 Windows G4 固定 `vt-1.0.2`，commit `573c4a21e02311ae87844af26b6a7a179f82858e` 的同一 DLL，未下载或重建 native。

## 3. 差分矩阵

字段名使用 DTO 的序列化键。空差异表示所有键、值及 images 相同，不是只比较可见文字。

| 检查点 | DTO / ANSI 差异 | 验证结果 |
|---|---|---|
| R1 四个真实读块 | 无 | 4/4 全字段相等，哨兵存在 |
| R2 80×8 初始 | 无 | 全字段相等 |
| R2 80×16 | cells、cursor、data、totalLines | total 44/51，光标行 15/8，历史 28/35 |
| R2 40×8 | 无 | 全字段相等 |
| R2 100×20 | cells、cursor、data、totalLines | total 46/58，光标行 19/7，历史 26/38 |
| R2 80×12 | cells、cursor、data、totalLines | total 47/50，光标行 11/8，历史 35/38 |
| R2 80×8 收敛及末尾模式复位 | 无 | 全字段相等；每阶段 40 个历史哨兵各 1 次、严格按序，尺寸正确 |
| S1 七段与滚动 | 无 | CJK/emoji、样式、链接、prompt_marks、title、inputMode、alt-screen 全字段相等 |
| S2 OSC 52、BEL | 无 | 两引擎事件恰为 ClipboardStore("hello")、Bell；读取、replay 未产生额外事件 |
| S3 600 行、cap=500、共同 offset 0–24 | totalLines | 504/28；每个共同视口 cells、cursor、data、wrappedRows、其他字段相等 |
| S3 限窗 overscan（offset 3、overscan 2、maxLines 12）及零 cap | 无 | 只读视口、限窗和清空历史通过 |
| S3 非零 cap 降低再调高、追加、拓宽、clear、alt | 修复前 totalLines；修复后无 | 详见 §5；普通行定向通过 |
| S4 复杂 emoji | cells、cursor、data | 国旗单个 regional indicator 宽度 1/2；光标列 22/24；文本完整、无相邻 cell 重叠 |
| S5 软换行截断后 reflow | cells、cursor、data、totalLines（对齐情形可另有 wrappedRows 差异） | 旧信息重现，未修复 |

本轮的快照比较覆盖 cols、rows、totalLines、displayOffset、marginRows/marginRowsBelow、scrollPixelOffset、applicationCursor、inputMode（各子字段）、title、wrappedRows、promptMarks、images、cells（所有子字段）、cursor（所有子字段）、data。没有在本轮新语料制造非零像素偏移、有数据的内联图片或全套查询，应继续以 T2.2/T2.3/T2.5 的全量回归及对应报告为证据，不把空字段视为专项覆盖。

## 4. 分类清单（独立评审 REJECTED 后复验）

| ID | 差异 | 建议 | 依据 |
|---|---|---|---|
| A1 | 500 行上限实留 24 行 | 合同违反，开放 | key 34 不限字节、key 35 = 500，80 列实际完整页 573 行；小于一页的 cap 存在大幅留存损失。2,000 行档的页粒度下限通过，不覆盖 500 行档。 |
| A2 | resize 中间历史、可见格子与光标位置不同 | 可接受语义差异，附记录 | Windows Ghostty 必须禁用 RESIZE_PULL_SCROLLBACK；两次真实 ConPTY 实测历史和长行内容不丢失，末态完全一致。 |
| A3 | emoji 国旗的列宽与后续 cell/cursor/ANSI 位置不同；新增 keycap 字符及紧边界恢复差异 | 几何差异仍开放；新增合同违反，不放行 | 原单行用例字串不缺失、无 cell 重叠、同引擎 keyframe 全字段往返；双向跨引擎 replay 文本仍完整，按来源 ANSI 恢复绝对光标列（0→1 为 22，1→0 为 24）。[A3 扩展实测](phase2-emoji-a3-evidence.md) 新增 7 项测试，其中 6 条严格 RED：keycap 丢 VS16、8 列跨引擎 keyframe 丢字、Ghostty 同引擎 keyframe 丢软换行标志、双向紧边界 baseline 历史重复或缺失。国旗、TUI 边框、编辑及 resize 几何差异仍开放，未新增可接受差异。 |
| V1 | 上限缩小后再调高，之前不可见的整行重现 | 合同违反，已定向修复 | 与现有精确环形缓冲的裁剪语义不同；影响可访问历史、导出及读取锚点。 |
| V2 | 已裁剪软换行的前缀在扩宽时重现 | 合同违反，未修复 | 跨裁剪边界的 reflow 仍可把旧字符带回历史甚至活动网格；总行数上限满足不足以保证旧内容不重现。S5 严格断言保留。 |

### 4.1 整页裁剪证据

原 T2.2 的 `target/t22-engine-20261206/extra-red.log/.exit` 保留精确 500 行比较失败。本轮 `red.log/.exit` 再测相同 80×4、上限 500、600 条 `line-NNNN\r\n`。可访问历史 Alacritty=500、Ghostty=24，快照总行数为 504/28；请求 offset=500 分别被钳制为 500/24。逐条比较 Ghostty 的 24 条 `primary_history` 与 Alacritty 的后 24 条，不是把两份历史截成等长再宣称完整相等。共同 offset 0–24 的全部 25 个快照仅 totalLines 不同。

固定库 `terminal.h` 的 `GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_LINES`（29）规定物理行数是估计值，完整页才能裁剪。固定源码 `PageList.zig` 的 `PageList max lines does not round larger limits` 测试给出下限 `cap + 1 - page_rows`。后继 Windows 实测通过公开 GridRef 的页指针同一性，测得 80 列下实际完整页为 573 行。第 576 条输出后有 573 行历史；600 条后只剩 24 行，恰好少了 573 行。并非实留一个 24 行的完整页。

构造、resize 80×5 和 resize 80×4 的 key 34 均返回 `NO_VALUE`（不限字节），key 35 均为 500。1 MB、10 MB 的显式 byte cap 对 24 行结果无影响。2,000 行档实留 1,451 行，达到 `2000 - 573 + 1 = 1428`；500 行档的公式为负，不能作为有效 oracle。Codux 现在在设置、构造及 resize 后核对实际 key 值，若 resize 改变上限则重应用并验证。原 500 行档仍留严格 RED，A1 不放行。详见 [留存修复报告](phase2-retention-fix.md)。

**P1-2：Ghostty 作为客户端恢复宿主长历史时，native 页裁剪可能使恢复历史少于宿主。** 原桌面逻辑只比较候选与 pane 自身旧历史，新 pane 的旧历史为 0，可能静默接受丢失。后继 Windows 实测以 Alacritty 宿主 597 行历史、Ghostty 客户端 500 cap 复现该问题。现在 Ghostty 候选必须用原 200,000 字符、2,000 行预算重新导出完整 canonical baseline，且未截断、与输入逐字节一致；否则在安装前拒绝并保留原画面。此为安全有限恢复，不等于跨引擎长历史完整恢复通过，也不改变 Ghostty 宿主 origin proof 为 false 的合同。

## 5. 合同违反修复与未解决边界

### 5.1 V1 非零上限

`edge-red.log/.exit`（101）先记录 80×4、40 条硬换行：缩 500→2 时两引擎 totalLines=6，再升到 500 时 Alacritty 仍为 6，Ghostty 变为 41，已隐藏 35 行重新出现。

在 feature 内，增加固定公开 ABI 的 `ghostty_terminal_grid_ref_track`、`ghostty_tracked_grid_ref_set/point/free` 薄封装。CoreTerminal 拥有引用和对应析构，以 screen 坐标追踪可访问历史首行。GhosttyEngine 在写入、尺寸或 cap 变化后限制对外可访问历史。备用屏中延迟应用最小 primary cap，切换序列末字节前后分别限制，避免一次 feed 包含历史输出及 alt 切换时重现旧行。没有引入第二个 VT 解析器、私有 native 内存布局、协议字段或持久化。

在 `green1.log/.exit`、`focused-final.log/.exit` 中，原 RED 通过。新增定向核验覆盖新硬换行增长、短行拓宽、clear、隐藏主屏 shrink/raise、同 feed 先输出后切换 alt。普通行不再重现。原有 223 项 feature-on 测试仍通过。

### 5.2 V2 软换行

S5 在 8×4 送入 9 个连续的八字符段（3 个 OLD、6 个 KEEP），cap 500→2→500。扩宽前快照及保留历史相同，扩宽后：

| 宽度 | Alacritty | Ghostty |
|---|---|---|
| 16 | 0 历史行，活动区仅 6 个 KEEP | 历史第一行 `OLD22222KEEP3333`，其余 KEEP 在活动区 |
| 80 | 0 历史行，活动区仅 6 个 KEEP | 0 历史行，活动区出现 3 个 OLD 与 6 个 KEEP |

实际设置范围复验：8×4、255 个连续八字符段（51 个 OLD、204 个 KEEP），cap 500→200→500，resize 16×4。扩宽前 DTO 与历史相等；扩宽后 Alacritty (OLD, KEEP)=(0, 204)，Ghostty=(1, 204)。

证据：`wrap-odd-red.log/.exit`、`wrap-matrix-red.log/.exit`、`user-cap-red.log/.exit` 均 exit 101。严格测试名 `ghostty_corpus_clipped_wrap_reflow`、`ghostty_corpus_user_cap_wrap_reflow`。这不是只影响不受支持的小 cap。

固定 1.0.2 的 tracked ref 可以跟随 row/cell 到新位置，但不能改变 native grid 或精确删除页内行/字符。公开 `RESIZE_PULL_SCROLLBACK=false` 文档明确允许跨活动区的软换行重新合并。只屏蔽历史首行前缀无法处理扩宽到活动区的案例；屏蔽活动 cell 又可能隐藏后续真实输入，改变 cursor/mode/绘制语义。强制清除所有历史会丢弃 KEEP。以私有内存操作或重建 engine 代替精确裁剪，超出当前固定 ABI 适配范围且会带来恢复及同实例状态风险。

因此保留已通过的 V1 普通行修复、V2 的严格失败和实质缺口。后续需设计能在保持 native 活动网格、模式、样式及 cursor 的前提下精确处理裁剪边界的方案，再按两个严格 oracle 复验。**不勾选 T2.6，不建议含 Ghostty 的 Windows 发布通过。** 默认 feature-off 回归与准备工作不受此判定影响。

### 5.3 A3 复杂 emoji 扩展证据（仅测试）

[专项报告](phase2-emoji-a3-evidence.md) 记录家庭/职业 ZWJ、国旗对、VS16、肤色、keycap、CJK 混排，以及边界编辑、TUI 表格、长行 resize 和双向 keyframe/baseline 恢复。国旗对 cursor.col=6/10，国旗表格顺序输出右边框 col=7/9；固定 CUP 边框同为 7。纯几何差异仍开放。字符和恢复合同出现新 RED：keycap 丢 VS16，8 列 0→1 keyframe 丢 🇳 和 Z，1→1 丢 wrappedRows，紧边界 0→1 baseline 重复 H3 并丢部分可见字串，1→0 丢 H3。跨裁剪边界的 emoji 长行再次观察到 OLD 重现，只补充 V2 现象，不改变 V2/A1 判定。

定向 1 passed / 6 failed，feature-on 全量 232 passed / 11 failed（原 5 条严格 RED 加新 6 条），均 exit 101；feature-off 152 passed / 0 failed，exit 0。日志在 `target/t26-a3-emoji/`，见专项报告的逐项行号。未修改生产逻辑，T2.6 与 T4.2 仍有合同违反及待测试缺口。

## 6. 验证命令与结果

所有 Cargo 命令从仓库根执行，均含 `--locked --offline`。本机实际执行 `C:/Users/Bry/.cargo/bin/cargo.exe`。

```powershell
$native = (Resolve-Path "docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install").Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
cargo check -p codux-terminal-core --locked --offline
cargo check -p codux-terminal-core --locked --offline --features ghostty-vt
cargo test -p codux-terminal-core --locked --offline
cargo test -p codux-terminal-core --locked --offline --features ghostty-vt -- --include-ignored
cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib ghostty_corpus -- --nocapture --test-threads=1
cargo test -p codux-terminal-pty --locked --offline --features ghostty-vt powershell_conpty_resize -- --nocapture
```

原轮日志/退出码在 `target/t26-corpus-20261206/`，成对的 `.log/.exit` 文件保留所有实际运行，不能累加中间通过数。

| 前缀 | Exit | Passed / Failed / Ignored | 备注 |
|---|---:|---|---|
| red | 0 | 5 / 0 / 0 | 初始语料已有行为通过，不是功能 RED |
| edge-red | 101 | 5 / 2 / 0 | V1 及 S4 精确 DTO 相等假设失败（按 §4 分类） |
| green1 | 0 | 8 / 0 / 0 | V1 修复及 S4 实际宽度/字串断言 |
| focused-final | 0 | 9 / 0 / 0 | 扩展备用屏和 overscan |
| emoji-roundtrip | 0 | 1 / 0 / 0 | 同引擎完整 DTO、跨引擎文字及 source cursor |
| wrap-edge | 0 | 1 / 0 / 0 | 恰好对齐的旧前缀边界 |
| wrap-odd-red / wrap-matrix-red | 101 / 101 | 各 0 / 1 / 0 | 非对齐边界，扩宽 16/80 |
| user-cap-red | 101 | 0 / 1 / 0 | 500→200→500 实际范围仍复现 |
| check-off-final / check-on-final | 0 / 0 | — | 构建通过 |
| test-off-final | 0 | 152 / 0 / 0 | 默认基线未退化；doc-tests 0 项 |
| test-on-all | 0 | 232 / 0 / 0 | 尚未加入 S5 两条严格 RED 的中间结果；不是最终验收 |
| test-on-final | 101 | 232 / 1 / 0 | 加入首条 S5 RED |
| focused-final2 | 101 | 9 / 1 / 0 | 加入首条 S5 RED |
| check-off-final2 / check-on-final2 | 0 / 0 | — | 最终代码 feature 开、关检查 |
| test-off-final2 | 0 | 152 / 0 / 0 | 最终默认全量；doc-tests 0 项 |
| test-on-final2 | 101 | 232 / 2 / 0 | 最终 feature-on 全量，两条 S5 严格 RED；0 新增忽略/跳过 |
| focused-final3 | 101 | 9 / 2 / 0 | 最终 11 项语料定向，两条 S5 严格 RED |
| pty-resize | 0 | 1 / 0 / 0 | 实际 vendored ConPTY 双引擎，受控自然清理 |
| lock-check / diff-check | 0 / 0 | — | Cargo.lock 无差异；diff 检查无错误 |

原轮最终 feature-on 全量执行 234 项，原基线 223 项全部通过；新增语料 11 项，9 通过、2 失败。未达到 feature-on 0 failed 门槛。失败测试无 ignore 或 skip。默认 feature-off 152 项全部通过。

## 7. 待测试与交接

| 项目 | 状态 |
|---|---|
| V2 精确裁剪与 reflow | 实质合同违反，待技术方案与修复；已收集两组 RED，不能视为环境待测试或已接受差异。 |
| A1 | 独立评审 REJECTED 后实测明确 native 页大小和配置值；500 行档仍失败，维持合同违反。 |
| A2 | 独立评审接受，附中间态差异记录。 |
| A3 | [扩展证据](phase2-emoji-a3-evidence.md)：国旗列宽/TUI 对齐/编辑/reflow 几何仍开放；keycap VS16 丢失、紧边界 keyframe/baseline 字符及历史缺损、同引擎 wrappedRows 丢失为合同违反，新增 6 条严格 RED。真实 TUI、复制选择、字体/渲染、持续编辑及产品级恢复待测试；没有新增可接受差异。 |
| P1-2 Ghostty 客户端恢复宿主长历史 | 可能少于宿主；原新 pane 静默接受已复现。候选重新导出不一致则安全拒绝，长历史完整恢复缺口仍开放。 |
| PowerShell 真实完整日常/交互负载、其他 CJK/emoji 布局 | 当前仅有隔离真实脚本/产品哨兵，其他语料待补。 |
| Bash、zsh | PATH 未找到；发现 Git 的 bash.exe，不代表能执行可用的交互 PTY 负载，未启动 WSL、未安装或下载。待测试。 |
| Vim、tmux | 先前 Vim 实际启动失败，Win32 error 5（T2.7 `vim-version.log/.exit`）；tmux 不在 PATH。待测试。 |
| Claude Code、Codex | 本机存在 npm 命令入口，但未验证隔离真实 TUI、认证或服务可用性；没有符合本轮要求的录制，不伪造语料，也没有启动联网 AI 会话。待测试。 |
| Linux/Debian 10、macOS 双架构、老 Win10 内置 ConPTY、适用 WSL、真实跨设备互操作 | 未运行，保持待测试；按用户已确认安排环境后重启。不能计为通过。 |

没有修改 Cargo.lock、依赖版本、系统 PTY、DTO、设置键或默认后端。没有提交、推送、发布、下载或重建 native，也没有新增生产历史落盘。T2.6、G8、Phase 2 与实际发布确认保持开放。保留全部语料、严格 RED、报告；关闭 feature 即可回滚。
