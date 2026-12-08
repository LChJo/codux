# T2.4 keyframe/baseline 与恢复（Windows）

## 1. 结论

2026-12-06（本地 12-07），Windows 核心范围通过。Alacritty 仍是默认引擎，`ghostty-vt` 默认关闭。

在 T2.3 的代码上实施。本次复用 8 项原恢复夹具，增加 5 项恢复专项，共 13 项通过。默认全量 152 项、开启 feature 全量 216 项通过，均无失败或忽略。原 alt-screen resize、keyframe 样式和 responder/replay 断言也在全量中通过。

此结论只覆盖 T2.4 的核心恢复合同。它不证明跨设备历史完整恢复，不关闭 G8、G9 或 Phase 2，也不构成发布授权。

## 2. 实现

- FFI：复用固定 1.0.2 的 grid-ref、cell、row API，增加 full-screen 坐标读取（包括 scrollback）。读取不变更 viewport，不保存 native grid reference。
- Ghostty 引擎：按保留窗口和行数预算逆序选择整行，按原顺序编码。复用 Codux 样式 SGR、OSC 8、文本及宽字符表示。保留软换行，硬换行使用 CRLF；每行独立收尾样式和链接，字符预算不会截断 ANSI 序列或 UTF-8 字符。纯样式空格也保留在历史中。
- 可见 keyframe：worker 负责主/备用屏切换，不重复送入同一 DECSET/DECRST；重绘只影响活动网格，不把原画面推入 scrollback。完整替换仍清除历史，再安全 replay。
- wrapped rows：1.0.2 的公开 ABI 只提供读取。安装 baseline 时使用普通 ANSI 自动换行重绘逻辑行，恢复光标位置；不借助私有内存布局或 native snapshot。
- 主屏历史可以只读导出；备用屏沿用现有 raw replay 合同，native 保留隐藏主屏。隐藏主屏不可直接读取时返回 None，不能据此证明恢复。

恢复只使用现有 `TerminalScreenSnapshot`、Codex keyframe 与 compact ANSI。没有新增持久化、wire 字段、设置键、依赖、系统 PTY 或 native 材料。

## 3. 运行与结果

使用固定 G4 产物，不下载或重建。所有 Cargo 命令从仓库根执行，均为 locked/offline。

```powershell
$native = (Resolve-Path "docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install").Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
```

本机通过 `C:/Users/Bry/.cargo/bin/cargo.exe` 调用 Cargo。测试夹具从指定绝对路径加载 DLL，并断言实际引擎为 Ghostty、无回退原因。普通 `target/debug/deps` 中没有该 DLL。

日志和退出码成对保存在 `target/t24-keyframe-20261206/`，表中前缀对应 `.log`、`.exit` 文件。以下为最终代码实测，不累加中间运行。

| 日志前缀 | 命令 | Exit | Passed / Failed / Ignored |
|---|---|---:|---|
| check-off-final2 | `cargo check -p codux-terminal-core --locked --offline` | 0 | — |
| check-on-final2 | `cargo check -p codux-terminal-core --locked --offline --features ghostty-vt` | 0 | — |
| test-off-final2 | `cargo test -p codux-terminal-core --locked --offline` | 0 | 152 / 0 / 0（doc-tests 0 项） |
| test-on-final2 | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib -- --include-ignored` | 0 | 216 / 0 / 0 |
| recovery-final2 | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib ghostty_recovery -- --include-ignored` | 0 | 13 / 0 / 0 |
| lock-check | `git diff --exit-code -- Cargo.lock` | 0 | 无差异 |
| diff-check | `git diff --check` | 0 | — |

T2.3 基线为默认 152、feature-on 203。本次增加的 13 项全部执行，不新增 ignore/skip。

## 4. RED → GREEN

先移植原断言并增加跨引擎与安全边界测试，再实现。下面保留全部功能 RED 及随后通过的日志，未把编译失败当作功能 RED。

| 阶段 | RED 日志 / Exit | 实际失败 | GREEN 日志 / Exit |
|---|---|---|---|
| 历史导出、wrap 与跨引擎 | red / 101（6 passed、4 failed） | 历史为空、预算尾部缺失、完整 DTO wrap 不一致、截断合同失败 | green2 / 0（10 passed） |
| 可见替换和当前样式 | edge-red / 101（3 passed、1 failed） | 重复退出备用屏使当前背景样式丢失，与 Alacritty 不同 | edge-green / 0（12 passed） |
| 纯样式空格 | style-red / 101（0 passed、1 failed） | 历史行遗漏空格上的 OSC 8 及 SGR 58 色 | style-green / 0（13 passed） |
| 最终回归 | 以上 RED 均保留 | 无新增失败 | recovery-final2 / 0（13 passed） |

原恢复夹具中首次即通过的断言保留原样，包括完整 keyframe 清除旧 history、只换活动网格、主/备用屏切换和隐藏光标的后续擦除。扩展验证还比较了历史行本身、宽字边界、软换行和样式，而不仅是行数。

## 5. 跨引擎往返矩阵

`ghostty_recovery_cross_engine_roundtrip` 对以下每个方向进行完整 `TerminalScreenSnapshot` 相等断言，不是仅比较 data 或可见文本。

| 编码 → 解码 | 数据与操作 | 结果 |
|---|---|---|
| Alacritty → Ghostty | 主屏 keyframe，索引色、粗体、OSC 8、扩展下划线色、CJK/combining、隐藏光标、kitty、focus、paste、application cursor | PASS |
| Ghostty → Alacritty | 同上 | PASS |
| Alacritty → Ghostty | alt keyframe，鼠标拖动/SGR 模式，重建备用屏 | PASS |
| Ghostty → Alacritty | 同上 | PASS |
| Alacritty → Ghostty | parsed-history + keyframe + wrapped_rows，8×4 网格，逐个保留 offset 比较完整 DTO | PASS |
| Ghostty → Alacritty | 同上 | PASS |
| Ghostty → Ghostty | 原基线夹具：样式、soft wrap、宽字、combining，导出前后 host viewport 不变，逐 offset 比较 | PASS |
| Ghostty → Ghostty | 原预算夹具：0/3/20/96/4096 字符，12 行限制，保留尾部且后续正常文本可解析；alt baseline 不切换主屏 | PASS |

完整 DTO 断言覆盖当前测试数据的所有字段（包括空/default 字段）。独立 keyframe 沿用现有 ANSI 表达；软换行恢复依赖 baseline 的 `wrapped_rows`。未扩展 ANSI keyframe 以单独传输标题、非默认光标形状、prompt marks 或图片。它们不属于本次新增的跨引擎安装合同；T2.5、T2.6 继续验证相应字段与语料。

## 6. 历史证明与边界

- `primary_origin_complete` 对 Ghostty 保持 false。native 页裁剪不能证明保留历史的原点；当前可读行内容不等于绝对行身份。
- `line_limit_truncated` 反映当前 native 保留网格中被设置上限或行预算省略的行，`char_limit_truncated` 反映字符预算未容纳完整行。两者为 false 不代表已证明历史原点。已经被 native 整页淘汰的行不能计为已恢复。
- 不改变 500/2000/200k 策略，不新增输出或输入历史落盘。未证明、缺失或不匹配的证明仍按既有 T3.6 安全拒绝合同处理。本次不修改该安装/协商路径，不用文本匹配推断绝对行身份。
- 没有提供 Ghostty 隐藏主屏的历史证明或选择范围映射。备用屏退出后的可见主屏由 native 自身保持；隐藏历史不可读的场景继续安全拒绝。对于超留存及 reflow，未承诺完整历史。

## 7. 后续及回滚

| 项目 | 状态 |
|---|---|
| T2.5 | 未做：OSC 133/1337、prompt_marks、图片与预算专题 |
| T2.6 | 未做：真实语料差分、整页裁剪分类、合同违反项清零 |
| T2.7 | 未做：真实 ConPTY/resize、旧 Win10、vim/tmux/PowerShell |
| Linux / Debian 10 | 待测试：开关 check、native 运行、完整 agent 链接及基线 |
| macOS arm64 / x86_64 | 待测试：可信 XCFramework、双架构链接和原生运行 |
| 真实新新/新旧设备互操作及适用平台/WSL | 待用户安排环境后重启测试 |

其他平台没有执行测试，不计为通过。未运行 WSL，未提交、推送或发布。关闭 `ghostty-vt` 即回到默认 Alacritty。发布仍需实际 Windows 产品测试和独立发布确认。
