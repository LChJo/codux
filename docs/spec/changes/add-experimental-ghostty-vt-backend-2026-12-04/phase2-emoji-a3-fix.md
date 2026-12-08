# T2.6 A3 紧边界修复与根因复验（Windows）

日期：2026-12-07。环境：Windows x64，固定 libghostty-vt 1.0.2。

**结论：A3.9 的紧边界文字覆盖已修复；A3.3、A3.10 和 A3.12 仍为合同违反。** 本轮完成责任层定位和独立测试。A3.10 的现行 keyframe 表达存在歧义，A3.12 尚未找到不猜测历史边界的安全最小修复。T2.6、G8、Phase 2 不关闭。

输入：[A3 证据报告](phase2-emoji-a3-evidence.md)，结果 `work_result:partner_run:action_593ac59c-5d6b-4e95-ab04-b177c538f464:COMPLETED`；[Spec](specs/terminal-vt-backend/spec.md)、[D8](design.md#d8-状态表示与持久化codex-格式是唯一权威)、[差分报告](phase2-corpus-diff.md)、[留存修复报告](phase2-retention-fix.md)。本报告是增量，不覆盖原报告或独立复审。

## 1. 根因、处置和证据

以下行号均从 1 开始，以 `target/t26-a3-fix/` 为日志目录。引擎 0 为 Alacritty，1 为 Ghostty。

### A3.3 — native cell 已缺失 VS16（保留 RED）

新增 `ghostty_corpus_a3_native_keycap_probe`。测试直接构造固定 DLL 的 `CoreTerminal`，调用 `write` 后取得 viewport grid reference。绕过 adapter、快照和 ANSI 编码，直接调用 `ghostty_grid_ref_graphemes`，再与 `CoreTerminal::cell` 的字符串码点逐个比较。

| 输入 | C ABI status / 原始 u32 | Rust FFI cell 码点 |
|---|---|---|
| `1\u{fe0f}\u{20e3}` | 0 / 31, 20e3 | 31, 20e3 |
| `❤\u{fe0f}`（对照） | 0 / 2764, fe0f | 2764, fe0f |

`focused-final.log` L6～8 记录以上结果。原 `sequences` 保留严格原字符串检查，Ghostty 的 cells.text 和 data 都少 U+FE0F。责任层已经定位到 native 的 cell 文本读取边界：固定 1.0.2 的公开 ABI 未返回该字符。Rust `cell_at` 的码点转换和控制字符过滤没有删除它。本轮未进一步裁定 native 内部解析还是 cell 导出实现丢失，也不凭观察结果补造选择符。

责任层探针通过仅证明读取一致，不代表 keycap 通过。保留原 6 个涉及 keycap 的组合检查中的输入完整性断言。此项归入 A1/V2 用户决策门材料（尤其选项 b 的 native 能力评估；a、c、d 均须单独决策）。

### A3.9 — 跨引擎紧边界 CUP 覆盖（已修复指定样本）

旧 keyframe 的第 1 行 ANSI 负载为 `12345🇨🇳Z`，然后是 `CSI 2;1 H` 和 `NEXT`。Alacritty 每个 regional indicator 占 1 列；Ghostty 占 2 列。8 列目标上，第二个 indicator 和 Z 通过 autowrap 进入第 2 行。下一条绝对 CUP 把它们覆盖。不是原字符串在编码阶段漏字，也不是原始 replay 丢字。

最小修复落在 Ghostty 的 keyframe 恢复侧，不改 Alacritty 生成的 keyframe 字节。不改普通 live/replay 解释。新 `prepare_keyframe` 使用现有 VTE parser 读取 Codex ANSI 的行锚点，避免把 OSC 8 内容当成 CUP。只处理 normal-screen、非 ASCII、至少两个行锚点且目标启用 autowrap、未启用 origin mode 的情况。在 worker 内用同版本临时 native grid 实测目标宽度。若后续行锚点会覆盖前一段实际占用的行，且移位后所有行能容纳，才按实测行号修正相应 CUP 和光标行。试排不能纳入滚动历史。无须移位、非支持格式或试排越界时，保持现有路径，不启动另一个后端。

该处理应用于完整 keyframe 和可见区替换。它不改变源 keyframe 格式、不持久化临时 grid，也不把源列宽、行布局或 cursor 的差异宣称为等价。目标空间不足、特殊模式、alt-screen 和源软换行无法判定等情况仍未解决。

- RED：`focused-probes-red.log` 中 `ghostty_corpus_a3_tight_keyframe_text` 丢 🇳 与 Z。
- GREEN：`focused-final.log` L290～291，完整恢复 `12345🇨🇳ZNEXT`，无重叠，totalLines=4，cursor=(2,4)。同一测试还在已有历史下替换可见区，严格要求完整文字及 primary history 完全相等。
- 原复合用例的失败元组（`focused-final.log` L234）已去掉 `("tight", 0, 1, "keyframe")`；其余 keycap 和同引擎 wrappedRows RED 保留。

### A3.10 — 同一 keyframe 字节表示两种换行（设计缺口，保留 RED）

新增 `ghostty_corpus_a3_tight_keyframe_wrap`，在同一 8×4 Ghostty grid 先比较自动换行输入与显式 CUP 定位输入。前者 wrappedRows=[true,false,false,false]，后者全 false。两者的 keyframe data 字节完全相同（`focused-final.log` L292）。严格断言了字节相等和 wrap 不等，再对自动换行源执行完整 keyframe 恢复，要求全 DTO 相等，仍失败。

共享 `terminal_snapshot_data` 逐物理行发 CUP，不编码 wrappedRows；完整 `replace_with_keyframe` 仅收到字节。此处无法从现行字节唯一推断原软换行。baseline 另有 wrappedRows 参数，不代表独立 keyframe 已携带这项状态。

曾按现有 ANSI autowrap 试验省略连续行 CUP、排除宽字符延迟换行的 spacer head。定向 `focused-wrap.log` 中独立 wrap 测试转绿；但 `core-on-check.log` 新增 4 个既有测试失败：`ghostty_corpus_recorded_resize`、`ghostty_core_snapshot_fields`、`ghostty_recovery_cross_engine_roundtrip`、`ghostty_recovery_visible_repaint_keeps_history_and_wraps`。两引擎本可相同的快照 data 不再相等；反向恢复的物理行位置也发生变化。改动已全部撤回，未改 Spec/D8、默认字节输出或断言。此试验是设计缺口证据，不是最终修复。

待选项 c 授权评估独立 keyframe 的明确 wrap 表达及兼容性（含既有 keyframe 字节承诺、跨引擎行映射、旧客户端），未经批准不更改格式。

### A3.12 — baseline 物理行分界漂移（保留 RED）

新增 `ghostty_corpus_a3_tight_baseline_text`。沿用 8×4、7 条逻辑行、500 行 cap、200,000 字符 / 2,000 行预算，独立语料移除 keycap 以排除 A3.3。先仅 replay 紧凑 ANSI，再走正式 `rebuild_from_baseline`。两源导出同一紧凑 ANSI 字节，四个仅 replay 方向都完整保留原文字。

| 方向 | 源 totalLines | 仅 compact replay totalLines | 重建结果 |
|---|---:|---:|---|
| 0→0 | 8 | 8 | 文字完整 |
| 0→1 | 8 | 9 | H3 重复，丢 🇸Q |
| 1→0 | 9 | 8 | H3 整行丢失 |
| 1→1 | 9 | 9 | 文字完整 |

证据：`focused-final.log` L282～289，原复合语料 L26～51。不同 native 列宽使同一逻辑流产生 8 或 9 个物理行，导致历史与活动区分界不同。0→1 重放后 H3 已在 history，源可见区替换又写 H3；1→0 重放后 H3 仍在可见区，随后被源可见区清除。这与 A1 cap 无关，未达到留存压力。0→1 还存在活动区 4 行无法容纳源 4 行全部宽字符的矛盾，A3.9 的试排不把它推入 scrollback。

未将完整 compact replay 直接当作权威 keyframe，未按文本搜索/猜测分界，未更改 trim、留存证明或候选安装判据。现行紧凑 ANSI 不单独编码源物理历史/可见分界；跨引擎时不能把目标活动区边界当源边界。仅保留 replay 结果会改换源权威可见网格和模式恢复语义，且无法证明截断、重复文本和软换行跨界下的安全性。此次未找到在现行合同内足以覆盖此项的安全最小修复，因此不宣称 A3.12 通过；保留两个独立方向 RED。后续选项 c 可评估源分界与逻辑行映射的可证表达，以及候选拒绝语义；不与 A1/V2 留存修复合并。

## 2. 最终 diff 范围

| 文件 | 变更 |
|---|---|
| `headless_screen.rs` | worker 区分完整 keyframe 与普通 replay；可见 keyframe 替换共用可选恢复准备。默认引擎不修改输入字节。 |
| `headless_screen/ghostty_engine.rs` | 解析现行 CUP 行锚点，同版本 native 临时 grid 试排；仅在容纳且出现覆盖时调整恢复侧行定位。 |
| `ghostty_ffi/core.rs` | 仅新增 native 码点探针测试。 |
| `headless_screen/corpus_tests.rs` | 仅追加三个独立测试（紧边界文字、wrap 歧义/往返、无 keycap 的 baseline 双向），既有测试不改。 |

## 3. Windows 实测

从仓库根目录运行，固定 native 安装目录 `poc-windows/reproduction-20261206/install`。DLL SHA-256：`ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6`，与原报告一致。所有 Cargo 入口均为 `--locked --offline`。

```powershell
$native = (Resolve-Path "docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install").Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
$cargo = "C:/Users/Bry/.cargo/bin/cargo.exe"
& $cargo test -p codux-terminal-core --locked --offline --features ghostty-vt ghostty_corpus_a3 -- --nocapture --test-threads=1
& $cargo test -p codux-terminal-core --locked --offline --features ghostty-vt -- --include-ignored --nocapture --test-threads=1
& $cargo test -p codux-terminal-core --locked --offline
& $cargo test -p codux-runtime-live --locked --offline --lib
& $cargo test -p codux --bin codux --locked --offline
```

日志为进程 stdout/stderr 直接捕获，非 PowerShell 默认 UTF-16 重编码。各 `.log` 配对同名前缀 `.exit`，旧日志未覆盖。中间试验不累加到最终计数。

| 运行 / 日志前缀（行号） | Passed | Failed | Ignored | Exit |
|---|---:|---:|---:|---:|
| 原 A3 RED 重现 / focused-red | 1 | 6 | 0 | 101 |
| 加探针、未修复 / focused-probes-red | 2 | 9 | 0 | 101 |
| A3 最终 / focused-final L312 | 3 | 8 | 0 | 101 |
| Core feature-on 全量 / core-on-final L721 | 234 | 13 | 0 | 101 |
| Core feature-off 全量 / core-off-final L159、doc-tests L165 | 152 | 0 | 0 | 0 |
| runtime-live 默认全量 / runtime-live-final L431 | 340 | 0 | 1 | 0 |
| Desktop 默认全量 / desktop-off-final L588 | 341 | 0 | 0 | 0 |
| Desktop 实际 feature-on 全量 / desktop-on-final L617 | 337 | 4 | 0 | 101 |

Core feature-on 全量失败集合（L707～719）恰为原 5 条 A1/V2 严格 RED，加原 A3 6 条组合 RED 及新独立 wrap、baseline 两条 RED。原 A1/V2 名单不变：

- `ghostty_core_native_retention_limits`
- `ghostty_corpus_page_retention`
- `ghostty_core_capped_history_and_zero_limit`
- `ghostty_corpus_clipped_wrap_reflow`
- `ghostty_corpus_user_cap_wrap_reflow`

新通过项为 native 责任层探针和紧边界文字测试。相对原 243 项 feature-on 基线（232/11/0），新增 4 项是 2 PASS、2 RED，总计 247 项；原 A3 组合测试不因单独一项转绿而改为通过。default Core 152 不变；runtime-live 340/0/1 与 T3.5 一致（既有 `owner_probe_child`）；Desktop 默认 341/0/0 与留存修复基线一致。

另运行实际 feature-on Desktop 全量：沿用留存报告方法，仅临时复制固定 DLL 到 `target/debug/deps/ghostty-vt.dll`，设置 `CODUX_T26_EXPECT_GHOSTTY=1`，执行 `cargo test -p codux --bin codux --locked --offline --features codux-terminal-core/ghostty-vt -- --nocapture --test-threads=1`。测试后移除本轮复制件。L612～615 的 4 条失败与留存报告中间全量基线完全相同：`terminal_vt_backend_ui_native_window`、`terminal_vt_backend_ui_states`、`terminal_vt_backend_action_headless`、`terminal_vt_lifecycle_native`。此次 337/4/0，相对既有 336/4/0 无新增失败，不宣称 feature-on Desktop 全绿。

## 4. 决策门和边界自检

- A3.9 仅指定紧边界文字覆盖修复，不关闭 A3.2/A3.4/A3.5/A3.6/A3.8 的列宽、坐标、布局及真实 TUI 验证；可接受语义差异新增 0 项，A2 原接受记录不变。
- A3.3 native 责任层、A3.10 表达歧义、A3.12 源/目标历史分界不一致均保持严格 RED；供 A1/V2 四选项决策分别评估。未证明 A3.12 必须修改 Spec 才可解决，只确认本轮没有安全最小解。
- 固定 native 版本/头文件/DLL 只读复用，无下载或重建；无新增依赖或 Cargo.lock 修改。默认 Alacritty、默认关闭 ghostty-vt、PTY/DTO/设置键以及 500/2000/200k 策略不变。
- 不新增输出或输入历史落盘，不持久化 native snapshot，不修改 Spec/design D8。原 5 条严格 RED 与原 A3 断言不弱化；未新增 ignore/skip 或以回退 Alacritty 计数。
- Linux/Debian 10、macOS 双架构、旧 Windows/WSL、真实新新/新旧设备和 TUI/IME/复制/字体渲染按原要求待测试，不外推。T2.6/G8/Phase 2 不勾选，不构成发布授权，未提交或推送。
