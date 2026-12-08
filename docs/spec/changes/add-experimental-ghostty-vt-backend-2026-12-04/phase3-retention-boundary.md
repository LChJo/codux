# T3.6 超留存边界专项报告（既存产物核验与模型安全修复）

> **重启合同交叉引用（2026-12-06）**：旧磁盘 RED（0 vs 1）保留，现合同不要求跨进程输出历史；布局/身份恢复及独立内存 replay 已定向通过，见[重启合同与定向复验 §13](phase3-lifecycle-regression.md#13-无新增输出落盘的重启合同与定向复验)。本报告中的磁盘二选一/待决文字为历史状态；不改变本专项的历史证据及其他门槛。

> 当前状态：**core 内部历史起点与导出截断检测已定向通过（§14），未接入正式恢复链路。** 2k 行饱和重复行模型 RED 已转 GREEN；完整窗口原生正例及历次失败证据保留（§11–13）；全域历史身份证明仍缺正式合同。§1–13 保留各 Work 当时的证据与结论，不重跑原生矩阵。本轮仅纯模型/单元测试与本地检查，不启动 PTY/产品/WSL、不改正式 wire、夹具、输出持久化或 `Cargo.lock`。T3.6、G9、Phase 3 均保持未勾选。
>
> 历史原生结论：**line 组曾为产品 RED**——模型接受了已被宿主 2k 行上限截断的基线，旧 `T36-RET-BASE` 消失，旧历史的行身份被同形新行替代（画面仍有 `RPT`，但已不是旧行；总行数 523→2000，历史 500→1977），严格父驱动以 `retention history continuity` 失败并退出 101。**unicode/alt 组是安全拒绝**，但三次运行都早于当前含 reflow/ack/attempts 的源码与观察驱动，不能用来证明最新代码已经执行或通过。三次运行的 28/28 `checks.json` 只覆盖原 C/D 断言集，**不包含超留存安全断言**。

## 1. 范围、方法与证据层级

本报告只使用现存文件：

- 三组运行目录：`target/t36-hosted-b206ff28-38df-4b51-9643-118ff32e73b3/`（line）、`target/t36-hosted-328ea6b8-47fa-47ff-9ed4-06852364669c/`（unicode）、`target/t36-hosted-9685ec93-062e-4a8f-ac41-255956f59cae/`（alt）。
- 三份外层严格日志：`target/t36-retention-line-a.log`、`target/t36-retention-unicode-a.log`、`target/t36-retention-alt-a.log`。它们是 UTF-16 含 NUL 的 PowerShell 重定向输出，已按实际编码只读解码；不是空输出。
- 构建与 RED 日志：`target/t36-retention-native-build*.log`、`target/t36-retention-model-red.log`。
- 只读审计脚本与摘要：[`target/t36-retention-audit/audit.py`](../../../../target/t36-retention-audit/audit.py)、[`summary.json`](../../../../target/t36-retention-audit/summary.json)。脚本只解析现存文件，不导入、不执行产品、原驱动或任何记录命令。

证据层级：

| 层级 | 含义 |
|---|---|
| A | 可由现存原始文件独立复算（字符/字节/行/wire 分块/哈希） |
| B | 仅由 `retention.json`、`run.log` 或外层日志声称，未独立复算 |
| C | 版本不匹配：运行产物早于当前源码/驱动，或当前二进制已被覆盖 |
| D | 材料缺失，无法证明 |

## 2. 版本时间线与归属

### 2.1 时间线

| 时间（2026-12-06，本地） | 事件 | 证据 |
|---|---|---|
| 03:56:40 | `apps/desktop/src/terminal/model.rs` 最后修改 | 文件 mtime |
| 03:58:44 | `crates/codux-terminal-core/src/headless_screen.rs` 最后修改 | 文件 mtime |
| 04:21:51 | `apps/desktop/src/terminal/tests/output_protocol.rs` 最后修改 | 文件 mtime |
| 04:22:23 | 模型 RED 测试运行：`hosted_repeated_retention_boundary_requires_row_identity` FAILED，退出 101 | [`t36-retention-model-red.log`](../../../../target/t36-retention-model-red.log) |
| 04:22:40 | `apps/desktop/runtime/src/remote/host/terminal_buffer.rs` 最后修改（wire 记录开关） | 文件 mtime |
| 04:24:04 / 04:24:25 | build1/build2 编译失败（`serde_json` 递归限制） | [`build`](../../../../target/t36-retention-native-build.log)、[`build2`](../../../../target/t36-retention-native-build2.log) |
| 04:25:10 | build3 成功，产出 `target/debug/deps/codux-0f92735819769e49.exe` | [`build3`](../../../../target/t36-retention-native-build3.log) |
| 04:25:24–04:25:29 | line 组运行 | [`run.log`](../../../../target/t36-hosted-b206ff28-38df-4b51-9643-118ff32e73b3/run.log)、[`network.log`](../../../../target/t36-hosted-b206ff28-38df-4b51-9643-118ff32e73b3/network.log) |
| 04:25:40–04:25:48 | unicode 组运行 | [`run.log`](../../../../target/t36-hosted-328ea6b8-47fa-47ff-9ed4-06852364669c/run.log)、[`network.log`](../../../../target/t36-hosted-328ea6b8-47fa-47ff-9ed4-06852364669c/network.log) |
| 04:26:04–04:26:12 | alt 组运行 | [`run.log`](../../../../target/t36-hosted-9685ec93-062e-4a8f-ac41-255956f59cae/run.log)、[`network.log`](../../../../target/t36-hosted-9685ec93-062e-4a8f-ac41-255956f59cae/network.log) |
| 04:27:36 | `apps/desktop/src/app/vt_hosted_loopback.rs` 最后修改（加入 unicode reflow 判据与 `reflow` 字段） | 文件 mtime |
| 04:27:55 | `codex-0f92735819769e49.exe` 被重新构建并覆盖 | 文件 mtime；[`build4`](../../../../target/t36-retention-native-build4.log) |
| 04:28:14 | `controller.rs` 加入 `retention ack` 打印；`tools/t36-hosted-loopback-observe.py` 加入 `retention_attempts` 独立 oracle | 文件 mtime |
| 04:28:26 | build5 日志结束但没有 `EXIT_CODE=0`，未形成可验证成功记录 | [`build5`](../../../../target/t36-retention-native-build5.log) |

### 2.2 归属结论

1. **三次运行使用的二进制路径相同，但内容已不可验证。** 三份 `network.log` 的 `command` 都是 `target/debug/deps/codux-0f92735819769e49.exe`；该文件在 04:27:55 被 build4 覆盖，晚于三次运行。文件名中的 `0f92735819769e49` 是 Cargo 元数据哈希，不是内容哈希，不能证明运行时二进制与当前文件相同。
2. **现存记录中，build3 是三次运行之前最后一次成功构建**（build4 在三次运行之后）；若没有未记录的构建，三次运行使用 build3（04:25:10）。但 build3 的源码快照没有留存，无法证明其与当前工作树一致。这是有记录支撑的推断，不是已验证事实。
3. **当前源码与驱动晚于三次运行。** `vt_hosted_loopback.rs` 的 reflow 逻辑（04:27:36）、`controller.rs` 的 ack 打印与 `observe.py` 的 attempts oracle（04:28:14）都在运行之后。现存 `retention.json` 缺少当前源码会写入的 `generation.reflow`、`history.after_live`、`primary_unchanged`、`query_observed`、`shell_nonce` 字段；现存运行也没有 `retention-reflow-*.json`、`retention-attempts.json` 或 `retention ack generation=` 行。这些缺失本身就是版本不匹配的证据。
4. **build5 没有成功退出记录。** 因此当前“reflow + ack + attempts”组合既没有成功构建证据，也没有运行证据。失败 Work 的最新改动不能由任何现存运行背书。
5. **模型 RED 测试是当前代码证据。** `output_protocol.rs`（04:21:51）、`model.rs`（03:56:40）与 `headless_screen.rs`（03:58:44）均早于 04:22:23 的测试运行，且之后未再修改；该测试在当前模型上失败。它独立于三次原生运行，证明重复行前缀会被错误接受。

## 3. 三组证据矩阵

| 项目 | line | unicode | alt |
|---|---|---|---|
| 运行目录 | `t36-hosted-b206ff28…` | `t36-hosted-328ea6b8…` | `t36-hosted-9685ec93…` |
| `retention.json` 结果 | `accepted-truncated` | `rejected-unchanged` | `rejected-unchanged` |
| `safe` | **false** | true | true |
| `accepted` | **true** | false | false |
| `failure` | null | 前缀不包含 | alt raw 不完整 |
| `fixture_ok` | true | true（旧判据） | true |
| 28 项 `checks.json` | 28/28 true | 28/28 true | 28/28 true |
| 子进程退出 | 0 | 0 | 0 |
| 严格父驱动 | **101**（`retention history continuity`） | 0 | 0 |
| wire 候选数 | 1 | 2 | 2 |
| wire ack 行 | 0 | 0 | 0 |
| `reflow` 字段/文件 | 无/无 | **无/无** | 不适用 |
| 当前驱动 attempts 文件 | 无 | 无 | 无 |

三份 `checks.json` 的 SHA-256 相同（`448de71fa5155283…`），说明它们是同一组 28 项断言，不是按 case 区分的超留存断言。

### 3.1 line：产品 RED（accepted-truncated）

独立复算（A 级）：

- 生成文件 `project/ret-gap.txt`：10,513 bytes / 10,513 chars / 2,101 个换行（2,100 行 `RPT` + 1 行 `T36-RET-GAP`），与 JSON 的 `generated_bytes=10513`、`logical_rows=2100` 一致。
- 宿主 `retention-host-raw.txt`：23,922 chars / 2,805 行，含 `RPT` 2,700、`T36-RET-BASE` 1、`T36-RET-GAP` 1。
- 宿主 `retention-host-wide.txt` 与 `retention-host-capped.txt` 完全相同：10,090 chars / 1,999 行，含 `RPT` 1,997、`T36-RET-GAP` 1、**`T36-RET-BASE` 0**。这说明 200k 字符上限没有绑定，绑定的是宿主 2k 行上限；旧 `BASE` 落在 2k 行屏幕窗口之外（raw ring 仍含 `BASE`，但 parsed history 不含）。
- wire 候选：1 个 requestId、1 个 chunk，`data` 10,194 chars，`screenData` 443 chars，`wrappedRows` 全 false，`startOffset=0`、`hasPrevious=false`、`truncated=false`、`bufferLength=10194`、`bufferEnd=24156`、`outputSeq=7`；`data` 含 `RPT` 1,994、`T36-RET-GAP` 1、`T36-RET-BOUNDARY` 1、**`T36-RET-BASE` 0**。
- 可见文本：`retention-before-text.txt` 1,647 chars，含 `RPT` 520、`T36-RET-BASE` 1；`retention-after-text.txt` 6,180 chars，含 `RPT` 1,994、`T36-RET-GAP` 1、`T36-RET-BOUNDARY` 1、**`T36-RET-BASE` 0**。
- 历史/锚点：before 523 行 / anchor 500 / BASE 1；after 2,000 行 / anchor 1,977 / BASE 0。

判定：**产品 RED**。模型接受了候选，但候选已经丢失旧 `BASE`，并用同形新行替代了旧历史的行身份；可见画面从“RPT + BASE”变成“RPT + GAP + BOUNDARY”，旧 `BASE` 被静默覆盖。`safe=false`、`accepted=true`、父驱动 101 与此一致。`untouched=true` 只表示失败分支未被触发，不能用来证明“未改动”；接受分支本来就会重建 screen。

根因（源码链，A 级）：

- [`parsed_history_data`](../../../../crates/codux-terminal-core/src/headless_screen.rs#L1246) 以 `max_lines` 计算保留窗口；当宿主屏幕历史只有 2k 行时，窗口从当前底部往前取，旧 `BASE` 已不在宿主屏幕 2k 行窗口中（raw ring 仍含）。
- [`terminal_buffer_window`](../../../../apps/desktop/runtime/src/remote/host/terminal_buffer.rs#L157) 的 `tail=true` 分支把 `has_previous` 设为 `baseline.offset > 0`，`truncated` 硬编码为 `false`。行窗口截断不会反映到这两个字段。
- [`apply_hosted_baseline`](../../../../apps/desktop/src/terminal/model.rs#L302) 的普通分支只按位置比较旧历史行与候选历史行。line 组的旧行与候选行都是 `RPT`，位置比较通过；但候选窗口已经整体后移，旧 `BASE` 不在候选中。**内容相同不等于绝对行身份相同。**

### 3.2 unicode：安全拒绝，但当前判据未满足

独立复算（A 级）：

- 生成文件：427,213 bytes / 321,613 chars / 801 行（800 行 Unicode + 1 行 GAP），与 JSON 一致。
- 宿主 wide：943,744 bytes / 833,324 chars / 934 行，含 `BASE` 1、`GAP` 1。
- 宿主 capped：225,756 bytes / 199,274 chars / 202 行，含 `GAP` 1、**`BASE` 0**；200k 字符上限绑定。
- 宿主 raw：199,957 bytes / 150,317 chars / 376 行，含 `GAP` 1、`BASE` 0。
- wire：2 个 requestId（重试），各 13 chunks、`data` 199,393 chars、`screenData` 8,373 chars、`startOffset=0`、`hasPrevious=false`、`truncated=false`、`bufferLength=199393`、`bufferEnd=344921`、`outputSeq=8`；`data` 含 `GAP` 1、`BOUNDARY` 1、`BASE` 0。
- 可见文本 before/after 完全相同（8,490 bytes / 4,498 chars，`BASE` 1、`GAP` 0）；历史 162 行、anchor 139 不变。

判定：**安全拒绝**（`rejected-unchanged`、`safe=true`、父 0）。但当前 `vt_hosted_loopback.rs` 的 unicode 判据要求实际 widen/restore 且 `reflowed=true`，并把 `reflow` 写入 generation；本次 JSON 没有 `reflow` 字段，也没有 `retention-reflow-widened.json` / `retention-reflow-restored.json`。因此：

- 不能声称当前 unicode oracle 已通过；
- 不能把“拒绝”外推为“Unicode 超留存恢复已验证”；
- 需要用当前二进制与当前驱动重跑，才能判断 reflow 判据是否满足。

### 3.3 alt：安全拒绝，raw 不完整

独立复算（A 级）：

- 生成文件：225,000 bytes / 225,000 chars / 2,500 行，与 JSON 一致。
- 宿主 wide/capped：199,912 chars / 2,223 行，含 `GAP` 1、`BASE` 0；raw 199,966 chars / 2,224 行。
- wire：2 个 requestId，各 13 chunks、`data` 199,912 chars、`screenData` 1,963 chars、`startOffset=54`、**`hasPrevious=true`**、`truncated=false`、`bufferLength=199966`、`bufferEnd=235076`、`outputSeq=8`。
- 可见文本 before/after 都是 12 chars（`T36-RET-BASE`），历史 23 行、anchor 0 不变。

判定：**安全拒绝**。模型因 `has_previous=true`（或 raw 字符数不等于 `buffer_end`）拒绝重建 alt screen，保留旧画面。该拒绝符合“alt raw 未完整覆盖原子 end 不重建”的现行保护；但它也说明 alt raw 超过 200k 后没有恢复路径，只有安全拒绝。

## 4. 独立 oracle 对账

### 4.1 生成内容

| case | 文件 | bytes | chars | 换行 | JSON 声称 | 一致性 |
|---|---|---:|---:|---:|---|---|
| line | `ret-gap.txt` | 10,513 | 10,513 | 2,101 | 10,513 / 2,100 行 | 是（2,100 行 + GAP 行） |
| unicode | `ret-gap.txt` | 427,213 | 321,613 | 801 | 427,213 / 321,613 / 800 行 | 是（800 行 + GAP 行） |
| alt | `ret-gap.txt` | 225,000 | 225,000 | 2,500 | 225,000 / 2,500 行 | 是 |

### 4.2 wire 候选

| case | requestId 数 | chunks | data chars | screenData chars | startOffset | hasPrevious | truncated | bufferEnd | BASE/GAP/BOUNDARY |
|---|---:|---:|---:|---:|---:|---|---|---:|---|
| line | 1 | 1 | 10,194 | 443 | 0 | false | false | 24,156 | 0/1/1 |
| unicode | 2 | 13 + 13 | 199,393 ×2 | 8,373 | 0 | false | false | 344,921 | 0/1/1 |
| alt | 2 | 13 + 13 | 199,912 ×2 | 1,963 | 54 | true | false | 235,076 | 0/1/0 |

所有 chunk 的 `offset` 连续、`chunkIndex` 从 0 递增；这一点可独立复算。`requestId` 只区分尝试，不携带内容坐标。

### 4.3 输入计数

| case | input_before | input_after | expected_input | no_reply |
|---|---:|---:|---:|---|
| line | 257 | 280 | 23 | true |
| unicode | 268 | 291 | 23 | true |
| alt | 235 | 235 | 0 | true |

这些是 `retention.json` 的记录值（B 级）。它们只说明“记录到的输入增量等于预期命令字节”，不能证明没有未记录的隐藏写入；本报告不把它当作超留存安全证明。

### 4.4 28 项断言

三组 `checks.json` 均为 28 项且全部 true，内容是原 C/D 的 reattach/rebind/hidden primary/retry 断言集，**没有一项名为 retention/超留存/重复行**。因此“28/28”不能覆盖本报告的 line RED；line 的父驱动 101 正是因为驱动在 28 项之外追加了 `retention history continuity`。

## 5. 实际反例与安全范围

### 5.1 重复行反例已实际复现

此前的源码反例是“旧 100 行 A、宿主 2100+ 行同样 A，2k 尾段可有相同 prefix”。本次 line 组用真实 Windows PTY 与真实 shell 复现了同一机制：

- 旧本地历史：520 行 `RPT` + `BASE`（before 523 行，anchor 500）。
- 宿主在断线期间输出 2,100 行 `RPT` + `GAP`，宿主屏幕 2k 行窗口不包含旧 `BASE`（raw ring 仍含，parsed history 不含）。
- 候选基线：约 1,999 行（含 1,997 行 `RPT`、`GAP` 及前缀/空行），`hasPrevious=false`、`truncated=false`、`startOffset=0`。
- 模型逐位置比较旧历史行与候选历史行：两边都是 `RPT`，比较通过；候选被接受。
- 结果：旧 `BASE` 消失，旧历史的行身份被同形新行替代，after anchor 从 500 跳到 1,977。

**安全范围**：这不是“超限一律安全拒绝”的又一例，而是“重复行 + 行窗口截断”组合下的错误接受。缺前缀、alt raw 不完整等情况仍会安全拒绝；但内容相同的重复行不能证明绝对行身份，现有位置比较不足以保护这种情况。

### 5.2 模型级 RED 测试（当前代码）

`target/t36-retention-model-red.log`（UTF-16 解码）记录：

- 测试：`terminal::tests::output_protocol::hosted_repeated_retention_boundary_requires_row_identity`。
- 结果：`retention diagnostic result=Ok(()) before lines=102 after lines=2000 anchor=80 -> 1978`。
- 断言：`result.is_err()` 失败，`test result: FAILED. 0 passed; 1 failed`，`EXIT_CODE=101`。

该测试断言“截断的重复行不能证明旧前缀，BASE 应被丢弃”；当前模型返回 `Ok(())`，即接受了候选。它与 line 组原生运行相互独立地证明同一产品缺口。测试源码见 [`output_protocol.rs`](../../../../apps/desktop/src/terminal/tests/output_protocol.rs#L377)。

### 5.3 unicode/alt 的“安全”不等于“可恢复”

- unicode：拒绝是安全的，但当前 oracle 要求 reflow 证据；本次没有。它证明“候选前缀不匹配时不会覆盖”，不证明“Unicode 超留存可以恢复”。
- alt：拒绝是安全的，因为 raw tail 不完整；它证明“alt raw 不足时不重建”，不证明“alt 超留存可以恢复”。
- 因此三组不能合并成“超留存已安全”或“超留存已通过”。line 是数据丢失 RED；unicode/alt 是安全拒绝但恢复能力缺失。

## 6. 现有字段为何不能推导绝对行身份

| 字段 | 当前语义 | 为什么不足以证明保留起点/行身份 |
|---|---|---|
| `offset` / `startOffset` | 候选数据在宿主解析历史或 raw 中的字符偏移 | line/unicode 均为 0，即使 `parsed_history_data` 因 2k 行或 200k 字符丢弃了更早内容；它是字符偏移，不是行号 |
| `hasPrevious` | `tail=true` 时为 `baseline.offset > 0` | 行窗口淘汰不改变 offset，因此 line/unicode 为 false，尽管旧内容已不在候选中 |
| `truncated` | `tail=true` 分支硬编码 `false` | 三组均为 false；不能表示行/字符截断 |
| `bufferLength` / `bufferEnd` | 解析历史字符数 / raw 字符水位 | normal compact 历史是逐 cell 重编码（SGR/OSC8），字符数与 raw 不可直接比较；alt 才用 raw replay |
| `outputSeq` | 宿主 flush 计数 | 可协调 live 重叠，不携带历史起点 |
| `requestId` | 恢复尝试/代次 | 只标识尝试，不标识内容坐标 |
| `screenData` / `wrappedRows` | 可见 keyframe / 每行换行标志 | 不是历史行身份；可见区会因新输出合法变化 |

上限来源也不同：

- 200,000 字符是 [`REMOTE_TERMINAL_BUFFER_MAX_CHARS`](../../../../crates/codux-protocol/src/lib.rs#L7) 的正式协议常量；
- 2,000 行是 [`REMOTE_SCREEN_SCROLLBACK_CAP`](../../../../crates/codux-runtime-live/src/terminal_pty/mod.rs#L35) 的宿主内部上限，独立于用户 `scrollback` 设置。

三组分别命中不同上限：line 命中 2k 行、unicode 命中 200k 字符、alt 命中 200k raw 字符且 `hasPrevious=true`。没有一组提供“第一条保留行对应旧屏幕哪一行”的绝对坐标。**因此，仅凭现有字段，客户端无法区分“候选窗口与旧历史对齐”与“候选窗口整体后移但内容恰好相同”。**

## 7. 最小后继

### 7.1 已授权内部实现可先做（不需要用户新决策）

1. **把 line RED 转为安全拒绝。** 在 `apply_hosted_baseline` 的普通分支增加“重复行歧义”保护：当候选历史比旧历史长、且旧历史前缀在候选中无法唯一对齐（例如旧行全为同一内容，或同一前缀在候选中可匹配多个偏移）时，返回错误并保留旧 screen/anchor。目标是把 `accepted-truncated` 变成 `rejected-unchanged`，不是恢复。需要新增模型测试，并重跑现有 `hosted_repeated_retention_boundary_requires_row_identity`（预期 `Err`）。
2. **让宿主 tail 元数据说真话。** 在 `terminal_buffer_window` 的 `tail=true` 分支，当 `parsed_history_data` 因 `max_lines` 或字符预算丢弃内容时，设置 `has_previous=true` / `truncated=true`，或增加一个内部（非 wire）保留起点标记供模型拒绝。这样模型可以在无法证明对齐时安全拒绝。它可能让更多恢复变成拒绝，但不会造成数据丢失；需评估现有 tail 消费者（移动端/其他客户端）对这两个字段的依赖，若会改变既有行为则改用内部标记。
3. **用当前二进制与当前驱动重跑三组。** 先完成 build5（当前没有成功退出记录），再运行 line/unicode/alt，确认生成 `retention-reflow-*.json`、`retention-attempts.json` 和 `retention ack generation=` 行；unicode 必须实际 widen/restore 且 `reflowed=true`。这是测试/夹具工作，不是合同变更；本层未执行，留给下一个有界 AFK。
4. **可选内部缓解：评估提高宿主 remote scrollback 上限。** 当前固定 2,000 行，独立于用户设置。提高上限可减少 line 类窗口截断，但会增加内存，且无法解决无界离线输出；不能替代绝对行身份。

### 7.2 确需正式合同变化的事项（需要用户确认具体范围）

1. **绝对保留起点/行身份。** 若要真正恢复超过宿主窗口的旧历史，而不是安全拒绝，需要宿主在 baseline 中提供可校验的绝对行坐标（例如 `historyStartLine` / `firstRetainedLine` / `retentionStart`），并定义它与 session generation、reflow 的映射。客户端才能把候选第一条保留行与自己的旧行对齐；内容比较本身无法区分重复行。
2. **reflow 合同。** 当前 unicode 判据是测试夹具里的 widen/restore；如果产品验收依赖它，需要定义：resize 前后行数映射、软换行/宽字符的处理、reflow 代次如何与恢复事务绑定，以及客户端如何证明同一逻辑历史。仅靠 `reflowed=true` 的测试字段不足以成为产品合同。
3. **alt raw 保留边界。** 超过 200k raw 时，当前只有安全拒绝。若要恢复，需要更大的 raw 保留窗口或定义 raw 起点/水位合同；否则应明确“alt 超留存 = 安全拒绝”的产品行为。
4. **200k 协议常量。** 改变 `REMOTE_TERMINAL_BUFFER_MAX_CHARS` 属于协议常量变更，需按正式变更评估；它不是关闭 line RED 的前提。

以上不是“先审批所有 raw 方案”的泛化门槛：安全拒绝、元数据真实性、测试重跑都可以在现有授权内推进；只有绝对行身份、reflow 产品合同、alt raw 恢复边界和 200k 常量变更需要用户确认具体合同。

## 8. 网络与清理对账

| case | 绑定/候选/握手 | 采样 | socket rows | unsafe | cleanup | 子/父 |
|---|---|---|---:|---|---|---|
| line | 全部 `127.0.0.1`；`discovery=0 relay=disabled` | 44 | 84 | false | `{}` | 0 / **101** |
| unicode | 全部 `127.0.0.1`；`discovery=0 relay=disabled` | 73 | 143 | false | `{}` | 0 / 0 |
| alt | 全部 `127.0.0.1`；`discovery=0 relay=disabled` | 73 | 143 | false | `{}` | 0 / 0 |

- `network.log` 中出现的 IP 只有 `127.0.0.1`；未发现 `STOP`、`unsafe=True`、relay/DNS/mDNS 或非 loopback 地址。
- `run.log` 有 `controlled shutdown: no running fixture PTY`；`network.log` 有 `cleanup remaining observed links={}`。
- **ticket 未在本次 `run.log`/`network.log` 中记录**，因此不能声称 ticket 已核验；只能确认绑定、候选地址与 QUIC 握手对端为 loopback。
- 这些是观察驱动对自有夹具进程树的采样，不是全机抓包；不能排除其他进程的网络活动，也不能证明父驱动之外的行为。

## 9. 原始文件与哈希

| 文件 | SHA-256（前 16 位） |
|---|---|
| [`line/retention.json`](../../../../target/t36-hosted-b206ff28-38df-4b51-9643-118ff32e73b3/retention.json) | `73357300d530656d` |
| [`line/checks.json`](../../../../target/t36-hosted-b206ff28-38df-4b51-9643-118ff32e73b3/checks.json) | `448de71fa5155283` |
| [`line/retention-wire.jsonl`](../../../../target/t36-hosted-b206ff28-38df-4b51-9643-118ff32e73b3/retention-wire.jsonl) | `a6776640c9748769` |
| [`unicode/retention.json`](../../../../target/t36-hosted-328ea6b8-47fa-47ff-9ed4-06852364669c/retention.json) | `711522883ddc4814` |
| [`unicode/checks.json`](../../../../target/t36-hosted-328ea6b8-47fa-47ff-9ed4-06852364669c/checks.json) | `448de71fa5155283` |
| [`unicode/retention-wire.jsonl`](../../../../target/t36-hosted-328ea6b8-47fa-47ff-9ed4-06852364669c/retention-wire.jsonl) | `d71b24621e5e1071` |
| [`alt/retention.json`](../../../../target/t36-hosted-9685ec93-062e-4a8f-ac41-255956f59cae/retention.json) | `8951488ee5a9ecca` |
| [`alt/checks.json`](../../../../target/t36-hosted-9685ec93-062e-4a8f-ac41-255956f59cae/checks.json) | `448de71fa5155283` |
| [`alt/retention-wire.jsonl`](../../../../target/t36-hosted-9685ec93-062e-4a8f-ac41-255956f59cae/retention-wire.jsonl) | `46d0d8b87d3f1f61` |
| [`line 外层日志`](../../../../target/t36-retention-line-a.log) | `b0586e5a5517fc59` |
| [`unicode 外层日志`](../../../../target/t36-retention-unicode-a.log) | `40262d16787da58e` |
| [`alt 外层日志`](../../../../target/t36-retention-alt-a.log) | `e97defeb1cf532a9` |

构建与 RED：

- [`build3`](../../../../target/t36-retention-native-build3.log)（成功，`EXIT_CODE=0`）
- [`build4`](../../../../target/t36-retention-native-build4.log)（成功，但晚于三次运行）
- [`build5`](../../../../target/t36-retention-native-build5.log)（无 `EXIT_CODE=0`，未形成成功记录）
- [`model RED`](../../../../target/t36-retention-model-red.log)（`EXIT_CODE=101`）

## 10. 前一 Work 状态与门槛（历史，当前增量见 §11）

- **line 组是产品 RED**：`accepted-truncated`，旧 `BASE`/历史丢失，父驱动 101。它不能用 28/28 或 child 0 冒充通过。
- **unicode/alt 组是安全拒绝**：不覆盖旧画面，但没有恢复；unicode 还缺当前 reflow 证据。
- **版本结论**：三次运行早于当前 reflow/ack/attempts 源码与驱动；当前二进制已被覆盖，build5 无成功记录。最新代码没有运行证据。
- **下一有界 AFK**：完成 build5 → 用当前二进制/驱动重跑三组 → 先把 line 转为安全拒绝并补模型测试 → 再评估绝对行身份/reflow/alt raw 合同。
- **需要 HITL 的具体合同变化**：绝对保留起点/行身份、reflow 产品合同、alt raw 恢复边界、200k 协议常量变更。安全拒绝、元数据真实性、测试重跑不需要新决策。
- **独立磁盘 `output_tail` RED（marker 0 vs 1）及受限持久化合同/验收范围二选一 HITL 保留**，不代选、不整体落盘含 `input_history` 的 DTO、不注入历史；该事项不阻断本层。
- **T3.6 / G9 / Phase 3 保持未勾选。** G3–G6/T0.6、T2.1 及依赖它的 T3.5、完整产品/跨设备/WSL/移动端/其他适用平台/跨引擎、Phase 2/4/5 及发布确认门槛不变。Phase 1 Windows-only 不外推。
- **Alacritty 仍为默认且唯一实际接入的 VT 后端**；未接 Ghostty native/FFI，未改 Cargo.lock，未新增依赖，未提交/推送/发布。

## 11. 2026-12-06 有界模型安全修复（当前 Work）

### 11.1 实施和 RED → GREEN

- 在现有 `apply_hosted_baseline` 候选事务内，安装前检查候选总行数是否达到宿主 compact 2k 行上限，或候选历史是否达到 pane 自己的 scrollback 容量。有旧历史时，饱和候选的首行身份无法由重复内容证明，普通分支及 alt→normal 隐藏 primary 分支均返回 Err；不修改旧 screen、历史、锚点或引擎身份。精确达到上限也可能是合法完整窗口，这是有意的保守拒绝。无旧历史的新 pane 不因本条判据一律拒绝；此处不声称其已有画面的行身份得到证明。
- 复用 `codux_runtime::terminal_pty::REMOTE_SCREEN_SCROLLBACK_CAP` 的既有 2000 值，仅公开 Rust 内部常量供模型引用，未修改值或正式协议常量。未修改 host tail 的 offset/truncated/hasPrevious、core 解析、控制器、夹具或持久化。
- 原 ignored RED 先用原过滤实际运行，保留两项原断言；加强为完整 primary history（包含每行 wrap、display offset）及无写入断言。修复后显式 `--ignored` 运行成功，再将其变为常规纯模型测试，feature-off 仍执行。原症状 `Ok(())` 102→2000 行、anchor 80→1978，现为 `Err` 102→102 行、anchor 80→80。
- 新增隐藏 primary 饱和拒绝（包括历史查询、旧 alt snapshot 与隐藏 history 不变、可应用独立完整窗口正例）、本地候选容量饱和拒绝两项测试，均先 RED 后 GREEN。普通完整窗口正例增加重复行、宽字符及实际软换行、完整历史前缀、wrap 与锚点检查；原隐藏 primary 的完整窗口正例保留。拒绝后 controller 的 acceptance gate、held 批次拒绝、过期代次、同会话有界 retry 用既有 in-memory capturing transport 单元测试复验。模型测试中的较小完整候选仅是独立正例，不代表真实已截断宿主能回到旧水位。

### 11.2 现有合同的确切不可区分反例

[正式协议](../../../protocol.md#baseline-output) 明确 `truncated` 是 offset page 后还有数据，`hasPrevious` 是 `startOffset` 前仍有保留历史；compact 的 offset/bufferLength 是序列化字符位置，`bufferEnd` 是独立 raw PTY 字符水位。将淘汰历史映射到前两个字段会改变公开语义；移动端及其他消费者不能据此选择安全的新行为。保持合同不变。

新纯模型测试 `hosted_baseline_wire_cannot_distinguish_smaller_host_retention_origin` 实际构造了两个 20×4 host：共同旧输出 10 行 `RPT\r\n`，A（100 行 scrollback）再写 12 行 RPT + GAP，B（20 行 scrollback）再写 60 行 RPT + GAP；A 追加 240 个 NUL no-op，使两条 raw 字符计数相同（共同 50 + 后续 305 = 355），但不增加行数。两者最终总行数 **24**，通过断言确认导出的 compact history 和整个 keyframe snapshot 相等。A 保留全部旧行，B 已淘汰全部旧行；同一批次计数可令 outputSeq 也相同，两者 startOffset=0/hasPrevious=false/truncated=false、相同 bufferLength、相同 bufferEnd。旧 pane 看到的内容没有可区分信息，模型当前容量 3000 和 2k export guard 都不能识别这个低于上限的反例。

因此本轮只封住可由已知饱和边界判定的错误接受，不增加任何文本 suffix、重合行猜测或去重规则。低于 2k 的动态/配置留存（包括 idle shrink 后再扩容）、字符预算截掉整行但总字符少于 200k、reflow 或清除历史后重复内容等情况下，原有位置前缀路径仍**不能证明绝对行身份**，不可称其为全域安全；反例测试验证合同不可区分，不宣称该路径已得到安全恢复。无权擅自改变合同且不能一律关闭合法完整窗口，故保留该明确未决。旧 unicode/alt 实际拒绝并不否定此反例。

最小需要确认的安全合同：为明确协商的 hosted 恢复能力提供原子、与 session/布局代次绑定的 `historyOriginComplete`（或等价证明）：必须能证明从共同已接受的历史起点以来未淘汰、未发生无法映射的 clear/reflow；未知/旧 peer 缺字段、代次不一致、无映射均对已有历史拒绝。生产者须在行/字符 export 截断及更早 grid 淘汰时保持该信息，不能把未满窗口误作完整。若要求**恢复成功而非拒绝**跨淘汰历史，则还需要可校验的绝对保留起点/行身份、resize/reflow 映射及缺失区间的数据来源；现有水位不能替代。需要用户确认此具体合同或接受限定的安全拒绝范围，不能自行扩 wire、扩大 200k 常量或回灌旧历史。

### 11.3 当前运行证据

以下命令均在当前 repo 执行，`cargo` 使用本机既有 C:\Users\Bry\.cargo\bin（首次 PATH 未发现 cargo，已仅在命令进程补 PATH 恢复），`--offline --locked`。所有日志记录退出码。仅运行所列纯模型/单元测试，无原生 smoke、网络、PTY、shell 夹具、WSL 或 observe 驱动。

| 命令（cargo 后） | 结果 | 日志 |
|---|---|---|
| `test --offline --locked -p codux --bin codux --features smoke-loopback terminal::tests::output_protocol::hosted_repeated_retention_boundary_requires_row_identity -- --exact --ignored --nocapture`（修复前） | 1 failed，101 | [RED](../../../../target/t36-retention-model-fix-red.log) |
| `test --offline --locked -p codux --bin codux --features smoke-loopback terminal::tests::output_protocol::hosted_baseline_rejects_ -- --nocapture`（新增测试、修复前） | 2 failed，101 | [额外 RED](../../../../target/t36-retention-model-fix-extra-red.log) |
| 同原 RED 精确命令（修复后、移出 ignore 前） | 1 passed，0 | [GREEN](../../../../target/t36-retention-model-fix-green-ignored.log) |
| `test --offline --locked -p codux --bin codux terminal::tests::output_protocol::hosted_ -- --nocapture`（默认 feature-off） | 9 passed，0；含不可区分反例 | [模型](../../../../target/t36-retention-model-fix-final-feature-off.log) |
| 同上一命令（最终，补充底部实时网格完整快照不变断言） | 9 passed，0 | [最终原子性](../../../../target/t36-retention-model-fix-final-atomic.log) |
| `test --offline --locked -p codux --bin codux terminal::tests::pty_binding::reconnect_event_does_not_hide_failed_hosted_recovery -- --exact` | 1 passed，0 | [重连错误可见性](../../../../target/t36-retention-model-fix-reconnect.log) |
| `test --offline --locked -p codux-runtime --lib remote::controller::tests::terminal_output_recovery_ -- --nocapture` | 6 passed，0 | [controller](../../../../target/t36-retention-model-fix-runtime.log) |
| `test --offline --locked -p codux-runtime-live --lib terminal_pty::tests::capture::remote_screen_scrollback_is_capped -- --exact` | 1 passed，0 | [host cap](../../../../target/t36-retention-model-fix-host-cap.log) |
| `check --offline --locked -p codux --bin codux`（默认 feature-off） | 0 | [check](../../../../target/t36-retention-model-fix-check.log) |
| `git diff --check`（全工作树） | 0 | [diff](../../../../target/t36-retention-model-fix-diff.log) |

源码/测试身份（SHA-256，工作树仍包含之前变更，未提交；HEAD `fe7606f8fdab7b5a305e01438d516b763337339b`）：

| 文件/阶段 | SHA-256 |
|---|---|
| model.rs（原 RED） | `AECBA0C4822DB5F3CF2FE12640F3E77DE0186534480BB866254AC96A5513B8C3` |
| output_protocol.rs（原 RED） | `AABB0E846E97186EEA5A6F95C38EF724718C58C0D300F15EA6D6632F29B3D117` |
| output_protocol.rs（额外 RED及 ignored GREEN） | `A1006B04A8ECDCD0BA2954B0770A3A540527F002475C01AE0401134988BF79B4` |
| model.rs（GREEN及最终） | `F645CAD8A9D6EFA7ECF1A91CCD6D1F8A5D1F9FB39D7408640A8E29AFF4729FAF` |
| output_protocol.rs（含不可区分反例） | `E839156C65ED3212277A9CE750E57F20A004A3274BFB0A4772A230B9F72F4E65` |
| output_protocol.rs（最终，含底部网格快照断言） | `33DD8F5675E32F5B524D8641A69AE741E73EA3083B09EB506A912E9E83B87FA0` |
| terminal_pty/mod.rs（最终） | `8014D73FAA902CA8154B0AA4AE1B489D640F7811D51FEDB1E22DC36845C12FBD` |
| controller.rs（既有、未改） | `9AAA005DC44FCBF531DC9D53789ADEA5E02D6CDB9ADAE26F63C202A29A1BFA56` |
| headless_screen.rs（既有、未改） | `41E4958EDD6E91D46326A68A349E309D8D09F81DA6E784A12EE7383C6AC3B10A` |
| Cargo.lock（前后相同） | `288FDDFEBDC2F8227E9C1D75901634F7860A96428636D1AD3E644201833DD254` |

最终默认 feature-off 测试二进制 `target/debug/deps/codux-07b975d4fb8bdbaa.exe` SHA-256 `40C05FEAA5848F648905B7DBA754FB0030C6358BC77210F7D90A5B21BE44A716`；原 ignored GREEN 的 smoke-loopback 测试二进制 `codux-0f92735819769e49.exe` SHA-256 `5A9A6029E5952AB74A299B552BA0F5E8F51DB033619D0F17B2E419F8FB3E670F`。二者只证明各自纯模型测试，不背书历史或当前原生驱动。

### 11.4 活动缺口与下一最小步骤

- 不再把历史产物对账或原模型 RED 标为待做。当前 line 安全修复只有模型级证据，原生 line/unicode/alt 在最新 reflow/ack/attempts 代码上未运行；当时尚未执行独立原生验证（现有开发测试授权已涵盖其隔离程序化入口，见 §12），生成实际 reflow/ack/attempts 数据（unicode 要实际 reflow），区分安全拒绝与真正恢复，不能以旧 28/28 代替超留存检查。
- 超留存真实恢复、低于上限的身份不可区分、reflow 和 alt raw 合同按 §11.2 保留；独立磁盘 `output_tail` marker 0 vs 1 及持久化合同/验收范围二选一需用户决定，不整体落盘含 input_history DTO、不注入历史。
- 完整产品/跨设备/WSL/移动端/适用平台/跨引擎与 Phase 4 性能矩阵、G3–G6/T0.6、T2.1/T3.5、Phase 2/4/5 和发布确认门槛均不变。T3.6/G9/Phase 3 **保持开放**。Alacritty 默认且唯一实际接入，不接 Ghostty native/FFI，不提交、推送、发布。

## 12. 2026-12-06 当前修复原生专项复验（六个全新隔离夹具）

**结论：line 的历史产品 RED 在当前饱和窗口上转为原生安全拒绝；Unicode/reflow 和 alt raw 不足也均保留旧状态并有界拒绝。最终加强 oracle 的三组父/子均 0、完整窗口各 28/28，首轮 Unicode 同次完整窗口 LIVE 丢失的严格 101 必须保留；另外 Unicode 输入到宿主已有 U+FFFD，不能声称端到端字符无损。没有超留存恢复成功证据，不关闭 G9/T3.6/Phase 3。**

### 12.1 身份及隔离

- HEAD `fe7606f8fdab7b5a305e01438d516b763337339b`；[起始工作树](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/git-status-before.txt)、[变更范围](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/diff-stat.txt)、[最终工作树](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/git-status-after.txt)。§11 生产模型 SHA-256 仍为 `F645CAD8A9D6EFA7ECF1A91CCD6D1F8A5D1F9FB39D7408640A8E29AFF4729FAF`，driver 为 `5DEC85E94232FFB748E532B5586E15C3ABC74E734B6984918C14821119872093`，Cargo.lock 与 §11 相同；复用原 17 项定向 GREEN，不重跑全库。
- [预检](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/preflight.txt)：CIM 访问被拒绝，改用 Toolhelp [进程父链](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/process-tree.txt) 和 [Get-Process 路径](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/process-paths.txt)；未发现活动仓库 test exe/Cargo/rustc/link，现存安装版 Codux 不属于夹具；不以历史 UNKNOWN 推断活动、不杀未知进程。各轮新 UUID、独立 HOME/USERPROFILE/APPDATA/LOCALAPPDATA/TEMP/TMP/ProgramData、host/client support、数据库与项目，固定 session ID 只在该隔离 host 内；原产品设置/会话不接触。驱动检查 cmd AutoRun 不存在、验证 runtime paths；所有控制器调用显式 smoke-loopback，relay/address lookup/portmapper 禁用，mDNS 禁用。
- 两次均使用本机既有工具链 PATH、workspace target/TEMP、`cargo test --offline --locked -p codux --bin codux --features smoke-loopback --no-run --message-format=json`，退出 0；从 Cargo compiler-artifact 解析同名真实路径 `target/debug/deps/codux-0f92735819769e49.exe`（文件名不是内容哈希）。首轮 [构建命令](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/build-command.txt)、[完整 JSON](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/build.jsonl)、[stderr](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/build.stderr.log)、[退出](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/build-exit.txt)、[artifact](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/build-artifact.json)、[源码](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/source-before.json)、[exe hash](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/exe-hash.json)；加强轮 [命令](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/strengthened/build-command.txt)、[JSON](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/strengthened/build.jsonl)、[stderr](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/strengthened/build.stderr.log)、[退出](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/strengthened/build-exit.txt)、[artifact](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/strengthened/build-artifact.json)、[源码](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/strengthened/source-before.json)、[exe hash](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/strengthened/exe-hash.json)。
- 首轮 fixture 源码 `C5A3DF486752CBA07DDB9D9339C1CB40FD4CFEFAB6AC718B544D9AAEE594BA3A`、exe `33D9C7F703D606A0B6D931BF58006190AAA31E03A4DCDA3083EBA90DBD5033D0`。加强轮只改 test-only `vt_hosted_loopback.rs`：额外保留/比较底部完整快照及非空 primary history（全部编码行、wrap、display offset），拒绝观察和最终状态均比较；Unicode 补 reflow 前快照，原全部实质断言保留。加强后 fixture `92F6D72CE05E827E9C8552EC417EB621835DD7DDFCEED40E6B4115AB01C8BEB6`，exe `7B375A1094F7C51F1D6772C230942B9BFB7DBD7D88F8B215363B43E22DE1C6E0`。同一 driver，两轮各组三次运行前/后关键源码和 exe 哈希一致（[身份核验](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/identity-check.txt)）；首轮 exe 后被第二次成功构建覆盖，保留当时真实内容哈希，不拿当前文件背书旧轮。仅执行当前 driver `python tools/t36-hosted-loopback-observe.py <上述解析 exe> {line|unicode|alt}`，没有复制历史日志命令。
- [后检](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/process-tree-after.txt) 无当前 test exe、无构建；各组受控 shutdown，无仍运行 fixture PTY、自有观察树 remaining={}。所有采样本机 127.0.0.1、unsafe=False；trace 绑定/候选/QUIC 对端为 loopback，discovery=0 relay=disabled；未记录 ticket 内容，不称 ticket 已独立复核。采样不是全机抓包，未操作其他进程。

### 12.2 严格运行矩阵（父/子）

| 轮次 / case | 新 fixture（run.log） | 父日志/退出 | 专项结果与原 28 项 | samples/rows |
|---|---|---|---|---|
| 首轮 line | [f4fb3806](../../../../target/t36-hosted-f4fb3806-c1c9-4d7b-ba98-44beef8c9c2d/run.log) | [0/0](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/line-parent.log) | rejected-unchanged，28/28 | 81/159 |
| 首轮 unicode | [187bebe6](../../../../target/t36-hosted-187bebe6-314d-4467-8aa4-8c9048b4829d/run.log) | [**101/0**](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/unicode-parent.log) | 专项 rejected-unchanged；27/28：reattach baseline remains unique after live，BASE=1/GAP=1/LIVE=0 | 86/170 |
| 首轮 alt | [97c8c9d8](../../../../target/t36-hosted-97c8c9d8-4bb5-4fb2-90d7-61e5c931098c/run.log) | [0/0](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/alt-parent.log) | rejected-unchanged，28/28 | 78/154 |
| 加强 line | [cf911e7d](../../../../target/t36-hosted-cf911e7d-7d8d-483f-b932-ed97b8beb004/run.log) | [0/0](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/strengthened/line-parent.log) | rejected-unchanged，28/28 | 81/158 |
| 加强 unicode | [f356e83e](../../../../target/t36-hosted-f356e83e-180c-44d9-8d54-0d369dcf591b/run.log) | [0/0](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/strengthened/unicode-parent.log) | rejected-unchanged，28/28；真实 reflow；已有 U+FFFD | 85/167 |
| 加强 alt | [20cfa616](../../../../target/t36-hosted-20cfa616-c207-4879-9710-8fade24802b2/run.log) | [0/0](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/strengthened/alt-parent.log) | rejected-unchanged，28/28 | 79/155 |

首轮 Unicode 的完整窗口 RED 发生在专项 generation 之前，未改产品算法/未删断言；加强轮通过只证明可再次通过、不证明丢失问题已修复。应后续在同一完整窗口正例采集丢失 LIVE 前后宿主/新 pane 网格及实时帧顺序，定位间歇性丢失再修复，保留 strict RED，不能将本次最终 28/28 外推为稳定性证明。

### 12.3 加强轮独立核验

[审计脚本](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/audit.py)、[独立汇总](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/audit.json)（六轮原始 JSON、文本、wire/ack、快照及网络采样回读）。数据生成文件实际读回：

| 项 | line | unicode | alt |
|---|---|---|---|
| generated bytes/chars/逻辑行（含末尾 marker 总文本行） | 10513/10513/2100(2101) | 427213/321613/800(801) | 225000/225000/2500(2500) |
| 宿主总行（含 23 viewport） | 2023，compact 2k 窗口 | 1765，低于 2k | 23，alt |
| wide/capped/raw chars | 10090/10090/23922 | 833324/199274/150317 | 199912/199912/199966 |
| BASE wide/capped/raw | 0/0/1；1997 RPT 在 capped | 1/0/0 | 0/0/0 |
| 原 pane 总行 / anchor | 523→523 / 500→500 | 162→162 / 139→139 | 23→23 / 0→0 |
| primary 历史/阅读锚点/软换行数（前后逐行相等） | 500/500/0 | 139/139/20 | 隐藏 74/74/0 |
| 底部快照（cells/wrap/模式等） | 全等，147 cells | 全等，753 cells，10 wrap rows | 全等，12 cells |
| 输入实际字节 | 257→318，仅 61 主动字节 | 268→329，仅 61 主动字节 | 235→237，仅两次主动 x；raw 有 CSI ?996n |
| 旧 BASE/新 GAP/BOUNDARY/LIVE | 1/0/0/0 | 1/0/0/0 | 1/0/0/0 |
| identity/visible error/untouched | true/true/true | true/true/true | true/true/true |

旧 screen、底部网格、全 primary 行数据及 wrap/锚点独立逐值回读相等，alt 隐藏 primary 非空；不能借 RPT 同形文字推断绝对行身份。line 宿主淘汰 BASE 事实与 raw BASE 仍存独立一致，实际拒绝原因是 scrollback origin，非内容猜测。三组同 shell nonce 在宿主真实 live 出现、旧 pane 不应用，session created_at/model screen/engine/viewport 与隔离偏好保持；无历史额外 PTY 输入。Unicode 旧历史 20 wrap、底部 10 wrap，widen/restore 真实 127→147→127 列、1765→935→1765 行、generation 2→3→4；三个可见快照宽字符分别 656/1314/656，均 width=2 且列跨度不越界，前/恢复 cells 和 wrappedRows 全等（10→0→10）。wire 分块每块及宿主文本严格 UTF-8 解码成功，字符坐标连续，capped 未超 200k；**但生成文件无替换字符，而宿主 wide/capped/raw 已有 U+FFFD 645/156/291，reflow 前/宽/恢复可见替换字符 12/18/12**。这不是 resize 新引入的证明，也不能宣称原始字符无损；真实 PTY 转码/分块 ingress 定向复查仍需区分生成器/ConPTY/UTF-8 解码/VT 与 export，不能用安全拒绝掩盖字符保真缺口。

| case | requestId（首次/唯一 retry） | chunks / data chars | startOffset / 原子 bufferEnd / outputSeq | 两次 ack |
|---|---|---|---|---|
| line | ae1a1cec-d61b-4027-a312-a665175e32a8 / 09ecd00d-145f-4922-abfd-c58bf44d466f | 1+1 / 10194 各 | 0 / 24156 / 7 | Err scrollback origin |
| unicode | a3664111-f138-483b-99ee-d22df6ecfd48 / 7f90d06d-c5e2-42bf-a7c5-65f36e5b9eb6 | 13+13 / 199393 各 | 0 / 344921 / 8 | Err retained scrollback prefix |
| alt | 90b25af0-0f44-4988-8639-427aaa02a37a / 8c259769-b0a2-44dc-a25e-9ec6ac97faa8 | 13+13 / 199930 各 | 54 / 235094 / 8 | Err incomplete raw history |

独立按实际顺序核对每代 requestId、snapshotId、chunkIndex、offset、chunkCount、startOffset、bufferLength、bufferEnd、outputSeq 与各块元数据一致，首块独立 screenData、终点等于 bufferLength，requestId 与 attempts 及唯一 ack 一一对应；两代 bufferEnd/seq 相同，truncated=false，normal hasPrevious=false、alt=true。不把 transport 完成当 model 接受，model 两次 Err 与最终可见拒绝一致。三组每次都先执行完整窗口正例，最终 28/28：normal GAP/BOUNDARY 等恰一次，旧 alt/replay，离线 hidden-primary 返回，故意不可信候选 Err 后一次 retry Ok、87→93 行/anchor 连续、真实输入 155→181 仅主动 BOUNDARY，新 pane 及历史 query 不额外写 PTY，session/nonce/Alacritty/viewport/偏好和隔离保持。没有把新饱和保护变成全拒绝；首轮 Unicode 例外如上。

各加强夹具的直接证据（所有目录互异、仅合成项目）：

| case | 结果/尝试/原 wire | 快照/正例/网络 |
|---|---|---|
| line | [retention](../../../../target/t36-hosted-cf911e7d-7d8d-483f-b932-ed97b8beb004/retention.json) · [attempts](../../../../target/t36-hosted-cf911e7d-7d8d-483f-b932-ed97b8beb004/retention-attempts.json) · [wire](../../../../target/t36-hosted-cf911e7d-7d8d-483f-b932-ed97b8beb004/retention-wire.jsonl) | [primary before](../../../../target/t36-hosted-cf911e7d-7d8d-483f-b932-ed97b8beb004/retention-primary-before.json) · [after](../../../../target/t36-hosted-cf911e7d-7d8d-483f-b932-ed97b8beb004/retention-primary-after.json) · [checks](../../../../target/t36-hosted-cf911e7d-7d8d-483f-b932-ed97b8beb004/checks.json) · [network](../../../../target/t36-hosted-cf911e7d-7d8d-483f-b932-ed97b8beb004/network.log) |
| unicode | [retention](../../../../target/t36-hosted-f356e83e-180c-44d9-8d54-0d369dcf591b/retention.json) · [attempts](../../../../target/t36-hosted-f356e83e-180c-44d9-8d54-0d369dcf591b/retention-attempts.json) · [wire](../../../../target/t36-hosted-f356e83e-180c-44d9-8d54-0d369dcf591b/retention-wire.jsonl) | [reflow before](../../../../target/t36-hosted-f356e83e-180c-44d9-8d54-0d369dcf591b/retention-reflow-before.json) · [widened](../../../../target/t36-hosted-f356e83e-180c-44d9-8d54-0d369dcf591b/retention-reflow-widened.json) · [restored](../../../../target/t36-hosted-f356e83e-180c-44d9-8d54-0d369dcf591b/retention-reflow-restored.json) · [checks](../../../../target/t36-hosted-f356e83e-180c-44d9-8d54-0d369dcf591b/checks.json) · [network](../../../../target/t36-hosted-f356e83e-180c-44d9-8d54-0d369dcf591b/network.log) |
| alt | [retention](../../../../target/t36-hosted-20cfa616-c207-4879-9710-8fade24802b2/retention.json) · [attempts](../../../../target/t36-hosted-20cfa616-c207-4879-9710-8fade24802b2/retention-attempts.json) · [wire](../../../../target/t36-hosted-20cfa616-c207-4879-9710-8fade24802b2/retention-wire.jsonl) | [hidden before](../../../../target/t36-hosted-20cfa616-c207-4879-9710-8fade24802b2/retention-primary-before.json) · [after](../../../../target/t36-hosted-20cfa616-c207-4879-9710-8fade24802b2/retention-primary-after.json) · [checks](../../../../target/t36-hosted-20cfa616-c207-4879-9710-8fade24802b2/checks.json) · [network](../../../../target/t36-hosted-20cfa616-c207-4879-9710-8fade24802b2/network.log) |

### 12.4 仍开放的物质缺口与释放条件

- §11.2 低于 2k 的历史原点不可区分证明仍成立；本层仅验证已知饱和、字符/alt raw 具体拒绝样本。需要用户确认与 session/布局代次绑定的原子历史起点完整证明或显式限定安全范围；若真恢复则另需绝对行身份/reflow 映射/可用缺失数据，alt raw 合同明确拒绝或恢复（常量/wire 变更单独确认）。释放：所选合同的反例与真实恢复/拒绝严格验收；目前不得扩 wire。
- 新发现的两项可继续 AFK：首轮完整窗口 LIVE=0（父101，后续 0 未解释）；Unicode 生成→host 已出现 U+FFFD（两轮一致）。关联 implement-spec/T3.6/D5/D8，影响正常 reattach 连续性/字符完整性；分别定位丢失 marker 的 grid/帧顺序、原生 PTY Unicode ingress 到 export 的字符边界并以失败测试复现，验收保持原断言、无意外 U+FFFD 或证明来源及真实语义，完整窗口多次严格稳定。现有隔离程序化入口无需新授权；产品算法变更不在本证据层。
- 独立磁盘 output_tail marker 0 vs 1 及敏感持久化/重启验收二选一（用户确认，不代选；不得整体保存 input_history DTO）仍独立；G3–G6/T0.6、T2.1/T3.5、完整产品/跨设备/WSL/移动端/其他平台/跨引擎、Phase 2/4/5 与发布用户确认保留。Phase 1 Windows-only 不外推。Alacritty 默认及唯一实际引擎，真实产品保存偏好不变；无 Ghostty native/FFI、正式 wire、依赖、Cargo.lock、生产落盘变更；不提交/推送/发布。仅 test-only 夹具加强及文档证据维护，未重复模型单测/feature-off check（当前改动仅 smoke-loopback 测试模块）。

## 13. 2026-12-06 LIVE 与 Unicode 定向诊断修复

**结论：两条可解释的 LIVE 游标状态反例 RED→GREEN，Unicode 夹具生成→实际 PTY→VT export 的完整目标字符序列 RED→GREEN。历史 §12 首轮 27/28、父 101 及原替换证据不抹去。历史 LIVE 的精确瞬时事件序列无法从旧日志还原，受控同症状反例及当前原生复验不是对其历史因果的绝对证明。T3.6/G9/Phase 3 仍开放。**

### 13.1 LIVE：首处状态丢失与受控反例

- 原失败 [run.log](../../../../target/t36-hosted-187bebe6-314d-4467-8aa4-8c9048b4829d/run.log)、[checks](../../../../target/t36-hosted-187bebe6-314d-4467-8aa4-8c9048b4829d/checks.json)：先 BASE/GAP/LIVE=1/1/1，AFTER 后 1/1/0，同 nonce、同 session；发生于 Unicode 生成之前。[父日志](../../../../target/t36-current-native-c7757431-b2cb-4a3f-8cb7-c7ecb849c1e5/unicode-parent.log) 实际 BOM FF FE，按 UTF-16 读取为 DRIVER_EXIT_CODE=101，非 PTY 字符证据。
- 旧 attach 接收 create 自动推送的 compact replay；controller 只转发 data，独立 screenData 刻意不作为未经关联的 live 画面处理。compact history 记录各行文字，**不保证恢复宿主实际 cursor/mode**。受控测试以真实 Alacritty host export、实际 pane attach 入口与 model 处理，构造 BASE/GAP/空行/LIVE，宿主游标定位第三行；旧新 pane 初始 LIVE 存在，但游标在第四行。后续相同 CSI 2K + AFTER 清行，宿主在第三行保有 LIVE，新 pane 却覆盖 LIVE。确切失败为“LIVE disappeared after cursor-relative live erase”，非 sleep/采样推测。
- 最小接线：`pane.rs` 新 hosted pane create 前只预留稳定 id 的输出路由与生命周期事件，create 返回实际 session 后、释放待写输入前复用已有 request-scoped baseline/ack/held/live 水位事务；不把自动 seed 与关联 baseline 都回放。旧无关联 tail 仍由宿主正常发出，controller 事务忽略它而只接受相关 requestId。无正式字段、协议常量或历史行身份合同变化；resize/live 独立 screenData 的原防重复规则不变。
- 同类边界：若宿主 cursor 隐藏，旧 keyframe 只有 visible=true 才编码 CUP，正确事务仍可能丢位置；新 core 反例同样在 CSI 2K+AFTER 后 LIVE 消失。最小修正是在 cursor 实际位于 viewport 时编码位置，visibility 单独决定是否显示，滚出 viewport 的隐藏游标不猜位置；不新增 wire 字段。两种受控模型反例均验证底部 cells、wrap、cursor 相等且第一项无历史 PTY 写入。对这两处代码缺陷置信度高，对 §12 当时具体事件触发机制为中等（缺当时逐帧 grid/游标）。未观察到原生当前同症状再现，不宣称仅凭多次 28/28 证明稳定性。

### 13.2 Unicode：原始 ingress 已有替换，独立解码缺陷也有修复

诊断新夹具 [36f2e8d5](../../../../target/t36-hosted-36f2e8d5-1b83-4064-a8a7-3be1f2d7d2d6/run.log) 保留原命令 `chcp 65001` + `type ret-seed.txt/type ret-gap.txt`。原始 PTY [字节](../../../../target/t36-hosted-36f2e8d5-1b83-4064-a8a7-3be1f2d7d2d6/raw-pty/terminal-t36-hosted-other.ans) 与 [read 边界](../../../../target/t36-hosted-36f2e8d5-1b83-4064-a8a7-3be1f2d7d2d6/raw-pty/terminal-t36-hosted-other.idx)：455618 bytes、4253 reads，完整严格 UTF-8 和标准增量解码皆得 645 个 U+FFFD；原始 bytes 已包含 215 组三连 EF BF BD，首个替换 offset 12302（read offset 12217、len 88，elapsed 2388ms），上下文 `1b 5b 33 32 6d ef bf bd ef bf bd ef bf bd 1b 5b 33 31 6d`，前后原始宽字符合法。实际 codepage 回显 65001。生成 seed/gap 分别每个目标宽字 990/26400，合计每字 27390；入口及完整 wide export 分别界 27282、語 27283、FFFD 645，raw retained 12264/12265/291，capped 6542/6543/156，恰同 §12 样本。故第一处在 cmd/type 到 ConPTY 输出之间，**不是 Codux decoder/VT/export 引入这些替换**；尚不区分 Windows 内部 type 字节切分与 ConPTY 内部转换具体实现点。原始合法替换必须保持，不能在 VT 猜原文。置信度高。

独立生产 decoder 缺陷：旧 decode 在首个非法字节存在时对整个 read 做 lossy，未保留后续合法多字节不完整 suffix。测试逐一遍历读边界，字节 FF + SGR + E7 95 8C + SGR + E8 AA 9E 只期望一个 U+FFFD 与确切“界/語”。split=7 旧实际为一个合法替换加三个意外替换；修复循环消费已验证前缀与确定非法段，保留任意末尾 incomplete suffix；EOF 既有语义不改。与上面 literal EF BF BD 的真实夹具原因分开。

仅修正 Unicode 夹具的输出生产者：使用本机 Windows PowerShell `-NoLogo -NoProfile -NonInteractive -Command "Get-Content -Encoding UTF8 ... | ForEach-Object { Write-Host $_ }"` 按 Unicode 行输出。未改真实用户 shell/codepage/偏好。父驱动新增 exact oracle：生成文件两字完整有序序列 = raw ingress = wide export；retained raw/capped 必须是确切后缀；每个 read 边界连续、标准严格增量解码拼接等于完整原始 UTF-8。原 28 项全部保留。用本次诊断实际产物执行新 oracle，退出1（[RED](../../../../target/t36-live-unicode-diagnosis/unicode-fidelity-red.log)）；不是历史 UNKNOWN 启动或重放。两次修复后全新真实 native fixture 均严格父0、子0、28/28 + 新字符序列 true。最终原始 468082 bytes、4776 reads，界/語各 27390、FFFD 0，wide 完全等序，tail 11979/11979/0、capped 6568/6569/0，两个后缀精确。原生字符范围限于这两种字、ANSI 样式、实际分块和 reflow，不泛化所有 Unicode/所有终端程序。

### 13.3 命令与运行身份

所有 Rust 命令用已安装 Cargo，workspace target/TEMP，`--offline --locked`。原未提交工作树保留，[开始状态](../../../../target/t36-live-unicode-diagnosis/git-status-before.txt)、[开始身份](../../../../target/t36-live-unicode-diagnosis/source-before.json)。定向测试：

| 命令（cargo 后，过滤项） | 结果 |
|---|---|
| `test --offline --locked -p codux-runtime-live --lib terminal_pty::tests::capture::utf8_decoder_preserves_valid_suffix_after_invalid_byte_across_reads -- --exact --nocapture` | [RED](../../../../target/t36-live-unicode-diagnosis/decoder-red.log) 101 |
| `test --offline --locked -p codux-runtime-live --lib terminal_pty::tests::capture:: -- --nocapture` | [GREEN](../../../../target/t36-live-unicode-diagnosis/decoder-green.log) 24/24，0 |
| `test --offline --locked -p codux --bin codux --features smoke-loopback terminal::tests::pty_binding::hosted_new_pane_preserves_live_marker_when_next_frame_erases_at_host_cursor -- --exact --nocapture` | [RED](../../../../target/t36-live-unicode-diagnosis/live-red.log) 101 |
| 同上改过滤为 `terminal::tests::pty_binding::` | [首次编译诊断](../../../../target/t36-live-unicode-diagnosis/live-green.log) 101（闭包 bool/()），修正事件闭包后 [GREEN](../../../../target/t36-live-unicode-diagnosis/live-green2.log) 9/9，0 |
| `test --offline --locked -p codux-terminal-core --lib parsed_baseline_preserves_hidden_cursor_for_subsequent_live_erase -- --nocapture` | [RED](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-red.log) 101 |
| `test --offline --locked -p codux-terminal-core --lib headless_screen::tests:: -- --nocapture` | [GREEN](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-green.log) 42/42，0 |
| `test --offline --locked -p codux --bin codux terminal::tests::pty_binding:: -- --nocapture` | [最终 feature-off](../../../../target/t36-live-unicode-diagnosis/final-binding-feature-off.log) 9/9，0 |
| `test --offline --locked -p codux --bin codux terminal::tests::output_protocol::hosted_ -- --nocapture` | [最终模型/饱和拒绝](../../../../target/t36-live-unicode-diagnosis/final-model-feature-off.log) 9/9，0 |
| `test --offline --locked -p codux-runtime --lib remote::controller::tests::terminal_output_recovery_ -- --nocapture` | [最终 controller](../../../../target/t36-live-unicode-diagnosis/final-controller.log) 6/6，0 |
| `test --offline --locked -p codux-runtime-live --lib terminal_pty::tests::capture:: -- --nocapture` | [最终 capture](../../../../target/t36-live-unicode-diagnosis/final-capture.log) 24/24，0 |
| `check --offline --locked -p codux --bin codux` | [默认 feature-off](../../../../target/t36-live-unicode-diagnosis/final-check.log) 0 |

三次实际 `cargo test --offline --locked -p codux --bin codux --features smoke-loopback --no-run --message-format=json` 均 0，解析 compiler-artifact 为 `target/debug/deps/codux-0f92735819769e49.exe`，每次均 `python tools/t36-hosted-loopback-observe.py <实际 exe> unicode`。SHA-256 按各运行前/后读回一致：[独立 audit](../../../../target/t36-live-unicode-diagnosis/audit.json) 含全部关键源码、驱动、exe 全量 hash、grid/水位与尝试记录，前两次 exe 后被后续 build 覆盖，不用现有文件冒充旧身份。

| 轮次 | 实际 exe SHA-256 | fixture/driver SHA-256 前缀 | 父/子、检查 |
|---|---|---|---|
| 诊断 | 658BC14C8BA61215FF30C8CE8E0CB7ECD7A1DFF2126BB97CF947DD9BE1303C36 | BD45466C / 62D74E6F | [父日志](../../../../target/t36-live-unicode-diagnosis/unicode-parent.log) 0/0，原 28/28；新 oracle 另验 RED |
| attach+Unicode | F353DDFE31855AE18F2B8E5AACDFAF0F263E307A5061E1046FBF650FF3DEAC42 | C5E80ACD / FEDC02FF | [父日志](../../../../target/t36-live-unicode-diagnosis/final/unicode-parent.log) 0/0，28/28 + fidelity |
| 追加 hidden cursor | 00767FF5C6AB1A8EE99162FF965EDFA236A94B1F9C64321BB97AE9444AAEEBD6 | C5E80ACD / FEDC02FF | [父日志](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-final/unicode-parent.log) 0/0，28/28 + fidelity |

最终身份：[源码/driver 构建前](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-final/source-before.json)、[Cargo JSON](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-final/build.jsonl)、[stderr](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-final/build.stderr.log)、[exit](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-final/build-exit.txt)、[artifact](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-final/build-artifact.json)、[exe](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-final/exe-before.json)、[运行后](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-final/source-exe-after.json)。pane E62CD011…E45，core 65E42402…1F9，capture A69779C2…84B4，controller 44786440…E3A7（仅 opt-in smoke 观测增加），model F645CAD8…9FAF 未变，Cargo.lock 288FDDFE…5254 未变。诊断构建 [JSON](../../../../target/t36-live-unicode-diagnosis/build.jsonl) 与 [hash](../../../../target/t36-live-unicode-diagnosis/native-exe-before.json)，中间轮 [JSON](../../../../target/t36-live-unicode-diagnosis/final/build.jsonl) 与 [hash](../../../../target/t36-live-unicode-diagnosis/final/exe-before.json)。

### 13.4 最终真实帧、严格安全拒绝与隔离

最终夹具 [c55f4923](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/run.log)：[before grid](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/reattach-before-after.json)、[after grid](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/reattach-after-after.json)、[controller 收包序](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/reattach-wire.jsonl)、[checks](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/checks.json)；两个时刻 host/pane 全底部 cells、wrappedRows、cursor（22,75 visible block）、displayOffset=0 相等，total lines 90→93、pane primary 67→70，BASE/GAP/LIVE 始终恰一，AFTER 0→1。首个 fresh attach 关联 baseline seq0/end33，随后 live seq1/end214（214 chars，前33已在水位内），既有 rebind baseline seq3/end8183，live seq4/end8446 后，new pane 自动无 requestId seed seq4/end8446 与关联 request `818dd83a-7d37-4ef3-981c-4bff8b6dc27c` seq4/end8446 均到达，关联 ack Ok 后下一 live seq5/end8712，266 chars。两次快照同实际水位，无重复 seed、无 missing LIVE。对照中间轮 [wire](../../../../target/t36-hosted-c9a8ea59-0721-45ae-a84f-3a66caa191b7/reattach-wire.jsonl)，同 8446→8712。真实 hidden-primary 返回、故意不可信候选失败再一次 retry、历史查询无额外 PTY 输入等原 28 项通过；hidden cursor 精确擦除条件由单测强制，非原生随机触发。

最终 Unicode [fidelity](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/unicode-fidelity.json)、[原始 bytes](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/raw-pty/terminal-t36-hosted-other.ans)、[read idx](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/raw-pty/terminal-t36-hosted-other.idx)、[raw retained](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/retention-host-raw.txt)、[wide](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/retention-host-wide.txt)、[capped](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/retention-host-capped.txt)。[专项](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/retention.json) fixture_ok=true、safe=true、rejected-unchanged（实际 127→147→127，1766→934→1766 行，generation 2→3→4）；[两代请求](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/retention-attempts.json) 13+13 chunk、各 199275 chars、end358245/seq9、两次 Err retained prefix，旧底部/primary/anchor/身份不变，输入只有主动命令。仅复验受影响 Unicode+完整窗口，不机械重复三组矩阵。

三次 driver 使用新 UUID、全隔离 HOME/USERPROFILE/APPDATA/LOCALAPPDATA/TEMP/TMP/ProgramData、project、host/client support 和数据库，确认 cmd AutoRun 不存在及 runtime paths；CIM 拒绝访问，改用 Get-Process 路径与既有 Toolhelp 父链观察。历史 UNKNOWN 未启动、安装版 Codux 未触碰。只在这三次隔离子进程环境显式启用既有 raw 调试 lever，输出仅合成 fixture，父 deadline 有界、关闭后不落盘到实际用户；无新增生产捕获/持久化。已确认实际 socket、候选、QUIC 对端 127.0.0.1、discovery=0 relay=disabled、mDNS/portmapper 关闭。[诊断网络](../../../../target/t36-hosted-36f2e8d5-1b83-4064-a8a7-3be1f2d7d2d6/network.log) 86/167、[中间网络](../../../../target/t36-hosted-c9a8ea59-0721-45ae-a84f-3a66caa191b7/network.log) 105/207、[最终网络](../../../../target/t36-hosted-c55f4923-2e90-4565-93df-05daf74d0bf2/network.log) 97/189（samples/socket rows），最终实际 bound/peer 127.0.0.1:61751 与 :61754，均 unsafe=False、remaining={}、child0，受控清理（包括自有 PowerShell/ConPTY）。[最终预检](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-final/preflight.txt) 与 [后检](../../../../target/t36-live-unicode-diagnosis/hidden-cursor-final/postflight.txt)。采样非全机抓包，未读取真实用户输入/凭据、不外联。

### 13.5 范围与余项

§12.4 的两个局部 AFK 已获得上述修复证据；无新增用户签署要求。若未来真实独立复现 LIVE 丢失，最小动作是沿本轮同样的关联/未关联 baseline、raw read、游标/格与水位证据定位不同触发，不能声称已还原首轮精确事件。Unicode 真实 cmd type 的内部转换细节未分离，当前无需改变生产 VT 对合法 U+FFFD 的解释；若产品要求任意 shell 生产程序字符保真，需独立覆盖该程序的原始输出合同，不能擅自猜测替换字符。

低于 2k 历史起点不可区分/绝对行身份/reflow 映射/缺失数据/alt raw 真恢复仍依 §11.2；独立磁盘 output_tail marker 0 vs 1 与受限持久化或收敛验收二选一仍未决定；完整产品、跨设备/WSL/移动端/其他适用平台/跨引擎、G3–G6/T0.6、T2.1/T3.5、Phase 2/4/5、发布门槛保持。Alacritty 默认及唯一实际引擎、系统 PTY 保留。T3.6/G9/Phase 3 不勾选，无正式 wire/公开字段语义、常量、依赖/Cargo.lock、生产持久化、真实用户偏好或 Ghostty native/FFI 变更；不提交、推送、发布。


## 14. 2026-12-06 core 内部历史起点与导出完整性跟踪

**结论：AFK 准备层定向通过，未接入正式恢复链路。** 以只读方案结果 `work_result:partner_run:action_66f17d0b-e86d-40f9-bd6a-d90c18a31b9b:COMPLETED` 为参考，不把该提案视为额外授权。§13.5 的磁盘二选一已由用户 `restart-recovery-contract` 取代（见报告开头）：旧 marker 0/预期 1、退出 101 的 RED 原样保留，布局/身份/创建时偏好及必要回退、有内存 tail 时安全 replay 的定向通过仍有效。不新增生产输出或输入历史落盘。

### 14.1 实现、语义与边界

仅修改 `crates/codux-terminal-core/src/headless_screen.rs` 和 `src/lib.rs`（core 类型 re-export），含 7 个新增纯内存测试。保留既有未提交工作。依据本地 Alacritty 0.26.0 源码：`Grid::scroll_up` 从顶端滚动时将受 max_scroll_limit 限制的 history 增长后旋转，饱和前后的行数不能区分具体淘汰；`Term::input/put_tab` 可经 wrapline → linefeed 滚动，scroll_up/delete_lines/newline 亦可能滚动；`clear_screen(All)` 在 primary 使用 clear_viewport 滚动，Saved（CSI 3J）清理 history；RIS 在 alt 会切回 primary 再重置两 grid。Term::set_options 在 alt 更新 inactive grid，Grid::update_history 真实缩短超出新上限的 history。

| 内部行为 | 实施语义及限制 |
|---|---|
| 起点状态 | AlacrittyEngine.primary_origin_complete 初始 true，表示自本 grid 创建以来未观测到可能丢失 history 起点的操作；不是绝对行 ID、raw 起点或 session 证明。失效 sticky，clear 内部重建 engine 也不重置。 |
| 可能滚动/淘汰 | 在已有 VTE HandlerObserver 的可能滚动回调后检查 primary history 是否达到容量，覆盖同 feed 内滚动后立即切 alt、多行 scroll、LF/换行、自动 wrap/宽字符、tab、ED2 滚动等实际 dispatch 路径，不扫描 escape 字节猜测，不复制额外 grid。未满不因普通输出失效。 |
| 缩容 | 当前 primary（alt 时既有 hidden-primary 副本）实际 history > 新容量即失效；无淘汰的缩容/扩容不清除也不恢复证明。 |
| clear / resize | clear、normal clear_keep_prompt、primary CSI 3J、RIS（含 alt RIS）、实际改变尺寸均不可证明；同尺寸 resize no-op。alt-only ED2/ED3 和 clear_keep_prompt no-op 不改变 primary；普通可见区编辑不是历史起点丢失。 |
| normal / alt | 单个 sticky primary 标志跨 alt 进出保持；alt 自身滚动不影响它。若 hidden-primary 缺失，采样不提供证明；resize/shrink 可使隐藏 primary 失效。alt 不生成 compact history，现有 raw replay 不变。 |
| 导出级状态 | TerminalHistoryExport { data, line_limit_truncated, char_limit_truncated }。line 标志反映 row 窗口遗漏（含 max_lines=0），char 标志反映 prefix 不足或选中行中有整行放不下；不推断已被行数预算排除的行。双零预算双 true。导出涵盖 history 与可见区 row 窗口，空字符串/仅 prefix 不因此获完整证明。按原 chars().count()、prefix、反向收集、整行 ANSI/OSC/Unicode 和 CRLF/wrap 规则编码。截断仅影响本次导出，不永久改变起点。 |
| 同一 worker 快照 | 原 BaselineSnapshot 命令保存 viewport 后取 primary 状态及 compact 丰富结果，生成原 keyframe、恢复 viewport；snapshot_with_integrity() 读取非序列化 HeadlessTerminalBaselineSnapshot；旧 snapshot() 仍返回 (Option<String>, TerminalScreenSnapshot)，仅投影原 data。worker 失联仍回落默认/空 snapshot，不提供证明。未由 TerminalPtySession 读取新 API，未绑定 raw 水位/session/布局代次。 |

**保守误拒绝边界：** 达到上限的单次 dispatch 可能只是恰好填满；零容量时甚至普通字符、饱和后无实际滚动的编辑、无 history 的 CSI 3J 或无淘汰的实际 resize 也可能变 false。false 包含未知而非必然丢失。true 只针对自初建 grid 起这些内部可观测操作和保留窗口；不能证明外部 replay 来源、旧候选行对应关系、raw 数据完整、整个 session 保留或 wire 恢复安全。该方法不是绝对行身份/reflow 映射，也不是用户硬性产品合同。

**500 行 idle shrink：** terminal_state.rs 最后 viewer 离开时缩至 REMOTE_SCREEN_IDLE_SCROLLBACK=500，激活复原 min(user,2000)，已淘汰行不会复原。测试以 2000 上限写入 600 行、先缩到 1000（仍 true）、进入 alt 再减到 500，直接检查隐藏 primary 恰有 500 行且 false；扩到 2000、返回 normal 仍恰 500 行、false。未来若按该 proof 严格拒绝旧 pane 恢复，超过 500 行且经历 idle shrink 的常见会话即使重连时不足 2k 也无法自动通过。<=500 且无其他失效操作时，缩容本身不使起点失效。必须同时考虑恢复可用性和 idle 内存；500/2000/200k 生产政策不变。

### 14.2 定向 TDD 与回归（Windows，本地离线）

使用既有 Rust 工具链（将 %USERPROFILE%\.cargo\bin 加入进程 PATH），均 --locked --offline。日志在仓库 target 中。未跑真实 PTY/产品/WSL、跨设备、其他平台、原生夹具矩阵或跨仓库全量。

| 命令 | 实际结果 / 日志 |
|---|---|
| `cargo test --locked --offline -p codux-terminal-core --lib history_integrity`（先写 4 个测试） | 101，E0599 缺少 snapshot_with_integrity，[RED](../../../../target/t36-history-integrity-red.log)；首次实现 0，4 passed / 145 filtered，[GREEN](../../../../target/t36-history-integrity-green-first.log) |
| 同命令（扩至 7 个） | 101，5 passed / 2 failed；空预算提前返回分支移动导致极大 max_lines 减法 overflow、worker 退出；wrap 夹具仅一次滚动未到 2 行上限，断言过早，[扩展 RED](../../../../target/t36-history-integrity-expanded-red.log)。恢复旧提前返回顺序并正确构造多次 wrap，0，7 passed / 145 filtered，[扩展 GREEN](../../../../target/t36-history-integrity-expanded-green.log)。前者为本次实现回归，后者为夹具修正，不把二者都称为原产品 RED。 |
| 同命令（补队列同快照断言及新增代码格式后） | 0，7 passed / 0 failed / 0 ignored / 145 filtered，[最终定向](../../../../target/t36-history-integrity-final-targeted.log) |
| `cargo test --locked --offline -p codux-terminal-core --lib` | 0，152 passed / 0 failed / 0 ignored，[最终全库](../../../../target/t36-history-integrity-final-core.log)；前一轮亦 152/152。 |
| `cargo check --locked --offline -p codux --bin codux`（默认 feature-off） | 0，[最终 check](../../../../target/t36-history-integrity-final-check.log)，warning（含 desktop 6 条与 proc-macro-error2 future-incompat）不当作失败。 |

| 新增测试（history_integrity_ 前缀） | 关键断言 |
|---|---|
| distinguishes_identical_retained_windows | 20×4，23 vs 63 条重复行，容量 100 vs 20；完全相等的 compact bytes 和整个 keyframe（24 行），起点 true vs false；扩容不恢复。core 反例不等于原 runtime/raw 水位模型已修复。 |
| idle_shrink_hidden_primary_and_clear | 600 行、非淘汰缩容保持、alt/ED3 不污染、隐藏 primary 500 淘汰、复容/退出 alt/clear 后 false。 |
| invalidation_is_sticky_for_clear_and_reflow | clear、clear_keep_prompt、跨 feed CSI 3J、alt resize/reflow、alt RIS；相同尺寸保持；先入队的 baseline 在后续操作后读回仍为旧 8×4 + history + true；反复切屏不重获证明。 |
| export_limits_are_independent_of_grid_origin | Unicode CJK/组合字符/样式/OSC 8/wrap；行、字符、双重限制，零行/零字符、极大 max_lines 的零预算分支、恰好足够预算；与旧接口文本投影、keyframe 相等，导出不改变 grid origin。 |
| observes_parser_scrolls_before_alt_transition | LF、CSI SU、CSI DL、自动 wrap、CSI ED2 多行滚动，同 feed 进入 alt 已失效；无 compact、返回 normal 不恢复。 |
| conservative_capacity_and_normal_shrink | 恰填满时 BASE 尚在但 false、再滚动 BASE 真消失；normal 缩至恰好保留数仍 true、再减一失效、扩至 2000 仍缺行；零容量初始 true、滚动后 false。 |
| alt_edits_do_not_discard_primary_proof | alt 绘制/滚动/ED2/ED3/clear_keep_prompt no-op 后 hidden 与恢复的 primary history 逐值相等且 true；normal resize 失效。 |

直接受影响既有断言未删、未新增 ignore/skip：独立 golden legacy_screen_snapshot_baseline_and_responder_contract（旧 baseline/snapshot/responder 序列化合同）、parsed_baseline_budgets_keep_whole_ansi_rows_and_tail（整行 ANSI/OSC、预算和 SAFE_MARKER）、parsed_baseline_preserves_styles_wraps_and_host_viewport（cells/wrap/全历史 viewport 逐值回放）、parsed_baseline_preserves_hidden_cursor_for_subsequent_live_erase、parsed_baseline_does_not_swap_or_clear_the_alternate_screen、hidden_primary_observation_is_read_only、replayed_history_does_not_answer_stale_queries / replayed_color_queries_do_not_write_to_the_pty 均在最终 152 项全库通过。原文本编码循环保持，仅附加截断标志和投影；不声称本轮实际 host/client 恢复已经验证。

### 14.3 旧 peer 兼容矩阵（仅后继提案，未接线）

现行 compact tail offset=0；hasPrevious 为传输表示内更早保留页，truncated 为请求 offset page 之后仍有数据，bufferEnd 为 raw 字符水位，outputSeq 为 flush 计数，均不是历史起点或绝对行 ID。§7 曾考虑重用既有字段；当前推荐**不改这些字段定义**。可提案 additive capability 和可选证明字段（如 historyOriginComplete、geometry），在 host 原子 baseline 时与 session 实例/布局代次/requestId/原始水位绑定。缺字段是未知，与明确 false 区分，不默认为 true。以下全部是拟议合同，本轮四组合均保持当前行为，不变更版本或能力：

| Host | Client | 未来若采用协商证明的建议与风险 |
|---|---|---|
| 旧 | 旧 | 原合同；低于 2k 同形歧义仍存在。 |
| 旧 | 新 | 新 client 无证明；已有历史建议 fail-closed，保留旧画面/anchor、显示恢复不可用、有界 retry；新 pane 可按既有路径安装但不标记为已证明。代价是旧 host 恢复可用性。 |
| 新 | 旧 | 旧 client 不认识 proof，不能假定安全；additive 字段不能保护旧 client。保留原兼容行为、限制未协商旧 peer 恢复或要求升级，是待确认取舍；不偷改旧字段/版本，不全面拒绝正常恢复。 |
| 新 | 新 | 协商后建议仅使用同 session/geometry/代次且完整的当次 baseline proof，保留原前缀、饱和、alt raw、ack/live 校验；false/未知不覆盖旧历史；新 pane 可安装但不能把未知认作完整。有效 proof 不等于跨截断恢复。 |

### 14.4 剩余实质缺口与释放条件（G9）

| 受影响要求 | 证据与影响 | 推荐补救 | 真正待决/需要环境及释放条件 |
|---|---|---|---|
| implement-spec T3.6/D5/D8：低于 2k 旧历史安全 | §11.2 不可区分 wire 模型、§14.2 同形 core 正反例；新标志未进 runtime/protocol，产品仍不可区分。 | 原子 baseline 绑定 origin、导出完整性、session/geometry/代次/raw 水位；additive 能力协商、保留原校验/原子失败/retry。 | 确认公开行为合同：缺失/false/代次不匹配时已有历史与新 pane 的处理、§14.3 新旧 peer 安全与兼容取舍；不用签署内部方法。接入后模型 RED→GREEN、四组合互操作及真实隔离恢复验证，才释放。 |
| implement-spec T3.6/D5：idle 内存与恢复可用性 | 500 行 shrink 真实淘汰；严格 proof 可能拒绝现行可恢复普通会话，保守 cap/reflow 即使无实际淘汰亦可能误拒绝。 | 比较提高 idle 下限、保持现政策但明确有限恢复、后继 raw-origin 重建；按内存约束验证，必要时细化内部观测。 | 在内存政策或用户可见恢复可用性改变时确认取舍；设可用性/内存基准，缩复容/不同配置/正常正例/超限安全拒绝通过。当前不变 500/2000/200k。 |
| implement-spec T3.6：真正超留存/clear/reflow/alt raw 恢复 | §12–13 原生安全拒绝及 RED、200k raw 不足；core 仅 sticky 保守状态，无绝对行身份/重映射/缺失数据。 | 若需成功恢复，定义可校验绝对起点、重映射及获权数据来源；alt raw 不足单独定义拒绝或支持范围。 | 确认超留存成功与安全拒绝合同、资源/数据策略；不能伪造 ID 或生产持久化，不重开已解决磁盘二选一。释放依合同：可信对齐和缺失来源或原子安全拒绝的跨边界及真实验证。 |
| implement-spec T3.6/G9 完整生命周期与兼容性 | 既有 Windows 完整窗口、hidden-primary、retry、LIVE/Unicode 和重启子项定向通过，本轮仅 core；首轮 LIVE/Unicode 的失败和诊断结论保留。 | 按 Spec 分阶段验证完整产品入口、跨设备、WSL、移动端、适用平台与跨后端；不把旧运行充当新证据。 | 需要对应测试环境与跨平台/跨引擎可用路线；G3–G6/T0.6、T2.1/T3.5、Phase 2/4/5 原门槛和发布确认保持。实际验收后才释放，不以 core 单测替代。 |

### 14.5 范围确认

本 Work 只完成 core 准备层及报告/台账增量；不改正式 wire/DTO、协议版本、消费者接受/拒绝、系统 PTY/session identity、默认引擎、Ghostty native/FFI、留存常量、依赖、Cargo.lock、CI、生产持久化；不提交、推送、发布。无真实用户会话、无新增网络、无下载或安装。**T3.6/G9/Phase 3 仍开放**；历史原生与重启合同证据保留。后继在已确认行为合同和适用环境内推进原子 proof 接入和旧 peer 验证；若合同待决，继续非阻断独立项，不擅改协议/资源政策。

## 15. 2026-12-06 runtime 内部原子快照完整性透传（§14 后继）

**结论：独立 AFK 准备层定向通过；不是正式恢复验收。** 按 leader `r45:q7` 和 G9 的独立后继范围实施，§14 的 core 结果仍有效。r45 已确认的真实 Windows 入口普通 PTY 生命周期子范围通过；实际 VT 像素、初始布局超时的独立观测工作不属于本轮，保留其证据及专项报告。既有磁盘 marker 0/预期 1 的 RED（101）、LIVE/Unicode 历史 RED、已通过的无落盘重启合同及其他已有证据原样保留。

### 15.1 具体实现及保证

仅修改 `crates/codux-runtime-live/src/terminal_pty/session.rs`、新增其直接测试 `tests/baseline_integrity.rs`（纯内存，不构造或启动 PTY）。原 session backend 创建代码和其他 writer 的 BOUND 未提交改动保留。无其他构造点需适配。

- `TerminalPtySession::baseline_snapshot` 调用私有 `PendingTerminalBaseline::queue(...).finish()`。queue 在原 `output_commit` 临界区内读取 raw tail (data/offset/retained length/lifetime watermark)，并在 screen mutex 下排队同一 baseline worker 命令；返回值只持有采样值与该 request，不持有锁。finish 在锁外等待唯一的 `snapshot_with_integrity()` 回复，移动其 screen 与 export 数据，不再二次取屏或复用前一基线的状态。
- `TerminalBaselineSnapshot.integrity` 为 crate 内部非序列化 metadata：`primary_origin_complete` 原样携带 core 保守、单调的 primary/hidden-primary 起点状态，false 表示无证明（包括实际淘汰、保守失效及 worker 回复失败），并非一定发生丢失；`compact_export: Option<CompactExportTruncation>` 的 Some 独立保留 line/char budget 截断，None 代表本次无 compact 导出（alt/raw 或失败），不能解读为未截断。
- geometry 就是同次回复的 `screen.cols/rows/margin_rows/margin_rows_below`，无需再次查询或重复存储。普通 keyframe 的 rows 为实际屏行；remote viewport 可含 overscan，20×4 物理 grid 样例的 legacy viewport 是 20×8（margin_rows=4），不能当作 PTY 尺寸。失败回复按 core default 保留空 screen/零 geometry，无 proof。
- normal compact 仍按 export 文本字符数计算 `buffer_length`、offset=0；raw fallback 原 data/offset/length 不变；`buffer_end` 始终是同一次 raw lifetime 字符水位。alt 时即使 hidden-primary 标志 true，raw 起点和 raw replay 完整性仍未知。该采样不是 session/布局代次的公开证明，不是绝对行身份/reflow 映射，也不是整体可恢复证明。没有将任何 metadata 接入恢复消费、wire 或 capability。

### 15.2 实际 RED → GREEN 与定向回归

Windows 现有 Rust 工具链，所有 cargo 操作 `--locked --offline`。只运行以下纯内存定向测试与 feature-off 检查，复用 §14 同状态 core 全库 152 项通过记录，不重复宽泛矩阵。

| 实际命令 | 退出码 | 证据与结果 |
|---|---:|---|
| `cargo test --locked --offline -p codux-runtime-live --lib baseline_integrity_tests`（先写反例） | 101 | [RED](../../../../target/t36-runtime-integrity-red.log)：原 API 缺 PendingTerminalBaseline/integrity（E0425/E0433/E0609），未执行测试。 |
| 同命令（内部接线后首轮） | 101 | [首轮](../../../../target/t36-runtime-integrity-green.log)：5 passed / 1 failed；测试误将 stacked viewport rows 8 当物理 rows 4。核对 core remote_viewport_snapshot 的 stack 行为，修正 oracle 并断言 margin_rows 与独立 unstacked 同次几何，不改变旧投影。 |
| 同命令（最终） | 0 | [GREEN](../../../../target/t36-runtime-integrity-final.log)：7 passed / 0 failed / 0 ignored，331 filtered。 |
| `cargo test --locked --offline -p codux-terminal-core --lib history_integrity` | 0 | [core](../../../../target/t36-runtime-integrity-core.log)：7 passed / 0 failed / 0 ignored，145 filtered。 |
| `cargo test --locked --offline -p codux-runtime-live --lib terminal_pty::tests::capture::` | 0 | [capture](../../../../target/t36-runtime-integrity-capture.log)：24 passed / 0 failed / 0 ignored，314 filtered。 |
| `cargo check --locked --offline -p codux --bin codux` | 0 | [默认 feature-off](../../../../target/t36-runtime-integrity-check.log)，既有 warnings，不是产品启动或 Ghostty native 验收。 |

新增 7 项 runtime 测试覆盖生产 queue/finish 和 from_sample 路径：同形 24 行 compact/keyframe 区分 true/false；固定 2000 导出行预算（仅内存夹具 capacity=3000）与字符预算四组合独立；600 行→1000（无淘汰）→alt 缩500（真实淘汰）→2000/normal 仍 false 且历史仍500，独立 clear/reflow 失效及后续不复真；queued baseline 后写入 alt、resize 仍返回旧 watermark/geometry/metadata/完整旧五字段，验证 host display offset 恢复；alt raw fallback 与隐藏 primary 状态独立，模拟 core default 失败回复仅测试生产投影函数、不制造 worker 真故障；有 live DSR 应答但 baseline/replay 无额外应答；重绘后 compact 历史可恢复、往返 scroll 与 raw overlap/suffix 的现行处理保留。所有 normal/alt 代表样本逐值比较旧 `snapshot()` 投影和 raw 规则。没有新增 ignore/skip 或删除原断言；原需真实 PTY 的 manager fixture 本轮不启动，直接相关行为由上述纯内存回归覆盖。

### 15.3 正式缺口（更新 §14.4 的 runtime 未接入状态）

| 待验收范围 | 当前证据与影响 | 推荐补救、具体待决及释放条件 |
|---|---|---|
| 正式 wire/capability、低于 2k 同形历史 | 内部 runtime 已能区分但 host DTO/wire/consumer 仍不能；现象仍可能静默覆盖旧历史或锚点。 | 推荐 additive proof/capability、同 session identity/布局代次/geometry/request/watermark 绑定，保留原有校验；需要确认公开合同和已有历史遇到 false/unknown/mismatch 时是否保留旧画面并可见拒绝、新 pane 如何标识；验证模型 RED→GREEN、host/controller/consumer 全链与真实隔离恢复。禁止借义 hasPrevious/truncated。 |
| 旧 peer 策略 | §14.3 四组合当前均未变化；旧 host 不提供 proof，旧 client 忽略新字段，仅透传不能保护旧 client。 | 与正式合同联合确认旧 host+新 client 未知时的安全/可用性行为，以及新 host+旧 client 是否兼容保留残留风险、拒绝不可信 baseline 或要求升级；推荐保留旧画面而非静默覆盖，逐组合互操作/重试/状态不变验收，非当前授权。 |
| Idle 内存/恢复可用性 | 实测 shrink 至500 真淘汰，扩2000不能恢复；严格 proof 可能拒绝目前普通长会话，保守 reflow 亦可失效。 | 推荐对比提高 idle 下限（内存换可用性）和保持 shrink + raw-origin 重建（成本/数据边界更大），或显式限定恢复范围。用户仅需就改变资源政策/恢复可用性作联合选择；建立内存/恢复正例指标并验证，当前 500/2000/200k 不变。 |
| 真超留存、绝对行身份/reflow、alt raw | 内部 origin/截断不是绝对身份、没有缺失数据来源，raw 完整性未证明。 | 推荐窗口外安全拒绝、不覆盖旧状态；若产品要求窗口外成功恢复，须明确获权数据来源、可校验行身份和 reflow 映射/alt raw 边界的独立合同及验证。确认成功恢复 vs 限定安全拒绝的产品范围；不新增生产输出/输入历史持久化，不重开已确认重启合同。 |
| 完整产品与跨平台、跨引擎 | 本轮没有运行真实产品/PTY/网络/原生矩阵。 | r45 显示/布局独立工作及既有适用设备/平台环境、G3–G6/T0.6、T2.1/T3.5、Phase 2/4/5、用户发布确认均依原门槛；不把本轮内部通过当作正式验收。 |

**本轮内部方法无需新增用户签署或环境；T3.6/G9/Phase 3 仍开放。** 未改协议/正式 DTO/消费者政策/identity/留存/系统 PTY/依赖与 lock/默认 Alacritty/Ghostty FFI/native，未提交、推送、发布。


## 16. 2026-12-06 正式历史证明与安全拒绝增量

用户已明确批准 `bounded-safe-history-recovery` 的安全优先有限恢复：缺失/false/不匹配及旧端拒绝，已有画面不覆盖，新 pane 不安装未知历史；容许部分长会话/混用不能恢复。保持 500/2000/200k，不新增输出或输入落盘。§15.3 的合同取舍不再待决；保留其历史记录、旧同形窗口和 marker 0 vs 1 RED。本轮接入 V1 proof/capability、两类正式 host 和 desktop/mobile 消费，见 [历史证明专项报告](phase3-history-proof.md)。离线 Rust 验证不等同真实恢复；移动 Dart SDK 权限缺口、重启显示/几何及其他平台/跨引擎/T0.6/T3.5/发布门槛均开放。T3.6/G9/Phase3 不关闭。
