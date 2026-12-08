# T4.1 Windows 跨引擎组合矩阵

日期：2026-12-07。范围：Windows x64、固定 Ghostty 1.0.2 DLL、系统 ConPTY、桌面渲染模型和宿主协议路径。移动端和其他环境不在本轮实测范围内。

**结论：T4.1 保持开放。** Windows 原有四条 iroh controller 测试串行通过。四组合 native 夹具均执行，实际引擎无回退。Alacritty 宿主的两组恢复通过；Ghostty 宿主的两组无法提供完整 primary 起点证明，正式 V1 恢复安全拒绝。此限制不是 A3 六条几何差异，不能作为新增合同例外或记为恢复通过。

## 1. 测试方式与证据

复用既有固定源码离线构建产物，不重新下载或构建 native。DLL：`poc-windows/reproduction-20261206/install/bin/ghostty-vt.dll`，SHA-256：`AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6`。以 `CODUX_T26_EXPECT_GHOSTTY=1` 要求实际 Ghostty，不允许 native 测试回退到 Alacritty。

新增定向夹具：

- `apps/desktop/src/terminal/tests/combination_matrix.rs`：四个独立测试，实际宿主 VT screen 导出 history/keyframe/integrity。使用桌面 `TerminalModel` 的正式 verified baseline 安装、live 解析、viewport event/resize 路径。500 行本地留存，baseline 2000 行 / 200000 字符。短行序号、唯一 live/missing/handoff marker、快照比较、无历史查询写入均有断言。
- `apps/desktop/runtime/src/remote/host/tests/terminal_viewport.rs`：实际 `RemoteHostRuntime`、`TerminalManager`、系统 `cmd.exe`/ConPTY，两种实际宿主引擎。正式 `send_terminal_buffer` 的 wire gate、真实 terminal.input/live envelope、viewport claim/resize/release、非 owner resize 拒绝、resize 不额外推屏幕 keyframe。采用隔离目录和捕获 transport，不访问真实设备。
- `apps/desktop/runtime/src/remote/controller.rs`：在真实 controller routing/recovery 状态机注入丢失 raw 区间及 outputSeq 跳跃，验证错误、重请求、应用 ACK、重叠 live 去重、重复 gap、重试预算和注销取消。transport 为既有 CapturingReplyTransport，另有原始 iroh 忽略测试验证真实往返/重连。

这是一组分层、程序化的手动矩阵记录，不是四组真实设备或四个 Win32 窗口的端到端联调。四组桌面渲染模型实际运行指定 native 引擎；真实宿主测试独立覆盖 wire gate 与 viewport 归属。不能用单层成功替代被完整性门槛拒绝的正式 hosted 会话。

## 2. Windows 四组合 × 四场景

| 宿主 | 桌面渲染 | baseline/keyframe | live 流 | viewport handoff | seq gap 重同步 |
|---|---|---|---|---|---|
| Alacritty | Alacritty | 通过：完整证明、短历史及 keyframe 精确恢复 | 通过（分层）：live marker 一次 | 通过（分层）：真实宿主归属变化、桌面调整网格后 repaint | 通过（分层）：controller 自动重请求，model 恢复遗漏 marker 一次 |
| Alacritty | Ghostty | 通过：完整证明、短历史及 keyframe 精确恢复（实际 Ghostty） | 通过（分层）：live marker 一次 | 通过（分层）：真实宿主归属变化、Ghostty model 调整网格后 repaint | 通过（分层）：controller 自动重请求，Ghostty model 恢复遗漏 marker 一次 |
| Ghostty | Alacritty | 差异/开放：origin=false，安全拒绝；原画面不变 | 独立 live parser 通过；正式 hosted 恢复后 live 未通过（基线阻断） | 真实宿主归属变化及桌面 viewport event/repaint 分层通过；完整 hosted 会话仍缺证 | 差异/开放：缺失区间的重新 baseline 安全拒绝，无法恢复 |
| Ghostty | Ghostty | 差异/开放：origin=false，安全拒绝；原画面不变 | 独立 live parser 通过；正式 hosted 恢复后 live 未通过（基线阻断） | 真实宿主归属变化及 Ghostty viewport event/repaint 分层通过；完整 hosted 会话仍缺证 | 差异/开放：缺失区间的重新 baseline 安全拒绝，无法恢复 |

四组合测试 `desktop-on.log` 和修复后的最终 `desktop-on-final.log`：均为 4 passed / 0 failed / 0 ignored（341 filtered），exit 0。日志逐组打印 requested/actual、baseline、live、missing interval、viewport 结论。测试绿色表示断言符合现行合同（包括安全拒绝），不表示四组业务恢复全部通过。

真实宿主 `runtime-on.log`：2 passed / 0 failed / 0 ignored，exit 0，包含宿主测试和 gap 测试。最终真实宿主 `host-visible-final.log`：1 passed / 0 failed / 0 ignored（432 filtered），exit 0，两宿主均实际执行。Alacritty 的 baseline wire `origin=true, failed=null`；Ghostty 的 wire `origin=false, failed=true`，data 为空，无 screenData。两宿主 live `outputSeq=1, bufferEnd=660`，接收引擎及宿主的可见 marker 均出现一次。两宿主 viewport generation 都为 0 → 1 → 2 → 3（claim、resize、release），实际引擎保持不变。

补充真实 live 断言的两次 RED 保留：`runtime-on-final.log`（1/1/0，exit 101）和 `host-live-final.log`（0/1/0，exit 101）。后者输出实际 raw stream：ConPTY 将展开后的命令写入 OSC 0 标题，也写入可见行，raw 字符串有两次 marker。以实际 VT 解析后的可见 cell 作为判据，保留唯一 marker、递增 sequence、水位与真实 host screen 断言。`host-visible-final.log` 通过，未改生产输出或过滤 TUI 字节。

证据根目录为仓库内 `target/t41-matrix/`，各命令对应 `.log` 和 `.exit` 文件。

## 3. Controller 回归与 TDD 修复

| 命令/阶段 | passed / failed / ignored | exit | 证据 |
|---|---:|---:|---|
| `cargo test -p codux-runtime -- --ignored controller`（首次，默认并行） | 2 / 3 / 0 | 101 | `controller-default.*` |
| `cargo test -p codux-runtime -- --ignored remote::controller::e2e --test-threads=1`（Windows 定向） | 4 / 0 / 0 | 0 | `controller-windows-serial.*` |
| 新增 gap 测试 RED：接受 baseline 后丢失 live 区间 | 0 / 1 / 0 | 101 | `controller-gap-red.*`，missing recovery request 1 |
| 最小修复后的 gap 测试 | 1 / 0 / 0 | 0 | `controller-gap-green.*` |
| 追加竞态测试 RED：已接受 retry 后立即出现 gap | 0 / 1 / 0 | 101 | `controller-gap-race-red.*`，missing recovery request 4 |
| 竞态修复后的完整 gap 测试 | 1 / 0 / 0 | 0 | `controller-gap-final.*` |
| 原始 controller 命令串行复验（`RUST_TEST_THREADS=1`） | 4 / 1 / 0 | 101 | `controller-literal-serial-final.*` |
| Windows controller 串行最终复验 | 4 / 0 / 0 | 0 | `controller-windows-final.*` |
| 既有 `terminal_output_recovery` feature-on 最终定向 | 9 / 0 / 0 | 0 | `recovery-regression-final.*`（初次亦通过） |

原始过滤词 `controller` 同时选中 `runtime_state::app_runtime_ready_tests::actual_wsl_blackboard_requests_use_owner_store_and_controller_project_scope`。本机未提供 `CODUX_TEST_WSL_AGENT_PATH` 指向的 native Linux agent。该用例按 v16 仍待测试；没有删除测试、添加 ignore/skip 或伪造环境。首次并行还有配对拒绝、host.info 超时；串行复验的四条 Windows iroh 用例已全部通过。原始命令仍为 exit 101，不能记成命令全绿。

新增 RED 定位到 `register_terminal_recovery` 的后台任务在首次接受 baseline 后返回。后续 live raw 区间有缺口时，controller 安全拒绝但没有重新请求 baseline。最小修复为：已接受 generation 保持事件驱动等待；缺口触发新的 V1 请求，每轮仍最多两次尝试（首次 + 一次 retry），不放宽证明、ACK、水位或旧代次判据。用弱引用避免空闲任务持有 controller/transport；注销或替换 generation 取消等待。新增提交标记处理 ACK 成功和下一条 gap 紧邻的竞态，避免将新一轮 gap 误判为上一轮 retry 耗尽。没有更改协议格式。

seq gap 检查针对实际漏掉的 raw 区间。仅 outputSeq 跳号、raw 水位仍连续时，不推断丢失字节（空的 resize keyframe 也可能消耗序号）。

## 4. 未通过项和边界

`ghostty_engine.rs` 的 `primary_origin_complete()` 按固定 native ABI 保守返回 false。`protect_terminal_history` 拒绝发送未经证明的可渲染历史；`apply_verified_hosted_baseline` 也独立拒绝。真实宿主和桌面模型均验证了该行为。现行 `bounded-safe-history-recovery` 明确要求拒绝缺失/false/未知的 origin，因此不伪造 proof、不跳过 gate、不改写 TUI 字节，也不称安全拒绝为恢复。T4.1 的全组合成功恢复目标在此处仍有缺口；需要独立的可证技术路线或用户对本项验收口径的明确决策，不能沿用 A3 的 v20 开放缺口批准自动放行。

| 移动端（Alacritty） | baseline/keyframe | live | viewport handoff | seq gap |
|---|---|---|---|---|
| Alacritty 宿主 → 移动端 Alacritty | 待测试 | 待测试 | 待测试 | 待测试 |
| Ghostty 宿主 → 移动端 Alacritty | 待测试 | 待测试 | 待测试 | 待测试 |

Linux/Debian 10、macOS 双架构、真实新新/新旧设备及 WSL/适用平台仍待测试。T3.6/G9/Phase 3 不关闭。A3.2/.4/.5/.6/.8/.11 六条严格 RED 不计通过，八项已批准例外不扩大。精确几何使用默认 Alacritty。Ghostty 保持实验、固定 1.0.2；系统 PTY、500/2000/200k、无新增历史落盘不变。T4.2/T4.3 依赖 T4.1，U10 性能接受待独立实测决定。Windows 测试完成后的条件性发布决定和 T5.1 独立确认不变，本轮不构成实际发布授权。

## 5. 复现

在仓库根执行。固定产物路径与 Phase 3 feature-on 报告一致。离线 cargo 缓存已存在。

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:CARGO_NET_OFFLINE = 'true'
cargo test -p codux-runtime -- --ignored controller
$env:RUST_TEST_THREADS = '1'
cargo test -p codux-runtime -- --ignored controller
cargo test -p codux-runtime -- --ignored remote::controller::e2e --test-threads=1
cargo test -p codux-runtime --locked --offline t41_live_gap_after_accepted_baseline_requests_resync -- --nocapture --test-threads=1
$native = (Resolve-Path 'docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install').Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T26_EXPECT_GHOSTTY = '1'
$env:CODUX_T3_EXPECT_CAPABILITY = 'on'
$dll = 'target/debug/deps/ghostty-vt.dll'
if (Test-Path $dll) { throw 'DLL already exists; do not overwrite' }
Copy-Item "$native/bin/ghostty-vt.dll" $dll -ErrorAction Stop
try {
    cargo test -p codux-runtime --locked --offline --features codux-terminal-core/ghostty-vt t41_ -- --nocapture --test-threads=1
    cargo test -p codux-runtime --locked --offline --features codux-terminal-core/ghostty-vt terminal_output_recovery -- --nocapture --test-threads=1
    cargo test -p codux --bin codux --locked --offline --features codux-terminal-core/ghostty-vt t41_matrix -- --nocapture --test-threads=1
} finally {
    Remove-Item -LiteralPath $dll
}
```
