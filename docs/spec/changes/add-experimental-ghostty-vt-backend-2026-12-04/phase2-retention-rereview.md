> **归档日期**：2026-12-07
> **来源 resultId**：`work_result:partner_run:action_8db2888c-a5a2-411f-8bf2-b49ea12bdde6:COMPLETED`

> **交叉引用（2026-12-07 归档时注记）**：本归档记录的是留存修复报告的复审。其中“A1/V2 仍为合同违反”是报告时点的状态。v19 选项 a 已将 A1/V2 及 A3.3/A3.10/A3.12 修订为仅限实验 Ghostty 1.0.2 的文档化差异/限制，见[逐项修订报告](phase2-contract-revision-option-a.md)。修订的独立复审结论为 ACCEPTED_WITH_LIMITS，见[复审归档](phase2-contract-revision-rereview.md)。本归档原文未改写。

reviewVerdict: ACCEPTED

# T2.6 修复后独立复审记录（只读 · Windows 范围）

**复审日期**：2026-12-07  
**复审对象**：`phase2-retention-fix.md` 及其引用的 `phase2-corpus-diff.md`、`tasks.md`、`implementation-gaps.md`、Spec/D8、native 头文件与固定源码、测试源码、`target/t26-retention-fix/` 归档日志。  
**复审方式**：仅用 read/grep/find/ls/git_read 只读核读；未执行构建或测试，测试结论以归档 `.log/.exit` 为准。  
**结论摘要**：前次 REJECTED 的三项阻断（A1 误分类、P1-2 未披露、A3 默认放行）均已得到有证据的纠正。A1 改判为合同违反并保留严格 RED；P1-2 新增 Ghostty 客户端安全拒绝测试并披露长历史恢复缺口；A3 保持开放。V2 两条严格测试未弱化、仍 RED，报告如实披露，T2.6 未勾选。台账与任务状态同步，回归计数与日志一致，feature-off 默认全绿。**A1/V2 合同违反仍未清零，T2.6 不得勾选；本 ACCEPTED 仅指修复报告的分类、披露与台账记录经复核成立，不构成发布授权。**

---

## 1. 逐项裁定

| # | 复审项 | 裁定 | 关键证据 |
|---|---|---|---|
| 1 | A1：键 34/35 实际读数 | **成立**：配置值已生效（key 34 = NO_VALUE，key 35 = 500），但有效留存仍为 24，未达 500 | `core.rs:209-261`、`core.rs:511-548`；`native-red.log`；`native-probe2.log` |
| 1 | A1：留存 oracle | **成立**：大 cap 采用 `>= cap - page_rows + 1`；子页 cap 采用更严格的 500 判据；`(1..=500)` 已废除 | `core.rs:550-567`；`corpus_tests.rs:152-199`；`headless_screen.rs:4653-4683`；全库 grep 无 `1..=500` |
| 1 | A1：重新分类 | **成立**：维持合同违反；476 行损失虽小于实测一页 573，但页大于整个 cap，不能推导有效 500 行留存 | `core-on-final2.log:29-30`；`PageList.zig:12253-12287`；`terminal.h:2348-2373` |
| 2 | V2：软换行跨裁剪 | **成立**：两条严格测试未弱化、仍 RED；报告如实披露；T2.6 未勾选 | `corpus_tests.rs:268-329`；`core-on-final2.log:88,96,112,118`；`tasks.md:135-140` |
| 3 | P1-2：长历史恢复 | **成立**：§4.1/§7 已披露；Ghostty-as-client 拒绝/接受测试通过；无新增输出/输入历史落盘 | `phase2-corpus-diff.md` §4.1/§7；`model.rs:358-374`；`output_protocol.rs:564-650`；`desktop-on-focused-final.log:246,250` |
| 4 | A3：复杂 emoji | **成立**：记录为开放差异，含 TUI 布局/光标影响，未默认放行 | `phase2-corpus-diff.md` §4/§5/§7；`corpus_tests.rs:331-370` |
| 5 | 台账与任务状态 | **成立**：G8 首段与表行同步 REJECTED 与实测状态；T2.6 未勾选 | `implementation-gaps.md:125-129, 342-356`；`tasks.md:135-140` |
| 6 | 回归计数与默认行为 | **成立**：计数与日志一致；无未披露新增失败；feature-off 152/341 全绿 | `core-off-final.log:165`；`core-on-final2.log:447`；`desktop-on-focused-final.log:252`；`desktop-off-final.log:601` |

---

## 2. A1：有效上限、页粒度与重新分类

### 2.1 键 34/35 实际读数证明配置已生效，但不证明有效 500 行留存

`ghostty_ffi/core.rs:209-261` 的 `scrollback_limits_match`/`set_scrollback` 在设置后读取两个 data key，`resize` 后若不匹配则重新应用并再次核验。`ghostty_core_native_retention_limits`（`core.rs:511-548`）在构造、resize 80×5、resize 80×4 三个阶段断言：

- key 34 status = `-4`（`GHOSTTY_NO_VALUE`，即不限字节），输出缓冲未写入的 0 不代表 byte cap=0；
- key 35 = 500。

`native-red.log` 的实际输出逐行印证：

```
new: key34 status=-4 value=0, key35=500
resize 80x5: key34 status=-4 value=0, key35=500
resize 80x4: key34 status=-4 value=0, key35=500
native retained=24
```

这排除了前次评审怀疑的“默认 10,000 byte cap 仍在生效或 resize 后被重置”：byte cap 已是不限，line cap 确为 500。`native-probe2.log` 进一步显示，即使显式把 byte cap 设为 1,000,000 或 10,000,000，key 34 正确读回、key 35 仍为 500，实留仍是 24 行；而把 native line cap 临时设为 2,000（byte cap 不限）时，同一 600 行负载实留 597 行。因此 24 行不是 byte cap 或配置未生效造成的，而是 native 页粒度裁剪造成的。

**但必须明确**：这些读数只证明“配置值已写入 native”，不证明“有效上限按 500 行执行”。实际留存 24 行，A1 仍是合同违反。修复报告没有把读数误读为“有效上限已生效”，这一点处理正确。

### 2.2 页粒度与 oracle：公式正确，子页 cap 采用更严格判据

`ghostty_core_native_large_cap_page_retention`（`core.rs:550-567`）用公开 `GridRef.node` 的同一性测页，断言：

```rust
assert!(page_rows < 2000, "fixture cap must exceed a native page");
assert!(retained >= 2000 - page_rows + 1);
```

`core-on-final2.log` 显示 `cap=2000: page_rows=573, retained=1451`，即 `1451 >= 2000 - 573 + 1 = 1428`，通过。这与固定源码 `PageList.zig:12253-12287` 的 `PageList max lines does not round larger limits` 测试给出的下限 `max_lines + 1 - page_rows` 一致。

对于 cap=500 < 实测页 573，`500 - 573 + 1 = -72`，页粒度公式失去正下限。修复报告没有用该公式或 `1..=500` 放行，而是采用更严格的判据：500 档要求有效留存 500，实际 24，仍失败。`ghostty_corpus_page_retention`（`corpus_tests.rs:152-199`）保留共同尾部、对应快照、offset、overscan、零 cap 及恢复新输出断言，最后 `assert_eq!(retained, 500, "a cap below the measured native page span must not collapse to a near-empty history")`；`ghostty_core_capped_history_and_zero_limit`（`headless_screen.rs:4653-4683`）同样断言 `display_offset == 500`。全库 grep 已无 `(1..=500)`、`(1..=2000)` 或 `contains(&retained)` 形式的过宽 oracle。

**页测量修正了前次评审的“24 行 = 一页”推断**：`core-on-final2.log:29-30` 明确输出 `first page rows=573, history before eviction=573` 与 `native retained=24, page_rows=573`。24 行是整页驱逐后的剩余尾部，不是一个 24 行标准页。`PageList.zig:7961-7966` 的 `minMaxLines(cols) = initialCapacity(cols).rows` 也说明 80 列下的最小页是 573 行，而非 24 行。前次评审基于 `minMaxLines` 推断“24 行恰好一页”的前提不成立；修复报告用直接页标识测量纠正了这一点，证据更强。

### 2.3 重新分类：维持合同违反，证据充分

固定头文件 `terminal.h:2348-2373` 写明：`SCROLLBACK_MAX_LINES` 是估计值，内部按页粒度裁剪，“actual available scrollback lines will almost always be higher than configured”；降低上限会立即删除完整的可裁剪历史页。本次观测到的却是**远低于**配置值（24 vs 500），与“almost always higher”的预期相反，也不在 `PageList max lines does not round larger limits` 测试覆盖的“cap > page”区间内。D8（`design.md:202-206`）只约定用 `SCROLLBACK_MAX_LINES` 配置 Codex 的 `scrollback_lines`，并未承诺精确环形留存；但在 500 行设置下仅留 24 行（损失 476 行，约 95.2%）不能由“页粒度舍入”解释为可接受语义差异。

修复报告的表述准确：“A1 的 476 行损失在实测一页以内，但页比整个设置档还大，不能从该界限推导出有效 500 行留存。”因此 A1 维持合同违反、保持严格 RED 是正确的保守裁定；最终是修复 native 页内精确裁剪能力，还是由用户/Spec 明确接受该差异，仍需后续决策，当前不能默认放行。

---

## 3. V2：软换行跨裁剪边界

`ghostty_corpus_clipped_wrap_reflow`（`corpus_tests.rs:268-301`）仍以 `assert!(failures.is_empty(), "discarded prefix returned: ...")` 结束；`ghostty_corpus_user_cap_wrap_reflow`（`corpus_tests.rs:304-329`）仍断言 `counts == [(0, 204), (0, 204)]`。两条测试均未删除、未弱化断言，也未新增 ignore/skip。

`core-on-final2.log` 显示两条测试均 FAILED：

- 第 88 行：`500 -> 200 -> 500, reflow 8 -> 16: (old, retained)=[(0, 204), (1, 204)]`，Ghostty 仍有 1 个 OLD 重现；
- 第 112 行：`discarded prefix returned: [(16, 1, "OLD22222KEEP3333..."), (80, 1, ...)]`，16 列与 80 列扩宽均重现 OLD。

报告 §3/§5.2 如实说明：固定 1.0.2 的 tracked ref 只能跟随坐标，不能删除页内已裁剪软换行前缀；盲目隐藏活动 cell 会吞掉后续真实输入，清空历史会丢弃 KEEP，禁止 resize 则破坏 ConPTY/布局合同；未找到同时保留合法历史、活动网格、模式和输入坐标的公开 ABI 安全修复。因此保留两条 RED、V2 不关闭。`tasks.md:135-140` 的 T2.6 仍为 `- [ ]`，状态行明确“V2 两条严格 RED 均未关闭……不勾选 T2.6”。这符合“保留 RED 须如实披露且 T2.6 未勾选”的复审要求。

---

## 4. P1-2：Ghostty 客户端长历史恢复

### 4.1 披露

`phase2-corpus-diff.md` §4.1 已有独立段落：“**P1-2：Ghostty 作为客户端恢复宿主长历史时，native 页裁剪可能使恢复历史少于宿主。** 原桌面逻辑只比较候选与 pane 自身旧历史，新 pane 的旧历史为 0，可能静默接受丢失……现在 Ghostty 候选必须用原 200,000 字符、2,000 行预算重新导出完整 canonical baseline，且未截断、与输入逐字节一致；否则在安装前拒绝并保留原画面。此为安全有限恢复，不等于跨引擎长历史完整恢复通过。”§7 待测试表也有对应行：“P1-2 Ghostty 客户端恢复宿主长历史 | 可能少于宿主；原新 pane 静默接受已复现。候选重新导出不一致则安全拒绝，长历史完整恢复缺口仍开放。”

### 4.2 修复与测试

`apps/desktop/src/terminal/model.rs:358-374` 在 Ghostty 客户端候选上新增收口检查：候选 backend 必须与现有 screen 相同；通过 `baseline_snapshot_request(200000, 2000, None).snapshot_with_integrity()` 重新导出完整 canonical baseline；`line_limit_truncated`/`char_limit_truncated` 必须为 false，且 `export.data.as_bytes() == history`；否则返回 `"Host baseline history cannot be retained exactly by Ghostty"`，不安装候选。原有 T3.6 proof、旧历史逐行位置比较及事务锁保留。

新增测试：

- `hosted_ghostty_client_rejects_truncated_long_history`（`output_protocol.rs:564-610`）：Alacritty 宿主 cap=1,000、600 条硬换行产生 597 行历史，带完整 origin proof、无预算截断；Ghostty 客户端 cap=500。空 pane 旧历史为 0，原行为返回 Ok，`desktop-red.log` 记录修复前 1 failed（exit 101）。修复后断言返回明确错误、画面不变；已有 Ghostty pane（本地历史 + offset=3）同样被拒绝且 `primary_history` 不变；`written_bytes_for_test().is_empty()` 证明不向 PTY 写入历史查询应答。
- `hosted_ghostty_client_accepts_exact_short_history`（`output_protocol.rs:612-650`）：40 条短输入的未截断宿主 baseline 可完整恢复，快照与 `primary_history` 与宿主一致，且无 PTY 写入。

`desktop-on-focused-final.log:246,250` 显示两条测试均 ok；`desktop-off-final.log:496,498` 显示 feature-off 下两条测试也 ok（native 缺库回退 Alacritty 后按 fallback 行为通过）。测试显式设置 `CODUX_T26_EXPECT_GHOSTTY=1` 防止缺库回退被误计为通过。

### 4.3 无新增落盘

修复路径只在内存中创建候选、重放、导出比较，没有文件 I/O；测试断言 `written_bytes_for_test().is_empty()`（无 PTY 写入）。报告 §4 明确“不新增任何输出或输入历史落盘”，与代码一致。

**保留意见**：安全拒绝只保证失败不污染 pane，不是长历史恢复一致性验收。复杂 emoji 的 canonical 导出可能不一致，也可能导致本可恢复的短历史被拒绝；报告已披露这是“有限恢复”，Ghostty 宿主 origin proof 仍保守为 false。该缺口保持开放，未被计作完整互通。

---

## 5. A3：复杂 emoji 开放差异

`phase2-corpus-diff.md` §4 表将 A3 列为“开放差异，不接受为可接受”；§5 说明复杂 emoji 含 ZWJ、国旗、VS16、肤色组合，两引擎字串完整、无 cell 重叠，但 regional indicator 宽度为 1/2，最终光标列 22/24，cells 与 ANSI data 不同；TUI 表格边框、光标定位、覆盖删除和跨后端 reflow/恢复位置可能不同。§7 待测试表也列 A3 为开放。

`ghostty_corpus_complex_emoji`（`corpus_tests.rs:331-370`）仍以 22/24 的实际宽度作特征断言并通过，但它是特征测试，不是共同几何合同通过的证据；报告没有用它推导 A3 可接受。A3 未被默认放行，处理正确。

---

## 6. 台账与任务状态

`implementation-gaps.md:125-129` 的 G8 首段已更新为“2026-12-07 T2.6 独立评审及修复复验（未关闭）”，明确引用前次 REJECTED 结果，并记录 A1（key 34 不限字节、key 35=500、整页 573、500 cap 仍只留 24 行、严格 RED；2,000 cap 达到页粒度下限）、V1 已修复、V2 两条 RED 保持、P1-2 安全拒绝但完整恢复开放、A2 接受附记录、A3 开放；结尾明确“T2.6、G8、Phase 2 与实际发布确认均不关闭”。

表行（`implementation-gaps.md:342-356`）也已同步：T2.1–T2.5/T2.7 为 ✅ 并标注各自缺口转 T2.6；T2.6 为“⛔ Windows 差分已实测，评审 REJECTED，未勾选 | A1/V2 未清零，A3 开放；P1-2 安全拒绝”；T4.1–T4.4 为“⛔ 未验收”；T4.5 为“Windows 只读审查已完成，未发现阻断项”；T5.1/T5.2 为“⛔ 未开始”。这与修复报告和 T4.5 结果一致，不再有“T2.1–T2.7/T4.x 仍写未开始”的漂移。

`tasks.md:135` 的 T2.6 仍为 `- [ ]`；第 140 行状态写明“独立评审 REJECTED……A1……仍为合同违反……V2 两条严格 RED 均未关闭……不勾选 T2.6”。任务状态与证据一致。

**后续**：本次复审的 ACCEPTED 结论尚未写入台账（修复 Work 无法预知复审结果）；下一轮台账更新应记录“修复后复审 ACCEPTED（仅指报告分类/披露/台账成立），A1/V2 仍开放，T2.6 仍不勾选”。这不是本次修复报告的缺陷。

---

## 7. 回归计数与默认行为

| 套件 | 报告计数 | 归档日志 | Exit | 核对 |
|---|---:|---|---:|---|
| Core feature-off 全量 | 152 / 0 / 0 | `core-off-final.log:165`：152 passed, 0 failed, 0 ignored | 0 | 一致 |
| Core feature-on 全量 | 231 / 5 / 0 | `core-on-final2.log:447`：231 passed, 5 failed, 0 ignored | 101 | 一致 |
| Desktop feature-on 恢复定向 | 23 / 0 / 0 | `desktop-on-focused-final.log:252`：23 passed, 0 failed, 318 filtered | 0 | 一致 |
| Desktop feature-off 全量 | 341 / 0 / 0 | `desktop-off-final.log:601`：341 passed, 0 failed, 0 ignored | 0 | 一致 |
| Vendored ConPTY 双引擎 resize | 1 / 0 / 0 | `pty-resize.log`：1 passed, 0 failed, 4 filtered（两次相同运行） | 0 | 一致 |
| Desktop feature-on 中间全量 | 336 / 4 / 0 | `desktop-on.log:636`：336 passed, 4 failed, 0 ignored | 101 | 一致 |

Core 的五条失败与报告清单完全对应：`ghostty_core_native_retention_limits`、`ghostty_core_capped_history_and_zero_limit`、`ghostty_corpus_page_retention`（三条 A1 严格 RED）与 `ghostty_corpus_clipped_wrap_reflow`、`ghostty_corpus_user_cap_wrap_reflow`（两条 V2 RED）。相对修复前的 232/2，新增三条 A1 RED 中有两条是原弱 oracle 测试转为严格判据、一条是新增页测量测试；同时新增一条大 cap 页下限通过（`ghostty_core_native_large_cap_page_retention`）。这些是有意收紧的测试，不是未披露的回归；所有最终运行均 0 ignored。

Desktop feature-on 中间全量的四条失败（`terminal_vt_backend_ui_states`、`terminal_vt_backend_action_headless`、`terminal_vt_backend_ui_native_window`、`terminal_vt_lifecycle_native`）来自既有 UI/设置/lifecycle 夹具对 feature-off 不可用态的断言；报告明确披露，未修改或忽略这些夹具，也未宣称桌面 feature-on 全量通过。该项属于 Phase 3/4 范围，不构成本次 T2.6 复审阻断。

Feature-off 默认行为：Core 152/0、Desktop 341/0，Alacritty 仍为默认后端，Ghostty feature 仍默认关闭；未更改依赖版本、Cargo.lock、系统 PTY、协议 DTO 或设置键。

---

## 8. 非阻断观察

- **O-1（兼容性）**：`scrollback_limits_match`（`core.rs:219-240`）把 key 34 的非 0/非 -4 状态视为不匹配，并在 `set_scrollback` 中返回 `OperationFailed`。Windows 实测为 -4；若其他平台把不限字节报告为具体 `usize::MAX` 值（status 0），Ghostty 引擎构造会失败并回退 Alacritty。这是 fail-closed，但 Linux/macOS 待测试，后续应确认各平台 key 34 的 NO_VALUE 表示。
- **O-2（健壮性）**：`set_scrollback`（`core.rs:242-261`）先 `set(29)` 再 `set(28)`；若后者失败，native line cap 已改变而 `scrollback_lines` 仍是旧值。错误会向上传播，且下一次 resize 会按旧值重新应用并自愈，但中间态不一致。建议后续调整为先写 byte cap 或失败时回滚 line cap。
- **O-3（P1-2 保守拒绝）**：`model.rs:365-373` 的逐字节 canonical 导出比较，可能在复杂 emoji、软换行等 canonicalization 差异下拒绝本可恢复的短历史。报告已披露这是有限恢复；后续若要扩大 Ghostty 客户端可恢复范围，需要定义可证明的等价判据，而不是放宽为文本猜测。
- **O-4（恢复成本）**：每次 Ghostty 客户端恢复都会创建候选并重新导出最多 200,000 字符/2,000 行（`model.rs:365-367`）。该成本有界但未测量；长历史/高频恢复场景建议后续做性能观测。
- **O-5（桌面 feature-on 全量）**：四条夹具失败已披露，但意味着桌面 feature-on 全量仍非绿色。T2.6 不以桌面全量为验收范围；Phase 3/4 应单独处理这些 feature-off 不可用态断言。
- **O-6（A1 子页判据）**：500 档的严格 500 判据在固定 ABI 下必然失败，这是有意保持合同违反可见。它会使 Core feature-on 全量持续为 5 failed，直到 A1 通过 native 能力、合同修订或用户接受解决；报告已说明，不应被误读为测试不稳定。
- **O-7（日志计数）**：`pty-resize.log` 包含两次相同的 1 passed 运行；报告按 1/0/0 计数，属于保守计法，不构成冲突。
- **O-8（“无公开 ABI”结论）**：报告称固定 ABI 没有调整 page 容量或精确裁剪页内历史的公开接口。头文件选项枚举中确无 page 容量选项，且实测页 573、cap 2000 行为一致；但“无接口”是 absence 结论，后续若上游提供新 ABI 应重新评估。

---

## 9. 结论

- **reviewVerdict: ACCEPTED**（仅指修复报告的分类、披露、测试与台账记录经独立复核成立）。
- A1 已从“可接受语义差异”纠正为“合同违反，开放”：键 34/35 证明配置已生效，但 500 档实留 24 行；实测页 573 行，24 行是整页驱逐后的尾部，不是一页；476 行损失小于一页，但页大于整个 cap，不能据此放行。大 cap 的页粒度下限测试通过，`(1..=500)` 过宽 oracle 已废除。
- V2 两条严格测试未弱化、仍 RED，报告如实披露，T2.6 未勾选。
- P1-2 已在 §4.1/§7 披露，Ghostty-as-client 长历史（597 行 > 500 cap）安全拒绝测试与短历史接受测试均通过，无新增输出/输入历史落盘；长历史完整恢复仍开放。
- A3 保持开放，未默认放行。
- 台账 G8 首段、表行与 `tasks.md` T2.6 状态已同步 REJECTED 与实测状态。
- 回归计数与归档日志一致；feature-off 默认全绿；desktop feature-on 四条夹具失败已披露，不构成 T2.6 阻断。
- **A1/V2 合同违反仍未清零，T2.6 不得勾选，含 Ghostty 的发布不应通过；本复审不构成发布授权。** 下一轮应处理 A1 子页留存能力/合同取舍与 V2 精确裁剪，扩大 A3 复杂编辑/换行/跨引擎布局证据，并在台账记录本次复审结论。