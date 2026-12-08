# T4.1 origin 实验宿主恢复限制合同修订（v23 选项 a）

日期：2026-12-07。范围：Windows x64，固定 Ghostty 1.0.2，合同及台账修订与既有测试离线回归。

状态：合同修订已落盘，待独立复审；T4.1 未勾选，T4.2/T4.3 不解锁。

## 1. 授权与证据

用户 v23 答复选择选项 a（“修订 T4.1 口径，文档化实验宿主恢复限制”），对应 `t41-origin-option-a`。本决定只批准实验宿主的验收口径修订，不替代本人签署，不构成发布授权。

修订依据为 [origin 缺口评估](phase4-origin-proof-gap.md) §5.a 逐项对照及 §2–4 责任分类、可证性证据，另见 [Windows 四组合矩阵](phase4-combination-matrix.md) §2、§4、§5。

- `work_result:partner_run:action_829771d0-5324-4b37-b119-ff2ffbea634a:COMPLETED`：origin 评估。
- `work_result:partner_run:action_408ad9d0-3337-487a-bd59-36783bbba1b1:COMPLETED`：既有 Windows 矩阵。其日志保留在 `target/t41-matrix/`。

固定 ABI 缺少完整起点及驱逐观测，Ghostty adapter 保守返回 false。V1 发送及安装 gate 必须照常拒绝。仅接受实验宿主恢复不可用这一限制；不接受错误历史，不将渲染成功或独立 live/viewport 成功算作历史恢复。要求可靠恢复时，新会话应使用默认 Alacritty；不热切换已有 Ghostty 会话，不改写历史。

## 2. 四项原文 → 修订对照

以下按报告 §5.a 的四项顺序记录。[任务台账](tasks.md) 原历史批注保留，新增 v23 状态批注。

### 2.1 T4.1 内容和验收

原文：

> - 内容：宿主 {Alacritty, Ghostty} × 桌面渲染 {Alacritty, Ghostty} × 移动端 {Alacritty} 全组合：baseline/keyframe 恢复、live 流、viewport handoff、seq gap 重同步。
> - 验收：`cargo test -p codux-runtime -- --ignored controller`（iroh 往返/重连）+ 手动矩阵记录全通过。

修订：

> - 内容：宿主 {Alacritty, Ghostty} × 桌面渲染 {Alacritty, Ghostty} × 移动端 {Alacritty} 全组合：baseline/keyframe 恢复、live 流、viewport handoff、seq gap 重同步。逐组合、逐场景记录结果。实际固定 Ghostty 1.0.2 宿主的 V1 primary origin 未证时，初次及重连 baseline、seq gap 后重新 baseline 按实验限制记录：安全拒绝，恢复缺口开放，不计恢复通过。独立 live 与 viewport handoff 分别验证，不计为正式 hosted 会话恢复成功。
> - 验收：`cargo test -p codux-runtime -- --ignored controller`（iroh 往返/重连）+ 手动矩阵记录。Windows 使用有界过滤 `remote::controller::e2e` 串行验证四条 Windows iroh 用例，WSL 用例待测试。Alacritty 宿主的两个桌面渲染组合维持原恢复判据（baseline/keyframe、live、viewport handoff、seq gap 重同步全部通过）。仅限 v23 选项 a 单独批准的实际固定 Ghostty 1.0.2 宿主 origin 未证限制，安全拒绝且原状态保留为合格保护行为，恢复仍开放、不计通过；独立 live 与 viewport 必须分别通过。其余原判据不变。经本条单独批准及回归独立复审后，方可在 Windows 范围按 completed-with-gaps 另行收口；移动端及其他环境仍待测试、不计通过。

依据：原矩阵 §2、§4 记录四组合与每场景；origin 评估 §2 记录两个实际 Ghostty 宿主的拒绝。Windows 使用原矩阵 §5 的定向过滤，未豁免 WSL 或移动端验证。两组 Alacritty 宿主判据不变。仅经回归独立复审后可另行带缺口收口；本轮不勾选。

### 2.2 T4.1 回滚

原文：

> - 回滚：任一组合失败 → 实验后端不发布，定位修复后重跑。

修订：

> - 回滚：任一组合失败 → 实验后端不发布，定位修复后重跑。仅对 v23 选项 a 单独批准的实际固定 Ghostty 1.0.2 宿主 origin 未证且安全拒绝限制，经回归独立复审后，不以该限制单独阻断 Windows 后续测试与发布准备。除此之外仍按原回滚；非安全拒绝、错误接纳或画面改变、静默假成功及其他合同违反仍阻断。

依据：§5.a 第二项。仅限此类已批准且符合 V1 的拒绝。不豁免其他失败，不解除发布确认门槛。

### 2.3 跨引擎格式互通和恢复一致性

[Spec](specs/terminal-vt-backend/spec.md) 原文（三条规范保留）：

> 跨引擎的宿主/客户端组合必须通过 Codex 自有 keyframe/baseline 格式互通。

> - **THEN** keyframe 与紧凑 ANSI 基线必须被对端引擎正确解码
> - **AND** 恢复后的可见网格、滚动历史与输入模式必须与宿主状态一致

修订：上述三条原文不删不改。在宿主权威条款后新增：

> 依据 v23 选项 a（`t41-origin-option-a`，见[修订记录](phase4-origin-contract-revision.md)），仅限实际固定 Ghostty 1.0.2 实验宿主的 V1 primary origin 无法证明时，不承诺正式 hosted 历史恢复或缺失区间恢复成功。格式互通与可信候选的正确解码及一致性要求仍然成立。该同源限制在移动端的实际表现待实测，不视为已验证；移动端渲染仍固定 Alacritty。

在跨引擎基线互通场景的既有例外说明后新增：

> v23 选项 a 单独批准的实验宿主限制：实际固定 Ghostty 1.0.2 宿主无法证明 V1 primary origin 时，初次、重连及 seq gap 后重新 baseline 均须安全拒绝，保留已有 pane 原状态，新 pane 不装载未知历史，并明确报告失败。恢复缺口保持开放。不得仅推送可渲染 keyframe 冒充历史恢复。独立 live 与 viewport 通过不代表正式 hosted 恢复成功。两种接收引擎的可信候选仍须遵守上述正确解码和一致性要求；Alacritty 宿主的恢复判据不变。

依据：§5.a 第三项，固定 ABI 观测缺口限制的是实验宿主能否提供可信历史，并非放宽接收引擎对可信候选的解码与一致性要求。移动端固定 Alacritty，实际同源影响待测试。

### 2.4 V1 安全拒绝

原文（Spec「历史重连的安全优先有限恢复」）：

> 依据已批准的 `bounded-safe-history-recovery`，正式历史重连必须双向协商版本化完整性证明，同次 baseline 绑定实际 PTY 生命周期、session、请求代次、geometry、compact 导出及原始水位。primary 起点完整、独立行/字符未截断只是必要条件，仍须前缀/容量/live/代次校验。缺失、false、未知、绑定不一致或 alt/raw 未证时安全拒绝。已有 pane 保留画面、历史和 anchor/selection/scroll，新 pane 不接受未知历史；明确失败且重试有界，不猜测文本对齐或退回旧路径。500/2000/200k 和无新增历史落盘不变。

> - **GIVEN** proof 缺失、false、未知、绑定不符或一端不支持 V1
> - **WHEN** 正式历史恢复
> - **THEN** 新端拒绝未经证明历史，已有 pane 原状态保留，明确失败；新 pane 不装载
> - **AND** 新 host 在发送历史前拒绝旧端，旧旧行为与残留风险不变；不封禁非历史正常操作

修订：原文逐字不变。有限正常窗口可恢复、分块及超留存边界、成功候选的其余条件也不变。Spec 新增说明明确禁止缺证时仅推送可渲染 keyframe 冒充恢复。

依据：§5.a 第四项、§3.1 发送和消费 gate 及 `bounded-safe-history-recovery`。没有修改实现或测试断言。

## 3. Windows 离线回归

在仓库根执行。使用固定产物，不下载依赖、不重建 native，不更改固定 DLL。Windows iroh 用例串行运行，限定 `remote::controller::e2e`，不扩展到 WSL。

运行前 SHA-256：

```text
AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6
```

产物路径：`poc-windows/reproduction-20261206/install/bin/ghostty-vt.dll`（相对于本报告目录）。预期 hash 与读回一致。运行前确认 `target/debug/deps/ghostty-vt.dll` 不存在，按原矩阵方法临时复制固定产物供测试加载。

复现命令：

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:CARGO_NET_OFFLINE = 'true'
$env:RUST_TEST_THREADS = '1'
cargo test -p codux-runtime --locked --offline -- --ignored remote::controller::e2e --test-threads=1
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
    cargo test -p codux --bin codux --locked --offline --features codux-terminal-core/ghostty-vt t41_matrix -- --nocapture --test-threads=1
    cargo test -p codux-runtime --locked --offline --features codux-terminal-core/ghostty-vt t41_ -- --nocapture --test-threads=1
    cargo test -p codux-runtime --locked --offline --features codux-terminal-core/ghostty-vt terminal_output_recovery -- --nocapture --test-threads=1
    cargo test -p codux-terminal-core --locked --offline --features ghostty-vt origin -- --nocapture --test-threads=1
} finally {
    Remove-Item -LiteralPath $dll
}
```

实际执行按套件保存原命令、日志和 exit code；每个套件非零即停止后续测试，不改测试转绿。日志归档在仓库根的 `target/t41-contract-revision/`，旧归档不覆盖。

### 3.1 逐套件结果

各套件日志和 exit 文件已读回。全部为 exit 0，无意外 RED。以下计数为各命令实际执行的测试，不含过滤掉的用例；重复执行的 gap 测试不计为新增独立覆盖。

| 套件（归档文件前缀） | passed | failed | ignored | exit |
|---|---:|---:|---:|---:|
| Windows iroh controller ignored，有界串行（`controller-windows`） | 4 | 0 | 0 | 0 |
| Controller gap 自动重请求 feature-off（`controller-gap`） | 1 | 0 | 0 | 0 |
| 四组合 native 桌面矩阵（`desktop-matrix`） | 4 | 0 | 0 | 0 |
| 真实 Windows 宿主、feature-on gap（`runtime-on`） | 2 | 0 | 0 | 0 |
| 既有 recovery feature-on（`recovery-regression`） | 9 | 0 | 0 | 0 |
| Core origin（`core-origin`） | 2 | 0 | 0 | 0 |

每个前缀均有 `.command`、`.log` 和 `.exit`。真实宿主套件 2 条包括 `t41_host_baseline_and_viewport_handoff`（1 条，内部运行两个实际宿主）和 `t41_live_gap_after_accepted_baseline_requests_resync`（1 条）。Core 两条为 `ghostty_recovery_origin_and_truncation` 和 `history_integrity_export_limits_are_independent_of_grid_origin`，分别验证实验宿主保守 origin=false、正常起点证明和独立导出截断。

Windows controller 4/0/0、exit 0，429 条用例被过滤。既有原始 `controller` 过滤含 WSL 黑板用例的 exit 101 记录仍保留，本轮未运行该 WSL 用例。没有新增 ignore 或 skip。Cargo 编译 Rust 测试时出现既有 warning，不影响退出码。

### 3.2 逐组合回归结论

| 宿主 → 桌面渲染 | baseline/keyframe | live | viewport handoff | gap 后重新 baseline |
|---|---|---|---|---|
| Alacritty → Alacritty | 通过 | 分层通过 | 分层通过 | 分层通过 |
| Alacritty → Ghostty | 通过 | 分层通过 | 分层通过 | 分层通过 |
| Ghostty → Alacritty | 安全拒绝，画面不变，开放 | 独立解析通过 | 分层通过 | 安全拒绝，画面不变，开放 |
| Ghostty → Ghostty | 安全拒绝，画面不变，开放 | 独立解析通过 | 分层通过 | 安全拒绝，画面不变，开放 |

`desktop-matrix.log` 逐组输出 requested/actual 一致，无引擎回退。两组 Ghostty 宿主输出 `GAP: unproved native origin; unchanged receiver` 和 `missing-interval baseline GAP: native origin unproved`；严格 snapshot 对比断言通过。两组的 live 从独立 seed replay 开始，`hosted recovery prerequisite=false`。通过的是保护性断言，不是正式 hosted 恢复。

`runtime-on.log` 真实宿主 wire：Alacritty 为 `origin=true failed=null`，Ghostty 为 `origin=false failed=true`（空 data，无 screenData 断言通过）。两宿主均实测 `outputSeq=1 bufferEnd=660`，viewport generation 为 0 → 1 → 2 → 3。真实宿主测试和四组合桌面模型是分层实测，不能替代真实设备完整会话验证。Controller 验证有界重请求、ACK 和 gap 重同步，不补造源端证明。

移动端两组（Alacritty/Ghostty 宿主 → Alacritty 移动渲染）所有场景仍待测试，不计通过。

### 3.3 产物读回

运行后固定 DLL SHA-256 再次读回：

```text
AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6
```

与运行前完全一致（`dll-before.sha256`、`dll-after.sha256`）。临时 DLL 已清理，固定产物未修改。真实宿主夹具沿用原代码中的 support_dir，在旧目录下生成两个新的 UUID 隔离目录：`host-67283342-9d82-4418-b6a9-dd923d6b0739` 和 `host-d92fa69e-f45f-4cac-af24-b4f802eba2a3`，未覆盖旧归档文件。新测试输出和 exit 均在本轮日志目录。

## 4. 台账读回和不变门槛

本轮仅写入 [tasks.md](tasks.md)、[Spec](specs/terminal-vt-backend/spec.md)、[implementation-gaps.md](implementation-gaps.md) 及本记录，另保存回归日志。G10/T4.1 条目与任务放行汇总已同步为合同修订、待独立复审。G10 未关闭。

读回三份既有 Markdown 后将本轮明确替换的文字逆向还原，与写入前逐字比较，全部相同（`target/t41-contract-revision/markdown-readback.log`）。Spec「历史重连的安全优先有限恢复」起至文件末尾逐字不变。tasks.md 29 个勾选框的原文、状态和顺序全相同，T4.1 保持：

```markdown
- [ ] **T4.1 跨引擎组合矩阵**
```

本轮没有修改生产代码、协议 wire、native、固定 DLL 或测试断言，没有新增/修改 ignore 或 skip，没有新增输出或输入历史落盘。保留默认 Alacritty（含精确留存和 origin 证明）、Ghostty 实验且 feature 默认关闭、系统 PTY、500/2000/200k 及固定 1.0.2 源码路线。

- v19 八项例外不扩大。v20 六条严格几何 RED（A3.2/A3.4/A3.5/A3.6/A3.8/A3.11）仍开放、不计通过，要求精确几何时使用默认 Alacritty。T2.6/G8/Phase 2 仍为 completed-with-gaps。
- T3.6/G9/Phase 3 不关闭。Linux/Debian 10 基线和完整 agent 链接、macOS 双架构原生运行和可信 XCFramework、真实新新/新旧设备、WSL/移动端及适用平台仍待测试。
- U10 性能接受待 T4.3 实测后另行决定。T4.1 尚待独立复审，T4.2/T4.3 不解锁。复审通过后才能另行按修订口径收口，不能将恢复缺口算作通过。
- 发布仍须 Windows 测试完毕后依 v16 条件性批准，并经 T5.1 独立确认。未执行 commit、push 或发布。


