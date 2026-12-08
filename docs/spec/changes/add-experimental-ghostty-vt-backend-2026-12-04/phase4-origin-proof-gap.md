# T4.1 Ghostty 宿主 origin 证明缺口

日期：2026-12-07。范围：Windows x64，固定 Ghostty vt-1.0.2，离线证据评估。本文是用户决策材料，不修改合同，不实施修复。

## 1. 裁定

- **责任分类：native 可观测性为主要约束，adapter 为直接致因。** 固定 ABI 没有 V1 所需的完整历史起点证明。Rust adapter 明确返回 false；不是 DLL 的同名函数返回 false，也不是序列化丢字段。Core/runtime 忠实传递该值，协议和客户端正确拒绝。已有 tracked ref 可以发现某些位置的丢弃，但不是完整历史的身份或驱逐账本。
- **合同内可证路线：无已证可落地、足以满足 T4.1 全组合恢复的路线。** 固定 ABI、现行 500/2000/200k、原 wire 与任意 TUI 输入的组合下，未找到能可靠产生 true 的通用最小改动。普通硬换行、无 resize 的受限子集可讨论充分条件，见 §4；没有产品正例证据，不能据此解除门槛。这个裁定不是对所有未来独立证明算法的数学不可能性证明。
- **T4.1 仍开放。** 两种 Ghostty 宿主组合恢复及缺失区间重新 baseline 未通过；安全拒绝符合 V1，并非成功恢复。选项 a/b/c 均未执行。T4.2/T4.3 不解锁。

## 2. 证据范围与现象

直接核读 [Windows 矩阵报告](phase4-combination-matrix.md) §1–5、实际夹具和归档日志。上游 Work：`work_result:partner_run:action_408ad9d0-3337-487a-bd59-36783bbba1b1:COMPLETED`。Work 交付完成不等于 T4.1 验收完成。

本轮实际以 AMD64 Windows 核读仓内文件；设置 `CARGO_NET_OFFLINE=true`，未重新运行 cargo、下载或构建 native。固定 DLL 的本轮 SHA-256 读回为 `AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6`，与既有报告一致。路径：`poc-windows/reproduction-20261206/install/bin/ghostty-vt.dll`。以下引用的测试结果均是既有归档，不是本轮新增实测。

同批 ABI 头文件也已重新计算 SHA-256，与 E0 §2 归档一致。

| 头文件 | 本轮 SHA-256 |
|---|---|
| `terminal.h` | `13DBD0B137A5503D9C842A67B4850E4A1D64D88BA28D77E1F31DC1E62679EAE7` |
| `grid_ref.h` | `3618E00E9D1637481B0662F327B5363783D6FCC0F1FBD16FC6E0A32247198D31` |
| `grid_ref_tracked.h` | `57CDC4F349DE150A944D4DD7B6F17BF604B15D8368563102F577253098482E5A` |

| 证据（仓库根 `target/t41-matrix/`） | 已有结果 | 对本缺口的意义 |
|---|---|---|
| `desktop-on-final.log:219–244`、同名 `.exit` | 4/0/0，exit 0；实际引擎与请求一致 | 两组 Alacritty 源 baseline 和 missing interval PASS；两组 Ghostty 源报告 GAP，接收端画面不变 |
| `host-visible-final.log:196–204`、同名 `.exit` | 1/0/0，exit 0；真实 cmd.exe/ConPTY，两个实际宿主 | Alacritty wire origin=true、failed=null；Ghostty wire origin=false、failed=true，历史 data 空、无 screenData |
| 同日志、矩阵 §2 | 两宿主 live outputSeq=1、bufferEnd=660；viewport generation 0→1→2→3 | 独立 live 解析、归属与 resize/repaint 分层通过，但没有证明 Ghostty hosted baseline 成功后的完整会话 |
| `controller-gap-final.log/.exit` | 1/0/0，exit 0 | controller 有界重新请求机制有效，不会补造源端证明 |
| `controller-windows-final.log/.exit`、`controller-literal-serial-final.log/.exit` | Windows 4/0/0、exit 0；原过滤范围 4/1/0、exit 101 | 原命令还选中缺 native Linux agent 的 WSL 黑板测试，仍待测试 |

矩阵使用 `apps/desktop/src/terminal/tests/combination_matrix.rs:76–112,125–145`。80×4、500 行上限，从 40 条短硬换行开始，尚未达到 500 行，baseline 已因 origin=false 拒绝。由此能排除“本次确实丢了一页才返回 false”的解释。Ghostty 分支另从 seed replay 开始验证 live；这不是通过拒绝 gate 后的正式 hosted 恢复。

真实宿主测试 `apps/desktop/runtime/src/remote/host/tests/terminal_viewport.rs:5–65` 断言实际 backend、origin、baselineFailed、data 和 screenData。另有既有 Core 夹具 `crates/codux-terminal-core/src/headless_screen.rs:4226–4246`，明确断言短行 compact 含 one、两项截断均 false，但 origin 仍为 false；缩小导出限制时两项截断为 true，alt 无 compact，resize 后仍为 false。夹具代码与矩阵实测相符，本轮未单独运行该 Core 测试。

真实宿主和两种接收模型同时出现相同源端缺口，可以排除仅某个 renderer 解码出错、DLL 回退、controller 未重请求这三种解释。两次旧 live RED 由 ConPTY 的 OSC 标题与可见行重复 marker 引发，最终以可见 cell 检查通过（矩阵 §2），与起点证明是不同问题。

## 3. 责任链与 ABI 边界

下列 Rust 文件和行号相对仓库根；native 源文相对 `poc-windows/reproduction-20261206/source/libghostty-vt-1.0.2/src/terminal/`，头文件相对 `poc-windows/reproduction-20261206/install/include/ghostty/vt/`。固定版本 commit 为 `573c4a21e02311ae87844af26b6a7a179f82858e`，见 [E0 可证性](phase2-e0-provability.md) §2。

### 3.1 直接致因与数据传递

| 层 | 源码证据 | 判定 |
|---|---|---|
| Ghostty adapter | `crates/codux-terminal-core/src/headless_screen/ghostty_engine.rs:838–841`，`primary_origin_complete()` 注明 native page eviction 不提供 retained-origin proof，函数体恒为 false | 直接致因，所有会话即使很短也拒绝；不是 native 返回的 bool |
| Adapter 保留视图 | 同文件 :39–64、:822–835 | 依据物理历史数、tracked origin 和配置 cap 限定可见尾部。追踪的是最旧可暴露行，不是全生命周期原点证明 |
| FFI | `crates/codux-terminal-core/src/ghostty_ffi/core.rs:315–344` | `scrollback()` 读 data 15；`history_origin()` 在没有引用或 NO_VALUE (-4) 时都返回 0。有效坐标 0 和未知合并为同一个视图值，绝不可据此生成 true |
| Core worker | `crates/codux-terminal-core/src/headless_screen.rs:2042–2064` | 一次 BaselineSnapshot 采集 engine origin、normal compact、screen；alt 无 compact；不另推断 origin |
| Runtime 原子采样 | `crates/codux-runtime-live/src/terminal_pty/session.rs:48–68,73–130` | output_commit 下读取 raw tail、排队 worker 请求，锁外等待；同次 sample 的 origin 和独立截断 flags 投影到 proof，绑定 session、instance、request、baseline、geometry、raw end、length、seq |
| 宿主发送 gate | `apps/desktop/runtime/src/remote/host/terminal_buffer.rs:18–27`；`crates/codux-protocol/src/lib.rs:819–904` | V1 先验证绑定，再要求 origin=true 且两种截断均 Some(false)；不满足则 baselineFailed、清 data/screen/wrap；旧 peer 不下发未经证明历史 |
| 桌面消费 gate | `apps/desktop/src/terminal/model.rs:317–340,343–387,395–415` | 即使绕开宿主 gate，false 也在安装前被拒绝；后续候选还要求同引擎、完整 canonical export（Ghostty receiver）、容量、前缀、实例与水位一致；不能用接收候选通过反证宿主 origin 为 true |

因此，adapter/core/protocol 没有“已知 true 被漏算或丢失传递”的证据。当前 adapter 可以更细地记录不确定状态，但现有投影无法反推出丢失的历史。协议已有承载真值的字段，无需为这一位增加 wire 字段；缺的是可置信的生产来源。

### 3.2 固定 native ABI 能看见什么

| ABI/源码 | 可观察量与限制 |
|---|---|
| `terminal.h:2792,2799` 的 TOTAL_ROWS、SCROLLBACK_ROWS；`c/terminal.zig:2105–2106` | 当前 active grid 总行数和历史行数（total_rows - rows），不是自会话开始的累计行数或未丢失证明 |
| `terminal.h:2346,2373,2998,3009` 的 OPT/DATA_SCROLLBACK_MAX_BYTES 与 MAX_LINES | 配置限制和读回值，不是有效历史保留起点、实际裁剪数量或驱逐事件。产品 `core.rs:220–253` 对正行数关闭独立 byte cap，对零行启用 no-scrollback；不能把 E0 的有限 byte cap 反例误认为当前正常档必然触发 |
| `PageList.zig:7845–7906` 的 Limits.exceeded/enforce | 超限时整页删，活动区重叠页保留；removed 只用于本地行数/viewport 修正，removed pages 的 pin 标记 garbage。无 V1 origin 字段或累计驱逐账本经上述 ABI 返回 |
| `PageList.zig:4320–4368` | 内部节点可复用、赋新 serial；`grid_ref.h:60–75` 公开位置引用不能当跨 mutation 内容身份；读取当前同位置不代表原内容 |
| `grid_ref_tracked.h:67–75,121–127`，`ghostty_tracked_grid_ref_has_value/point/snapshot/set`；`c/grid_ref_tracked.zig:44–98` | garbage、失效 screen 或不可表示返回 false/NO_VALUE；可追踪某个位置、重设引用。有效引用不等于内容未改、没有其他段丢失或仍在同一逻辑起点。不能把 set 到新位置当重新证明旧起点 |
| `terminal.h:3267–3312` 的 `ghostty_terminal_vt_write_until` | GROUND 字符串边界等 parser stop，不提供逐次 scroll/evict 事务回调。一次已消费的 action 可导致多次滚动；metadata parser 不等于 native 行 mutation observer |

此处“驱逐不可见”指缺少**完备的历史完整性观测**，不是所有驱逐都不可检测。已有 pin 失效和 H 下降是负证据，但不能把它们的反面当作通用正证明。

### 3.3 对照 Alacritty

`crates/codux-terminal-core/src/headless_screen.rs:970` 初始化 origin=true。:1009–1021、:1038–1044、:1070–1097 通过 HandlerObserver 在实际 Alacritty handler dispatch 后检查可能滚动的动作（input、tab、LF、newline、scroll up、DL、clear 等），达到 cap 时保守置 false；在 cap 恰好填满时也不猜测。:1048–1067 记录隐藏 primary；reset 与主屏 ED3 置 false；:1265–1285 clear、:1300–1314 改变几何、:1339–1357 缩 cap 超历史或未知隐藏屏、:1379–1390 clear_keep_prompt 都保守失效。扩大 cap 不重置 true。:1433–1434 返回生命周期跟踪值。

同文件 :1442–1486 的 compact 导出另计算 line/char 截断，与 origin 独立。worker 同次读取后交 runtime；原始水位不能代替历史证明。Alacritty 不是全输入无条件 true，而是对已建立起点、未遇失效条件的有限窗口证明。此前 [T3.6 证明](phase3-history-proof.md)、[宿主证明消费](phase3-host-proof-consumption.md) §2–3 和 [对账](phase3-history-proof-reconciliation.md) 记录真实 Windows host 短窗口 origin=true、resize 后 origin=false 安全拒绝，以及消费端对未知与旧 peer 的处理。矩阵短行正例没有越过这些失效边界。把 Alacritty observer 原样移植到 Ghostty 不成立：已有 parser 只筛 metadata/query，native handler 才实际执行几何、滚动和页驱逐。

## 4. 合同内可证路线评估

### 4.1 原判据及反例

[Spec](specs/terminal-vt-backend/spec.md) :297–318 的 V1 要求 primary 起点完整及独立行/字符未截断，再做实例、前缀、容量、geometry、live/代次校验。true 必须代表自实际 PTY 实例起点的可信完整性，不是“当前还可导出若干行”或“接收端看起来相同”。

复用 [E0 报告](phase2-e0-provability.md) §3–6、同目录 `poc-e0/probe.log` 和 `transition.log`（合成数据）。

| 候选证明 | 反例及裁定 |
|---|---|
| 当前 H < cap、导出 first=0 且未截断 | `probe.log:23`，80×4、500 档 577 条时 H 从 573→1，600 条结束 H=24，起点实际为 00573。当前行数低于上限且导出未截断不能排除旧页裁剪。Ghostty `ghostty_engine.rs:845–866` 的 first 只针对现存 native rows 与 cap，不知道已消失行 |
| 以 tracked origin 有效、坐标 0 或 node 为证明 | `probe.log:44–47`，pin 从 B 被覆盖至 Z、DL 后追到 C 仍有效；驱逐后 false/-4，H=27。证明特定位置仍可访问不是证明所有合法历史和起点完整。产品 FFI 还将 -4 折成 0；不能仅改成 Option 后取 Some(0) 当 true |
| 观察每次写入前后 H、缩小读取 chunk、逐字节喂入 | `probe.log:48–49`，42000 B 一次写丢 5730 行；`transition.log:23–25`，80×800 的一个 CSI S 最终字节使 H 从 1001→655，内部多次滚动。见 `Terminal.zig:3400–3469` 与 `stream_terminal.zig:695`。即便单字节仍不是单行 mutation 边界 |
| Pmax 或多留物理页 | E0 §3–4 证明单页跨度上界 65535、行限制的最低余量条件；独立 byte 限制与非固定几何/附加数据破坏简单预算。多留页不证明起点身份，事后扩大也不恢复丢行。通用 B/E1/E2/E5 已 gated off，本 Work 不修改留存 |
| 以 raw 水位、全文 hash、文本前缀或 Alacritty shadow 输出作证 | raw 水位是增量区间位置，compact 是解析后投影；两者不等价。重复行与编辑不允许猜对齐。A3 六项几何反例证明跨引擎不能假设 mutation 等价。既有 E0 §6 还记录 formatter 可观察状态碰撞。即使传输完整，也不能证明源 VT 未淘汰；不能存更多历史以补全 |
| 放宽检查或访问隐藏 native state/snapshot | 不是证明。绕 gate、伪造 true、用 native snapshot 上 wire/落盘、变更 DLL 或 wire 都不在当前授权 |

### 4.2 受限充分条件是开放候选，不是通过

固定 ABI 不排除更保守的证明子集。若未来得到单独实施授权，可以先验证一个只覆盖全新主屏、固定几何、普通硬换行的候选：从真实 PTY 创建时开始维护单调的“可证”状态；只对已证明无自动换行、无复杂控制序列、无编辑/切屏的短 ASCII 行及 CR/LF，按每次合法操作计算最多滚出行数。在固定正 cap、byte 不限、预测历史量严格小于 cap 的前提下，按实际初始空屏、native H/geometry、原点 pin 可表示且未被重新定位、无处理异常的同次观测交叉核对；证明第一次可能丢弃前所有历史仍在。任何未知输入、处理错误、cap 饱和、reset/clear、resize/reflow、切屏、失效或绑定不一致永久标为不可证（直到新的 PTY 实例），不将后续较小 H 重新标为 true。

在该封闭模型成立且全部验证通过的情况下，true 只代表起点到同次 compact 的完整历史，并不代表所有接收端一定容得下。仍必须生成既有 V1 两项截断标记及全部绑定字段，交原 gate 和候选校验；不改变 TUI 字节、系统 PTY 或留存。旧端、超容量、未经证明的 alt/raw、未知 mutation、复杂 TUI、清屏/重排仍拒绝。从构造参数和 ABI 现有观察量综合建立不变量，而不是由某一计数或 pin 推导真值。

这是可供证伪的研究假设，不是本轮确认可接入产品的实现。既有 [受限 E1 原型](phase2-e1-restricted-proto.md) 仅在已知编号、80×4、普通硬换行等受限语料证明尾部留存，且使用另一套物理预算；未验证从会话起点到正式 V1 producer/consumer 的证明。真实 ConPTY 含 OSC/控制序列，普通硬换行夹具不能代表它。实际短会话中 pin 创建时点、所有 mutation 覆盖、分块 parser 边界、native error、空行与导出语义、真实 host 的允许子集比例都需要新增代码/测试才能确立。本 Work 不实施。

验证该候选至少需要：证明初始点和 native 配置；真实宿主短窗口 true 正例；到达 cap 后整页驱逐、单次多滚动、重复文本、清除、resize、切屏、失效 pin、部分写入等负例均拒绝；既有 host 字节零改动、同次绑定、接收端不改变旧画面及有界重试；再重跑两组 Ghostty 宿主 baseline/seq-gap 及 Alacritty 回归。只使合成短夹具返回 true 仍不足以满足现 T4.1。

结论：合同内没有已证的最小修复，当前 gate 应继续保守返回 false。不能排除有界白名单研究，但不能自动启动、视为矩阵通过、恢复通用方案 B 或用它扩大 v19/v20 许可。

## 5. 用户决策材料（未选、未实施）

参照 [A3 责任分类](phase2-emoji-a3-geometry-fix.md) 与 [v20 收口](phase2-v20-settlement.md)。本缺口只涉及 Ghostty **宿主** 的 V1 origin，不是 A3.2/.4/.5/.6/.8/.11 几何 RED，也不在 v19 八项例外中。v20 允许六条几何 RED 开放继续，不是本条授权。

### a. 单独修订 T4.1：实验宿主恢复文档化限制

建议文本仅供决策，未写入规范或验收行。下表任务位置以追加状态批注前的行号为准。

| 原文（当前位置） | 建议修订 |
|---|---|
| `tasks.md:227–228`：“宿主 {Alacritty, Ghostty} × 桌面渲染 {Alacritty, Ghostty} × 移动端 {Alacritty} 全组合：baseline/keyframe 恢复、live 流、viewport handoff、seq gap 重同步。” “验收：`cargo test -p codux-runtime -- --ignored controller`（iroh 往返/重连）+ 手动矩阵记录全通过。” | 保留全部组合和场景记录。Alacritty 宿主的两桌面组合维持原恢复判据；实际固定 Ghostty 1.0.2 宿主的 origin 未证时，初次/重连 baseline 和 gap 后重新 baseline 记录为实验限制（安全拒绝、恢复开放、不计恢复通过）。独立 live/viewport 必须分别验证，不得称正式 hosted 会话恢复成功。仅经本条单独批准及回归复审，可在 Windows 范围按 completed-with-gaps 收口；移动端和其他环境仍待测试，不计通过。 |
| `tasks.md:229`：“回滚：任一组合失败 → 实验后端不发布，定位修复后重跑。” | 仅对已单独批准的 origin 安全拒绝限制，不以该限制单独阻断 Windows 后续测试与发布准备；除此之外失败仍按原回滚。非安全拒绝、错误接纳/画面改变、静默假成功、其他合同违反仍阻断。 |
| Spec :128：“跨引擎的宿主/客户端组合必须通过 Codex 自有 keyframe/baseline 格式互通。” :149–150：“keyframe 与紧凑 ANSI 基线必须被对端引擎正确解码”“恢复后的可见网格、滚动历史与输入模式必须与宿主状态一致” | 保持格式互通及可信候选正确解码和一致性要求；仅明确实际 Ghostty 1.0.2 宿主的 V1 primary origin 无法证明时，不承诺 hosted 历史恢复及缺失区间恢复成功。是否涉及移动端同源限制需在文档注明待实测，不假设已经验证；移动渲染仍固定 Alacritty。 |
| Spec :299、:310–313：“缺失、false、未知、绑定不一致或 alt/raw 未证时安全拒绝。” “新端拒绝未经证明历史，已有 pane 原状态保留，明确失败；新 pane 不装载” | 原文不变。V1 gate 与成功候选的恢复条件不变。不允许缺证时仅推送可渲染 keyframe 冒充历史恢复。 |

证据：§2 两组实际 Ghostty 宿主安全拒绝、§3–4 固定 ABI 可证性、原矩阵 §4。推荐验证后续文档化判据时，必须保留同样的严格负例和状态对比，回归原 Alacritty 两组恢复、live、viewport、gap retry，并独立检查支持与限制说明准确。默认 Alacritty（包括其精确留存）及接收 Ghostty 的可信输入判据均不变。

后果：用户接受实验 Ghostty 宿主目前不具备正式 hosted 历史恢复能力，不能把它用于依赖重连/seq-gap 恢复成功的会话保证。用户可选择新会话使用 Alacritty；不对现有 Ghostty 会话热切换或改写历史。需要用户明确批准本项新的验收口径、影响范围与 T4.1 带缺口收口资格；随后另行修订合同并复审，不凭本文直接勾选。其他环境、性能及发布门槛保留。

### b. 另行授权 native/协议路线调查

原合同及 T4.1 成功恢复要求暂不改变。调查目标：native 是否能提供可信累计裁剪/生命周期/行段映射，或是否有可验证的新证明协议与兼容协商。最小候选应先证明观测契约，再评估 ABI/版本、CPU/RSS、三平台供应链、旧新 peer、真实设备、跨 renderer 的验证成本。已有 V1 字段能表达布尔结果，不能仅升级 wire 解决信息缺失。

后果：可能需要改变固定 1.0.2 源码/ABI、构建产物或 wire 兼容策略，属独立路线，须用户明确调查边界及是否允许改变 pin/ABI/wire。调查不等于实施认可；需另行验证缺证拒绝、旧端协商、无新增历史落盘、原精确留存和默认 Alacritty，不能改变系统 PTY 或伪造原点。调查成功后仍须经合同/路线决策和完整 Windows 测试；在没有真实 producer 正证据前 T4.1 继续开放。

### c. 保留 RED 与原验收

原文不改，不新增任何实验例外，不开展新 native/协议路线。证据沿用 §2–4；保留 Ghostty 宿主两组恢复与 seq-gap 重新 baseline 的开放缺口，正式恢复继续安全拒绝。默认 Alacritty 及其他已经验证的层不受影响。

后果：T4.1 不勾选，T4.2/T4.3 及相应后续门槛不解锁，依赖 T4.1 的实验发布不能放行。用户须决定是否维持此阻断，待有可证路线再授权调查或修复。安全拒绝是合格的保护行为，但不是恢复成功；不得以绿色 fixture 计数把缺口隐去。

## 6. 台账与保留门槛

- 在 [implementation-gaps.md](implementation-gaps.md) G10 下登记 T4.1 origin 缺口，任务放行汇总同步为 T4.1 开放；来源、责任层、影响、补救选项及释放条件见该条。
- 在 [tasks.md](tasks.md) T4.1 下追加评估状态，保持原内容、验收、回滚及依赖文字和所有勾选框不变。未执行任何选项。未修改生产、协议、合同、native、既有测试或断言。
- 默认 Alacritty、Ghostty 实验且 feature 默认关闭、系统 PTY、固定 1.0.2 路线、500/2000/200k、无新增历史落盘不变。v19 八项例外不扩大；v20 六条几何 RED 仍开放、不计通过。T2.6/G8/Phase 2 保留既有 completed-with-gaps 状态；T3.6/G9/Phase 3 不关闭。
- Linux/Debian 10、macOS 双架构及可信 XCFramework、真实新新/新旧设备、WSL/适用平台和移动端均待测试。U10 性能接受待 T4.3 实测另行决定。发布仍须 Windows 测试完毕后依 v16 条件性决定，并经 T5.1 独立用户确认。本评估不构成发布授权或本人签署。

本轮交付限本报告和两份 Markdown 台账。未重跑测试，未建立新的成功恢复证据；既有原始日志、固定 DLL、勾选框和原合同保持不变。

写入台账后，读回并移除本轮插入段，与写入前的内容逐字比较，差异仅为本轮新增文字。任务台账 29 个勾选框原文与顺序均一致；报告的 12 个本地链接均存在。没有执行 commit、push 或发布。
