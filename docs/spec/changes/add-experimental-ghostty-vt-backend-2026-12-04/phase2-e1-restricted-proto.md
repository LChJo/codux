# 受限 E1：普通硬换行精确留存原型

日期：2026-12-07。环境：Windows x64。状态：隔离实验完成，非产品验收。

## 1. 裁定

**在固定 80×4、已知编号、普通硬换行子集内，预算余量 + 单调逻辑水位可实现精确尾部留存。** 500、2,000 行两档在短样本及 80,000 次逐行写入中均达到目标，且没有把历史 cell 再存入一份影子历史。下降、升回、零留存和清除均未在逻辑历史中重现已裁剪编号。

这只是有界原型的结论。全局页上界在该样本中需要额外约 43 MiB RSS；80 列几何候选的实测页跨度为 573。后者不能用于任意字宽、样式或 resize。两种预算均不能解决通用内容身份、合法段重建或 V2。原生 cap=500 的直接反例仍为 24 行，原严格测试不改。

本轮依据用户 v18 的分阶段论证授权、[D8 设计评估](phase2-d8-retention-design-evaluation.md) §5、§7、§10 及 [E0 报告](phase2-e0-provability.md) §1、§7。E0 工作交付已通过复核，但其技术裁定是通用前提不成立。joi 仅放行本受限隔离实验，不放行通用 E1/E2/E5、D8 修订或用户合同取舍。A1/V2 仍需用户在 G8 的 a/b/d 路径中决策。

## 2. 环境与可复现边界

Windows 11 build 26200、AMD64、Python 3.13.7。复用固定 vt-1.0.2，commit `573c4a21e02311ae87844af26b6a7a179f82858e`。DLL 由 [Windows 受控复现](phase0-windows-reproduction.md) 提供；没有重建、下载或引入上游 main。

| 文件（相对 `poc-windows/reproduction-20261206/install/`） | SHA-256 |
|---|---|
| `bin/ghostty-vt.dll` | `ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6` |
| `lib/ghostty-vt.lib` | `718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227` |
| `include/ghostty/vt/terminal.h` | `13dbd0b137a5503d9c842a67b4850e4a1d64d88ba28d77e1f31dc1e62679eae7` |
| `include/ghostty/vt/grid_ref.h` | `3618e00e9d1637481b0662f327b5363783d6fcc0f1fbd16fc6e0a32247198d31` |
| `include/ghostty/vt/grid_ref_tracked.h` | `57cdc4f349de150a944d4dd7b6f17bf604b15d8368563102f577253098482e5a` |

每个 native 子进程复用 `poc-e0/probe.py` 的 ABI 绑定，绝对路径加载 DLL，核验上述 hash、指针宽度及结构尺寸。没有保留跨 mutation 的 grid ref。所有 terminal 均显式设 opt 41 `RESIZE_PULL_SCROLLBACK=false`。没有 PTY、effects callback、产品运行时或 Cargo 构建。

**输入约束**：空白主屏起始，固定 80×4。每次 write 仅提交一条自动生成的五位十进制编号 + `界` + CR LF（10 B，7 个显示列）。编号最多 99,999，行长严格小于 80。没有 SGR、OSC、DCS、复杂 CSI，也没有覆盖、DL/IL、局部滚动、切屏、soft wrap 或 resize。宽字仅验证该固定 CJK 字；样式只覆盖默认样式。cap 调整、清除使用独立 typed opt，不是任意输入 escape。其他几何仅引用 E0，未作为本轮实测。

## 3. 预算

固定源码路径相对 `poc-windows/reproduction-20261206/source/libghostty-vt-1.0.2/src/terminal/`：

- `size.zig:8,22` 的 `CellCountInt=u16` 与 `page.zig:2094–2123` 的页容量定义约束单页跨度 `Pmax≤65535`。
- `PageList.zig:543–579` 用标准页布局调整列数；`:4479+` 的增长继承附加数据需求，列行尺寸以 `initialCapacity` 为起点。`page.zig:1963–2011,2224–2253` 约束行与 cell 布局。本 fixture 无附加样式/链接、组合码点、重排；80 列初始及后续采样页均不超过 573 行，驱逐最大值也是 573。573 是本子集的几何预算候选，不作为未测 mutation 的证明。
- `PageList.zig:7780–7964` 的行上限按完整历史页驱逐，effective 限制不少于 explicit。`terminal.h` opt 28/29 双配置，data 34/35 返回配置而非 effective；`:4263–4409` 的 byte 驱逐可独立删除历史。因此只在 byte 不限、无其他删除机制时使用 E0 公式。

令 `L` 为逻辑 cap，`N=L+Pmax-1`（`L>0`）。发生驱逐前历史 `H_before>M≥N`，删除页行数 `p≤Pmax`，则最后一次驱逐之后 `H_after≥N+1-Pmax=L`。未产生 L 行时，不能补造。零档 `N=0`，同时将 opt 28 设为 0；单独 opt 29=0 不能保证无历史。正向样本启动时明确设 opt 28 为 `SIZE_MAX`、opt 29 为 N，并断言 key 34=`(-4,0)`（NO_VALUE，输出初始值 0），key 35=`(0,N)`。每次写入后读取 H、total，验证尚合法的逻辑历史不超过 H；任何不足即拒绝投影。

### 3.1 正向样本

`G=max(0,写入次数−3)` 是本 4 行夹具累计滚出的行数。`min H` 指初次达到逻辑 cap 至结束期间每次写入观测的最小 H（包括填充边界）。有意让 80,000 次写入超过全局预算，以实际触发驱逐，而非只测试未满的 buffer。

| 次数 | L | P 候选 | N / key 35 | 最终 H | min H | 逻辑行数 | 驱逐次数 / 最大跨度 |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 600 | 500 | 573 | 1,072 | 597 | 500 | 500 | 0 / 0 |
| 2,600 | 2,000 | 573 | 2,572 | 2,024 | 2,000 | 2,000 | 1 / 573 |
| 80,000 | 500 | 573 | 1,072 | 923 | 500 | 500 | 138 / 573 |
| 80,000 | 500 | 65,535 | 66,034 | 65,672 | 500 | 500 | 25 / 573 |
| 80,000 | 2,000 | 573 | 2,572 | 2,069 | 2,000 | 2,000 | 136 / 573 |
| 80,000 | 2,000 | 65,535 | 67,534 | 67,391 | 2,000 | 2,000 | 22 / 573 |

全部 key 34 为 `(-4,0)`；key 35 为 `(0,N)`。终态完整页扫描最大使用跨度均为 573。每次驱逐检查跨度不超过预算候选，并验证新逻辑首行编号。`HYPOTHESIS budget-and-exact-tail HOLDS_SAMPLE` 仅限这 6 个观察样本。

### 3.2 反向对照

| 假设 | 写入次数 | key 34 | key 35 | 目标 L | 实际 H | 裁定 |
|---|---:|---|---|---:|---:|---|
| 未加余量也能保留 L | 600 | `(-4,0)` | `(0,500)` | 500 | 24 | COUNTEREXAMPLE，拒绝投影 |
| 有行余量且设 400,000 B byte cap 仍能保留 L | 4,600 | `(0,400000)` | `(0,2572)` | 2,000 | 586 | COUNTEREXAMPLE，拒绝投影 |

`final-controls.log` 分别打印 `HYPOTHESIS insufficient-budget-still-has-L COUNTEREXAMPLE` 与 `EXPECTED_REJECTION insufficient or inconsistent native history`。两个反例都没有隐藏或改写 H。exit 0 只表示预定反例采集完成，不能视为 500/2,000 合同通过。

## 4. 统一尾部索引

### 4.1 模型与验证方法

隔离 Python `Ledger` 等价于本子集的 Rust 元数据方案。记录输入行计数、cap、永久裁剪水位 `S`，不存历史 cell。逐行 write 后可知新增滚出量为 0 或 1（无编辑、全屏默认滚动区、短行、CR LF）。同一几何下，合法历史是编号区间 `[S,G)`。更新 cap 或 feed 时 `S=max(S,G−L)`；历史清除使 `S=G`；调高 cap 不降低 S。初始填充时 `G=0`。

设 `K=G−S`，native H 必须满足 `K≤H≤G`。所有逻辑行 `j`（含活动区）唯一映射为 `physical=H−K+j`，`0≤j<K+4`。数据通过 `GHOSTTY_POINT_TAG_SCREEN`（`point.h` tag 2）在同次未变 grid 上读取；`grid_ref.h` 的引用不得跨 mutation 使用。真实活动坐标以 tag 0 (`ACTIVE`) 交叉核验。`screen.h` 的 `GhosttyCellWide`、`GhosttyRow` wrap/continuation 和 `style.h` 的 16 B `GhosttyStyle` 均按公开 ABI 读取。

测试 oracle 独立于公式：用 deque 模拟 4 行活动区及滚出列表，按 cap 丢弃首项。它不参与 ledger 投影，只为测试提供期望编号。逐次检查 cursor、H/total、K 与 oracle；驱逐时检查首行及跨度。在 6 个终态和 cap 过渡 checkpoints 扫描全部逻辑历史与活动区的 80 列，直接比较以下值：

| 行数据 | 严格判据 |
|---|---|
| 顺序、文本、空格区 | 编号依次恰一次；前 5 个 ASCII 数字，第 6 个 cell 为 `界`，尾部空 cell 不伪造字符 |
| 宽 cell | 第 6 个 cell 的 wide 值 1、第 7 个 spacer tail 值 2；其余为 0 |
| style | 所有 cell 的公开 16 B 默认 style 与全零期望值一致 |
| wrap | wrap 和 continuation 对每一行均为 false |
| offset / overscan | 枚举全部有效 offset，在 overscan=0/2 下核对映射范围；底部、中间、顶部及超范围夹紧另采集实际 cell 视图 |
| 历史导出 | 由同一映射重新读取历史；按 LF 拼接，500 档 3,499 字符、2,000 档 13,999 字符，无隐藏前缀 |
| 选择复制 | 用逻辑行及列范围读取同一映射，宽字 lead/tail 复制恰一个 `界`；跨历史/活动边界复制 `界` + LF + 活动首行前 3 字符 |
| 输入坐标 | 仅活动区接受坐标，4 行每行 x=0/5/6/79 与 native ACTIVE tag 交叉检查；历史坐标拒绝 |

短样本尾部编号分别是 00097～00596、00597～02596。长样本分别是 79497～79996、77997～79996；两种物理预算得到同一逻辑尾部。未逐次复扫全部 cell，也未测试非默认样式、真实 selection epoch、鼠标编码或产品 DTO/ANSI 导出。这里的 snapshot 是隔离 grid 投影，不是 native snapshot API 或产品可见快照的性能证明。

### 4.2 cap 与清除不复活

两种预算的 500 档从 80,000 次写入开始执行同一过渡。key 34/35 每次设置后读回。`Terminal.zig:527–553` 的 byte cap=0 擦除历史并进入 no-scrollback，恢复不限字节后只允许后来从活动区滚出的内容进入历史。此处清除仅指历史，不擦活动区。活动区合法内容后来滚出不是历史复活。

| 操作 | 几何预算 H | 全局预算 H | 逻辑 H | 合法首尾编号 |
|---|---:|---:|---:|---|
| 原 500 档 | 923 | 65,672 | 500 | 79497～79996 |
| 500→200 | 350 | 65,672 | 200 | 79797～79996 |
| 200→500 | 350 | 65,672 | 200 | 79797～79996 |
| 新增 35 行 | 385 | 65,707 | 235 | 79797～80031 |
| 500→0 | 0 | 0 | 0 | — |
| 0 档新增 20 行 | 0 | 0 | 0 | — |
| 0→500 | 0 | 0 | 0 | — |
| 新增 10 行 | 10 | 10 | 10 | 80052～80061 |
| 清除历史并恢复原 cap | 0 | 0 | 0 | — |
| 新增 10 行 | 10 | 10 | 10 | 80062～80071 |

下降时 key 35 分别 772、65,734；升回 1,072、66,034。零档两 key 均 `(0,0)`；清除后 key 34 恢复 `(-4,0)`，key 35 恢复原预算。全局档降 cap 后物理仍有大量旧行，逻辑视图保持 200，调高也不复活。`HYPOTHESIS no-history-resurrection HOLDS_SAMPLE`。此结论不覆盖 reflow 将物理隐藏前缀移入活动区的 V2 反例，也不是通用清屏/恢复保证。

## 5. 开销（仅本子集）

每个 80,000 次写入样本运行在不同 Python 子进程中。Windows `GetProcessMemoryInfo` 的 `WorkingSetSize` 为 RSS（Resident Set Size，常驻工作集）；在创建 terminal 前和 feed 结束后记录，`PeakWorkingSetSize` 是进程生命周期截至 feed 结束的峰值，包含解释器、DLL 和测试 oracle。测量不包括随后全历史严判的分配峰值。

吞吐包括逐条 `vt_write`、key 33/14/15、cursor、ledger/oracle 检查及驱逐首行核验，不是 DLL 裸吞吐。每条 10 B。快照延迟为 feed 完成后 30 次 4 行底部 + 2 行上 overscan 的 480 cell 投影，p50 为中位数，p95 为排序后第 29 个样本。完整验证耗时包含两次全历史扫描、offset 枚举、样式、导出、选择及坐标断言，不是产品 snapshot 延迟。独立进程每配置 1 次，无并发终端、resize 或 GPUI 采样。

| L | P | 初始 RSS MiB | feed 结束 RSS MiB | 增量 MiB | feed 峰值 MiB | feed 秒 | 行/s | 快照 p50/p95 ms | 完整验证 ms |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|
| 500 | 573 | 25.82 | 26.85 | 1.03 | 27.73 | 0.657 | 121,754 | 2.672 / 4.572 | 614.8 |
| 500 | 65,535 | 25.55 | 69.76 | 44.21 | 69.76 | 0.778 | 102,776 | 2.967 / 5.322 | 654.6 |
| 2,000 | 573 | 25.54 | 27.76 | 2.23 | 27.76 | 0.654 | 122,404 | 2.704 / 3.710 | 2,110.4 |
| 2,000 | 65,535 | 25.61 | 70.61 | 45.01 | 70.61 | 0.620 | 128,942 | 2.978 / 5.121 | 2,444.7 |

`HYPOTHESIS global-budget-no-extra-rss COUNTEREXAMPLE`：全局档比几何档 feed 后 RSS 多 42.91/42.85 MiB（500/2,000），即使逻辑行数相同。[比较日志](poc-e1-restricted/final-comparison.log) 从 `METRICS` 原始字节记录计算差值，不设性能验收阈值。该数值不能作为所有机器的固定开销。吞吐样本约 1.03～1.29 MB/s，方向随档位改变；p95 也有抖动。没有判定通用性能通过或显著劣化的用户决策。T4.3 独立 1/10/100 终端及真实应用资源验证保留。

## 6. 测试、日志与复现

所有本轮脚本和日志在 [poc-e1-restricted/](poc-e1-restricted/)。只用 Python 标准库（含 ctypes），没有新增依赖及构建。`ledger.py` 为隔离等价模型，`test_ledger.py` 为单元测试，`probe.py` 为实测与反向对照。`run_matrix.py` 用不同子进程采集 stdout、stderr、exit 三份文件；同名前缀已存在时拒绝覆盖证据。

从仓库根目录复现。使用新的字母数字前缀（如 `repeat1`），以保留归档：

```powershell
$p = 'docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-e1-restricted'
python -B -u "$p/run_matrix.py" --prefix repeat1 > "$p/repeat1-matrix.log" 2> "$p/repeat1-matrix.stderr.log"
Set-Content -Encoding ascii "$p/repeat1-matrix.exit" $LASTEXITCODE
python -B -u "$p/compare_metrics.py" --prefix repeat1 > "$p/repeat1-comparison.log" 2> "$p/repeat1-comparison.stderr.log"
Set-Content -Encoding ascii "$p/repeat1-comparison.exit" $LASTEXITCODE
```

最终归档用 `--prefix final`。可单跑任一案例，例如 `python -B -u "$p/probe.py" --limit 500 --page 573 --count 80000 --lifecycle`。单元测试命令为 `python -B -u "$p/test_ledger.py"`。负对照为 `python -B -u "$p/probe.py" --controls`。

| 日志前缀（对应 `.log`、`.stderr.log`、`.exit`） | exit | 记录 |
|---|---:|---|
| `unit-red` | 1 | 4 个初始行为失败，未实现接口 |
| `unit-green` | 0 | 4 个行为通过；初始输入坐标算例中倒置的参数已按明确坐标修正 |
| `selection-red` | 1 | 新增选择范围测试缺少方法，其他 4 项通过 |
| `final-unit` | 0 | 5 项通过，unittest 正常把输出写入 stderr |
| `final-controls` | 0 | 2 个反例均拒绝 |
| `final-short-500` / `final-short-2000` | 0 / 0 | 600 / 2,600 次完整尾部检查 |
| `final-500-573` / `final-500-65535` | 0 / 0 | 80,000 次写入、cap 生命周期 |
| `final-2000-573` / `final-2000-65535` | 0 / 0 | 80,000 次写入、完整逻辑尾部 |
| `final-matrix` | 0 | 8 个子进程全部 exit 0 |
| `final-comparison` | 0 | 两档 RSS 差值反例，stderr 0 B |
| `gap-readback` | 0 | G8 插入前后字节核验，stderr 0 B |
| `self-check-final` | 0 | 报告存在、矩阵、反例、G8 字节保持、原任务框和 DLL hash 读回；首次 `self-check` 因 Windows PowerShell 重定向日志的 UTF-16 BOM 读取失败（exit 1），识别编码后复核成功 |

最终 7 个 native 子进程及 matrix 的 stderr 均为 0 B。保留 `smoke` 和 `run-*` 早期采样日志；表格以最终矩阵为准。单元测试验证预算/边界、offset/overscan、输入映射、永久裁剪/零档/清除和选择范围；native oracle 另验证实际数据。没有修改任何产品测试。退出码及 `HOLDS_SAMPLE` 不代表合同验收。

## 7. 放行边界及剩余缺口

原五条严格 RED 保留，不修改、跳过、重命名或弱化断言。本轮没有重跑 Cargo；读回 `target/t26-a3-fix/core-on-final.log` / `.exit` 为 234 passed、13 failed、0 ignored，exit 101：

- `ghostty_core_native_retention_limits`
- `ghostty_core_capped_history_and_zero_limit`
- `ghostty_corpus_page_retention`
- `ghostty_corpus_clipped_wrap_reflow`
- `ghostty_corpus_user_cap_wrap_reflow`

原第一条 RED 直接构造原生配置，不经过 adapter。本原型的 24 行反向对照再次说明不能靠逻辑裁剪将其原样转绿。另 8 条 A3 RED 及 A3.3 native VS16 缺失保持。V2 resize 未纳入，理由是 E0 已证明 573 不能跨 geometry 搬用，且隐藏旧段会参与 reflow；本子集没有映射合法段的通用证据。其他编辑、切屏、非默认样式、组合码点、复杂控制序列、锚点和真正状态重建均未证，不能由本原型推断通过。

Linux/Debian 10 及完整 agent 链接、macOS 双架构运行及可信 XCFramework、真实新新/新旧设备互操作、WSL 和其他 Windows 环境待测试（非通过）。保留用户 v18 决策与 post-E0 a/b/d 门槛，c 通用实施 gated off。T2.6/G8/Phase 2 不关闭，V2/A3.3/T4.3 不放行。

本轮只新增隔离探针、合成测试日志及本报告，并增量更新 G8 决策台账。产品、D8/Spec 原文、native、Cargo/lock、PTY、DTO、设置键及 wire 未改。Alacritty 仍默认，`ghostty-vt` 默认关闭，Windows no-pull、OS PTY resize 不变。500/2000/200k 策略不变；没有新增产品历史落盘、native snapshot 持久化或传输，日志仅为合成 fixture 计数及测量结果。未提交、推送或发布；不构成发布授权或本人签署，实际发布仍需独立确认。
