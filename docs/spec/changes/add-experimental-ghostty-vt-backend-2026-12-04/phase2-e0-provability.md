# E0 可证性：固定 1.0.2 的页预算、行身份与状态重建

日期：2026-12-07。环境：Windows x64。阶段：方案 B 的 E0（仅论证）。

## 1. 裁定

**E0 前提不成立，停止 B 的通用精确留存承诺。** 固定源码允许对单个物理页跨度给出保守上界。只受行数限制的整页驱逐，其最终一页的损失也可证明有界。但这不等同于可观察的内容身份、裁剪水位和跨 resize 的合法段映射。

| 检查项 | 裁定 | 依据 |
|---|---|---|
| 单页 `Pmax` | 有保守上界，不是 573 | `u16` 行容量；实测 1 列 23,218 行、8 列 5,160 行、65,535 列 215 行 |
| `N=L+Pmax-1` | 仅对行上限驱逐的行数下限成立 | 80×4 的 1072、2572 档分别实留最少 500、2000；有限 byte cap 可独立丢多页 |
| 行身份 | 通用证明失败 | 跟踪引用保持有效，覆盖/删行后却指向不同内容；失效引用不可当作会话原点 |
| partial write | 不具备通用无损交接证明 | 42,000 B 一次写可驱逐 5,730 行；单个 CSI 最终字节可触发 800 次滚动 |
| resize 和重建 | 仅部分状态可表达 | formatter 能复现简单 pending-wrap、滚动区及当前 SGR；保存状态碰撞、隐藏屏及锚点仍不能靠投影证明 |

建议 joi 停止通用 E1 实现门槛。若另行决定做受限 E1 原型，可在隔离的简单硬换行子集验证预算、尾部索引和开销，不能把它作为产品 A1 修复或通用实现提交。E2（V2）及 A3.3 不在本轮处置范围。T2.6、G8、Phase 2 不关闭。

本轮遵循 [D8 设计评估](phase2-d8-retention-design-evaluation.md) §1.2、§2、§5.1、§10 E0 行。用户 v18 已批准分阶段论证；本轮未修改 D8/Spec、现有产品代码、测试、配置、native 或发布产物。

## 2. 复现环境与证据索引

固定 vt-1.0.2，commit `573c4a21e02311ae87844af26b6a7a179f82858e`。复用 [Windows 受控复现](phase0-windows-reproduction.md) 的 `poc-windows/reproduction-20261206/install/`。源文引用的相对位置均以同一目录的 `source/libghostty-vt-1.0.2/src/terminal/` 为根；头文件以 `install/include/ghostty/vt/` 为根。未引入上游 main。

| 文件 | SHA-256 |
|---|---|
| `install/bin/ghostty-vt.dll` | `ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6` |
| `install/lib/ghostty-vt.lib` | `718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227` |
| `terminal.h` | `13dbd0b137a5503d9c842a67b4850e4a1d64d88ba28d77e1f31dc1e62679eae7` |
| `grid_ref.h` | `3618e00e9d1637481b0662f327b5363783d6fcc0f1fbd16fc6e0a32247198d31` |
| `grid_ref_tracked.h` | `57cdc4f349de150a944d4dd7b6f17bf604b15d8368563102f577253098482e5a` |

Windows 11 build 26200，AMD64，Python 3.13.7。探针用 `ctypes.CDLL` 从绝对路径加载固定 DLL，启动时断言 DLL hash、指针宽度和 ABI struct 大小（Point 24 B、GridRef 16 B、ModeConfig 4 B、WriteStop 40 B）。导入库仅核验 hash；探针动态加载，不重新链接或构建 native。每个 terminal 都显式设置 `RESIZE_PULL_SCROLLBACK=false`，不接 PTY、不安装 effects callback。输入均为探针程序内生成的合成 fixture。

| 探针 | 日志、退出码 | 覆盖 |
|---|---|---|
| [probe.py](poc-e0/probe.py) | [probe.log](poc-e0/probe.log)、[stderr](poc-e0/probe.stderr.log)、[exit](poc-e0/probe.exit) = 0 | 7 种几何、附加数据、resize、cap、行身份、批量 write、模式 |
| [transition_probe.py](poc-e0/transition_probe.py) | [transition.log](poc-e0/transition.log)、[stderr](poc-e0/transition.stderr.log)、[exit](poc-e0/transition.exit) = 0 | 不同几何预算、宽度过渡、CSI 原子滚动、formatter 与保存状态 |

从仓库根目录运行以下命令即可复现（为避免覆盖已归档证据，复跑时给日志另取名）。两次运行的 stderr 均为空。没有执行 Cargo 或 native 构建，因此无需依赖下载；后续 Rust 构建/测试仍须 `--locked --offline`。

```powershell
$p = 'docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-e0'
python -u "$p/probe.py" > "$p/probe.log" 2> "$p/probe.stderr.log"
Set-Content -Encoding ascii "$p/probe.exit" $LASTEXITCODE
python -B -u "$p/transition_probe.py" > "$p/transition.log" 2> "$p/transition.stderr.log"
Set-Content -Encoding ascii "$p/transition.exit" $LASTEXITCODE
```

探针以可证伪假设开展。`HYPOTHESIS ... COUNTEREXAMPLE` 表示假设不成立；程序 exit 0 表示采集完成，不是合同测试通过。`HOLDS_SAMPLE` 仅指该样本符合假设。读取 grid 前后均检查返回码和行数，写入后检查 key 33（VT processing error）。key 33 为 false 不代表 malformed/unsupported 输入都已处理，也不是完整性证明。

## 3. Pmax：静态上界与不同几何实测

### 3.1 源码约束

- `size.zig:8,22`：`max_page_size = maxInt(u32)`，`CellCountInt = u16`（以实际定义为准，不采用旧注释的 65 KB 说法）。
- `page.zig:2094–2123`：`std_capacity` 为 215×215、128 styles、非 test 构建 grapheme 字节 8192；`Size.rows` 和 `Capacity.rows` 均为 `CellCountInt`。因此任何合法页的实际行数都不超过 65,535。`PageList.zig:790,4222` 初始化/扩张均按容量确定 `size.rows`。
- `page.zig:1963–2011,2224–2253`：布局有 `rows×sizeof(Row)`、`rows×cols×sizeof(Cell)`、对齐及附加数据。`Row` 和 `Cell` 均为 packed u64（:2271、:2475）。`fitRows` 计算可容行数，夹紧到 `u16` 上限，再检查对齐后的实际大小。`PageList.zig:543–579` 的 `initialCapacity(cols)` 优先使用标准分配，不能容纳一行时保留标准行数并用较大分配。
- `PageList.zig:4479–4545,4653+`：普通增长继承并调整 styles、graphemes、strings、hyperlink map/set 的需求；`fitRows` 可改变行容量。`:5030–5109` 的容量调整、克隆及 `fillPooled` 进一步说明不能仅按 `std_capacity.adjust(cols)` 的初始结果定上界。`:1416+` reflow 和 `:3154+` 无 reflow 的扩列会重新分配多页。无 reflow 缩列还可能保留较宽的底层 capacity。
- `PageList.zig:5336–5352` 分配要求 layout 不超过 `max_page_size`。该约束和 `u16` 容量共同约束每个合法页，不保证所有尺寸/附加数据组合都能成功分配。

对成功、有效的 grid，设 `c_min` 为整个拟执行 mutation 中各页的最小有效列宽下界（不得低于 1）。单页上界可取：

```text
P_global = 65535
P_bound(c_min) = min(65535, floor((2^32-1) / (8*(c_min+1))))
N_bound(L,c_min) = L + P_bound(c_min) - 1  (L > 0)
```

后一个式子由行头和 cell 的最低字节量推出，省略非负的附加数据与对齐，因而只会高估行容量。要求页的分配列容量至少为 `c_min`。对已知固定几何可取该列宽；对 resize 必须覆盖旧页、中间页和新页，不能仅取目标列宽。若无法证明过渡的列下界，直接用 `c_min=1`。例如 65,535 列固定几何时 `P_bound=8191`；从任意宽度变化至 65,535 列时不能直接用 8191。通用维度上界仍为 65,535。所有预算与乘法应以已检查的 `usize` 运算。

换算：常见列宽 1、8、80、215、1024 的 `P_bound` 均为 65,535，对 500/2000 档分别给出 `N=66034/67534`。65,535 列固定时为 `N=8690/10190`。这些是行数的保守预算候选，不是可上线的资源预算。尤其极宽 grid 或大量复杂附加数据，理论空间开销很高，尚未通过 T4.3。0 档不加余量。

### 3.2 Windows 几何实测

`probe.log` 的 `GEOMETRY` 段。输入 `X CR LF`，不限字节、行数（key 34/35 均返回 `-4`，输出缓冲初始化为 0，不代表 cap=0）。静态扫描同一 grid 每行首 cell 的 `node`，连续相同 token 为一组。`page/Hist` 中每对数字分别是使用行数和其中的历史行数。不是分配容量，也不是页身份。

| cols×rows | 输入行数 | H | 实测最大页使用行数 | 页组（使用行数；括号为历史行数） |
|---|---:|---:|---:|---|
| 1×4 | 50,000 | 49,997 | 23,218 | 23218、23218、3565（3561） |
| 8×4 | 12,000 | 11,997 | 5160 | 5160、5160、1681（1677） |
| 80×4 | 1800 | 1797 | 573 | 573×3、82（78） |
| 215×24 | 700 | 677 | 215 | 215×3、56（32） |
| 1024×80 | 250 | 171 | 45 | 45×3、45（36）、45（0）、26（0） |
| 65535×2 | 220 | 219 | 215 | 215、6（4） |
| 80×800 | 1800 | 1001 | 573 | 573、573（428）、573（0）、82（0） |

极宽时标准缓冲容不下一行，源码回退到非标准分配。故 65,535 列的跨度大于 1024 列样本，并不单调下降。活动区可跨多个页，保留 `(573,428)` 这样的交叠页，不能按历史行数整除页跨度判断可驱逐页数。

`STYLED` 采用 1800 个不同 RGB 样式、OSC 8 URI 和组合字符 `X + U+0301`。同段连续 resize，并保持 no-pull。

| 尺寸 | H | 页组摘要 |
|---|---:|---|
| 80×4 | 1797 | 573×3、82 |
| 8×40 | 1797 | 1663、174 |
| 1024×80 | 1797 | 45 行多页，尾部 32 行，总计 1877 行 |
| 16×4 | 1797 | 1663、138 |
| 80×4 | 1797 | 571×3、88 |

与纯文本 80 列的 573 不同，最后三页为 571 行。8 列的 1663 也不是纯文本 5160。它们是附加数据和 resize 改变页布局的实测证据，并非样式/链接完整性验收。测量不能代替 §3.1 的保守上界，也不能排除其他未采样的布局。

## 4. 驱逐与预算公式裁定

### 4.1 行数下限的充分条件

`PageList.zig:7780–7908` 的 `Limits` 分别维护 explicit 与 min。`max(.lines) = max(explicit, initialCapacity(cols).rows)`（:7964）。key 35 返回 explicit，不是 effective。`enforce(.lines)` 只在 `H > effective` 时删除完整历史页。若最早页包含活动区顶部，则停止，即使仍超过 heuristic。

设配置物理行 cap 为 `N`，有效值 `M≥N`。在没有其他删除机制的前提下，若最后一次行限制驱逐之前 `H_before>M`，删除的历史页跨度 `p≤Pmax`，则：

```text
H_after = H_before - p >= M+1-Pmax >= N+1-Pmax
N = L+Pmax-1  =>  H_after >= L
```

多页循环不会改变这个结论：每轮删除仍需 `H>M`，取最后一次的前态即可，而不是把所有轮次的损失当成一个页跨度。如果没有合法历史达到 L，不能补造历史；若活动区交叠阻止删除，可能超过 M，此时仍需逻辑视图上限。上述仅证明**行限制驱逐**不会将已有足量物理历史降至 L 以下。不证明 reflow 前后合法 cell 段一致，不证明整组 mutation 没有其他丢失，也不保证每行是用户期望的最新合法行。

条件：byte cap 不限（key 34=`NO_VALUE/-4`）；`Pmax` 覆盖所有被删页；cap 预先设置且读回；调用成功、grid 有效；排除独立擦除、内容编辑及 reflow 本身造成的行数变化。对于 resize，若需保存逻辑行而非物理行，必须另证映射，不得把自然重排行数变化计作整页驱逐。

### 4.2 行限制实测

`RETENTION` 为 80×4 逐行 feed 五位编号 + CR LF。`BUDGET` 为逐行 `X CR LF`。每次读 H；达到 L 后记录最小 H，并记录每次下降。80 列预算样本额外逐行检查最终最近 L 条编号的顺序与文本。除有限 byte cap 专项外，key 34 恒为 `-4`，key 35 返回配置 N（成功）。

| 几何 | L | N | 输入行数 | 最小 H（达到 L 后） | 最终 H |
|---|---:|---:|---:|---:|---:|
| 80×4 | 500 | 500 | 600 | 1 | 24 |
| 80×4 | 500 | 1072 | 3600 | 500 | 732 |
| 80×4 | 2000 | 2572 | 4600 | 2000 | 2305 |
| 1×4 | 500 | 23717 | 49,000 | 500 | 2561 |
| 8×4 | 2000 | 7159 | 15,000 | 2000 | 4677 |
| 215×24 | 500 | 714 | 1200 | 500 | 532 |
| 1024×80 | 500 | 544 | 1200 | 500 | 536 |
| 1×4 | 500 | 66034（全局界） | 90,000 | 500 | 43,561 |

最后一项两次驱逐均从 H=66,034 降至 42,817；最小 H=500 来自填充过程。全局界通过这一有限样本，不代表可接受内存或吞吐。80 列 `N=500` 时，573→1 是第 577 条行的瞬时最低，600 条结束时 H=24，原第一条 RED 的根因复现。

`TRANSITION` 反例：80×4、N=1072，1800 条行后 H=651；resize 8×4 后 H=651、页组 `(655,651)`。继续 12,000 条行，key 35 仍返回 1072，但分别在第 4510、9670 条新增行从 H=5160 降至 1。说明 80 列的 N 不能直接带到窄列，读回 1072 不是有效预算证明。事后增加 cap 不能找回已丢行。

`MULTIPAGE`：80×4、N=2572、4600 条行后 2305 行历史。运行时将 opt 29 降为 500，删除 4 个完整 573 行页，剩 13 行。再升 2572 仍为 13，8×4→16×800→80×4 仍为 13。这是多页驱逐，不由单次 `write` 产生。没有违反 §4.1 的数学式（此时 N 已变为 500），但表明 cap 变更必须在逻辑裁剪前验证。

### 4.3 独立 byte 限制

`terminal.h` opt 28/29 与 data 34/35 明确两种限制并存。`PageList.zig:4263–4409` 的 `grow` 可为分配而先移除页，还会执行 `enforce(.bytes)`，例如更大的新页替代较小的旧页后，继续删除多个历史页直到满足容量限制。最终按行限制再裁剪。byte 限制不是按行跨阈值驱逐，因此 §4.1 的不等式不能覆盖。`minMaxSize`（:7915+）为活动几何保留空间，仍是 heuristic，不以 L 为最低保留行数。

`BYTE_CAP` 实测：80×4，N=2572，4600 条编号行一次写。opt 28/29 均成功且 data 34/35 原值读回。结果如下（单位 B）：

| opt 28 / data 34 | data 35 | H | 是否达到 L=2000 |
|---:|---:|---:|---|
| SIZE_MAX / -4 | 2572 | 2305 | 是（不限 byte 样本） |
| 0 / 0 | 2572 | 0 | 否 |
| 1 / 1 | 2572 | 586 | 否 |
| 400000 / 400000 | 2572 | 586 | 否 |
| 1000000 / 1000000 | 2572 | 586 | 否 |

`Terminal.zig:527–553`：opt 28=0 切换主屏 no-scrollback 路径并清除历史；opt 29=0 仍受最小行限制约束，并非 no-scrollback。备用屏没有 scrollback，两个 opt 均作用于主屏。零逻辑留存不能等同于单设行数 0。有限 byte cap 若要加入方案，必须先证明覆盖几何与附加数据所需内存；本轮没有这种实用上界。200k 只约束导出字符数，不是内存 byte cap。不得靠限制 byte cap 静默少留历史。

## 5. 行身份与 partial write

### 5.1 跨 mutation 的身份

`grid_ref.h` 与 `terminal.h:3600+` 规定 untracked ref 只在下一次 mutation 前有效。`PageList.zig:4320–4368` 可循环使用节点并赋予内部新 serial，公开 `GhosttyGridRef` 只有 node/x/y，不含 serial。`grid_ref_tracked.h` 的 point/snapshot 能跨页变更追随位置，并可在位置丢弃后报 `NO_VALUE`。它没有内容版本或 grapheme ID。

`PIN` 样本（80×4，N=500）：初始四行 AAA/BBB/CCC/DDD，跟踪第二行首 cell。将该行 CUP 覆盖为 ZZZ，再在第一行执行 DL，最后滚动 600 行。记录顺序为 `(has_value,point_rc,(x,y),snapshot_rc,首字符)`。

| 变更 | 观测 |
|---|---|
| 初始 | `(true,0,(0,1),0,B)` |
| CUP 后覆写 | `(true,0,(0,1),0,Z)` |
| DL 删除第一行 | `(true,0,(0,1),0,C)`，实际四行 ZZZ/CCC/DDD/空 |
| 历史驱逐后 | `(false,-4,None,-4,None)`，H=27 |

跟踪引用非恒定内容身份。它可以辅助定位已知且无编辑的行，但不能单独证明某段合法内容还在。重复文字或相同 grapheme hash 不能修复这个信息缺口。`CoreTerminal::history_origin()`（`crates/codux-terminal-core/src/ghostty_ffi/core.rs:319–330`）在无引用或 -4 时返回 0。0 同时代表真实坐标 0 和无法证明，不能推定完整。主屏 pin 在进入备用屏后仍可返回主屏坐标，不能误当当前 active screen。

若实施行 ledger，需要对全量 mutation 建立明确的内容级映射：滚出、覆盖、删除、插入、局部滚动、reflow 分/合段、清除和屏切换均需有可验证的转移规则。当前 API 的 tracked ref 有用但不足。只对比变更前后行数和 pin，不构成该证明。此处未证明任何可能的独立完整 VT 语义实现都不可能；它说明现有预算 + 观察接口不足以建立方案 B 的所需不变量。

### 5.2 partial write 并非 mutation 边界

`headless_screen.rs:45` 的 `PROCESS_CHUNK_BYTES=64*1024` 只控制输入字节。`ghostty_engine.rs:67+` 的分块、部分 OSC/CSI 拦截并不保证每块滚出一行。固定 `terminal.h:3267–3312` 的 `ghostty_terminal_vt_write_until` 支持 GROUND 与 APC/DCS/OSC START/END。不提供滚动前回调或行编辑事件。GROUND 是状态，已在 GROUND 时可消费 0 字节。

`UNTIL` 样本：80×4，N=500，一次传入 6000 条五位编号 + CR LF，共 42,000 B，小于 PROCESS_CHUNK_BYTES。

- 请求 GROUND（1）：返回 0，`consumed=0,reached=1`。
- 请求全部字符串边界（126）：返回 -4，`consumed=42000,reached=0`。H=267，第一历史行 05730，原点 pin 失效。未裁剪历史应有 5997 行，已丢 5730 行。

不能以 -4 当作未写入，不能以一次 chunk 处理完成当作滚动边界，也不能从结束 H 推算所有滚出量。即使逐字节写入，原子操作仍可能多次滚动。`Terminal.zig:3400–3469` 的 `scrollUp` 将数量夹紧到滚动区高度，再循环 `cursorScrollAbove`。`stream_terminal.zig:695` 在一个 action 内调用它。`ATOMIC_SU` Windows 样本（80×800、N=1072）：1800 条行后 H=1001，先写 `ESC[800`，H 不变且 GROUND=false。最后单写 `S` 后 H=655 且 GROUND=true。源码的 800 次增长、实测差值 346，对应 2 个 573 行页被移除（1001+800-1146=655）。逐字节仍无法在两次驱逐之间插入观测。

在仅普通硬换行、无编辑/切屏/特殊序列、已知编号输入的封闭 fixture，可以在每次行操作前采集并按单步滚动量确认映射。通用情况必须在一次原子操作前证明其最大新增行数、可编辑范围和 page/逻辑段映射；按预算预留整个原子操作的中间余量，或在完全隔离且可证明等价的候选执行中验证并提交。如果无法证明这三项，不可发布合法历史或将未知状态标为完整。当前 ABI 无相应观察事件，现有投影也非完整重建；本轮无法建立通用证明。仅检查最后一行、通过 GROUND 恢复或扫描已驱逐后的网格不能找回不可读内容。

## 6. 模式与 resize 可表示矩阵

### 6.1 读取、写入与回放

以下区分直接 typed API、VT formatter/控制序列及整份 snapshot。不能把单项 API 存在视为组合状态可重建。`terminal.h` 的 data/opt 枚举、`formatter.h` 的 extras、`snapshot.h` 均来自固定归档头文件。探针没有使用 native snapshot 编解码，也未把任何 snapshot 保存或上 wire。

| 状态 | 读取 | 写入/表达 | 实测、限制 |
|---|---|---|---|
| 当前光标 x/y、pending-wrap | data 3/4/5 | CUP/HVP 可定位；无直接 pending-wrap setter；formatter CURSOR 会在可行时重写边缘 cell 产生 wrap | `12345678` 在 8 列为 `(7,0,true)`；CUP 同坐标为 `(7,0,false)`；formatter 全 extras 样本成功返回 true 且画面相同。不保证宽字、样式、margin 或截断边缘 |
| 当前布尔模式 | data 37 `ModeConfig`（读需预填 mode） | opt 35 直接设当前 mode；opt 34 设置允许修改的默认值；CSI h/l 执行 VT 动作 | 1、6、7、25、1000、1006、2004、ANSI 4 切换及读回均符合。源码 `c/terminal.zig:1797–1807` 直接修改 bit，不执行屏切换等动作。1049 raw=true 时 screen=0；CSI ?1049h 后 screen=1 |
| 当前 SGR 和当前输出链接 | SGR data 10；cell 的 style、URI 通过 grid_ref；formatter STYLE/HYPERLINK | SGR、OSC 8；formatter extras | 红色 SGR fixture 回放后的 16 B style 与源一致（`01010000000000000000000000000000`）。当前链接的完整组合未验 |
| 保存的光标/属性 | 无对应独立 get；整份 snapshot 的 SCREEN 内有 saved_cursor | DECSC/DECRC 设置/恢复；无独立 setter；formatter extras 不含保存态 | `SAVED_COLLISION`：两个实例当前 cursor=(4,3,false)、画面及 formatter ALL 输出完全相同（各 5545 B），但 ESC 8 后分别为 `(1,0,false)`、`(3,2,false)`。无法从该 VT 投影恢复未知保存态 |
| 滚动区、tab stops、字符集、保护状态 | 无逐字段 typed get；formatter extras 可表达其中当前状态 | DECSTBM、DECSLRM、HTS/TBC、charset 序列、DECSCA | `FORMAT margins/style`：源设置 2–3 行滚动区、origin=true 后，formatter 含 DECSTBM，回放源/目标 cursor=(1,1,false)、origin 相同。未验证全部复合状态及后续编辑 |
| 主/备用屏、隐藏主屏 | data 6 当前 screen；grid/formatter 基于 active；已存在的 tracked ref 可指向原 screen | VT 47/1047/1049 带清屏及保存/恢复语义；整份 snapshot 可包含两屏 | `ALT` screen=1、primary pin 仍可读；`PRIMARY` screen=0。raw 模式 bit 非切屏动作。没有无副作用的完整隐藏屏独立投影 setter |
| 物理行、cell、wrap、grapheme | grid_ref 的 row/cell/grapheme/style/URI；`screen.h` row wrap 及 continuation | VT 打印及编辑；formatter 可发 VT 或文本；无任意 cell/row 原地赋值或页内裁剪接口 | 读得到 wrap 不代表可重建全部 geometry；A3.3 固定 ABI 码点缺失及 A3.10 碰撞证据仍在 |
| 选择、prompt/image 等锚点 | data 31 selection、32 viewport-active、39 cursor-at-prompt；grid row prompt tag、图像接口和 tracked ref | opt 22 selection、scroll_viewport、受限 VT 操作 | 选择坐标和位置 pin 不是稳定内容身份；Codux 锚点属于外层逻辑坐标，必须在可信映射下迁移；未验证全部 image/prompt |
| 输入坐标及鼠标/键盘 | data 1/2/16/17、8 kitty flags、11 mouse tracking、37 modes；scrollbar/point 坐标转换 | resize 像素参数、key/mouse encoder 的 state/size 参数 | 16×5、8×16 cell 读回 128×80 px。输入可由正确模式及几何编码，但屏幕映射、选择锚点及鼠标跨 resize 后续行为未证 |
| 不完整解析状态 | data 38 GROUND；continuation API（需提前设置 opt 32 的 continuation max） | 原始续字节或 replay-safe continuation；不是普通 keyframe | `ESC [` 后 false，`0m` 后 true。不能在非 ground 随意插序列，也不能由 ground 推断保存态/滚动区完整 |

注：continuation 的配置以 `terminal.h` 中 `GHOSTTY_TERMINAL_OPT_CONTINUATION_MAX_BYTES` 实际枚举为准，读回 key 36。不是 Codux 输出或输入历史的新落盘格式。

`snapshot.h` 提供原生完整状态编解码（READY/HISTORY/FINISH），格式版本独立于 ABI，不是稳定的 Codux 数据格式。固定源码 `snapshot/terminal.zig:1–33`、`snapshot/screen.zig:1–20,358–475,1135+` 表明它包含两屏、保存光标、pending-wrap、滚动区等普通投影缺失状态。但 SCREEN 使用覆盖 active 区的完整 PAGE 后缀，第一页可有历史交叠；源注释明确省略页 capacity/ID/pointer、history availability、selection、viewport、dirty 与派生 prompt。decoder 的 history extent 是 advisory，图像存储限制造成逐出（`snapshot.h:124–148,206–227,628–715`）。整份克隆不提供“仅删除逻辑非法前缀，同时保留全部合法状态和外部锚点”的公开编辑事务；不应修改私有格式、跳过 FINISH 或把 READY 后仍有 overlap 当作合法裁剪。若将来研究内存临时 clone，需要独立等价性证明。本轮不使用它绕过 D8/U12。

### 6.2 resize 的额外限制

`Terminal.zig:4972–5065`：合法尺寸变化更新像素、清除 synchronized output，列变化重建 tabstop；主屏按 wraparound mode 决定 reflow，备用屏不 reflow；主屏 resize 成功后，备用屏失败无法无损回滚，可能替换为空屏或回主屏。`PageList.zig:1320–1412` 的主流程在 reflow 前变更 limits，再执行多步 resize，最后 enforce 行限制。resize 并非只更新一个 viewport 行数。no-pull 选项不会禁用 reflow，也不保证隐藏逻辑前缀不会参与排版。

既有 V2 反例（[留存修复报告](phase2-retention-fix.md)、[D8 评估](phase2-d8-retention-design-evaluation.md) §1.2）：8→16 会在历史重现 OLD，8→80 会在活动区重现 OLD；cap 500→200→500 再 8→16，Ghostty OLD/KEEP 为 1/204，Alacritty 为 0/204。逻辑边界必须切断 native 仍可用于 reflow 的旧段。扩大 N、仅过滤可见行、拒绝 resize 或清空所有历史均不能证明合法 KEEP、光标、输入坐标和 saved state 同时保留。V2 通用安全解不在本轮授权，继续开放。

## 7. 原五条严格 RED 与阶段边界

不重跑既有 Cargo 套件，不修改、不跳过、不重命名、不弱化测试。核读仓内 [A3 修复报告](phase2-emoji-a3-fix.md)、`target/t26-a3-fix/core-on-final.log:707–721` 与 `core-on-final.exit`：234 passed、13 failed、0 ignored、exit 101。原五条均在失败清单。本轮探针 exit 0 不影响这些 RED。

| 严格 RED | 当前代码位置（`crates/codux-terminal-core/src/`） | 归档状态 |
|---|---|---|
| `ghostty_core_native_retention_limits` | `ghostty_ffi/core.rs:531` | RED（直接构造 `CoreTerminal::new(80,4,500)`，key 35=500 并要求 ≥500 行；本轮独立复现 24 行） |
| `ghostty_core_capped_history_and_zero_limit` | `headless_screen.rs:4665` | RED |
| `ghostty_corpus_page_retention` | `headless_screen/corpus_tests.rs:152` | RED |
| `ghostty_corpus_clipped_wrap_reflow` | `headless_screen/corpus_tests.rs:268` | RED |
| `ghostty_corpus_user_cap_wrap_reflow` | `headless_screen/corpus_tests.rs:304` | RED |

第一条只测试原生配置，不经过 GhosttyEngine。任何只改 adapter 的 E1 都不能让其原样通过。本轮没有将 native 断言改成逻辑 cap 断言。A3.3、A3.10、A3.12 等残留沿用原证据，不因本轮公式证明或 formatter 部分成功而转绿。另 8 条 A3 RED 保留。

当前范围：Windows 受控固定 DLL 的合成 fixture 已测试。Linux/Debian 10 基线和完整 agent 链接、macOS 双架构原生与可信 XCFramework、老 Win10、真实设备新新/新旧互操作及适用 WSL、不可用真实 TUI 负载均为**待测试**。未外推通过。T4.3 的 1/10/100 终端 RSS/吞吐/快照/resize 峰值须独立测量，本轮只给出预算约束，不作性能验收。

后续 E1 若要使用已证明的行数下限，至少应满足这三项：

1. 明确限定输入类别与 resize 过渡；计算保守 cap、读回两种限制，并证实物理预算在逻辑裁剪前足够。0 cap、cap 下降、清除操作不得恢复旧内容。
2. 对每类可接受 mutation 先给出滚出量、编辑范围、跨页及跨屏段身份的证明；所有 offset、overscan、history/export、selection/copy、prompt/image 与输入坐标共用同一映射。证明不成立，拒绝宣称精确。
3. 任何重建事务先在隔离候选验证当前与保存态、隐藏屏、锚点、后续编辑及无 effects，未证不提交。保持原五条 RED，不能以少留历史或安全拒绝当作完整恢复通过。

因为第 2 项通用证明不成立，E0 停止条件已触发。保守 `Pmax` 只是局部可用结论，不是 E0 放行依据。后续 E1 是否批准进入受限原型由 joi 决定；不自动执行 E1/E2 或修改 D8。

继续保持 Alacritty 默认、`ghostty-vt` 默认关闭、Windows `RESIZE_PULL_SCROLLBACK=false` 和 OS PTY resize 不变；500/2000/200k 策略、D8/U12 无 native snapshot 持久化、无新增历史落盘、D11 effects 白名单、wire/DTO/设置键均不变。Windows 测试完成后的发布决策仍遵循用户条件性决定及独立发布确认；本 E0 未放行 T2.6/G8/Phase 2，未提交、推送或发布，不代表发布授权或本人签署。
