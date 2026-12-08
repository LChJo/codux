# T2.5 OSC 133 / OSC 1337 共享拦截（Windows）

## 1. 结论

2026-12-07（UTC 12-06），Windows 核心验收通过。Alacritty 仍为默认后端，Ghostty 仍为默认关闭的实验后端。依据 [D9/U7](design.md)、[T2.3](phase2-responder-events.md) 和 [T2.4](phase2-keyframe-recovery.md) 实施。复用 2 项原夹具，新增 5 项 Ghostty 回归。

## 2. 实现与合同

共享拦截已在 screen worker 中，不需要重复实现。Ghostty 的 `cursor_buffer_position` 原来只返回活动屏行号。滚动后，prompt mark 和图片锚点均错位。现改为对外可见的保留历史行数加活动屏光标行，与视口滚动位置无关。列号不变。

- OSC 133;A：沿用共享的跨 chunk carry、记录时绝对缓冲行、连续相同行去重、快照范围过滤和最近 500 条预算。
- OSC 1337;File：沿用共享的 base64 解码、图片尺寸读取、cell 跨度、行预留和视口相交计算。图片 payload 不进入 VT parser。仅接受 inline=1，拒绝非内联下载。最近图片优先，最多 32 张、64 MiB 解码数据；保留 32 MiB encoded capture 上限。
- Native semantic prompt 不作为 Codux prompt_marks 的来源，生产回调白名单不变。Kitty graphics 不接入渲染。
- 不开启图片 file、temporary file、shared memory 三种 native medium。测试通过固定库 getter 读取实际关闭状态。

Alacritty 和共享拦截代码未修改。记录坐标仍是原合同的“记录时保留缓冲区绝对行”。历史开始丢弃旧行后，不声称永久全局行 ID 或跨引擎精确留存一致；整页裁剪差异由 T2.6 验收。

## 3. U7 同语料差分

`ghostty_interception_prompt_cap_and_native_semantics` 把同一组 505 行 shell 语料送给 Alacritty、共享拦截下的 Ghostty 和直接使用固定 DLL 的 CoreTerminal。每行包含 OSC 133 A/B/C/D、可见 prompt 命令及 CRLF。交替使用 BEL 和跨 chunk 的 ST；历史上限为 1,000 行，避免本试验出现历史裁剪。

使用测试专用 FFI 读取完整 native screen 的 `GHOSTTY_ROW_DATA_SEMANTIC_PROMPT`，仅收集 `GHOSTTY_ROW_SEMANTIC_PROMPT`（primary）行。

| 对照 | 实际行集合 | 数量 |
|---|---|---:|
| libghostty 1.0.2 原生 primary prompt 行 | 0–504 | 505 |
| Alacritty 共享拦截 prompt_marks | 5–504 | 500 |
| Ghostty 共享拦截 prompt_marks（修正后） | 5–504 | 500 |

native 行记录可以超过 500 条，不直接满足 Codux 合同。共享拦截下两引擎 total_lines 和 prompt_marks 均相等；滚动视口后坐标不变，clear 后为空。额外测试验证非底部视口记录 marker，以及备用屏不计主屏历史。原三标记夹具得到 [0, 2, 13]。

**U7 选择：保留共享拦截。** 本轮证明 native primary 行集合与完整合同不等价；不以此推断所有 native semantic prompt 语义或所有 reflow 情形。不引入 native prompt 回调。

## 4. RED → GREEN

所有 Cargo 命令均在仓库根运行，使用 `--locked --offline`。日志和退出码位于 `target/t25-interception-20261206/`，表中前缀对应同名 .log 和 .exit。

| 前缀 | Exit | Passed / Failed / Ignored | 结果 |
|---|---:|---|---|
| red | 101 | 1 / 3 / 0 | 原 OSC 133 滚动后为 [0, 2, 5]（期望 [0, 2, 13]）；505 行差分只得到 [0, 1, 2, 3, 4, 5]；滚动后图片 row=-1（期望 3）。原未滚动图片夹具已通过 |
| green | 0 | 4 / 0 / 0 | 仅修正 Ghostty 光标缓冲行坐标，同命令复验通过 |
| extended | 0 | 7 / 0 / 0 | 扩展预算、外部图片 medium 默认值、视口及备用屏测试；已有行为首次即通过 |
| focused-final | 0 | 7 / 0 / 0 | 最终定向复验 |

RED 和 GREEN 均使用以下命令。扩展测试不伪造 RED。

```powershell
cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib ghostty_interception -- --include-ignored --nocapture
```

| 测试后缀（ghostty_interception_） | 核验 |
|---|---|
| osc133_prompt_marks_record_absolute_lines_across_chunks | 原夹具、分块、滚动、绝对行 |
| osc1337_inline_images_anchor_to_grid_and_reserve_rows | 原夹具、分块、1×1 图片、行预留、payload 不显示 |
| prompt_cap_and_native_semantics | 505 行三方差分、cap 500、滚动不变、clear |
| images_scrolled_anchor_and_count_budget | 逐字节分块包括 split ST，滚动后的 row/col/2×2 跨度、解码字节、拒绝下载；遍历所有保留视口，验证 33 张中只留下 ID 1–32；两引擎最终快照相等 |
| image_byte_budget | 实际 Ghostty worker 复用共享存储预算，16 MiB × 4 恰好 64 MiB，加入第 5 条逐出最旧；共享 backing data 验证按解码字节计量，不是大图片解码压力测试 |
| native_image_media_disabled | native getter 验证 file=false、temporary file 目录为空、shared memory=false |
| marks_ignore_viewport_offset_and_alt_history | 非底部视口记录绝对行、备用屏坐标不受主屏历史影响 |

## 5. Windows 全量验证

固定材料沿用 G4，未下载、重建或启动 WSL。DLL 与 import library 的 SHA-256 重算匹配 T2.2，见 native-hashes.log/exit。

- DLL：`ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6`
- import library：`718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227`

```powershell
$native = (Resolve-Path "docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install").Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
```

本机通过 `C:/Users/Bry/.cargo/bin/cargo.exe` 调用 Cargo。Ghostty screen 夹具从绝对路径加载，断言实际后端为 Ghostty 且无回退原因。普通测试 exe 目录无 DLL（test-exe-dir.log/exit）。

| 日志前缀 | 命令 | Exit | Passed / Failed / Ignored |
|---|---|---:|---|
| check-off | `cargo check -p codux-terminal-core --locked --offline` | 0 | — |
| check-on | `cargo check -p codux-terminal-core --locked --offline --features ghostty-vt` | 0 | — |
| test-off | `cargo test -p codux-terminal-core --locked --offline` | 0 | 152 / 0 / 0（doc-tests 0 项） |
| test-on | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib -- --include-ignored` | 0 | 223 / 0 / 0 |
| focused-final | §4 定向命令 | 0 | 7 / 0 / 0 |
| lock-check | `git diff --exit-code -- Cargo.lock` | 0 | 无差异 |
| diff-check | `git diff --check` | 0 | — |

默认基线保持 152 项；feature-on 从 T2.4 的 216 项增至 223 项。没有新增 ignore 或 skip。
注释整理后，用相同全量命令再次运行，test-off-final 和 test-on-final 的退出码、计数均不变。

## 6. 未做与待测试

- T2.6：真实语料、整页裁剪差异分类、合同违反清零及可接受差异评审。
- T2.7：真实 ConPTY 与 resize 专项（含适用 Windows 版本）。
- Linux/macOS：源码同步，check、native 链接和运行待测试。Debian 10 与完整 agent 链接、macOS 双架构及可信 XCFramework、真实新新/新旧设备互操作及适用平台/WSL 覆盖，均保留待测试缺口，不计通过。

没有修改 Cargo.lock、依赖版本、系统 PTY、协议 DTO 或设置键。未提交、推送或发布。回滚只需关闭 `ghostty-vt`（默认关闭）。G8、G9、Phase 2 及发布执行确认保持开放。本次验收不构成发布授权。
