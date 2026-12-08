# T2.6 选项 a：实验 Ghostty 后端的合同修订

日期：2026-12-07。范围：Windows x64、固定 libghostty-vt 1.0.2。

用户 v19 答复选项 a（`contract-revision-option-a`）：逐项接受已经实测的实验后端差异，不再追求固定 ABI 下的通用精确留存。默认 Alacritty 的原合同不变。此次只修改合同、验收判据和台账，不改生产行为。

[E0 可证性报告](phase2-e0-provability.md) 已裁定通用前提不成立：固定公开 ABI 无法证明跨 mutation 的内容身份、无损历史交接及完整状态重建。方案 B 的通用 D8/E1/E2/E5 路径 gated off。受限 E1 只证明固定硬换行子集，不接入产品。固定版本、500/2000/200k 策略及无新增历史落盘约束不变。

## 逐项原文→修订对照（选项 a）

原文摘录来自 [原 Spec](specs/terminal-vt-backend/spec.md) 的“跨后端终端语义合同”“宿主权威与远端作用范围”、D8 及原严格测试。原 Spec 文本保留，新增明确限定的实验例外。下表的证据编号对应后面的报告及 work result id；日志行号从 1 开始，旧日志均保留。

| 项目及测试 | 原文摘录（原判据） | 修订文本（仅实验 Ghostty 1.0.2） | 证据与安全行为 |
|---|---|---|---|
| A1.1 `ghostty_core_native_retention_limits` | “scrollback 上限”；子页 cap 的 `minimum = 500`，要求 `retained >= minimum` | 保留 key 34 不限字节、key 35 = 500 及 resize 后校验。80×4、600 条编号行样本须测得完整页 573，驱逐后历史为 597−573=24；不承诺 500 档精确实留。2,000 档的原页粒度下限断言不变：1,451 ≥ 1,428。 | E1、E2、E3、E7；`target/t26-a3-fix/core-on-final.log` L7–16。不得增大物理预算或补造行；容量不符拒绝历史候选，需精确留存时切回 Alacritty。 |
| A1.2 `ghostty_corpus_page_retention` | “a cap below the measured native page span must not collapse to a near-empty history”；`assert_eq!(retained, 500)` | 同一夹具精确检查 Ghostty 实留 24；Alacritty 仍须 500。共同尾部逐行相等，共同 offset、overscan、滚动钳制、零档清理及其余 DTO 判据不变。允许的快照差异仅为该留存导致的 totalLines。 | E1、E2、E3；`target/t26-a3-fix/core-on-final.log` L363–422。以真实尾部为可访问边界，不把共同尾部相等当作完整恢复。候选不一致则拒绝。 |
| A1.3 `ghostty_core_capped_history_and_zero_limit` | “a sub-page cap must not collapse to a near-empty history”；`retained.display_offset == 500` | Ghostty 请求 500 的显示 offset 钳制为 24、totalLines=28；Alacritty offset=500、totalLines=504。共同 offset 的 cells/data/wrapped_rows/cursor、零 cap 及重新升档接收新行的完整快照仍相等。 | E1、E2、E3；`target/t26-a3-fix/core-on-final.log` L466–470。明确短缺；不虚构滚动位置或丢失内容，保留现有安全拒绝。 |
| V2.1 `ghostty_corpus_clipped_wrap_reflow` | “resize 语义与突发收敛”；`discarded prefix returned` 必须为空 | 8 列长逻辑行经 500→2→500 后，扩到 16 列只接受已测 OLD22222 一次，扩到 80 列接受三段已知 OLD 各一次；六个 KEEP 段各一次。Alacritty 仍不允许任何 OLD 段重现。 | E1、E2、E3；`target/t26-a3-fix/core-on-final.log` L333–347。裁剪不是敏感数据擦除；不阻断正常 resize、不盲藏 cell。reflow 使证明失效时拒绝重连；需要不重现保证时切回默认引擎。 |
| V2.2 `ghostty_corpus_user_cap_wrap_reflow` | `assert_eq!(counts, [(0, 204), (0, 204)])`；裁剪的前缀不得重现 | 用户可配 500→200→500、8→16 列样本，严格断言 (OLD,KEEP) 为 Alacritty (0,204)、Ghostty (1,204)。只接受这类跨裁剪软换行的已知重现，不接受 KEEP 遗失或普通硬换行 V1 复活。 | E1、E2、E3；`target/t26-a3-fix/core-on-final.log` L459。适用同 V2.1 的告知、重连拒绝及回滚。 |
| A3.3 keycap VS16 | “Unicode/CJK/emoji”；原 sequences、boundary_edits、table、soft_wrap_resize、keyframe_replay、baseline_roundtrip 要求原字符串完整 | 原输入 `1\u{fe0f}\u{20e3}` 的 Ghostty cells/data 允许仅少 U+FE0F。直接 ABI 探针固定检查 [0x31,0x20e3]，Rust FFI 必须与 raw 一致；心形 [0x2764,0xfe0f] 不变。所有六类语料按实际 Ghostty 源/目标分别检查精确码点，其他字符及几何合法性保持严格；默认输入无损判据不变。 | E4、E5；`target/t26-a3-emoji/focused-final.log` L243–244、L249、L138、L231、L269、L277、L49；`target/t26-a3-fix/focused-final.log` L6–8。Rust 不补造选择符，不从源缺失推断字符；含 Ghostty 源转 Alacritty 仍可能继承缺失。远端若不能证明内容完整，拒绝；需无损文本，请用 Alacritty 新会话。 |
| A3.10 `ghostty_corpus_a3_tight_keyframe_wrap`、复合 keyframe | “快照 DTO 全字段（含 … wrapped_rows …）”；“keyframe 编解码往返”；同引擎 `after == s` | 现有仅 bytes 的 keyframe envelope 无法区分同一 CUP 字节的硬/软换行。8×4、Ghostty→Ghostty 自动换行源 [true,false,false,false] 恢复允许变为全 false；其余 DTO、文字、原 bytes 不变。独立 keyframe 的逻辑行复制与恢复后 resize 不保证等价，不将这一例外扩展到已携带 wrappedRows 的 baseline。 | E4、E5；`target/t26-a3-fix/focused-final.log` L292–306，原 A3.10 证据 `target/t26-a3-emoji/focused-final.log` L203–212。不修改 envelope、不引入远端扩展；不猜测软换行，完整性不可证时拒绝历史恢复。需可靠逻辑行语义时切回 Alacritty。 |
| A3.12 `ghostty_corpus_a3_tight_baseline_text`、复合 baseline | “恢复后的可见网格、滚动历史与输入模式必须与宿主状态一致”；原跨引擎 `text == expected` | 8×4 既有 compact ANSI 不能证明源物理历史分界。完整原始 compact replay 仍必须保留文字；Core 重建 0→1 的已测分界为 8→9 行，精确记录 H3 重复及 🇸Q 缺失；1→0 为 9→8 行，精确记录 H3 缺失。原含 keycap 和不含 keycap 两组都核对特征；同引擎往返保持原判据。不是允许安装损坏历史，而是明确不支持此类完整恢复。 | E4、E5；`target/t26-a3-fix/focused-final.log` L282–289、L26–51；`target/t26-a3-fix/core-on-final.log` L54–74。远端源分界扩展不在本轮；不猜文本对齐，不把目标分界当源分界。现有 proof、canonical 候选、旧前缀/水位等校验不得放宽；失败保留已有 pane，明确拒绝，新 pane 不接受未知历史。 |

### 证据索引

以下 work result id 来自现有工作证据索引。历史报告中“RED”“未批准”等结论是报告时点的真实状态，不覆盖历史，也不把历史独立复审当作本次合同修订复审。

| 编号 | 报告路径及相关章节 | Work result id |
|---|---|---|
| E1 | [phase2-retention-fix.md](phase2-retention-fix.md) §2–4、§6；`target/t26-retention-fix/core-on-final2.log` L29–30、L88、L96、L112、L118 | `work_result:partner_run:action_02c764de-ec73-499a-aafe-03491bc2c279:COMPLETED` |
| E2 | [phase2-retention-rereview.md](phase2-retention-rereview.md) §1–3；复审仅限分类、披露及台账纠正 | `work_result:partner_run:action_8db2888c-a5a2-411f-8bf2-b49ea12bdde6:COMPLETED` |
| E3 | [phase2-corpus-diff.md](phase2-corpus-diff.md) §4、§4.1、§7；后继修复证据由 E1 引用 | `work_result:partner_run:action_24a3fa8d-0583-468d-8eda-281f5b3f5fe6:COMPLETED` |
| E4 | [phase2-emoji-a3-evidence.md](phase2-emoji-a3-evidence.md) §3 | `work_result:partner_run:action_593ac59c-5d6b-4e95-ab04-b177c538f464:COMPLETED` |
| E5 | [phase2-emoji-a3-fix.md](phase2-emoji-a3-fix.md) §1、§3 | `work_result:partner_run:action_ab55efa5-1ad0-4cfd-87d3-eda8275747f7:COMPLETED` |
| E6 | [phase2-e0-provability.md](phase2-e0-provability.md)；通用前提不成立 | `work_result:partner_run:action_08abdd2d-c3de-4c72-8240-149f08020c33:COMPLETED` |
| E7 | [phase2-e1-restricted-proto.md](phase2-e1-restricted-proto.md) §3、§7；`poc-e1-restricted/final-controls.log` L9–11 的反例 | `work_result:partner_run:action_58f2a94f-940f-4d58-b185-ef1636354ca1:COMPLETED` |

### 安全恢复边界

P1-2 的既有正式桌面恢复路径要求候选 canonical baseline 与源一致，不能因为 A1 或本次其他例外安装短缺历史。原实测 `target/t26-a3-fix/desktop-on-final.log` L540–541 的短历史接受、长历史拒绝成立。已授权的 `bounded-safe-history-recovery` 不变：证明缺失、false、未知或绑定不匹配，已有 pane 保留原状态，新 pane 不装载未知历史，错误明确且重试有界。

A3.10/A3.12 的本次测试是 Core 原语的差异判据，不代表已经实测每个 emoji 样本在真实设备的候选拒绝结果。不能证明源分界或 wrappedRows 时不宣称恢复成功；正式产品路径仍用原校验，不新增兼容 wire、native snapshot 或历史落盘。没有引入运行中的热切换。

## 不接受/仍开放

- A3.2 国旗及混排宽度、A3.4 ICH/DCH/覆盖的绝对列解释、A3.5 表格边框、A3.6 未裁剪长行 reflow 的共同几何、A3.8 跨引擎 keyframe 行布局/换行、A3.11 宽区 baseline 位置差异：全部仍开放。A3.9 指定紧边界文字修复的两个独立断言不改。A2 原接受记录不变，V1 原修复判据不变。
- 全 Alacritty 路径、非 keycap 字符完整性、普通硬换行、零 cap、应答/effects、历史证明/拒绝和安全回退仍严格。不能由 Core 全绿推出上述几何等价或真实互操作通过。
- Debian 10 真机及完整 agent 链接、Linux 基线、macOS 双架构原生运行及可信 XCFramework、真实新新/新旧设备互操作、其他适用 Windows/WSL、真实 TUI/IME/字体/选择复制：按既有决定待测试，非通过。G3/G5/G9 等门槛不改。
- U10/T4.3 性能仍待实测和用户另行决策；受限 E1 的 RSS 结果不作验收。T5.1 实际发布独立确认仍须满足，v16 的 Windows 测试完毕条件不等于已满足。本轮无发布授权或本人签署。

## 验收判据与测试范围

仅改三个测试区域：`ghostty_ffi/core.rs` 的 test module、`headless_screen.rs` 的 ghostty_core_tests、`headless_screen/corpus_tests.rs`。A1 用固定夹具精确值，不用任意范围；V2 检查指定旧段、保留段数量及顺序。A3 的 expected 值只允许字面 keycap 序列少 VS16，未对观测值做 Unicode 归一化。非 keycap 与 keycap 的 sequences、boundary edits、table、soft wrap、keyframe、宽区 baseline 分别运行。tight keyframe 的 1→1 wrap 例外与 0→0、0→1、1→0 单独运行。baseline 分出 tight 组合及无 keycap 的源分界探针，全部原混合语料和四个恢复方向仍执行。A3.10 只修改同引擎 tight 样本的 wrappedRows 期望，其他 DTO 完整比较。A3.12 按方向比较精确字符串与物理行数变化，不接受任意丢字、重复或任意差分。

旧测试只检查几何合法性和局部定位，并记录跨引擎几何差异；它们未承诺几何等价。原有合法性、绝对 CUP、光标、同引擎 DTO、同引擎主屏历史检查全部保留。已分离的测试通过仅证明这些原有判据及本次例外判据成立；不等同于 A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 收口。无新增 ignore/skip，不以回退 Alacritty 代替 native 测试。

## 实验发布说明草稿（尚未发布）

Ghostty 仍是可选实验 VT 后端，Alacritty 是默认稳定后端。Ghostty 1.0.2 采用整页滚动历史管理，500 行配置可能只保留几十行；2,000 行也不是精确行数。调高历史后扩宽窗口可能重现已裁剪软换行前缀，不能以裁剪作为安全擦除。keycap 可能缺少 VS16，独立 keyframe 恢复可能丢失软换行标志；复杂跨引擎历史可能无法完整恢复，证明不满足时会拒绝。复杂 emoji 宽度、真实应用及其他平台兼容性仍待验证。

如果需要稳定的历史留存、无损字符或恢复体验，请在设置中将 VT 后端切回 Alacritty，再新建终端。正在运行的终端保持创建时引擎。已缺失的历史与字符不能通过设置切换保证找回。构建级回滚可关闭 Ghostty feature，保存的偏好不改写。

## Windows 回归

复用 `poc-windows/reproduction-20261206/install`。DLL SHA-256 为 `ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6`，运行前后读回相同。没有下载或重建 native。日志均在仓库根下 `target/t26-contract-revision/`，以子进程 stdout/stderr 直接捕获为 UTF-8，保存对应的 `.exit` 文件。

先用原严格测试跑出 RED，再修改判据，运行以下入口（工作目录为仓库根）：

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

实际 feature-on Desktop 回归前，确认 `target/debug/deps/ghostty-vt.dll` 不存在，再临时复制同一固定 DLL 到该位置，设置 `CODUX_T26_EXPECT_GHOSTTY=1`，执行：

```powershell
& $cargo test -p codux --bin codux --locked --offline --features codux-terminal-core/ghostty-vt -- --nocapture --test-threads=1
```

运行后仅移除本轮临时 DLL 副本，已确认目标不存在，原夹具未改变。

| 入口 / 日志（行号） | Passed | Failed | Ignored | Exit |
|---|---:|---:|---:|---:|
| 原 Core feature-on 严格判据 / `baseline-red.log` L720 | 234 | 13 | 0 | 101 |
| A3 定向 / `focused-final4.log` L325 | 20 | 0 | 0 | 0 |
| Core feature-on 全量 / `core-on-final4.log` L708 | 256 | 0 | 0 | 0 |
| Core feature-off 全量 / `core-off-final4.log` L158 | 152 | 0 | 0 | 0 |
| runtime-live 默认 / `runtime-live-final4.log` L425 | 340 | 0 | 1 | 0 |
| Desktop 默认 / `desktop-off-final4.log` L578 | 341 | 0 | 0 | 0 |
| Desktop 实际 feature-on / `desktop-on-final4.log` L607 | 337 | 4 | 0 | 101 |

Core 两种构建的 doc-tests 均为 0/0/0，exit 0。runtime-live 原有 `owner_probe_child` ignored 未更改。Core 旧 247 项拆分后为 256 项（多 9 项），原 13 个 RED 的获准差异均按修订解释，未新增失败；A3 定向 11→20 项。实际 Ghostty 的大档仍为 1,451 行、完整页 573，500 档为 24 行（`core-on-final4.log` L6–12、L382）；V2 用户档原实测次数不变（L473）；A3.10 bytes 歧义仍在（L344）；A3.12 无 keycap 四方向的实际重建文字记录在 L310–316。

前两轮修订复验（`*-final.log/.exit`、`*-final2.log/.exit`）均为 A3 定向 18/0/0、Core feature-on 254/0/0；其余入口与最终结果一致。第二轮补充 V2 整段文字顺序、A3.10 硬换行标志及 A3.12 无 keycap 的行数判据。第三轮继续拆分 tight keyframe 的 1→1 例外和宽区 keycap baseline，增加两个独立测试。第四轮加强 V2 原 OLD 子串总数判据，重新运行全部六个入口，结果与第三轮一致。上表仅计最终一轮，不累加。

Desktop 实际 feature-on 保留原 4 项失败（L602–605），与 A3 修复轮一致：

- `terminal_vt_backend_ui_native_window`
- `terminal_vt_backend_ui_states`
- `terminal_vt_backend_action_headless`
- `terminal_vt_lifecycle_native`

未修改这些夹具或把它们算作通过。P1-2 的实际 Ghostty 短历史接受、长历史拒绝两项仍通过（L530–531），不是 A3.12 真实设备互操作验收。

最终自检日志：`target/t26-contract-revision/self-check-final.log/.exit`。检查两个精确标题、八项对照、任务及决策门状态、所有最终计数和退出码、原 247 个 Core native 测试名、默认测试集合、Desktop native 失败集合及固定 DLL 哈希。

## 收口判定

本轮合同修订和 Windows Core 限定判据验证完成。A1/V2 的五条原严格 RED 与 A3.3/A3.10/A3.12 改列为用户批准的实验差异或有限恢复限制，不再按原合同判为 RED；现象本身未修复。A3 其他几何仍开放，Desktop feature-on 仍有四项 RED，真实负载及差异清单独立复审未完成。T2.6 不勾选，G8/Phase 2 不关闭。其他环境保留待测试，不阻断当前 Windows 测试与发布准备，但不计为通过。

原默认路径、系统 PTY、DTO/wire、设置、依赖及固定 1.0.2 源码路线不变，无新增输出或输入历史落盘。没有提交、推送或发布。U10 性能和 T5.1 独立发布确认均保持原门槛。
