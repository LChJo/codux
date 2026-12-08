# T2.2 GhosttyEngine 核心实施与验证

日期：2026-12-06。Windows x86_64 MSVC 核心验收通过，Linux 和 macOS 待测试。本轮完成 T2.2。Alacritty 仍为默认后端，Ghostty 仍为默认关闭的实验后端。

依据：[实施任务](tasks.md)、[设计](design.md) D6/D7/D8、[T2.1 FFI 层](phase2-ffi-layer.md)、[T0.6 定案](phase0-route-decision.md)和[Windows 路线](phase0-windows-route.md)。

## 1. 实现

- `headless_screen.rs`：保留私有 `VtEngine` 和 screen worker。Ghostty 请求在 worker 内创建 native engine，并在构造返回前报告实际后端及回退原因。初始化失败只在首字节前回退；不修改保存偏好，不热切换已有实例。
- `headless_screen/ghostty_engine.rs`：实现 `advance`、resize、滚动视口和快照。每次 native feed 不超过 64 KiB。resize 沿用现有名义 cell 像素尺寸 10 × 20，不改变系统 PTY resize 路径。
- `ghostty_ffi/core.rs`：按固定 1.0.2 的 `terminal.h`、`grid_ref.h`、`point.h`、`screen.h`、`style.h` 和 `render.h` 声明 C ABI。读取实际 grid cell、style、grapheme、hyperlink、row wrap、cursor 和 DEC/kitty mode。render state 用于读取 cursor 形状。字符串和 grapheme 均复制到 Rust 所有的内存；grid ref 不在任何 terminal mutation 之后使用。
- `ghostty_ffi.rs` 和 `ghostty_ffi/native.rs`：扩展符号表，保留 T2.1 编译期、运行期版本校验，回调字节复制、panic 捕获和匹配析构。terminal 持有 API 的引用计数所有权，native 库的生命周期覆盖 terminal 和 render state。所有 engine handle 留在其 worker，仍不可跨线程移动或共享。macOS 静态符号表同步扩展（待测试）。
- `SCROLLBACK_MAX_LINES` 设置为 Codux 的配置值；正值下取消 native 默认 10,000 字节上限，以免提前截断行预算。零值额外以 `SCROLLBACK_MAX_BYTES=0` 禁用并清空历史。快照和视口对外限制为配置行数。Windows 在创建时设置 `RESIZE_PULL_SCROLLBACK=false`。
- 快照只返回现有 `TerminalScreenSnapshot`，不持久化或传输 native snapshot 字节。复用现有 Codux 快照 ANSI 生成函数，保持数据表达一致。终端输出的背景色擦除单元从 packed cell 的颜色字段读取；宽字符尾单元不重复输出，光标落在尾单元时映射到前导列。

初始化错误归一为明确的 `ghostty-init-failed: ...`：缺库、缺符号、ABI 不符、初始化及 native 操作失败。feature 关闭时保持 `backend-unavailable`。运行中 native 操作失败或 VT semantic failure 由 worker 错误路径报告并停止，不重放字节到 Alacritty。此边界依赖可信且遵守 ABI 的 native 库，不声称能隔离任意 native 崩溃。

T2.3 的 responder、事件和查询色彩没有接入。当前 native WRITE_PTY 使用丢弃回复的回调，绝不向 PTY 回写。T2.4 尚未实现完整 parsed-history、wrapped-row restore、隐藏 primary、历史完整性证明和 keyframe/baseline 安装合同。未证明的 origin 一律为 false，历史导出标记截断，选择范围暂不提供。T2.5 共享拦截层保持原状，本轮未验证其在 Ghostty 上的专门合同。

## 2. Windows 环境及材料

Rust/Cargo 1.97.0，host 为 `x86_64-pc-windows-msvc`。在仓库根执行。复用原 G4 产物，不下载、不重建 native，不启动 WSL。

| 文件 | 重算 SHA-256 |
|---|---|
| `bin/ghostty-vt.dll` | `ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6` |
| `lib/ghostty-vt.lib` | `718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227` |

两者与指定哈希一致。隔离部署复制件的 DLL 哈希也一致，见 `native-hashes.log`。采用 T2.1 显式绝对路径加载方式，不将 import library 作为无条件导入项。

```powershell
$native = (Resolve-Path "docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install").Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
```

普通 Cargo 测试 exe 目录不放 DLL。Ghostty 核心夹具使用 test-only 构造入口，从上述绝对路径加载；断言实际后端为 Ghostty 且无回退原因。T2.1 的缺库 fixture 继续走正式 facade。原有 2 项 ignore 均通过 `--include-ignored` 实际运行。本轮无新增 ignore 或 skip。

## 3. 验证证据

原始日志与退出码位于 `target/t22-engine-20261206/`，每条命令有同名前缀的 `.log` 和 `.exit`。计数按每次运行独立记录，不累加。

### 3.1 最终命令

| 前缀 | 命令 | Exit | Passed / Failed / Ignored |
|---|---|---:|---|
| check-off | `cargo check -p codux-terminal-core --locked --offline` | 0 | 不适用 |
| check-on | `cargo check -p codux-terminal-core --locked --offline --features ghostty-vt` | 0 | 不适用 |
| test-off | `cargo test -p codux-terminal-core --locked --offline --lib` | 0 | 152 / 0 / 0 |
| test-on | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib -- --include-ignored` | 0 | 188 / 0 / 0 |
| green-final | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib ghostty_core -- --include-ignored` | 0 | 31 / 0 / 0 |

默认全量与 T2.1 基线 152/152 相同；feature-on 基线 157 加 31 项，实际 188/188。其中 24 项直接复用原内嵌 VT 夹具的断言，另有 7 项 native 配置、快照比较、边界 feed、留存上限、cursor/mode、清理及部署测试。

### 3.2 RED 与同命令复验

下表均使用 §3.1 的 `green-final` 定向 Cargo 命令。测试代码先于对应行为的实现或修正。

| 前缀 | Exit | Passed / Failed / Ignored | 结果 |
|---|---:|---|---|
| red | 101 | 未运行 | 缺 Ghostty 构造入口，E0599 编译失败 |
| green1 | 0 | 2 / 0 / 0 | 实现 native engine 后，初始快照、feed、resize 和滚动通过 |
| fixtures-red | 101 | 未运行 | 缺 native 像素尺寸及行上限读取方法，E0599 |
| fixtures-run1 | 101 | 23 / 4 / 0 | clear_keep_prompt、滚动到底、光标可见性、像素滚动 RED |
| fixtures-run2 | 0 | 27 / 0 / 0 | 底部用 native BOTTOM 模式，保留 prompt 行后通过原断言 |
| extra-red | 101 | 28 / 2 / 0 | packed 背景色未映射；超留存精确 ring 假设失败 |
| extra-green1 | 101 | 28 / 2 / 0 | 背景色已修正；宽字尾光标与 native 整页裁剪仍有差异 |
| extra-green2 | 0 | 30 / 0 / 0 | 修正 cursor 前导列；按已固定 native 行上限合同独立核验留存及同一视口 |
| clear-red | 0 | 31 / 0 / 0 | 新增部分 OSC 后 clear 的比较测试，已有行为通过，无 RED |
| green-final | 0 | 31 / 0 / 0 | 最终复验 |

原 Alacritty 断言保留。新增的超留存测试首轮把设置 500 行误当作 native 必定保留 500 行，原失败完整留存。在固定源码 `PageList.zig` 的测试 `PageList max lines does not round larger limits` 中，整页裁剪明确允许实际留存少于上限。最终测试单独断言 native 配置与对外上限，并比较相同留存视口的实际内容、ANSI、换行和 cursor。没有人为填充行或伪造 total_lines。

### 3.3 正式 facade 的隔离部署

从 `target/debug/deps/codux_terminal_core-0629df1597e9cacc.exe`（test-on 日志所示）复制同一测试 exe 至 `target/t22-engine-20261206/deploy-final/t22-tests.exe`。先不放 DLL，后仅复制指定固定 DLL。执行：

```powershell
$test = "ghostty_ffi::tests::ghostty_core_deployed_windows_facade"
$env:CODUX_T22_EXPECT_DEPLOYED = "0"
& target/t22-engine-20261206/deploy-final/t22-tests.exe --exact $test
Copy-Item "$native/bin/ghostty-vt.dll" target/t22-engine-20261206/deploy-final/ghostty-vt.dll
$env:CODUX_T22_EXPECT_DEPLOYED = "1"
& target/t22-engine-20261206/deploy-final/t22-tests.exe --exact $test
```

| 前缀 | Exit | Passed / Failed / Ignored | 实际结果 |
|---|---:|---|---|
| deploy-missing | 0 | 1 / 0 / 0 | Alacritty，`ghostty-init-failed: native library unavailable` |
| deploy-present | 0 | 1 / 0 / 0 | Ghostty，capability 可用、回退原因为 None |

两场景都从正式 `new_with_backend` 入口创建 screen，验证保存偏好始终序列化为 `"ghostty"`。普通 replay 和 live 输出的快照与显式 Alacritty 相同。T2.1 的缺符号、版本不符、回调复制、panic 与正常/失败析构测试均包含在 188 项全量测试内。

## 4. 快照字段核验矩阵

比较使用真实固定 DLL。完整 DTO 相等断言覆盖常规输入，保留原夹具各自的字段断言。

| 字段或行为 | 证据和结论 |
|---|---|
| cols、rows、data | 普通文本、清屏和 cursor 移动；小尺寸、resize 突发、alt-screen resize；现有 ANSI 输出一致 |
| cell row、col、text、width | CJK 双宽与 combining grapheme、宽字尾 spacer 省略，逐字段相等 |
| fg、bg | 默认语义色、ANSI 索引、RGB、packed 背景色擦除；同一视口逐字段相等 |
| bold、dim、italic、inverse、hidden、strikeout | 常规 SGR 差分与样式映射；逐字段相等 |
| underline、underline_color | SGR 4:2/3/4/5、58 RGB 和索引色，原 underline 夹具及完整快照比较通过 |
| link | OSC 8 原 URI、BEL/ST、含 & 和百分号的目标，原 2 个夹具通过 |
| cursor row、col、visible、shape | block、beam、underline、隐藏、宽字尾归一、滚出视口；完整 DTO 比较及原夹具通过 |
| input_mode、application_cursor | DEC cursor、alternate screen/scroll、bracketed paste、focus、mouse tracking/drag/motion/UTF8/SGR、kitty flags push/pop；完整 DTO 比较通过 |
| title | OSC 0/2 实时和 replay；原夹具通过 |
| wrapped_rows | soft wrap、正常行与 overscan；逐字段比较及原夹具通过 |
| total_lines、display_offset | 普通短历史与滚动、绝对 offset、动态缩小、零上限；上限行为通过。整页裁剪导致的实际留存差异见下文 |
| margin_rows、margin_rows_below、scroll_pixel_offset | 原 overscan/只读 viewport/小数滚动夹具通过；常规快照零 margin |
| include_data=false | cursor 与 mode 测试比较无 ANSI data 的完整 DTO |
| prompt_marks、images | 常规无拦截输入下均为空；OSC 133/1337 专项归 T2.5，未宣称通过 |
| 64 KiB feed | 跨分块 UTF-8 字节、后续 clear 和 resize；实际 Ghostty 与 Alacritty 快照一致 |
| native resize 与 cap | 20×4 → 25×5，像素 200×80 → 250×100；读取 SCROLLBACK_MAX_LINES 100 → 2；Windows 扩大 active area 不拉回 scrollback，native 专项通过 |

**留存差异**：在 80×4、设置 500 行、输入 600 行的 RED 中，native 实际保留 24 行历史，Alacritty 为 500 行。libghostty 1.0.2 使用整页裁剪，实际留存可少于设置值；其最小页粒度也可能保留超过小上限的物理行。本实现不会让普通视口访问超过设置值的历史，total_lines 如实报告对外可见窗口。相同 offset 的留存内容与 Codux ANSI 表达通过比较。零值清除历史、重新启用后再滚动通过。物理页开销、极端留存差分及调高非零上限后的历史行为留待 T2.6/T4.3，当前不作跨引擎完整留存保证。

本轮使用的 24 个原夹具名称可在 `headless_screen.rs` 的 `ghostty_core_*` 测试入口确认。部分既有样式夹具自带简单 ANSI replay 断言，仍原样执行；这并不包含完整 keyframe/baseline 恢复专项。

## 5. 未做与待测试

| 项目 | 状态 |
|---|---|
| T2.3 | 未做：WRITE_PTY 到 responder 逐条对照、事件、动态色彩、replay 专项 |
| T2.4 | 未做：完整 keyframe/baseline、跨引擎往返、parsed-history 与隐藏 primary、历史完整性及恢复 |
| T2.5 | 未做：OSC 133/1337 拦截专项、prompt_marks 与图片坐标及预算合同 |
| T2.6 | 未做：真实语料及差分、原始留存差异分类 |
| T2.7 | 未做：真实 ConPTY / 老 Win10 回退及 vim/tmux/PowerShell resize |
| Linux x86_64 | 待测试：feature 开关 check、native 加载和全部核心夹具；Debian 10 与完整 agent 链接仍属 G3 |
| macOS arm64、x86_64 | 待测试：可信 XCFramework 核验、双架构静态链接、原生运行和 fixture；签名/公证仍属 G5/T4.4 |
| 其他环境 | 待测试：真实新新/新旧设备互操作、适用平台与 WSL 覆盖；按 v16 决策安排环境后重启 |

没有运行 Linux 或 macOS Cargo 检查、链接或 native 测试，不计为通过。原 responder、baseline、拦截等专项断言保留并在默认 Alacritty 全量中通过，Ghostty 专项按上述任务继续。G3、G5、G8、G9、Phase 2/3/4/5 仍开放。

## 6. 回滚

关闭 `ghostty-vt` feature（默认），Ghostty FFI 和 engine 不参与编译，新建终端全部使用 Alacritty。用户设置仍可保留 Ghostty 偏好，选择 Alacritty 只影响随后创建的实例。没有修改系统 PTY、DTO、设置键、Rust 依赖或 Cargo.lock。没有提交、推送或发布。本次验收不构成发布授权；Windows 产品测试及 T5.1 的实际发布确认仍按 Spec 执行。
