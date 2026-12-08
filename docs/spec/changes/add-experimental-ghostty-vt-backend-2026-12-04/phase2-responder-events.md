# T2.3 Ghostty 查询应答与事件

日期：2026-12-06。**Windows x86_64 MSVC 验收通过**。Linux、macOS 待测试。本轮仅完成 T2.3。Alacritty 仍为默认 VT 后端，Ghostty 为实验后端，`ghostty-vt` 默认关闭。

依据：[tasks.md T2.3](tasks.md)、[design.md D11 与 §4](design.md)、[T2.2 核心报告 §1](phase2-engine-core.md)、[T2.1 FFI 报告](phase2-ffi-layer.md)。

## 1. 实现与边界

- `headless_screen.rs`：Ghostty 创建分支接入现有 `TerminalPtyResponder`。保留 worker 独占与首字节前回退，复用原 `set_event_sink`、`set_query_colors`、`process` 和 `process_replay`。
- `ghostty_ffi.rs`、`ghostty_ffi/core.rs`：固定 1.0.2 ABI。注册 WRITE_PTY、BEL 和 clipboard write。回调只复制 Rust 所有的字节或文本并入队，捕获 panic；不调用外部 responder、事件 sink 或系统剪贴板，不重入 native parser。userdata 与 native handle 的生命周期不变。
- `headless_screen/ghostty_engine.rs`：每次 native feed 不超过 64 KiB，解析返回 Rust 后取出有序 effects。只有 live 的 `finish_feed(true)` 调用 responder 和 sink；replay 及内部 clear/restore 操作丢弃 effects。
- 复用已有 VTE 解析器跟踪查询元数据和 OSC 52 文本资格，不创建第二个终端网格。按 OSC/相关 CSI 边界切分 native feed；CPR 取实际 native 光标。对 DA、DECRQM、XTVERSION 差异作兼容转换。颜色请求在 feed barrier 按最终显式颜色值应答，保留原 BEL/ST 结束符。无配置或已 reset 的颜色不应答。size query 使用既有名义 cell 像素尺寸。
- OSC 52 只向已有 sink 发出 `ClipboardStore`（含空文本），由上层现有授权路径决定是否写入系统剪贴板。读取不注册回调，不返回内容；不授予 native clipboard session grant。其他协议的 native clipboard write 不作为 OSC 52 事件交付。BEL 发出 `Bell`。
- 未启用 TITLE_REPORT、XT_CHECKSUM_REPORT、file/temp-file/shm 图片加载或其他 effects。未调整 APC 字节上限。普通标题查询无回复；通过 native data getter 验证三种图片媒介均关闭。checksum 与 APC 默认状态为固定头文件和注册位置的静态核对，不声称做了攻击、文件加载或异常流测试。

没有改动系统 PTY、Cargo.lock、依赖版本、协议 DTO、设置键或默认后端。

## 2. Windows 环境与材料

Rust 1.97.0，host `x86_64-pc-windows-msvc`。在仓库根执行，复用 G4 固定 native 产物，不下载、不重建、不启动 WSL。

| 文件 | 重算 SHA-256（与 T2.2 一致） |
|---|---|
| `bin/ghostty-vt.dll` | `ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6` |
| `lib/ghostty-vt.lib` | `718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227` |

```powershell
$native = (Resolve-Path "docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install").Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
```

普通测试 exe 目录无 DLL。Ghostty 专项夹具通过 test-only 路径加载固定绝对路径，断言实际后端为 Ghostty 且回退原因为 None。全量 feature-on 使用 `--include-ignored` 实际执行原有 ignore 项。

## 3. 实测结果

日志与退出码成对保存在 `target/t23-responder-20261206/`（`.log`、`.exit`）。所有 Cargo 命令均为 locked/offline。每行是独立运行的计数，不累加。

| 日志前缀 | 命令 | Exit | Passed / Failed / Ignored |
|---|---|---:|---|
| check-off-final | `cargo check -p codux-terminal-core --locked --offline` | 0 | — |
| check-on-final | `cargo check -p codux-terminal-core --locked --offline --features ghostty-vt` | 0 | — |
| test-off-final | `cargo test -p codux-terminal-core --locked --offline --lib` | 0 | 152 / 0 / 0 |
| test-on-final | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib -- --include-ignored` | 0 | 203 / 0 / 0 |
| responder-final | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib ghostty_responder -- --nocapture` | 0 | 15 / 0 / 0 |

默认全量维持 152；feature-on 从 188 增至 203。15 项专项中，7 项复用原断言、8 项新测试，均已运行，无新增 ignore/skip。check 开关均无 warning。专项过滤掉的 188 项在全量中已运行。

### 3.1 RED → GREEN

除 internal-red/green（过滤 `ghostty_responder_internal_clear_does_not_defer_events_to_live`）外，下表均使用 responder-final 的定向命令。源代码先加测试，再根据实测失败实现或修正。静默行为已有正确实现的测试保留为回归项。

| 日志前缀 | Exit | Passed / Failed / Ignored | 实测结论 |
|---|---:|---|---|
| red | 101 | 2 / 7 / 0 | responder、事件、配置颜色未接通 |
| green1 | 101 | 7 / 2 / 0 | native 回调、live/replay、BEL/OSC52、配置色彩已通；DA 和完整矩阵仍失败 |
| color-red | 101 | 7 / 2 / 0 | 分批 palette 和同批次延迟色彩差异，另有 DA/XTVERSION |
| green2 | 0 | 9 / 0 / 0 | DA/XTVERSION 与色彩应答对齐 |
| extended-red | 101 | 9 / 2 / 0 | origin CPR、DECRQM 默认/未知模式；replay 同步更新中的色彩应答泄漏到后续 live |
| extended-green | 0 | 11 / 0 / 0 | 纯元数据解析不跨 replay 延迟交付，修正 origin 与模式报告；20,000 查询限时测试通过 |
| lifecycle-red | 101 | 11 / 2 / 0 | urgency mode 同批次切换顺序、OSC52 空文本 |
| lifecycle-green | 0 | 13 / 0 / 0 | 修正模式查询边界和空文本；颜色 reset/clear 保留原合同 |
| whitelist-red | -1073741819 (0xC0000005) | 未完整运行 | XTWINOPS 字节不一致；新测试以 bool 读取 TEMP_FILE（实际 GhosttyString）导致测试进程异常退出。保留原日志；这是测试 getter 类型错误，不是通过证据 |
| whitelist-green | 0 | 14 / 0 / 0 | 按固定头文件纠正测试输出类型；size query 对齐，三种图片媒介禁用实测通过 |
| internal-red | 101 | 0 / 1 / 0 | incomplete replay OSC 后内部 clear 留下事件，下一次 live 才交付 |
| internal-green | 0 | 1 / 0 / 0 | 内部 feed 丢弃 effects，不向后续 live 泄漏 |
| responder-final | 0 | 15 / 0 / 0 | 最终完整专项复验 |

## 4. 应答对照（逐字节相等）

以实际 Alacritty 0.26.0 作为 oracle。测试 `ghostty_responder_exact_query_matrix` 对整个有序回复字节数组做等号断言；以下用 ESC、BEL、ST 表示控制字节（ST = ESC + 反斜杠）。完整样本及两端实际字符串在 responder-final.log。

| 查询 | Alacritty 现状 / Ghostty 最终交付（相同） |
|---|---|
| DSR 5 | ESC[0n |
| CPR 6，hi 后且跨 feed | ESC[1;3R |
| CPR origin、重复查询、私有 CPR | origin 样本 ESC[3;4R；多次查询按实际光标逐条回复，私有 CPR 静默 |
| DECRQM | bracketed paste：ESC[?2004;2$y / ESC[?2004;1$y；未知模式为 0；sync 2026 为 2；全部受支持私有模式默认值、普通 4/20、未知 2/47/69 与 Alacritty 相等；1042 初始/关/开分别为 1/2/1 |
| DA1 / DA2 / DA3 | ESC[?6c、ESC[>0;2600;1c、静默 |
| kitty 键盘 query/push/pop | ESC[?0u、ESC[?3u、ESC[?0u |
| XTVERSION | 静默（Alacritty 当前不应答；不透传 libghostty 名称） |
| OSC 10 / OSC 11 | 配置 12/34/56 → ESC]10;rgb:1212/3434/5656 BEL；ab/cd/ef → ESC]11;rgb:abab/cdcd/efef ST；未配置静默 |
| OSC 4 | 未设置和 reset 后静默；设置 index 2 后 ESC]4;2;rgb:1212/3434/5656 BEL；多 index/同批次设置与查询顺序逐字节相同 |
| XTWINOPS | 20×4、cell 10×20：ESC[4;80;200t、ESC[8;4;20t；16/19 静默 |
| OSC 52 读、标题报告 | 静默 |

## 5. 事件与生命周期

- 7 个复用夹具：CPR/mode/DA、replay stale CPR、配置颜色与 clear、未配置颜色、replay 色彩、baseline historical events、live event sink。
- 新增测试：完整查询矩阵；replay/split events；replay sync 跨 live end；20,000 查询 worker barrier；剪贴板文本含空值；配置颜色 reset/clear；native image media defaults；内部 clear 不泄漏事件。
- OSC 52 c/p/s 有效文本、空文本、BEL/ST、跨 feed、replay 与读拒绝对照。事件只在 live 交付，title 仍为屏幕状态。
- 20,000 条 replay DSR 和 20,000 条 live DSR（多于 64 KiB）经同一真实 worker，10 秒上限内完成 barrier，收到恰好 20,000 条 live 回复；未观察到重入、重复回复或死锁。结构上 C callback 不持外部锁、不调用 responder/sink/native write。
- T2.1 callback copy/panic、初始化失败、析构等测试及 T2.2 核心 fixture 均包含于 203 项全量。

## 6. 未做与待测试

- Linux Debian 10 基线、完整 agent 链接与运行，macOS 两架构原生运行和可信 XCFramework：待用户安排环境后测试，非通过。
- T2.4 完整 keyframe/baseline/跨引擎恢复、T2.5 OSC133/1337、T2.6 实际语料差分及合同违反清零、T2.7 真实 ConPTY/resize 专项：仍待各自验收。本轮的 baseline 事件夹具不等于 T2.4 完成，库级 responder 通过不等于真实 ConPTY 或产品测试通过。
- 真实新新/新旧设备互操作、适用平台/WSL 覆盖、产品构建/打包/发布准备继续按 Spec。性能与内存评估仍属后续门槛。
- G8、Phase 2 仍开放。Windows 环境测试完毕后的用户条件性发布决策不等于本轮完成全部测试，实际发布执行仍需独立确认。本轮未提交、未推送、未发布。