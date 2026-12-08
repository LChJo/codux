# T4.3 Windows 双 VT 后端性能与资源对比

日期：2026-12-07。原测量状态：已完成本轮测量，**U10 待用户决策；T4.3 未勾选，未放行**。v25 当前决定见 §7：U10=A 已接受限定 Windows 差异，T4.3 已勾选；不放行发布。

## 1. 结论与范围

T4.1 已按 v23 选项 a 以 Windows completed-with-gaps 收口（见 [收口记录](phase4-t41-settlement.md)）。本次在同一台 Windows 机器上执行 Alacritty 与 Ghostty 1.0.2 的 Core 层比较，每个规模、每个后端各运行 3 个独立进程，共 18 组。所有进程退出码为 0，实际后端与请求后端一致，没有静默回退。

Ghostty 的单终端输出吞吐下降 30.7%；10 终端快照 p95 延迟增加 26.2%。1 和 100 终端的快照中位延迟也分别增加 31.9% 和 25.2%。这些是需要用户审阅的退化项，不判定为可接受。

Ghostty 的加载后 RSS 较低，resize 耗时也较短。但是，本语料中两后端可访问历史分别为 500 行和 131 行。历史容量差异是已有 A1 页粒度限制的具体表现，不能将内存与 resize 优势解释为等量历史存储下的优势，也不计作新增接受差异。

本报告测量 Core 生产入口 `HeadlessTerminalScreen`，含每个屏幕的真实工作线程、生产适配器及 Codux DTO 快照。没有模拟 VT 实现。以真实录制字节离线 replay，隔离 PTY、子进程、GPU、UI 绘制、远端传输、RingHistory 和磁盘 IO 的影响；不声称测得整套 Desktop 的 RSS、帧率或交互端到端延迟。T4.2 的真实负载功能回归独立进行。

## 2. 测量方法

### 2.1 环境和完整性

| 项目 | 实测环境 |
|---|---|
| 系统 | Windows 11，10.0.26200，x64 |
| CPU | 12th Gen Intel Core i5-12490F，12 个逻辑处理器 |
| 物理内存 | 51,362,918,400 字节（47.83 GiB，GlobalMemoryStatusEx；补采时可用约 11.11 GiB） |
| 工具链 | cargo 1.97.0，rustc 1.97.0；Python 3.13 |
| 构建 | 同一个 Rust release 优化可执行文件，feature `ghostty-vt` 开启，Cargo.lock 锁定 |
| Native | 固定 vt-1.0.2，commit `573c4a21e02311ae87844af26b6a7a179f82858e`；原 DLL 复制到 exe 同目录 |
| DLL SHA-256（测前、测后相同） | `AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6` |
| EXE SHA-256 | `051881a28dff2bd58d7fd169f8d9a48e4301a36f480430b26c0e714327b39445` |

所有 Cargo 命令使用 `--locked --offline` 和 `CARGO_NET_OFFLINE=true`。没有下载或重建 DLL，没有调用在线 CLI 或访问网络服务。机器未隔离其他进程，不宣称相当于专用基准实验室。仅用 3 轮取中位数，不做统计显著性推断。

### 2.2 语料

语料为既有 Windows PTY 录制，均来自真实 PowerShell 进程在隔离测试项目的输出。不是实际用户的私有命令历史。R1、R2 来自 [T2.6 语料差分](phase2-corpus-diff.md)；R3 来自 T3.6 产品 split 验证录制（见 [产品 split 报告](phase3-product-split-switch.md)）。

| ID | 文件及长度 | SHA-256 |
|---|---|---|
| R1 | `crates/codux-terminal-core/tests/fixtures/t26/powershell-marker.ans`，139 B | `069f04d47e6491f325410da76ed614ff7f2e9cc59fed8ff52f647ea56b6643e2` |
| R2 | `crates/codux-terminal-core/tests/fixtures/t26/powershell-resize.ans`，703 B | `291a8c458ed7779ee57f630922e7fcba882477d164bc58e12e55b9314a087913` |
| R3 | `target/t36-product-split-eef6f4d9-993c-4e41-ab46-9f9dde7e7a0d/capture/terminal-gpui-term-42afbfe5-cb24-4c91-93ab-3c9b0f2dbe4b-351c27c3-68f3-442e-baa3-43f334d69114.ans`，4,456 B | `d9ab1553d4c5719e066d8fb2cb066a0716c2116d5bac3a19889c6fc82bbe1cac` |

R3 具有真实的 PSReadLine 逐键重绘、光标移动、样式和进程哨兵。R1、R2 包含窗口、光标、历史和 resize 哨兵。三个录制依次拼接，每份末尾附 CRLF，共 5,304 字节。没有重造原始输出，也没有新增历史落盘。R3 依赖现有 target 录制；复验前须核对路径、长度和哈希，清理 target 前应保留原测试录制。

为保持两后端可比，按固定长度重放，不复刻原录制的读块、时间戳和 R2 中间 resize。语料规模较小，重复用于压力测量，未包含真实 AI CLI 交互录制或 Vim/tmux 等长期负载。该限制不应误写为已完成上述实测；更宽语料和整机测量可作为后续 U10 复核。

### 2.3 采样

- 每组新建独立进程，创建 1、10 或 100 个屏幕，初始 107×32，scrollback 500。每屏断言实际后端等于请求后端。使用相同 exe 与语料。
- RSS（Resident Set Size，常驻工作集）和 private bytes 通过 Windows `K32GetProcessMemoryInfo` 读取。采样点为进程初始化、空屏创建后（等待 150 ms）、一次预热 replay 后、加载完成后（等待 150 ms）以及 resize 后；原始数据还含进程历史峰值。RSS 为当前进程总值，不是每终端独占内存。
- 输出吞吐：每屏预热 1 次；正式 32 次。每轮先将相同字节流发送给所有工作线程，再逐屏用同步 `input_mode()` 应答等待处理完成，避免把异步 enqueue 速度当作消费速度。每组正式输入 N × 32 × 5,304 B；吞吐为总字节 / 完成时间，单位 MiB/s。
- 快照：处理完成后，通过 `snapshot()` 生成完整 DTO（含 ANSI data、cells 等），逐屏取 5 次，即每轮 5N 个样本。确认尺寸、总行数、历史上限和预热哨兵。每组报告最近秩 p95 及中位数。
- resize：107×32 → 80×24 → 120×40 → 80×24 → 107×32。逐屏计时调用 `resize()` 和同步 `input_mode()` 完成屏障，随后在计时区间外生成快照并核对实际尺寸。每组 4N 个样本。包含 worker 传输和实际布局计算，不含系统 PTY ioctl 或 GUI 渲染。
- 各规模 3 轮，轮内顺序 A/G、G/A、A/G；每进程之间等待 0.5 s。报告表为各轮指标的中位数（先计算各轮 p95，再取中位数，不把 3 轮合并成 p95）。N=1 的 p95 近似最大值（5 或 4 个样本），对调度抖动敏感。

## 3. 同机对比

A = Alacritty，G = Ghostty。MiB = 1,048,576 B。百分比 = (G/A − 1) × 100%，吞吐越大越好，耗时和 RSS 越小越好。数字四舍五入。

### 3.1 内存

| 终端数 | 初始化 RSS A/G（MiB） | 空屏 RSS A/G（MiB） | 加载后 RSS A/G（MiB） | 加载 RSS 变化 | 加载后 private A/G（MiB） | resize 后 RSS A/G（MiB） |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 4.59 / 4.59 | 5.74 / 5.79 | 9.04 / 7.31 | -19.1% | 6.69 / 3.43 | 10.47 / 7.65 |
| 10 | 4.58 / 4.65 | 7.75 / 6.21 | 33.70 / 15.62 | -53.7% | 50.02 / 20.49 | 37.32 / 12.47 |
| 100 | 4.57 / 4.61 | 25.29 / 10.67 | 277.26 / 94.12 | -66.1% | 480.52 / 187.33 | 309.39 / 58.99 |

| 终端数 | 空屏 private A/G（MiB） | 空屏 RSS 增量 A/G（MiB） | 加载可访问历史（每屏 A/G） |
|---:|---:|---:|---:|
| 1 | 3.34 / 2.69 | 1.10 / 1.19 | 500 / 131 |
| 10 | 23.64 / 17.00 | 3.17 / 1.60 | 500 / 131 |
| 100 | 224.29 / 160.30 | 20.72 / 6.07 | 500 / 131 |

空屏 RSS 增量为每轮空屏与初始化 RSS 的差，再取中位数。测试期间两后端均未突破 500 行上限，未改变留存合同；但 Ghostty 实留 131 行，不是 Alacritty 的等量历史。原始每屏历史行数保存在 JSONL。Alacritty 100 屏加载后 277.26 MiB，Ghostty 94.12 MiB，差 183.14 MiB；这只是同输入的观察值，不是等历史容量的比较。

### 3.2 吞吐和延迟

| 终端数 | 正式输入总 B | 吞吐 A/G（MiB/s） | G 吞吐变化 | 快照 p50 A/G（µs） | 快照 p95 A/G（µs） | G 快照 p95 变化 | resize p95 A/G（µs） | G resize p95 变化 |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 169,728 | 99.44 / 68.90 | **-30.7%** | 361.40 / 476.60 | 533.80 / 636.80 | +19.3% | 2,548.50 / 226.70 | -91.1% |
| 10 | 1,697,280 | 227.99 / 237.17 | +4.0% | 285.35 / 326.00 | 425.80 / 537.30 | **+26.2%** | 1,919.50 / 207.80 | -89.2% |
| 100 | 16,972,800 | 261.83 / 286.47 | +9.4% | 261.85 / 327.85 | 463.70 / 514.40 | +10.9% | 1,136.30 / 223.70 | -80.3% |

resize p50（A/G，µs）：1 屏 1,100.10 / 158.85；10 屏 475.35 / 160.85；100 屏 443.75 / 158.85。三个规模的 Ghostty resize p95 均低于 Alacritty，但两引擎实际留存历史不同，Windows Ghostty 禁用 resize pull scrollback，不推断为纯算法优势。

吞吐为所有屏幕的合计速率；不是每终端速率。100 屏较高总吞吐不能说明每屏交互更快。快照延迟不含 GPU 绘制，不能直接换算成 FPS。

### 3.3 三轮离散情况

| 规模/后端 | 加载 RSS（MiB） | 吞吐（MiB/s） | 快照 p95（µs） | resize p95（µs） |
|---|---|---|---|---|
| 1 A | 9.42 / 8.97 / 9.04 | 110.53 / 99.44 / 97.79 | 601.2 / 533.8 / 478.7 | 2,146.0 / 2,548.5 / 2,744.9 |
| 1 G | 7.31 / 7.30 / 7.32 | 58.55 / 68.90 / 83.19 | 636.8 / 482.5 / 662.1 | 252.3 / 193.2 / 226.7 |
| 10 A | 33.63 / 33.70 / 33.80 | 209.93 / 227.99 / 275.28 | 487.7 / 425.8 / 396.2 | 1,868.7 / 1,919.5 / 2,235.8 |
| 10 G | 15.62 / 15.86 / 15.49 | 180.74 / 275.75 / 237.17 | 599.3 / 537.3 / 520.9 | 207.8 / 248.0 / 188.7 |
| 100 A | 277.26 / 277.21 / 277.43 | 254.74 / 277.12 / 261.83 | 395.9 / 463.7 / 477.2 | 1,085.6 / 1,174.8 / 1,136.3 |
| 100 G | 94.24 / 93.34 / 94.12 | 336.27 / 256.36 / 286.47 | 518.3 / 514.4 / 499.8 | 228.3 / 223.7 / 210.9 |

## 4. Native page 和图片存储上限

单独用 Python ctypes 以固定 DLL 的公开 C ABI 直接创建 native terminal，107×32，不经过 Codux 工作线程和适配层。使用明确的 DLL 绝对路径，核验相同 SHA-256。此为 native 资源专项，不与 Rust 进程 RSS 直接相加。

### 4.1 page 大小和预分配

通过 Windows `VirtualQuery` 枚举当前进程，按 allocation base 合并已提交、私有、可读写区域。先创建并释放一个空终端预热 DLL 和分配器，取基线，再累积创建 1、10、100 个 native terminal。每个阶段等待 150 ms，记录新增区域大小的直方图和内存指标。最后全部释放。

| Native 空终端数 | 新增 397,312 B 区域数 | page 区域合计（MiB） | RSS 增量（MiB） | private 增量（MiB） |
|---:|---:|---:|---:|---:|
| 1 | 4 | 1.52 | 0.004 | 1.52 |
| 10 | 40 | 15.16 | 0.066 | 15.19 |
| 100 | 400 | 151.56 | 1.03 | 152.17 |

固定源码 `src/terminal/PageList.zig` 的 `page_preheat = 4`、`std_size = Page.layout(std_capacity).total_size` 与观察一致。标准 page 大小为 397,312 B（388 KiB，约 400 KB）。每个空终端新增 4 个此大小的区域，总计 1,589,248 B（1.52 MiB）已提交虚拟内存。400 KB 不是整个终端的 RSS 或全部预分配开销。未触及的页按需进入工作集，所以空屏 RSS 增量远小于 private 增量。

释放全部 100 个实例后，397,312 B 区域净新增数回到 0。RSS 从 24,698,880 B 降到 23,953,408 B，private 从 174,452,736 B 降到 15,097,856 B。基线分别为 23,617,536 B 和 14,888,960 B。第二次独立探测得到同样的 4/40/400 区域计数，说明 page 预分配量可复现。VirtualQuery 是 OS 观察，不读取 Ghostty 私有结构，不声称测得每个页的逐页物理驻留。

### 4.2 Kitty 图片上限

固定头文件 `terminal.h` 的 `GHOSTTY_TERMINAL_DATA_KITTY_IMAGE_STORAGE_LIMIT`（key 26）明确以字节返回当前屏幕的限制。实际 DLL 在 primary 与 alternate 分别返回 10,000,000 B（10 MB，约 9.54 MiB）。未调用设置键改变上限，未启用 file/temp-file/shm 媒介。

通过 Kitty direct medium 送入 4 张不同 ID 的 1,000×1,000 RGB 图片，各有 3,000,000 B 解码像素。以 3,072 B 原始块（4,096 B base64）发送分块 APC，最后检查 native 图像 lookup、expected length、实际 decoded pixel length 与可访问首字节。没有使用外部文件或共享内存媒介。

| 提交 ID | 累计输入像素 B | 实际仍可查找的 ID | 存储像素 B |
|---:|---:|---|---:|
| 1 | 3,000,000 | 1 | 3,000,000 |
| 2 | 6,000,000 | 1、2 | 6,000,000 |
| 3 | 9,000,000 | 1、2、3 | 9,000,000 |
| 4 | 12,000,000 | 2、3、4 | 9,000,000 |

第 4 张提交时驱逐旧图 1，图像数据总量维持在限制内。验证了 10 MB 的实际 getter 和跨上限驱逐行为；不是仅引用上游文档。随后进入 alternate，确认独立空存储及相同上限，送入 ID 5、6、7，各 3 MB，共 9 MB。回到 primary，2、3、4 仍在，共 9 MB。故 10 MB 是每屏的 native 图片预算，已实测双屏共存 18 MB；不能解释成一个终端进程总图片上限。双屏填充时该 Python 探测进程 RSS 42,450,944 B、private 37,797,888 B、峰值 RSS 43,839,488 B。100 终端同时双屏满额时存在理论 2,000 MB 像素预算，未做 100 屏图片饱和实测，不作为 RSS 预测值。

该预算针对 Ghostty native Kitty 存储，不是 Codux 的 OSC 1337 共享拦截预算，不包含 base64 parser、中间缓冲、压缩器、工作线程和 UI/GPU 开销，也不表示 Codux 新增 Kitty 图片渲染支持。相关安全合同见 [安全姿态记录](phase4-security-posture.md)。

## 5. U10 决策材料

下表标记此次观察到的显著退化（用于筛选，非合同判定：吞吐减少或延迟增加约 20% 以上，或 3 轮区间无重叠）。三个样本不足以证明统计显著性。其余慢项照实列出。

| ID | 观察 | 影响、决策要点 |
|---|---|---|
| P1 | **1 终端吞吐 -30.7%**，G 58.55～83.19 MiB/s，A 97.79～110.53 MiB/s，3 轮无重叠 | 单 worker 持续大量输出变慢；真实应用是否感知需补测。不得用 100 屏合计吞吐抵消。 |
| P2 | **10 终端快照 p95 +26.2%**，G 520.9～599.3 µs，A 396.2～487.7 µs，3 轮无重叠 | 多终端快照生成成本增加；尚未测 UI 帧率。 |
| P3 | **1 终端快照 p50 +31.9%**，p95 +19.3%；**100 终端快照 p50 +25.2%**，p95 +10.9%（三个 G p95 均高于三个 A p95） | 快照延迟整体变慢，绝对差为亚毫秒；小样本及调度影响仍需考虑。 |
| P4 | 同输入 RSS 降低，但实际历史 A/G = 500/131 行；resize 也受历史和 no-pull 差异影响 | 不宣称等量历史效率优势；A1 已知限制不扩大、不计为通过。 |
| P5 | 每 native 空终端 4 × 397,312 B page preheat；图片每屏 10 MB，双屏实测 18 MB | 大规模图片工作负载仍可能显著占用 private/RSS；10 MB 不是进程总内存上限。 |

供用户选择（均不自动发布）：

1. **继续实验路线并接受已量化的 Windows 差异**：需要明确接受 P1～P3，理解 P4～P5 和语料范围限制；不新增合同例外、不关闭原开放缺口。是否另补等量历史/真实应用压力测试仍可独立决定。
2. **暂缓 U10 决定，补充性能测试后再判断（建议）**：重点测单终端持续输出、10 终端快照、等可访问历史容量对照、真实 CLI/TUI 与完整 Desktop UI 压力、100 屏图片组合；采用更长采样和隔离环境。不得为了性能改变既定 500/2,000/200k 留存、系统 PTY 或固定 native。
3. **不接受差异，维持实验后端不发布**：本轮全部测量保留，按 Spec 的 T4.3 回滚条件处理。

本次未替用户选择。U10 是否接受、Windows 全部测试完毕后的发布条件，以及 T5.1 实际发布独立确认仍是不同事项。Linux/Debian 10、macOS 双架构及其他环境的性能仍待测试；既有六条 A3 RED、Ghostty 宿主 origin 未证恢复缺口不因本报告关闭。T4.3 未勾选。默认 Alacritty、系统 PTY、固定 1.0.2、500/2,000/200k、无新增历史持久化均未改变。

## 6. 复现与原始证据

### 6.1 文件

- [原始性能数据（JSONL）](phase4-performance-raw.jsonl)：共 20 行（2 条元数据、18 个进程记录）。每个进程记录含完整命令、exit code、每个采样点内存、每次快照与 resize 耗时、留存历史、吞吐时间。SHA-256 `C3DCC930938F188D71FAB644B209A611D3019D5E2803F6EE3A404C471C743BCF`。
- [Native 实测原始数据（JSON）](phase4-native-resource-raw.json)：最后一轮 page 确认、图片数据和双屏共存观测。SHA-256 `0DE9199E4A8D8E2B3DEB906E94B884217DF9FBAC4684D78E343B6865061DF454`。
- [Rust harness](../../../../crates/codux-terminal-core/examples/t43_performance.rs)：只新增 example，不接入产品入口。
- [批量驱动](phase4-performance-run.py)、[Native probe](phase4-native-resource-probe.py)。
- 辅助日志和退出码保留于 `target/t43-performance/`（`*.log`、`*.exit`；早期 native-result.json 为第一次独立实测）。

原始记录只包含性能数字、测试信息、路径与摘要；未将新终端历史写入生产存储。

### 6.2 命令与退出码

从仓库根目录执行。确保 rustup/cargo 已在 PATH 中。本机 cargo 位于 `C:/Users/Bry/.cargo/bin`。保留既有录制文件与固定 DLL；不联网。

```powershell
$env:CARGO_NET_OFFLINE = 'true'
$d = 'docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04'
cargo test --locked --offline -p codux-terminal-core --features ghostty-vt --example t43_performance
cargo build --locked --offline --release -p codux-terminal-core --features ghostty-vt --example t43_performance

# 仅在目标尚无 DLL 时复制，已有不同哈希的文件不得覆盖
$dll = 'target/release/examples/ghostty-vt.dll'
if (!(Test-Path $dll)) {
    Copy-Item target/t22-engine-20261206/deploy-final/ghostty-vt.dll $dll
}
if ((Get-FileHash $dll -Algorithm SHA256).Hash -ne 'AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6') {
    throw 'DLL SHA-256 mismatch'
}
$env:T43_DOC = $d
# 原始 JSONL 使用排他创建；复验时给 T43_DOC 指向新建的工作区内输出目录
python "$d/phase4-performance-run.py"
python "$d/phase4-native-resource-probe.py" --test
python "$d/phase4-native-resource-probe.py" $dll
Get-FileHash $dll -Algorithm SHA256
```

| 步骤 | 退出码 | 验证 |
|---|---:|---|
| Rust example 测试（RED） | 101 | 缺少 p95、mib、feed_and_fence、resize_and_fence，编译失败；red.log |
| Rust example 测试（GREEN） | 0 | 2 passed，0 failed；数值换算、实际数据处理和 resize；green.log |
| Rust release build | 0 | 优化构建，build.log |
| Python 性能驱动 | 0 | 18/18 子进程 exit 0，1/10/100 各双后端 3 次；run.log、JSONL |
| Python Native helper 测试（RED） | 1 | image_commands、region_delta 未定义；native-red.log |
| Python Native helper 测试（GREEN） | 0 | 2 tests OK；native-green.log、native-green-final.log |
| Native probe 首次、最终增强验证 | 0 / 0 | 4/40/400 page 区域；图片限制、实际像素长度、驱逐、双屏独立预算；native-run.exit、native-run-final.exit |
| DLL 末次哈希核对 | 0 | 固定基线相同 |
| 原始数据与台账读回 | 0 | 18 个唯一进程记录；语料、DLL、exe 和原始数据哈希；p95、输入字节数、page、图片结果、本地链接复核；T4.1 保持勾选、T4.3 保持未勾选；readback.log |

本轮测试与测量的退出码只证明测试程序按其断言完成。本报告没有宣称 U10 验收、T4.3 通过或发布已获授权。

## 7. v25 用户决定记录（2026-12-07）

用户结构化选择 `u10-a`，原文：“选择：A：接受已量化的 Windows 差异，继续实验路线”。按 §5 原选项 A 的逐字定义，接受已量化的 P1～P3 Windows 差异，理解 P4～P5 和语料范围限制，仅限实验 Ghostty 后端。原选项定义与原测量结论保留为历史证据。

接受范围包含本报告及 [v24 选项 B 补测](phase4-u10-option-b-supplement.md) 的量化数据：等可访问历史每屏 131 行时，1/10/100 终端加载 RSS 分别降低 19.1%/53.3%/66.1%；P1 单屏吞吐与 P2 十屏快照 p95 的退化幅度不稳定，P3 单屏快照 p50 增加约 25%～38%。100 屏图片压力 5/5 通过，真实 CLI 帮助 20 子场景通过。Desktop 整机端到端及长期真实 TUI 仍 NOT_RUN，不宣称整机性能等价或统计显著。

T4.3 原验收判据为对比报告归档、显著劣化项提交用户决策。18 组基准均 exit 0，选项 B 补测已归档，U10 经 v25 选择 A 接受，故 [tasks.md](tasks.md) 勾选 T4.3。证据：`work_result:partner_run:action_b7cef293-7f25-45ba-8a42-a83020264ca7:COMPLETED`、`work_result:partner_run:action_4f67ba76-d71e-4210-b6ee-98cb45f853b7:COMPLETED`。

不新增合同例外，不关闭原开放缺口。默认 Alacritty、系统 PTY、500/2000/200k 留存、固定 Ghostty 1.0.2 源码路线及无新增输入/输出历史落盘保持不变。v19 八项例外与 v20 六条 A3 RED 不扩大，六条 RED 和 Ghostty 宿主 origin 恢复缺口不计通过。其他环境待测试；T4.2/T4.4 未勾选，G9/G10、Phase 3/Phase 4 不关闭。决定不替代发布本人签署，不构成发布授权；T5.1 条件未达，不请求发布。见 [v25 用户决定记录](phase4-user-decision-pack.md#7-v25-用户决定记录2026-12-07)。
