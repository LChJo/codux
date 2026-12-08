# T2.6 留存合同修复与复验（Windows）

日期：2026-12-07。范围：固定 libghostty-vt 1.0.2、Windows x64、本地离线测试。**T2.6 不勾选；留存合同违反未清零。**

独立评审结果：REJECTED（`work_result:partner_run:action_90accab2-df8f-4d5e-b3a9-3c5eeb895803:COMPLETED`）。本报告说明后继实测与修复，不代替独立复审。

## 1. 分类结论

| 项 | 实测与处置 | 状态 |
|---|---|---|
| A1 | Native key 34 不限字节，35 为 500；80 列实际整页 573 行，500 档仍实留 24 行；2,000 档实留 1,451 行 | 配置校验加固；500 行档合同违反开放 |
| A2 | Windows 禁止增长时拉回历史，中间态不同、收敛后内容一致 | 按独立评审接受，附原报告记录 |
| A3 | 复杂 emoji 国旗宽度不同，光标列 22/24 | 开放差异，不归类为可接受 |
| V1 | 普通硬换行历史降低 cap 后再调高，不重现；备用屏、同 chunk 切换通过 | 已定向修复 |
| V2 | 跨裁剪边界软换行扩宽后，OLD 重现；两条原严格测试保留 | 合同违反，RED |
| P1-2 | 新 Ghostty pane 曾静默接受短于宿主的历史；现在候选完整导出不匹配时拒绝 | 安全拒绝通过；长历史完整恢复仍有缺口 |

依据：[差分报告](phase2-corpus-diff.md)、[Spec](specs/terminal-vt-backend/spec.md)、[D8/D9](design.md)、[任务](tasks.md)、[缺口台账](implementation-gaps.md)。

## 2. A1：有效上限和实际页跨度

### 2.1 固定材料

沿用 T2.6 原报告的 Windows 受控复现目录 `poc-windows/reproduction-20261206/install`，DLL SHA-256 为 `ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6`。版本为 vt-1.0.2，commit `573c4a21e02311ae87844af26b6a7a179f82858e`。原 `poc-windows/build/install` DLL 的 hash 为 `915fa8dfa5e88466d760589b4f714553981d0a2592ab3280366d2059b229815e`，两份是已有固定产物，不是本轮下载或重建。为保持原 T2.6 实测的 DLL 字节不变，选择同一受控复现产物。没有替换任何原始 DLL 或源码。

固定头文件 `terminal.h` 中 option 28/29 对应 MAX_BYTES/MAX_LINES；data key 34/35 对应实际显式 byte/line cap。固定源码 `src/terminal/c/terminal.zig` 的 get 实现遇到不限值（usize::MAX）返回 `GHOSTTY_NO_VALUE = -4`，输出缓冲未写入，因此下表中的初始缓冲 0 **不是 byte cap=0**。

| 阶段 | key 34 status / 输出缓冲 | key 35 status / 值 |
|---|---|---|
| 构造 80×4、cap=500 | -4 / 0，表示无限 | 0 / 500 |
| resize 80×5 | -4 / 0，表示无限 | 0 / 500 |
| resize 80×4 | -4 / 0，表示无限 | 0 / 500 |

RED 日志 `native-red.log` 说明原初始化和 resize 没有恢复默认 10,000 byte cap。原生直写 600 条编号行，实留 24 行，严格下限失败。诊断 `native-probe2.log`：即使 byte cap 显式设为 1,000,000 或 10,000,000，key 34 正确读回、key 35 仍为 500，实留仍是 24 行。保持不限字节、把 native line cap 临时设为 2,000，则同一 600 行负载实留 597 行。诊断只在测试端创建隔离 native 实例，未改变生产留存设置。

### 2.2 真实页粒度与 oracle

前轮评审把 24 行推定为一页。本轮没有沿用该推断。固定公共 `grid_ref.h` 的 `GhosttyGridRef.node` 是只读的内部存储页标识；只在同一未变更网格上比较其同一性，不解引用、不跨 mutation 保留引用。原生测试写入 576 条硬换行后，历史 573 行，从 screen 第 573 行起页标识改变。随后写至 600 条，未裁剪理论历史 597 行，实际 24 行，差值恰好 573 行。

固定 `page.zig` 标准容量起始 215×215，`PageList.zig::initialCapacity(cols)` 随列数重新 fitting；`Limits.minMaxLines` 把物理行限制的最小值抬到一个标准页。`Limits.enforce` 只能删除不与活动区交叠的整页。因此 500 行低于 80 列实测一页 573 行，即使显式 cap 正确，仍会在整页驱逐时严重下冲。24 行是剩余尾部，不是一个 24 行标准页。

对于大于页跨度的 cap，严格下限为 `cap - page_rows + 1`。用 80×4、cap=2,000、2,600 条编号行实测：页跨度 573，最低留存 1,428，原生实留 1,451，通过。对于 cap=500，500 - 573 + 1 = -72，无有效正下限。不能用它或 1..=500 作验收条件。小于一个实际页的 500 档采用保守严格判据：暴露的历史应达到配置 500 行，实际 24，仍失败。这个判据是防止将接近空历史当作通过的本轮门槛，不宣称 native 文档承诺精确环形容量。

A1 的 476 行损失在实测一页以内，但页比整个设置档还大，不能从该界限推导出有效 500 行留存。固定 ABI 没有调整 page 容量或精确裁剪页内历史的公开接口。简单重应用同样的 MAX_LINES/MAX_BYTES 不改变这次下冲；把 native cap 任意扩大则增加物理留存并加剧 V2 的旧内容重现风险，改变留存资源合同。未经证明的页预算扩张、私有内存操作和换库方案均不在本轮采用。A1 继续按合同违反登记。

### 2.3 代码变更

- `ghostty_ffi/core.rs`：保存期望的 scrollback_lines；设置后读回两个 data key 并返回不匹配错误；构造中 resize 同样经过验证。每次 resize 后核验，若值改变则重应用，再核验。不限值按 NO_VALUE 判断，不把未写入的 0 当成零上限。构造/resize 实测键值都正确；测试还模拟 byte cap 被改为 10,000，resize 后验证重新恢复期望值。
- `ghostty_ffi/core.rs` 测试：新增 `ghostty_core_native_retention_limits` 和 `ghostty_core_native_large_cap_page_retention`，通过公开 GridRef 测页。前者保留 500 行档 RED，后者以实际页粒度下限通过。
- `headless_screen/corpus_tests.rs` 和 `headless_screen.rs`：废除原过宽 oracle；500 档要求有效留存 500，并保留共同尾部、对应快照、offset、overscan、零 cap 及恢复新输出断言。原语料共同尾部仍相等，但完整历史不等。

没有改变 Alacritty 路径、系统 PTY、feature 默认、设置键、依赖、ABI pin 或 500/2000/200k 上限策略。

## 3. V2：跨边界软换行

原 `ghostty_corpus_clipped_wrap_reflow`、`ghostty_corpus_user_cap_wrap_reflow` 未减弱或删除断言。最终 feature-on 日志中，8→16 列时 OLD22222KEEP3333 进入历史；8→80 列时曾裁剪 OLD 进入活动网格。真实可配置 500→200→500 档在 8→16 列后，Alacritty (OLD, KEEP)=(0, 204)，Ghostty=(1, 204)。

当前固定 ABI 的 tracked ref 只跟随坐标，不能删除页内已裁剪软换行前缀。盲目隐藏活动 cell 会吞掉后续真实输入。清空整个历史会丢弃 KEEP，禁止正常 resize 则破坏 ConPTY/终端布局合同。没有找到能同时保留合法历史、活动网格、模式和输入坐标的公开 ABI 安全修复。因此保留两条 RED，V2 不关闭。V1 原普通硬换行、备用屏、同块切换断言继续通过。

## 4. P1-2：Ghostty 客户端恢复

原 `apply_hosted_baseline` 比较旧 pane 自身的历史行数，未证明候选保留宿主完整历史。新增桌面测试 `hosted_ghostty_client_rejects_truncated_long_history`：80×4、Alacritty 宿主 cap=1,000，600 条硬换行产生 597 行历史，带完整 origin proof、无预算截断；实际 Ghostty 客户端 cap=500。空 pane 的旧历史为 0，原行为返回 Ok，RED 测试失败（`desktop-red.log` exit 101）。

修复只在 Ghostty 客户端候选上新增收口检查。候选实际 backend 必须与现有 screen 相同；通过原 200,000 字符、2,000 行预算重新导出完整 canonical baseline，行/字符截断标记必须为 false，且导出与宿主输入逐字节一致。若不满足，返回明确错误 `Host baseline history cannot be retained exactly by Ghostty`，不安装候选。保留原 T3.6 proof、旧历史逐行位置比较及事务锁。不通过文本猜测对齐，不新增任何输出或输入历史落盘。

最终测试包含：

- 新 Ghostty pane：不接受宿主 597 行长历史；画面不变。
- 已有 Ghostty pane：有本地历史和 offset=3，新 baseline 被拒绝，原画面与 primary_history 不变。
- `hosted_ghostty_client_accepts_exact_short_history`：40 条短输入的未截断宿主 baseline，可完整恢复，快照/primary_history 与宿主一致。
- 两种恢复均不向 PTY 写入历史查询应答。测试显式设置 `CODUX_T26_EXPECT_GHOSTTY=1` 防止 native 缺库回退后误计通过；feature-off 默认回归保持 fallback 行为。

安全拒绝只能保证失败不污染 pane，不是长历史恢复一致性验收。复杂 emoji 的 canonical 导出可能不一致，也可能拒绝恢复。Ghostty 宿主 origin proof 仍保守为 false。旧端、缺证明、预算截断、不匹配的既有安全拒绝合同不变。

## 5. A3：开放语义差异

复杂 emoji 用例含 ZWJ、国旗、VS16 和肤色组合。源记录中，两引擎字串完整、无 cell 重叠，但 regional indicator 宽度为 1/2，最终光标列 22/24，cells 与 ANSI data 不同。TUI 表格边框、光标定位、覆盖删除和跨后端 reflow/恢复位置可能不同。现有单行 fixture 的字符完整不能证明共同几何合同。保持开放，不以默认接受代替用户或 Spec 决策。

## 6. Windows 验证

全部 Cargo 命令含 `--locked --offline`。日志及实测退出码成对保存在 `target/t26-retention-fix/`，以下不累加中间结果。执行入口：

~~~powershell
$native = (Resolve-Path "docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install").Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
$cargo = "C:/Users/Bry/.cargo/bin/cargo.exe"
& $cargo test -p codux-terminal-core --locked --offline --features ghostty-vt -- --include-ignored --nocapture
& $cargo test -p codux-terminal-core --locked --offline
# Desktop native 测试需要同目录 DLL；仅在测试目录临时布置固定 DLL。
Copy-Item "$native/bin/ghostty-vt.dll" target/debug/deps/ghostty-vt.dll
$env:CODUX_T26_EXPECT_GHOSTTY = "1"
& $cargo test -p codux --bin codux --locked --offline --features codux-terminal-core/ghostty-vt terminal::tests::output_protocol:: -- --nocapture
# 清理本轮测试复制件后，执行默认套件。
Remove-Item -LiteralPath "target/debug/deps/ghostty-vt.dll"
Remove-Item Env:CODUX_T26_EXPECT_GHOSTTY
& $cargo test -p codux --bin codux --locked --offline
& $cargo test -p codux-terminal-pty --locked --offline --features ghostty-vt powershell_conpty_resize -- --nocapture
~~~

| 日志前缀 | Exit | Passed / Failed / Ignored | 说明 |
|---|---:|---|---|
| native-red | 101 | 0 / 1 / 0 | key 值正确，但 24 行不达旧假设下限 |
| native-probe、native-probe2、native-probe3 | 各 101 | 各 0 / 1 / 0 | 诊断保留；测试仍有严格失败 |
| desktop-red | 101 | 0 / 1 / 0 | 新 pane 静默接受宿主长历史 |
| desktop-on | 101 | 336 / 4 / 0 | 中间全量 feature-on + DLL；P1-2 已通过，4 个既有 UI/设置/lifecycle 夹具断言 feature-off 不可用态，在实际启用时失败，不改动或忽略这些夹具 |
| core-on-final / core-on-final2 | 各 101 | 各 231 / 5 / 0 | 236 项，3 条 A1 RED、2 条 V2 RED；新增大 cap 页下限通过 |
| core-off-final | 0 | 152 / 0 / 0 | 默认全量，doc-tests 0 项 |
| desktop-on-focused-final | 0 | 23 / 0 / 0 | 实际 Ghostty 的 output_protocol 全套及两项新增测试，318 项过滤 |
| desktop-off-final | 0 | 341 / 0 / 0 | 默认桌面 binary 全量 |
| pty-resize | 0 | 1 / 0 / 0 | vendored ConPTY 双引擎、各 37 次 resize，40 条历史哨兵完整，正常清理 |

feature-on full 的 4 项桌面中间失败分别是 `terminal_vt_backend_ui_states`、`terminal_vt_backend_action_headless`、`terminal_vt_backend_ui_native_window`、`terminal_vt_lifecycle_native`；日志保留。仅与本次 desktop 修复相关的实际 feature-on output_protocol 套件全部通过。不能将该定向通过记作桌面 feature-on 全量通过。

core-on-final2 五项严格失败：

- `ghostty_core_native_retention_limits`
- `ghostty_core_capped_history_and_zero_limit`
- `ghostty_corpus_page_retention`
- `ghostty_corpus_clipped_wrap_reflow`
- `ghostty_corpus_user_cap_wrap_reflow`

无新增 ignore/skip，也不把中间失败覆盖为成功。没有触及 runtime 源码；T3.6 默认桌面完整回归通过，不追加虚假的跨设备验收。考虑 native resize 配置校验变更，额外复验 T2.7 vendored ConPTY 定向测试：两引擎各 37 次 resize（含 33 次突发），最终八行与 40 条历史哨兵完整；Job active=0，shell exit=0，无强杀。没有修改 PTY 源码，原 T2.7 的其他环境范围不变。

## 7. 台账和后续门槛

同步 `phase2-corpus-diff.md` 的 §4.1/§7、`tasks.md` 的 T2.6 和 `implementation-gaps.md` 的 G8、T2.1–T2.7、T4.x 现状。T4.5 只读审查未发现阻断项，证据 `work_result:partner_run:action_d6c44e8e-3a15-41e7-843c-e2bf28239616:COMPLETED`，不代替实测或发布确认。

下一轮仍须处理 A1 小 cap 页粒度与 V2 不重现合同，扩大 A3 的复杂编辑、换行、跨引擎布局证据，并独立复审。P1-2 的安全拒绝是允许的有限恢复，不能把无法恢复的长历史计作完整互通。其他 Linux/Debian 10、macOS 双架构和可信 XCFramework、真实新旧设备、适用平台及 WSL 按用户决定待测试（非通过，不阻断当前编码和 Windows 测试）。Windows Ghostty 验收及发布准备仍未全部通过；没有提交、推送或发布。