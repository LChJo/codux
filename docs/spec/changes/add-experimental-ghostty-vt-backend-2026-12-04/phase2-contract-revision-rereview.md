# 选项 a 合同修订独立复审归档（只读）

> **归档日期**：2026-12-07
> **来源 Work**：`work_f32221a4-b1f2-44bf-bac2-5529b5cf4057`
> **来源 resultId**：`work_result:partner_run:action_1be3ede5-b9e4-4fbd-a151-393f4b686d8a:COMPLETED`
> **复审方式**：只读。复审方仅用 `read`/`grep`/`find`/`ls`/`git_read` 核读，未修改任何文件，未重跑回归；测试结论以 `target/t26-contract-revision/`、`target/t26-a3-fix/`、`target/t26-a3-emoji/` 的归档日志与 `.exit` 为准。
> **reviewVerdict**：ACCEPTED_WITH_LIMITS。完整性、范围、断言零未授权弱化、回归证据、门槛保留、一致性六项通过，无 blocking finding。

## 归档说明与限定范围

复审对象是[逐项修订报告](phase2-contract-revision-option-a.md)及其引用的 Spec、design、tasks、GAP 台账和测试证据。分隔线之后是复审原文的逐字归档。归档方没有改写原文的结论、数字、行号和措辞。原文首行写“限定范围与 advisory 见 §5”，这部分内容实际位于原文第 8 节；归档方保留原文写法。

复审的限定范围如下，细节见原文第 8 节：

- A3.10/A3.12 的安全拒绝证据只有 Core 原语的差异判据。真实设备环境可用时，应补一条专项拒绝用例。
- A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 跨引擎几何差异仍开放。
- Desktop feature-on 的四项既有 native window/lifecycle 夹具 RED 未修改，也未计为通过。
- Debian 10、macOS 双架构、真实设备/WSL 等其他环境仍为待测试。

归档时保留的门槛：T2.6 未勾选，G8/Phase 2 未关闭，T4.3/T5.1 门槛不变。本归档不构成发布授权或本人签署。

---

**reviewVerdict：ACCEPTED_WITH_LIMITS**（无 blocking finding；限定范围与 advisory 见 §5）

复审方式：仅用 `read`/`grep`/`find`/`ls`/`git_read` 只读核读；未修改任何文件，未重跑回归。测试结论以 `target/t26-contract-revision/`、`target/t26-a3-fix/`、`target/t26-a3-emoji/` 的归档日志与 `.exit` 为准。

## 1. 完整性：通过

修订报告 `docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/phase2-contract-revision-option-a.md` 的八行对照覆盖 A1.1/A1.2/A1.3、V2.1/V2.2、A3.3、A3.10、A3.12，每行均含原文摘录、修订文本、证据编号与安全回退/拒绝行为。

证据引用可解析，关键行号已核对：

- A1.1：`target/t26-a3-fix/core-on-final.log` L7–16（key 34 = -4、key 35 = 500、页 573、实留 24）。
- A1.2：同文件 L363–422（Alacritty 504/500、Ghostty 28/24，共同 offset 仅 `totalLines` 差异）。
- A1.3：同文件 L466–470（原严格断言 `left: 24, right: 500`）。
- V2.1：同文件 L333–347（16 列历史 `OLD22222`、80 列三段 OLD；Alacritty 无 OLD）。
- V2.2：同文件 L459（原期望 `[(0,204),(0,204)]`，实测 `[(0,204),(1,204)]`）。
- A3.10：同文件 L292–306（同 data、`wrappedRows` 歧义）；`target/t26-a3-fix/focused-final.log` L6–8 为 native keycap 探针。
- A3.12：同文件 L282–289、L26–51、L54–74（8→9 重复 H3/丢 🇸Q；9→8 缺 H3）。
- A3.3：`target/t26-a3-emoji/focused-final.log` L243–244/L249（`1\u{20e3}` vs `1\u{fe0f}\u{20e3}`）、L138/L231/L269/L277/L49（编辑、keyframe、reflow、table、baseline 失败）；心形 `[0x2764,0xfe0f]` 保持。
- E7：`poc-e1-restricted/final-controls.log` L9–11（原生 500 仅 24 行、byte cap 400000B 仅 586/2000 的反例）。

安全行为逐项具备：A1 容量/完整性不匹配拒绝候选；V2 不把裁剪当安全擦除、reflow 证明失效拒绝重连；A3.3 不补造 VS16；A3.10/A3.12 完整性不可证时拒绝历史恢复并保留原 pane。P1-2 短历史接受、长历史拒绝在 `desktop-on-final4.log` L530–531 仍通过。

## 2. 范围：通过

`specs/terminal-vt-backend/spec.md` 新增 Requirement「实验后端文档化可接受差异与限制」明确限定“只适用于实际启用的固定 Ghostty 1.0.2 实验引擎，或包含该引擎的恢复组合”，并声明不适用于默认 Alacritty、不改变其精确留存/字符完整性/恢复合同。原「跨后端终端语义合同」「宿主权威与远端作用范围」「ConPTY resize 一致性」「快照差分」仅增加限定句，Alacritty 原文保留。

测试侧 Alacritty 仍严格：A1 仍为 500/504/offset 500；V2 Alacritty OLD 计数为 0；A3 非 keycap 文本、心形 VS16、同引擎 DTO 均按原判据比较。未发现把例外扩大到 Alacritty 或其他字符/几何的文本。

## 3. 断言零未授权弱化：通过

以修订前 `target/t26-a3-emoji/original-corpus.rs` 与 `baseline-red.log` 对照当前测试：

- A1.1：`retained >= 500` → `page_rows == 573`、`retained == 597 - page_rows`，同时保留 key 34 不限字节、key 35 = 500、resize 后 `scrollback_limits_match(500)`。
- A1.2：`retained == 500` → `retained == 24`；共同尾部逐行相等、共同 offset/overscan/滚动钳制/零 cap 仍严格。
- A1.3：offset 500 → 24；共同 cells/data/wrapped_rows/cursor 及零 cap、重新升档后的完整快照仍相等。
- V2.1：原“不得出现任何 OLD” → 仅接受指定 OLD22222 一次（16 列）或三段各一次（80 列），六个 KEEP 段各一次；Alacritty 仍 0。
- V2.2：`[(0,204),(0,204)]` → `[(0,204),(1,204)]`，KEEP 204 不变。
- A3.3：仅把字面 `1️⃣` 期望为 `1⃣`；心形与其他码点不变；native 探针断言 raw == ffi == `[0x31,0x20e3]`。
- A3.10：仅 `label == "tight" && src == 1 && dst == 1` 允许 `wrappedRows` 由 `[true,false,false,false]` 变为全 false；其余 DTO 通过 `after == expected_snapshot` 完整比较；0→0、0→1、1→0 在独立测试中按原判据运行。
- A3.12：跨引擎方向精确记录 8→9/9→8 及 H3/🇸Q 特征；同引擎仍 `after == s` 且历史相等；compact replay 四方向均保留原文字。

A3 的 keycap 与非 keycap 已拆分为独立测试（`a3_sequences`/`a3_keycap_sequences` 等），非 keycap 断言未改。A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 仍按各引擎几何合法性与文字检查，未新增跨引擎等价断言，报告明确列为开放。未发现新增 `#[ignore]`/skip；仅 `ghostty_ffi/tests.rs` 有两个既有 ignored，feature-on 全量使用 `--include-ignored`，最终 0 ignored。`target/debug/deps/ghostty-vt.dll` 不存在，临时副本已移除。

## 4. 回归证据：通过

| 入口 | 日志行 | Passed | Failed | Ignored | Exit |
|---|---|---:|---:|---:|---:|
| 原 Core feature-on 严格判据 | `baseline-red.log` L720 | 234 | 13 | 0 | 101 |
| A3 定向 | `focused-final4.log` L325 | 20 | 0 | 0 | 0 |
| Core feature-on 全量 | `core-on-final4.log` L708 | 256 | 0 | 0 | 0 |
| Core feature-off 全量 | `core-off-final4.log` L158 | 152 | 0 | 0 | 0 |
| runtime-live 默认 | `runtime-live-final4.log` L425 | 340 | 0 | 1（既有 `owner_probe_child`） | 0 |
| Desktop 默认 | `desktop-off-final4.log` L578 | 341 | 0 | 0 | 0 |
| Desktop 实际 feature-on | `desktop-on-final4.log` L607 | 337 | 4 | 0 | 101 |

Desktop 四项失败与 `target/t26-a3-fix/desktop-on-final.log` L612–615 完全一致，均为既有 native window/lifecycle 夹具，未被修改或计为通过。原 247 个 Core 测试名保留、新增 9 个拆分用例的声明，经 `ghostty_ffi`（11）、`corpus_tests`（20→29）、`ghostty_core_tests`（10）、`headless_screen::tests`（95）名称抽查及总数 247→256 核对一致。

## 5. 门槛保留：通过

- 500/2000/200k、固定 1.0.2、无新增输出/输入历史落盘、feature 默认关闭（`crates/codux-terminal-core/Cargo.toml` `default = []`）、Alacritty 默认、Windows no-pull（`ghostty_ffi/core.rs` 的 `set(41, &false)`）均未见改动。
- G3/G5/G9 仍标记待测试；T4.3/T5.1 未勾选；Debian 10、macOS 双架构、真实新新/新旧设备、WSL 等仍为待测试而非通过。
- `tasks.md` T2.6 仍为 `[ ]`；`implementation-gaps.md` G8 明确“未关闭”；报告收口判定明确 T2.6 不勾选、G8/Phase 2 不关闭，且声明无提交/推送/发布、不构成发布授权或本人签署，T5.1 独立确认与 U10/T4.3 门槛保留。

## 6. 一致性：通过

`design.md` D8（L208–210）记录 v19 选项 a、E0 前提不成立、方案 B 通用 D8/E1/E2/E5 gated off、受限 E1 不接入产品；`tasks.md` L135–143 记录 v19 状态、计数与 T2.6 未勾选；`implementation-gaps.md` L127、L150–171、L376 记录 G8/T2.6 与 v19 决策；`spec.md` 新 Requirement 与报告逐项对应。未发现相互矛盾的“已放行/已发布”表述。

## 7. Blocking findings

**无。** 未发现违反 `contract-revision-option-a` 或其他当前用户需求的实质违规，因此无需指认违规需求 id。

## 8. 限定范围与 advisory（不混入 blocking）

1. **A3.10/A3.12 的安全拒绝证据边界**：本次测试是 Core 原语的差异判据，不代表已实测每个 emoji 样本在真实设备的候选拒绝结果；报告已明确披露，通用 P1-2 拒绝测试通过。建议在真实设备环境可用时补一条 A3.10/A3.12 专项拒绝用例。
2. **A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 几何差异仍开放**：当前测试只保证各引擎几何合法性与文字，不证明跨引擎几何等价；报告已单列开放，未用 Core 全绿替代收口。
3. **Desktop feature-on 四项 RED**：与 A3 修复轮一致，未被修改或计为通过；属于 Windows 测试完成度的既有缺口，不是本次合同修订的违规。
4. **其他环境待测试**：Debian 10、macOS 双架构、真实设备/WSL 等保留为待测试，不是通过。
5. **历史报告措辞**：`phase2-corpus-diff.md`、`phase2-retention-rereview.md` 仍保留“REJECTED/合同违反”的历史结论；新报告已说明其为报告时点状态。建议仅加交叉引用，不重写历史。
6. **E3 引用**：`phase2-contract-revision-option-a.md` 的 E3 work result id `action_24a3fa8d-0583-468d-8eda-281f5b3f5fe6` 未在本轮读取的证据索引首屏出现，但 `phase2-corpus-diff.md` 文件路径可解析；如需审计可再核对完整索引。
7. **测试设计小点**：非 keycap 的 `a3_table` 拆分用例以 `AB` 作为末行，keycap 末行在独立 keycap 用例中；不影响合同判据，仅为覆盖描述上的细微差别。

**结论**：选项 a 合同修订在完整性、实验后端限定范围、断言零未授权弱化、回归证据与门槛保留方面均成立；建议按 ACCEPTED_WITH_LIMITS 接受，限定范围即上述开放几何、Core-only A3.10/A3.12 证据、Desktop 四项既有 RED 及其他环境待测试。
