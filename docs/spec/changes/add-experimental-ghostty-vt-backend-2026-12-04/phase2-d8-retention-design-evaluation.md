# D8 修订设计评估：精确留存、reflow 与恢复

日期：2026-12-07。状态：设计评估完成，修订提案未生效，未授权实施。

## 1. 背景与评估结论

v17 决策门已答复选项 c（`TIMEOUT_DEFAULT` 应用推荐项，按用户选择同等处理）。授权范围是评估 Rust 侧精确留存层、native 预算余量及逻辑裁剪，并论证 A3.10/A3.12 的恢复方案。此决定不批准修改 D8、产品代码、测试或发布。

**推荐先论证候选 B：有界 native 预算余量 + Rust 精确留存边界 + 可验证的重建事务。** 在普通硬换行场景，此方案有希望消除产品侧 A1；但固定 1.0.2 ABI 未提供可靠的页内删除和完整状态重建能力，V2 尚无通用安全解。候选 A（独立 Rust 影子历史）可作为备选，成本更高，同样需要解决活动网格的真实状态。A3.10 需要无歧义的 Codux 格式扩展；A3.12 需要可证明的源分界和目标行映射。两者均只能提出条件性可行方案，不能保证所有跨引擎状态可表示。

本次未重跑实验，未修改 Spec、测试或代码。五条 A1/V2 严格 RED 及 A3 残留均保持。T2.6、G8、Phase 2 不关闭。

### 1.1 证据来源

以固定 Windows x64、vt-1.0.2（commit `573c4a21e02311ae87844af26b6a7a179f82858e`）的归档证据为依据。下表的 ACCEPTED 仅适用于报告分类、测试证据和台账复审，不代表合同违反已清零。

| 证据 | 归档与结果 ID |
|---|---|
| 留存修复链，native 上限、页跨度、P1-2 | [phase2-retention-fix.md](phase2-retention-fix.md)，`work_result:partner_run:action_02c764de-ec73-499a-aafe-03491bc2c279:COMPLETED` |
| 留存独立复审 | [phase2-retention-rereview.md](phase2-retention-rereview.md)，`work_result:partner_run:action_8db2888c-a5a2-411f-8bf2-b49ea12bdde6:COMPLETED` |
| A3 扩展与修复链 | [phase2-emoji-a3-evidence.md](phase2-emoji-a3-evidence.md)、[phase2-emoji-a3-fix.md](phase2-emoji-a3-fix.md)，`work_result:partner_run:action_ab55efa5-1ad0-4cfd-87d3-eda8275747f7:COMPLETED` |
| A3 独立复审 | `work_result:partner_run:action_83df67df-c1bf-4da9-b119-1ad0914c62fd:COMPLETED` |
| 现有恢复和证明 | [phase2-keyframe-recovery.md](phase2-keyframe-recovery.md)、[phase3-history-proof.md](phase3-history-proof.md)、[协议](../../../protocol.md#terminal-history-recovery-proof-v1) |
| 现行约束 | [design.md D8、U10、D8 增量](design.md)、[tasks.md T2.6/T4.3](tasks.md)、[缺口台账 G8](implementation-gaps.md)、[正式 Spec](specs/terminal-vt-backend/spec.md) |

代码核读入口（仓库根目录相对路径）：`crates/codux-terminal-core/src/headless_screen.rs`、`headless_screen/ghostty_engine.rs`、`ghostty_ffi/core.rs`（后两者相对于该 crate 的 `src/`）；`crates/codux-runtime-live/src/terminal_pty/capture.rs`。仓内 `native/include/ghostty/vt/` 实际只有 `version.h`，完整固定头文件见本变更目录 `poc-windows/reproduction-20261206/install/include/ghostty/vt/{terminal,grid_ref,grid_ref_tracked}.h`。不依赖上游 main 或未来 ABI。

### 1.2 根因与必须保留的失败证据

| 问题 | 已有事实 | 当前裁定 |
|---|---|---|
| A1 | key 34 为 `NO_VALUE (-4)`（不限字节），key 35 为 500；80×4 输入 600 条编号行，裁剪前应有 597 行历史。完整页 573 行，驱逐后只剩 24 行。相对应保留的 500 行少 476 行（95.2%）。2,000 档实留 1,451，满足原页下限 1,428。 | 500 档违反合同；2,000 档仅原页粒度判据通过，非精确留存证明。固定 ABI 无调整页容量或页内精确裁剪接口。 |
| V2 | 8→16 列可重现 OLD 于历史，8→80 可重现 OLD 于活动区；500→200→500 后 8→16，Ghostty 的 OLD/KEEP 为 1/204，Alacritty 为 0/204。 | tracked ref 只跟随坐标。扩大预算、隐藏 cell、清空全部历史或拒绝 resize 均不能同时满足共同合同。 |
| A3.9 | 紧边界 `12345🇨🇳Z` + `NEXT` 原被后续 CUP 覆盖；同版本临时 grid 试排移位后，指定样本文字完整。 | 指定文字测试 GREEN，几何及全部模式未通过。 |
| A3.3 | C ABI 直接读取 keycap 返回 `[0x31,0x20e3]`，Rust FFI 一致；VS16 在 adapter 之前缺失。 | native 公开 ABI 责任层已定位。不得在 Rust 中补造 U+FE0F。 |
| A3.10 | 8×4 同一 Ghostty 引擎，软换行与硬 CUP 定位的 keyframe 字节完全相同，wrap 分别为 `[true,false,false,false]` 与全 false。 | 现行独立 keyframe 信息不足；基于省略 CUP 的试验已因 4 个既有测试失败撤回。 |
| A3.12 | 8×4、无 keycap、未达 cap 的样本，两源 compact ANSI 相同；Alacritty 源总行 8、Ghostty 源 9。0→1 replay 为 9 行，重建重复 H3、丢 🇸Q；1→0 replay 为 8 行，重建丢 H3。 | 独立的源/目标历史与活动区分界漂移，非 A1 cap。 |

原五条严格 RED：`ghostty_core_native_retention_limits`、`ghostty_core_capped_history_and_zero_limit`、`ghostty_corpus_page_retention`、`ghostty_corpus_clipped_wrap_reflow`、`ghostty_corpus_user_cap_wrap_reflow`。分别覆盖原生留存、产品可见精确留存/零 cap、差分、两个 reflow 反例。`target/t26-retention-fix/core-on-final2.log` 为 231 passed / 5 failed，exit 101；A3 后 `target/t26-a3-fix/core-on-final.log` 为 234 / 13，exit 101（原 5 条 + 8 条 A3 RED）。原 152 core、341 desktop feature-off 通过证据保留；未声明本次复验。

特别注意：第一条直接构造 `CoreTerminal::new(80,4,500)`，读回 key 35=500 并要求实际至少 500 行。任何只改 `GhosttyEngine`、不改 native 的设计都不能让这条原生断言原样转绿。调整 FFI 测试的请求含义或把该测试排除也不算修复。即使 adapter 达到精确留存，也须保留原失败证据，另由用户决定是否修订 native 与产品层合同及对应验收对象。本提案不变更判据。

## 2. 目标、边界与不变量

目标是在现有 ABI 内，考察能否把 Codux 逻辑留存与整页物理分配分开。设 `L` 为当前逻辑历史行上限（正常档 500/2,000；其他现有允许值及零 cap 语义不变），`H` 为历史行数，不包含活动网格 `rows`。候选设计应满足：

- 普通硬换行：在无其他已定义的清除操作时，历史恰为最近 `min(已产生的历史行数,L)` 个物理行，顺序、样式、链接、宽 cell、wrap 一致。不能用共同尾部比较掩盖不足 500 行。2,000 档也以逻辑精确为设计目标。
- reflow：删除的是已裁剪的 cell/grapheme 段及其逻辑行前缀。宽度变化只允许对仍合法内容再排版；新 `H` 可能因 reflow 自然改变，再夹紧到 `L`，不按旧物理行数补造行。cap 降低、零 cap、清屏及跨备用屏切换均不得在随后增 cap 或 resize 时恢复旧段。
- 所有画面来源一致：`total_lines=H+rows`（主屏）、offset、overscan、历史导出、选择及复制、prompt/image 锚点、活动区光标与输入坐标共享同一行映射。备用屏按现有合同独立处理。Windows `RESIZE_PULL_SCROLLBACK=false` 保持，OS PTY resize 不改。
- 现有 `500/2000/200k` 策略不变；200,000 是导出字符预算，不能当作 500/2,000 行 grid 的内存上界。不能为满足 RSS 而静默截短精确留存，或扩展用户可访问历史。
- 默认 Alacritty，`ghostty-vt` 默认关闭；仅 Ghostty feature 内的实现允许新增内存层。1.0.2 固定源码离线构建、DLL/import library 不变。现行 wire/DTO/设置键不改；Codux DTO 和 keyframe/compact ANSI 仍是唯一权威。
- D8/U12 无 native snapshot 持久化或上 wire，不新增输出/输入历史落盘；D11 effects 白名单不变。重放、内部试排不产生输入应答或用户事件。不得利用历史记录猜测当前模式或绝对行身份。

## 3. 当前架构及候选模块边界

现有 `CaptureReader` 在 `output_commit` 边界更新 `RingHistory`、向 screen worker 提交 PTY 输出并通知订阅方。`RingHistory` 是有字节上限的文本 chunk 队列，维护字符水位及 ANSI 安全截断；它不保存已解析 grid、软换行或逐 cell 样式。真实定义在 runtime-live 的 `terminal_pty/capture.rs`，terminal-pty 还有独立文本 ring。不能把任一文本 ring 当成精确历史或完整 VT 状态。现有可选 `CODUX_TERMINAL_CAPTURE` 调试开关不纳入生产留存设计。

`GhosttyEngine::feed` 使用增量 VTE policy parser 划分部分 OSC/CSI 和 screen switch，native `write` 后在 worker 外围收集 effects；一次普通写可包含大量滚动。`CoreTerminal` 封装 `write/resize/set_scrollback`、`screen_cell/screen_wrapped`、viewport 读取及 tracked origin，`history_origin()` 在已失效 reference 时返回 0。`history()` 目前以 native 行数减 origin 再 `min(scrollback)`，不是独立留存。`constrain_viewport()` 在 feed、resize、cap 变更时设置 origin，但不能阻止 native reflow 读取隐藏前缀。

以下均为拟议模块和接口名，不是当前代码：

```text
PTY → CaptureReader + RingHistory（现有字节/文本管线不变）
            │ output_commit / worker 消息顺序
            ▼
    HeadlessTerminalScreen → TerminalScreenWorker
      ├─ AlacrittyEngine（现状）
      └─ GhosttyEngine（单线程所有权）
           ├─ CoreTerminal（固定公开 FFI，实际 VT 状态及 live effects）
           ├─ RetentionLedger（逻辑 cap、行身份、epoch、已裁剪边界）
           ├─ RetainedRows / NativeWindow（候选 A / B）
           └─ RecoveryPlanner（Codux 表达、试排、验证、提交）
                ↓ 同一代次的 canonical projection
        DTO / keyframe / compact ANSI → 原 baseline/V1 gate → 原消费者
```

`RetentionLedger` 仅在 worker 持有，每次变更后原子推进 `generation`；记录 screen kind、逻辑行 ID、段内 grapheme/cell 范围、物理行映射、wrap、裁剪水位、完整性状态及 selection epoch。ID 是本实例内分配的标识，不从字符串 hash、页指针或 raw `outputSeq` 推导。软换行跨边界后，首个保留段必须记录“前缀已删除”，不可继续链接旧段。任何无法观察的 mutation 将证明标为 unknown，不凭 `tracked_ref` 返回 0 推定原点完整。

需要提供内部 `before_mutation/after_mutation`、`set_logical_cap`、`project_viewport/export_history`、`plan_resize/validate_candidate` 等职责；FFI 只暴露已有 API 的安全读写和临时引用生命周期，不引入私有结构操作。ABI 没有“每滚出一行”的可靠通用回调，采集或映射的正确性必须单独验证，不能假定每次 `write` 只滚一行。所有底层错误均显式传播；不能让部分 cap 写入或失效映射仍被发布为有效 snapshot。

## 4. 候选 A：Rust 独立影子 scrollback

### 4.1 数据流与接口

新增 feature-gated `RetainedRows`，采用 `VecDeque<Row>` 或分块 ring。每行保存已有 Codux 语义的 grapheme、宽度和 spacer、样式/颜色/OSC 8 链接、wrap、逻辑行 ID 与段起止位置。字符串、样式可在实例内驻留并引用计数；不保存 native snapshot 或 grid ref。`CoreTerminal` 保留活动网格，并配置尽可能小、但经证明足够采集的 native 历史窗口。不能直接设 0 后假定滚出行仍可读。

在每次可能导致历史变更的 feed、resize、clear、cap、主/备用屏切换前后，用 `screen_cell/screen_wrapped` 复制已确认滚出行。须在 native 驱逐之前完成交接。实现路径是解析到可证明的滚动/编辑边界，必要时进一步细分 feed，验证完整行身份及滚动量。普通 `PROCESS_CHUNK_BYTES` 分块不构成这一证明。若在高吞吐单次写、全屏清除、滚动区、宽字符自动折行、同块切屏等情况下无法无损交接，候选 A 的通用采集即失败。不得靠重复文本匹配或行计数差猜测。

每次变更后，Rust ring 删除超过 `L` 的行，零 cap 清空 ring，并维护首段裁剪标记。`GhosttyEngine::primary_history/parsed_history_export/snapshot` 及 scroll/offset/overscan 改为使用 Rust ring 与活动网格拼接视图；不再从 native viewport 直接读取已转存的历史。`RingHistory/CaptureReader` 不改；原共享拦截层的 prompt/image 坐标须以统一逻辑坐标计算，删除旧锚点、按可信映射迁移合法锚点，无法映射则不提交重建。

### 4.2 A1 与 V2 的可行条件

若能证明所有滚出段均在驱逐前复制，A1 在产品层可做到精确 500/2,000 行，即使 native 仍按页丢弃。采集复杂度接近另一个 VT 解析器：`ICH/DCH`、滚动区域、延迟 wrap、spacer、隐屏、reset 和未知序列均需正确处理。独立 Alacritty 影子解释器不是等价来源（已知 emoji 宽度不同），不能用它替代 Ghostty grid。若只能覆盖普通行，不能声称通用 A1 通过。

Rust 对保留逻辑行做 reflow 时可严格删除旧段，按目标 native 宽度及 wrap 规则布局合法内容。然而 native 活动网格仍可能在 resize 后吸收其自身隐藏的旧前缀。要避免 V2，必须在交界处真正切断 native 参与 reflow 的旧内容，并证明当前光标、延迟换行、输入模式、滚动区、当前/保存属性、隐藏主屏等状态重建与原合法状态等价。零 cap、`ED 3` 或单纯 Rust 裁剪无法完整证明这一点；`ED 3` 还可能丢掉 KEEP。独立 shadow 若接管活动格和所有 VT 输入语义，实际上成为第二套 VT 实现，超出本轮精确历史层目标。固定 ABI 下候选 A 不能保证 V2 清零。

### 4.3 资源、恢复及回滚

假设 80 列，每 cell 紧凑存储平均 16～32 B（估算，不是现有 Rust struct `size_of`），每行额外 32 B。500 行约 0.63～1.24 MiB，2,000 行约 2.50～4.94 MiB；稀疏表示可少于此值，复杂 grapheme/链接及分配器可能高于此值。另有 native 活动页及采集窗口，不能只按 Rust ring 估 RSS。1/10/100 终端的 Rust 新增估算分别为 0.63～1.24 / 6.3～12.4 / 63～124 MiB（500 档）或 2.50～4.94 / 25～49.4 / 250～494 MiB（2,000 档）。

吞吐额外代价至少为滚出行数 × 列数的跨 FFI 读取及编码；如果要逐 mutation 扫描全部历史，代价会升到每次 `O(L×cols)`，应判为不适合作热路径。快照历史行可从 Rust 读取，减少重复 FFI；resize 需重排 `O((L+rows)×cols)`、再验证活动网格，短时双份缓冲。T4.3 必须测量峰值而非只算稳态。

内部 ring 不另设恢复格式。输出仍用统一 Codux DTO/ANSI 和 V1，只有从会话原点连续观察、无任何淘汰/清除/未证 reflow 且同次原子导出时，才可考虑 `primaryOriginComplete=true`；一般仍 false。完整性未知就拒绝历史恢复。现有跨进程重启不依赖 ring；销毁后释放，不新增落盘、wire 或输出 capture。

跨引擎测试须比较每个 offset 的 DTO、history、wrap、样式、锚点和后续 editing；A3.3 未解决时不可用 shadow 恢复输入缺失码点。可回滚性：以 Ghostty 独立实现开关/提交为边界，后继未授权实施时不创建任何配置键；失败撤销该层或禁用 feature，新终端回到 Alacritty，现有终端不能中途静默换引擎。

## 5. 候选 B：native 预算余量与 Rust 逻辑裁剪（推荐论证路线）

### 5.1 数据流与预算

让 native 继续承担已解析历史与活动网格，避免复制全部 cell。将 `GhosttyEngine.scrollback` 的逻辑 cap 与 `CoreTerminal` 的物理 cap 分离。拟议 `NativeWindow` 记录实际配置、读回结果、几何、最早合法边界和物理到逻辑映射。`RetentionLedger` 仅记录行/段元数据及必要的重建暂存，外部不得读取隐藏余量。

对于普通整页驱逐，若能证明在指定几何和负载范围内最大有效页跨度为 `Pmax`、且无额外字节/多页驱逐约束，则物理行 cap `N=L+Pmax-1` 可覆盖原 `N-Pmax+1≥L` 下限。80 列观测 `P=573`，以此作算例（非通用上界）：500 档 `N=1072`，2,000 档 `N=2572`。逻辑 cap 仍为 500/2,000，0 档不加余量，下降立即永久删除逻辑边界之前的段。调整列宽须先验证新旧几何及 transition 所需余量；不能用 573 常数覆盖所有尺寸，也不能把无限 native cap 当作默认解。`SCROLLBACK_MAX_LINES`、`SCROLLBACK_MAX_BYTES`、data key 34/35 读回仍由 FFI 校验；若设额外 byte cap，它必须不造成精确行留存不足。超出可证明预算、算术溢出或部分设置失败应拒绝候选，不默默按小 cap 继续对外声称精确。

计算 `N` 需要固定源码页布局分析和后续只读测量，包含 resize 时多页重分配、样式/链接等附加数据、活动区交叠及极端列宽。`grid_ref.node` 仅可在不变 grid 内比较页边界，不用于跨 mutation 行身份。若无法建立 `Pmax` 或多页驱逐的保守上界，A1 保证也不成立。不得根据驱逐后的 `H` 再增 cap，并宣称已找回丢失历史。

### 5.2 精确视图与 reflow 事务

普通 feed 后，依据已证明的行映射，只将最近 `min(合法历史行数,L)` 作为逻辑历史。物理存储不足或行映射不连续时明确失败；`history_origin` 只作为坐标辅助。所有外部访问统一由逻辑索引转换为 physical row，snapshot/copy/selection/overscan/ANSI 导出均用同一 `NativeWindow`。不能只改 `total_lines`。主/备用屏切换时保存主屏逻辑裁剪边界，避免 cap 下降又调高时复活；隐藏主屏不可验证时，完整性保持 unknown。与 `CaptureReader/RingHistory` 的字节水位和数据流不变。

V2 需要独立的 resize 事务，不能依靠上述视图过滤。拟议过程：

1. worker 停在 feed 边界，冻结当次逻辑行/段映射、合法历史和活动区（Codux 内存表示）、必要状态与光标/锚点。对跨裁剪边界的 wrap 链标记首段已切断。未证状态立即判定不能安全重建。
2. 在临时同版本 native 实例中尝试仅用合法段重建；按源行元数据和目标宽度重新排版，执行所需 resize。临时实例无 live responder、事件 sink、历史 capture。不得把已裁剪前缀输入候选，也不允许按字符串删除 resize 后的 OLD。
3. 验证候选所有合法内容恰一次、无旧段、真实活动网格、光标（包括 pending-wrap）、模式、主/备用屏、保存/当前属性、滚动区、锚点和输入坐标等价；ConPTY 不从历史拉回。补充下一步编辑/查询的等价验证。只有存在完整可观察、可重建的状态子集并证明未来行为等价，才能原子提交，更新 selection epoch，之后恢复原 live effects 路径。不能利用只对外隐藏 cell 的假网格。
4. 任何验证失败，不安装候选；恢复事务按既有合同明确拒绝并保留旧 pane。对 live resize，保留旧 candidate 仅是事务安全，并不等于满足用户要求的 resize。无通用安全实现就停止该设计的发布放行，不允许禁止正常 resize、吞掉后续输入、静默切换引擎或清空合法历史来交差。

固定 1.0.2 公共 ABI 不保证能完整读取并写回全部 VT 状态。现有 `restore_visible_wrapped_rows` 仅以 ANSI autowrap 重绘，`prepare_keyframe` 仅针对特定普通屏 CUP 格式试排，不具备通用状态迁移能力。即使 `Pmax` 成立，扩大物理留存也可能增加 V2 重现机会。故本设计对 A1 有条件可行，对 V2 仅提供可验证调查路径，**不能保证清零**。重建失败不能用历史恢复的有限拒绝合同来豁免 live resize。

### 5.3 资源、恢复及回滚

U10 提供默认 page 约 400 KB/终端、图片 10 MB 上限的参考，未在 Codux 场景实测。按 573 行、约 400 KB/page 估计，额外 572 行目标余量通常增加约一页（实际峰值可能再多一页或更多，页 fitting、活动区及重分配会改变数量）。1/10/100 终端单页新增约 0.38/3.8/38 MiB；两页约 0.76/7.6/76 MiB。以每行 32 B 元数据估计，500/2,000 档分别约 0.015/0.061 MiB/终端（不含复杂段、分配器、样式及锚点）。这不是 RSS 承诺，native 原有页、图片、FFI buffer 与候选实例均另计。

正常 feed 主要维护边界和行元数据，避免全量 cell copy。若每次必须遍历全部 grid 才能确定行映射，则不满足轻量目标。快照和导出成本近现状；复杂 keyframe、跨界 resize 的候选创建/ANSI 编解码/验证增加延迟，峰值可能接近双 native 实例 + 临时 Codux buffer。需实测回收时间和 worker 排队。恢复也不得以物理隐藏余量证明 origin；裁剪和未知仍保守 false。只允许由统一逻辑视图生成已有 DTO/ANSI，不新增 raw 输出 ring、落盘、native snapshot 或 wire 字段。

行身份和边界模块可先单独验证，再接入所有视图；未通过 reflow 门槛不得作为产品修复合入。回滚整套 feature 内变更（包括预算），或关闭 feature；不放开被删除的逻辑历史、不迁移运行中实例。跨引擎等价验证同候选 A，另需覆盖当前 500 档 native probe 保留 RED 的事实。

### 5.4 候选选择

| 维度 | A 影子历史 | B 余量 + 逻辑索引 |
|---|---|---|
| 产品 A1 | 条件：无损采集与完整行身份 | 条件：可证明最大驱逐量、预算与行身份；普通样本更接近现有 native 语义 |
| V2 | Rust 历史可裁剪，但 native 活动区仍须安全切断/重建 | 同样必须真实重建或证明分离；预算余量本身无效 |
| 成本 | 多份 cell、密集 FFI 采集、额外 reflow 实现 | 主要新增页和元数据，重建时峰值增加 |
| 恢复 | 可独立存历史，仍需源分界和真实模式 | native 视图投影，须以可证明逻辑分界导出 |
| 复杂度/回滚 | 高，涉及视口历史数据来源切换 | 中至高，改动可集中在 Ghostty feature，预算可整体撤销 |

选择 B 作为后续最小可证性研究。首先验证物理预算数学前提及统一视图，而非直接扩大预算上线。若 B 无法满足全量边界观测，可以再评估 A；不推荐退化为双 VT 并行解释、无界 raw replay 或私有 native 内存操作。A、B 均不能使原生 500 行直接测试原样绿，均未证明 V2 通用安全解。维持现状是必要的停止条件，不替用户接受选项 a 或改选 b/d。

## 6. A3.10：兼容 keyframe wrap 表达与行映射

`terminal_snapshot_data` 为每个物理行发 CUP，`replace_with_keyframe` 仅收 bytes。两种源状态产生同一 bytes，任何纯解码算法对它们必然至少有一个恢复错误。baseline 单独传 `wrapped_rows`，不能解决独立 keyframe 歧义。省略 CUP 的试验改变普通 ANSI 等价性，已经回退。

评估两个表达方式：

1. **优先：Codux 内部带 wrap 的版本化 keyframe 封装。** 使用现有 DTO 的 `wrapped_rows/cells/cols/rows/cursor/input_mode/data`，在内部恢复入口形成同一 generation 的 envelope（可携带源各行的 grapheme/spacer/逻辑段位置）。保持现有 `TerminalScreenSnapshot` 字段和 ANSI `data` 字节原样；增加内部类型和版本化解析入口，完整检查长度/geometry、每行 wrap 和 grapheme 边界。现有 DTO 调用方可迁移，无需改 wire 字段。没有 DTO 元数据的独立 bytes 调用仍不可无歧义恢复；须另有经用户批准的格式扩展才覆盖它。不能以迁移调用方或往测试传额外参数使旧 bytes 合同假绿。
2. **备选：在 Codux keyframe bytes 内封装有界版本化 metadata。** 保留原 ANSI payload 字节，附一段明确的 Codux-only framing，记录版本、源尺寸、wrap bitset、源行范围、可选 logical segment map 与 cursor anchor；解码器先解析完整封装及长度/一致性，再只向 VT 送 ANSI/重建序列，绝不直接 feed 扩展数据。不能假定旧 VT/旧客户端会忽略任意 framing 或 OSC。对非协商旧路径只发原格式，遇到缺 metadata 的严格恢复拒绝；旧端仍可消费原 bytes 的非历史画面路径，不承诺 wrap 恢复。现有 V1 capability 只证明历史完整性，不证明理解新格式。不得把它当新格式协商。若需要在现有 `data` 字段中传扩展，且无法在不改 wire/capability 的前提下确认对端支持，则仅允许本地内存使用；远端仍沿用 DTO/原格式和有限拒绝。本提案不授权 wire 修改。

建议先尝试第一种；第二种只作为独立 bytes 入口必需的 D8 格式修订选项，须用户另行确认。两个方向都保留 legacy 普通 ANSI 和默认 Alacritty 字节确切输出。旧字节不能凭内容识别软换行；若无独立可信 DTO，可继续原非严格展示路径，但不能判为完整可恢复状态。

目标重建根据源 wrap 连接逻辑串，硬定位行保持独立。源 cursor、选择与 prompt 锚点以逻辑段 ID + grapheme 边界/偏移及目标物理行、列映射，不按源列号盲目复用。目标宽度由目标引擎实际试排确认，验证每个 grapheme 恰一次、宽 cell 不重叠、样式一致、wrap 可读回。对于目标无法容纳、cursor 落在宽 cell 中间、特殊模式或无法表示的几何，不强行截断/移位/溢出历史。源 DTO 是权威；若跨引擎“保持源物理布局”和“遵循目标原生宽度”冲突，必须先证明等价，不能自行选择其中之一并称通过。A3.9 指定 GREEN 保留；同引擎无歧义格式具备可行性，独立 legacy bytes 原合同和全方向几何仍未闭合。

## 7. A3.12：可证明源分界与候选重建

现有 `rebuild_from_baseline(history,keyframe,wrapped_rows)` 是 clear → replay → replace_visible → restore wrapped → bottom。compact ANSI 同时含历史与活动区内容，但未标出源物理边界；两引擎 reflow 后物理行数不同，目标 history/visible 分界与源不一致。不能从 `bufferEnd`、`bufferLength`、`outputSeq`、目标 `total_lines` 或搜索 H3 文本得出源分界。V1 `cols/rows` 也是 viewport 几何，不包含源物理历史行身份及逻辑段范围。

拟议内部 `BaselinePlan` 的来源是同一次 `baseline_snapshot_request` worker reply：导出时为每个源物理行记录（本实例 ID、logical segment、行序号、源宽度、wrap、完整 ANSI 字节/字符起止区间）；记录活动区首行在该列表的位置、连接前后的软换行切点，以及不可变 source epoch。源数据必须同次产生并与 DTO 一致，不能从另一快照拼接。字符范围需落在完整 grapheme、样式、ANSI 序列边界；200k/2,000 预算触发截断或未知时不生成完整恢复证明。此内部对象仅驻留内存。可先利用本地直接传递的 DTO 和行表；跨网络现有 V1 没有此分界字段，若不能由现有有证数据唯一导出，则远端保持安全拒绝，绝不偷偷增加 DTO/wire 字段或借用 proof 字段新语义。若要传递缺失的分界，须另经用户确认 Codux 格式封装及兼容路线（见 §6），并证明现有 wire/DTO 约束仍满足；否则不推进远端扩展。

重建事务按源历史、活动区两段分别规划。用目标引擎试排每个有 ID 的逻辑段，将源跨界片段映射到目标坐标。历史段只能进入历史区，活动段只能进入活动区，跨界逻辑行需要可证明的切分且仍保存软换行语义。若源 4 活动行按目标宽度需 5 行，目标 4 行无法保留全部时，直接拒绝候选；不得挪入历史、覆盖文字、改变源光标/模式来制造通过。仅 compact replay 不等于源可见网格权威。试排必须验证行 ID 的单调、不重叠、无缺失，各段字符/样式和 wrap，与预期 source projection 一致；重复内容靠源位置证明而非文本相似度。随后重新导出并核对现行 200k/2,000 完整 canonical baseline 和 DTO，沿用 P1-2 逐字节比较及 local prefix 检查，不放宽既有判据。若不同布局确需新的 canonical 等价判据，须单独论证、提请批准，原 RED 不改。

提交前仍需现有 V1 capability/per-request proof，明确匹配 `sessionId/sessionInstanceId/requestId/baselineId`、geometry、buffer/output 水位与全 chunk 一致性；`primaryOriginComplete=true` 且两截断字段为 false 才有安装资格。未知 origin、false、缺失/不匹配、旧端无证明、alt/raw、旧 request 或未证源分界均拒绝。已有 pane 的画面、history、selection、scroll 和 anchor 保持，给出明确恢复失败；新 pane 不接受历史、不成功 ack、不放出未知 live。保留 bounded retry 与现既有防旧事务覆盖，不改变 V1 wire。候选 replay/重建无 PTY 写入、无事件；只有原事务锁内验证完成后安装，同水位衔接 live。

以现有 8 行/9 行样本为验收：同引擎需完整重建；跨引擎须严格检查原 H3 与全部合法文字各一次、无丢失，并检查原合法活动网格与后续输入。若目标几何不可表示，安全拒绝可满足已批准有限历史恢复的失败语义，却不能替代 A3.12 原成功往返的严格测试。A3.12 仍开放，且与 A1 的工程任务独立。

## 8. D8 条文修订对照（提案，未生效）

下面仅列出候选 B 及恢复设计需要的精确修改对象。正式 D8 原文、本次 Spec 四类文件及任务验收均保持原样。实际修订须在可行性验证和用户确认后执行，不可先改合同让 RED 消失。

| 位置与原文 | 建议文本（待用户确认） | 理由及兼容边界 |
|---|---|---|
| D8 第一条：“跨引擎差分、远端 baseline/keyframe、恢复 replay 一律使用现有 `TerminalScreenSnapshot` DTO 与 Codex keyframe/紧凑 ANSI 格式。” | “跨引擎差分、远端 baseline/keyframe、恢复 replay 一律使用 `TerminalScreenSnapshot` DTO 与 Codex keyframe/紧凑 ANSI 格式。允许在同次 Codex 内存投影内记录明确的源 wrap、逻辑段/物理行映射与源历史分界，用于验证候选重建。DTO、wire 和原 ANSI data 不变。独立 keyframe 若需 Codux 版本化格式扩展，须另经确认；缺少证明或无法表示目标布局时，拒绝完整历史恢复。” | 优先复用 DTO wrap；不会自动批准 §6 的 bytes 扩展或新的远程协商。不得把拒绝计为原往返通过。 |
| D8 第二条：“**不持久化、不上 wire libghostty snapshot 字节**（官方明确其格式不在 ABI 承诺内）。” | 原文保留，并补充：“精确留存元数据、Codex 重建候选及临时 grid 仅在进程内存使用，生命周期不超出对应会话或恢复事务。不新增输出/输入历史落盘，不从磁盘重建跨进程历史。” | D8/U12 及重启合同保持；不新增 dump/capture、私有 native snapshot 输入或输出。 |
| D8 第三条：“`RingHistory`（文本历史）与 `CaptureReader` 输出管线保持不变；Ghostty 内部 scrollback 上限按 Codex `scrollback_lines` 设置配置（`SCROLLBACK_MAX_LINES`），字节预算与 page 开销在 PoC 实测（U10）。” | “`RingHistory`（文本历史）与 `CaptureReader` 输出管线保持不变。Ghostty 精确逻辑 scrollback 上限取 Codex `scrollback_lines`，500/2,000 行、200,000 字符策略不变。固定 ABI 的 native `SCROLLBACK_MAX_LINES` 可按经验证的有界页余量配置物理预算，逻辑历史与余量分离，零档仍禁用历史。逻辑裁剪永久生效，resize/reflow 不得使已裁剪内容重现于历史或活动网格；保留合法历史、活动网格、模式及输入坐标。所有视口和导出共享可证明映射。字节预算、页开销、正常及重建峰值由 T4.3 实测（U10），显著劣化提交用户决策。” | 原 native=逻辑 cap 的要求需修订。只修改实现侧物理配置，不能放宽产品保留值、原生 RED 或发布门槛；若 V2 未证则不得放行。 |
| D8 增量：“用户已确认 `bounded-safe-history-recovery`：保持 500/2000/200k、无新增历史落盘，未知/false/不一致及不支持证明的旧端安全拒绝，已有画面和锚点不覆盖。采用独立 V1 capability 与 per-request proof；具体 wire 见 [协议](../../../protocol.md)，实施和真实验证边界见 [历史证明专项报告](phase3-history-proof.md)。不改变双 VT API、系统 PTY、无落盘重启合同及发布门槛；旧旧端风险保留，不代表完整 T3.6 通过。” | 原文保留，并拟追加：“物理预算余量不是历史完整性。只有同次原点和分界均可证明、无 line/char 截断、真实候选逐段等价时才允许 V1 历史安装。未知源分界、未证 reflow、映射不可表示均按有限恢复安全拒绝；现有 V1 格式及消费者校验不变。已有画面、历史、选择、锚点和水位不覆盖；新 pane 不接受未证历史。无历史证明不妨碍正常 live-only；不得以恢复拒绝豁免 live resize 或原完整往返测试。” | 强化内部充分条件，不扩大现有 V1 证明语义或放松 P1-2；旧端缺证处置及原 T3.6 缺口不变。 |

配套影响须在未来正式修订时检查 D8 之外的内存/scrollback 共同契约（`design.md` §4）、正式 Spec 的跨后端终端语义合同、T2.6 与 U10/T4.3 的验收对象一致性。原 native probe 仍证明固定 ABI 的限制；如用户后来批准物理/逻辑合同分离，新增产品层精确测试与原 probe 并列，原失败保留及明确裁定，不能弱化、跳过或重命名以冒充通过。A3.3 的处理不包含在此次修订。

## 9. T4.3 性能与资源评估计划

依赖 T4.1。以下是未来评估计划，不是本轮测试结果。按 [tasks.md T4.3](tasks.md) 和 U10，同机同语料比较 Alacritty 基线、固定 1.0.2 现有 Ghostty、候选 B（若 A 进入验证，也纳入）。均验证实际引擎身份，不以 fallback 计数。记录固定 DLL hash、构建 feature、几何、逻辑/物理 cap、输入分块和采样环境。

| 指标 | 采样方法 | B 的预测及风险 |
|---|---|---|
| 1/10/100 终端 RSS | 同一进程空闲、输出前、稳定滚动、满 cap、缩放与重建峰值、关闭后回收；同时记录每终端页数、native/Rust 分配和图片用量，区分进程共享开销 | 稳态约每终端一页额外开销是 80 列示例；多页/极端宽度与双实例峰值可能显著增大 |
| 输出吞吐 | 同样真实录制及合成序列，固定总字节和原分块；记录 MB/s、worker CPU/等待、feed p50/p95/p99、队列深度 | 边界跟踪开销应小于全量复制；若需要逐行/全格扫描，高吞吐退化需否决或再设计 |
| 快照延迟 | 活动区 DTO、ANSI 包含/不包含、不同 offset、overscan 和 200k/2,000 导出；记录分位、分配量 | 常规 snapshot 近现状；元数据投影和 A3.9 临时试排增加成本 |
| resize 耗时 | 8→16→80→8、80×4↔80×5、实际 37 次 ConPTY 及 33 次 burst，含 alt 及边界切断；记录每次、端到端收敛及 UI 卡顿 | 普通 resize 接近 native；有 重建时 `O((L+rows)×cols)` 和双实例高峰，需测峰值及失败处理 |
| page 开销 | 在静态 grid 上比较公开 node 同一性，记录完整页行数、实际分配/释放、字节 cap、`Pmax` 证明范围及图片存储上限 | 573 行仅是 80 列观测；宽度/属性与 resize 会改变页数，需证实预算公式前提 |

建议每组先热身，再多轮独立重复，报告原始分布、峰值、离散程度、相对基线差异和绝对差值。专门比较 500 与 2,000 档、零 cap、多尺寸、100 终端混合 active/idle，以及备屏切换、恢复候选频繁创建/销毁。常规输出和真实 TUI 样本优先复用已归档 `CODUX_TERMINAL_CAPTURE` 语料或可控合成数据；不新增生产输出/输入历史落盘。保留旧证据，未来基准记录仅需度量、匿名合成 fixture 与归档测试日志，不保存真实用户会话内容。

正确性先于性能。若候选语义失败、内存设定无界、页面跨度上界不成立、出现丢字符或伪造 proof，立即停止该方案验收。对 RSS/吞吐/延迟不预设用户批准的百分比或毫秒硬阈值；U10 原标准“不劣于 Alacritty 基线或差异可接受并记录”，显著劣化项及接受与否交用户决定。T4.3 不替代 T2.6 或发布确认。

## 10. 后续实施建议与测试门槛（均待授权）

| 阶段 | 具体工作及测试 outline | 停止/回滚条件 |
|---|---|---|
| E0 可证性 | 在固定源码/头文件和隔离 fixture 中论证不同几何 `Pmax`、驱逐、行标识观测、partial write、模式读写和 resize 可表示范围；保持原 5 RED | 无保守预算或无法跨 mutation 追踪时停止 B 的通用精确留存承诺；不改 native |
| E1 逻辑历史原型 | feature 内新增 ledger 与预算分离，普通 80×4 600/2,600 行精确 500/2,000；所有 offset、overscan、样式、宽 cell、0 cap、500→200→500、同块切屏；测试原 A1 断言、不隐藏原生 probe | 任何重复、缺行、映射漂移或默认回归失败，撤销整组原型 |
| E2 V2 事务 | 冻结合法段，候选 resize 对比全部视图、OLD=0/KEEP=204、8→16/80、窄回宽、鼠标/光标与 follow-up edits、备用屏、滚动区、saved state、query/effects、ConPTY no-pull；保留原两严格 RED，证据须实际 Ghostty | 任一模式或活动坐标不能证明，候选不提交、不放行 T2.6；不以禁 resize 或拒绝恢复替代 |
| E3 A3.10 | 经确认后独立实现兼容表达；碰撞 pair、同引擎全 DTO、独立 bytes/legacy、ANSI 输出不变、双向宽字符行映射、延迟 wrap、样式、输入后续编辑；保留省略 CUP 试验的 4 个回归锚点 | 未协商旧格式不得新式发送；无法表示目标时保持安全拒绝及原 RED；撤销格式扩展 |
| E4 A3.12 | 先本地有证分界，再评估现 wire 可证范围；8/9 物理行反例、重复同形行、软换行跨界、预算截断/边界刚好、不同 geometry、旧/late request、V1 缺失/false/不匹配、重启已有 tail 的无 effects replay、旧 pane 原图/anchor/no ack、新 pane 不装历史 | 任意重复/缺失、证明猜测、原 pane 污染即拒绝；不以拒绝当成功往返；回滚恢复入口，保留原 V1 安全 gate |
| E5 回归与资源 | Windows T2.6 全差分及 T2.7 ConPTY、真实 TUI/edit/selection/copy、默认 feature-off 与 feature-on 实际端到端；按 T4.1 依赖进行 T4.3 1/10/100 实测，独立复审分类 | 不改原测试断言、不增 ignore/skip，不把缺库回退当 Ghostty 通过；提交 U10 差异和未解决合同给用户，不自动关闭门槛 |

重启专项只验布局/身份恢复、创建时设置选择后端、必要的安全回退、已有内存 `output_tail` 的无应答 replay；旧磁盘 marker 0/预期 1 的失败证据保留。所有候选仍不新增历史落盘。其他环境（Debian 10/Linux 基线与完整 agent 链接、macOS 双架构原生运行/可信 XCFramework、真实新新/新旧设备与适用平台/WSL）在对应编码后登记待测试，不记通过、不外推 Windows 证据，也不阻断已授权 Windows 测试与发布准备。

## 11. 结论、残留缺口与用户确认清单

| 项目 | 推荐 B 在硬约束内的评估结论 |
|---|---|
| A1 | 产品侧具有条件性可行性：必须验证物理预算足以覆盖任意已支持几何下的驱逐量及所有外部逻辑视图。固定 ABI 原生 500 直接断言仍不能靠 adapter 修复。尚未清零。 |
| V2 | 不能保证通用清零。必须实际切断 native 旧段并完整保留状态与后续输入语义；公开 ABI 能力未证明足够。只有全部严格回归通过才可裁定。 |
| A3.10 | 同引擎可通过明确 wrap 元数据解除信息歧义，旧独立 bytes 不能被无歧义解码；兼容格式是待确认修订，跨引擎坐标仍开放。 |
| A3.12 | 源分界可在同次内存投影中表达，但 V1 不提供全部分界数据，且目标物理网格可能不可表示。只能在可证子集重建，否则按有限恢复拒绝；原跨引擎严格 RED 不闭合。 |
| A3.3 | 固定 native 公开 ABI 责任层，Rust 层不可补造。需另行用户决策；本次不建议升级 native，也不接受字符损失。 |
| 其他 | A3.2/A3.4/A3.5/A3.6/A3.8 的几何/编辑/布局，真实 TUI 与渲染仍未验；P1-2 安全拒绝仅证明失败安全，Ghostty 宿主 origin 仍 false。A2 原接受记录及 A3.9 指定通过保持。 |

后续需用户确认（不是本 Work 的执行授权请求）：

1. 是否批准 D8 物理/逻辑预算分离修订，以及仅开展 E0/E1 的后续实现验证；现行 500/2,000/200k 与默认后端不变。原生 probe 仍 RED，若产品与原生合同分层，需明确后续验收处置，不弱化旧证据。
2. 是否批准 E2 的内存候选重建研究；在无法证明通用 V2 安全时，保持实验后端不放行，而非自动接受差异。
3. A3.10 是否批准本地 Codux 格式扩展，及独立 bytes 入口是否允许版本化 envelope。若远端需要新表达，又不能在现有 wire/DTO/capability 下安全交付，应另议合同，当前采用有限拒绝。
4. A3.12 是否批准可验证源分界/行映射的内部实现，及跨引擎几何不可表示场景的正式成功判据。已批准的有限拒绝保持，不意味着原成功往返测试可转绿。
5. 如何单独处置 A3.3 原生字符完整性残留及其他 A3 几何差异；本轮保持 RED，不预判用户接受损失。
6. T4.3 实测后，是否接受具体的内存、吞吐和延迟差异（U10）；无批准的硬阈值。若不接受，可否决实验发布。

用户已决定 Windows 测试完毕后即批准发布，实际执行仍须 T5.1 独立确认；此为条件性决策，不替代独立确认。本次只新增评估文档及 G8 决策节记录，未调整任务状态或执行发布。A1/V2 与 A3 严格失败未清零，不能据此关闭 T2.6/G8/Phase 2，也不能宣称完整 T3.6 或平台验收通过。
