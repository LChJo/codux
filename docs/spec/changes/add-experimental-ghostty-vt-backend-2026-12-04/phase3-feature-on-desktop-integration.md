# Phase 3/4 Desktop feature-on 集成复验

日期：2026-12-07。环境：Windows x64（NT 10.0.26200），固定 libghostty-vt 1.0.2。

## 1. 本次结论

四条既有 Desktop native/headless 夹具全部 RED→GREEN。实际 feature-on 全量从 337 passed、4 failed、0 ignored（exit 101）变为 341 passed、0 failed、0 ignored（exit 0）。默认 feature-off 仍为 341/0/0（exit 0）。另在 feature-on 未部署 DLL 的环境下复验七条 VT 设置及生命周期测试，全部通过。

根因均为测试没有区分实际能力，未发现需要修改的生产接线。真实 Ghostty 创建、设置保存、能力展示、回退和生命周期已由现有生产入口验证。本次只修改 Desktop 测试和测试辅助代码，不改生产行为，也不改 core 或 codux-runtime。

本报告关闭 G8 中 Desktop feature-on 四夹具子缺口。T2.6、G8、G9、Phase 2/3/4 仍开放。

## 2. 合同和基线

依据 [Spec](specs/terminal-vt-backend/spec.md)、[T2.2 引擎接入](phase2-engine-core.md)、[T3.1 设置持久化](phase3-settings-persistence.md)、[T3.2 设置动作](phase3-settings-actions.md)、[T3.3 设置 UI](phase3-settings-ui.md)、[T3.4 创建接线](phase3-creation-wiring.md)、[T3.5 回退](phase3-fallback-reporting.md) 和 [T3.6 生命周期](phase3-lifecycle-regression.md)。重启验收遵循已确认的无新增生产输出或输入落盘合同。

现行 [v19 选项 a 合同](phase2-contract-revision-option-a.md) 及 [独立复审归档](phase2-contract-revision-rereview.md) 保留。实验 Ghostty 的 A1×3、V2×2、A3.3、A3.10、A3.12 例外范围不变；不适用于默认 Alacritty。本次未更改任何 A3 几何或留存判据。

本次在改代码前重跑完整 Desktop feature-on 测试。原始日志为 `target/t3-feature-on-desktop/desktop-on-red.log`，对应 `.exit` 为 101。结尾四个失败名与 v19 基线一致。源 Work 的失败交付未产生代码或测试副作用；这里采用本轮独立复现实测作为 RED 证据。

## 3. 逐夹具根因及验证

下文的行号均对应 `target/t3-feature-on-desktop/` 内的日志。RED 和 GREEN 各自来自实际 Cargo 测试。

| 既有测试 | RED 根因与证据（desktop-on-red.log） | GREEN 验收（desktop-on-final.log） |
|---|---|---|
| `terminal_vt_backend_ui_native_window` | L295–315。真实可用的菜单项向生产保存动作派发了 `ghostty`，旧测试却要求派发 `alacritty`。属于夹具 feature-awareness 缺口。 | L296–321。保留模拟可用态预览且不写配置；实际可用态使用原菜单键盘动作选择 Ghostty，等待异步保存，校验内存、磁盘和行内反馈。真实 Win32 HWND 可见。新本地主机与 Desktop pane 都报告 `(Ghostty, None)`；无回退日志和提示，偏好未被改写。真实切回及不可写保存失败也通过。 |
| `terminal_vt_backend_ui_states` | L319–324。能力探测为 `None`，旧测试无条件要求 `Some("backend-unavailable")`。属于夹具缺口。 | L323。根据真实能力检验选项禁用、说明和实际实例报告。实际 Ghostty 显示正确；原不可用、初始化失败、切回及无实例时的断言仍执行，未删除。 |
| `terminal_vt_backend_action_headless` | L330–344。真实新 pane 报告 `(Ghostty, None)`，旧测试要求 `(Alacritty, Some("backend-unavailable"))`。属于夹具缺口。 | L329–337。三次归一化偏好设置（Ghostty→Alacritty→Ghostty）均验证新本地主机、本地及 hosted 待挂接 renderer、恢复 screen 的精确报告。既有 Alacritty pane ID、实例 ID、字体覆盖、PTY created_at、几何和 screen 均保留。已有内存 tail 的 marker 恰好一次且待发送输入为 0。真实保存错误不广播成功事件、不改偏好或既有会话。 |
| `terminal_vt_lifecycle_native` | L418–434。真实 split 创建的 screen 为 Ghostty，旧测试仍只接受 Alacritty 回退。属于夹具缺口。 | L412–440。分别启动 create、restore 子进程，均 exit 0 并写完成回执。实际 Ghostty 新 split 及 B 项目实例创建成功；A→B→A 保留旧窗格、实例、screen、created_at 与进程内 nonce。布局、split tree、ID 原样读回；重启时窗格休眠，按保存偏好显式挂载后实际 Ghostty，新 PTY 提示符到达。旧磁盘 marker 仍为 0；独立内存 tail 的 marker 恰好一次且待发送输入为 0。受控退出后无运行 PTY。 |

生产接线检查：`terminal_config_from_settings` 已传递用户偏好，`terminal_pty_config_with_view` 将同一选择传入 host 构造参数；`TerminalModel::new` 创建对应 screen；`VtBackendUi::new` 消费能力及实例报告；`register_terminal_pane` 仅在存在回退原因时提示。这些入口在上述夹具中实际执行，不需要另建 feature-on 生产分支。

## 4. 改动清单及双 feature 判据

| 文件（相对于 `apps/desktop/src/`） | 改动 |
|---|---|
| `app.rs`、`app/vt_backend_test_support.rs` | 增加仅在测试构建存在的能力校验与预期报告辅助函数。实际能力来自 core 公开探测，而非从被验证的 pane 报告反推。 |
| `app/settings/panes/general.rs` | 只修改 `vt_backend_tests`：按实际可用状态检查 UI，并始终执行原模拟禁用及初始化失败判据。 |
| `app/settings/panes/general/vt_backend_native.rs` | 真可用时严格验证 Ghostty 派发、异步保存、双 screen 真实引擎报告及无虚假回退；不可用时仍严格验证禁用、无写回、回退提示、两条日志和保存失败。子进程完成回执按能力分别校验。 |
| `app/settings_actions/tests.rs` | 校验 Alacritty 偏好始终得到 Alacritty；Ghostty 实际报告随能力变化。保留原会话复用、设置错误及恢复 marker 判据。 |
| `app/vt_lifecycle_native.rs` | 两个隔离子进程显式继承测试能力要求。新建、切回及重启 screen 使用精确引擎报告；保留原身份、布局、marker、进程和关闭判据。 |
| `terminal/pane.rs` | 仅新增 `#[cfg(test)]` 的待挂接会话输入队列检查。两个既有恢复夹具都断言没有待发送字节，不修改实际 replay 或 PTY 实现。 |

测试环境使用 `CODUX_T3_EXPECT_CAPABILITY` 明确要求三种能力，防止把错误构建或缺库回退当作 native 成功：

| 期望 | 能力探测必须为 | Ghostty 偏好的实际报告 |
|---|---|---|
| `on` | `None` | Ghostty，无回退 |
| `off` | `Some("backend-unavailable")` | Alacritty，原因精确为 `backend-unavailable` |
| `missing` | `Some("ghostty-init-failed: native library unavailable")` | Alacritty，原因精确为该初始化失败值 |

实际 native 回归同时保留既有 `CODUX_T26_EXPECT_GHOSTTY=1` 强制条件。关闭 feature 的实测仍检查禁用菜单跳过 Ghostty，设置文件字节不变，宿主及桌面回退各记录一次；缺 DLL 实测执行相同安全回退断言，并检查初始化失败说明。未新增 ignore/skip。RED、最终 on 和最终 off 的测试名集合均为同一 341 项，无删除、改名或新增过滤，集合比较见 `test-names.log`（exit 0）。

## 5. Windows 复验

日志与退出码一一对应，位于 `target/t3-feature-on-desktop/`。计数为 passed / failed / ignored。

| 入口 | 日志及对应 `.exit` 文件前缀 | 计数 | Exit |
|---|---|---:|---:|
| Desktop feature-on 原基线 | `desktop-on-red` | 337/4/0 | 101 |
| Desktop feature-on 第一轮 | `desktop-on-green` | 341/0/0 | 0 |
| Desktop feature-on 最终全量（含待发送输入断言） | `desktop-on-final` | 341/0/0 | 0 |
| Desktop feature-on 缺 DLL 定向（334 filtered out） | `desktop-on-missing` | 7/0/0 | 0 |
| Desktop 默认全量 | `desktop-off-final` | 341/0/0 | 0 |
| Core feature-on 全量 | `core-on-final` | 256/0/0 | 0 |
| Core feature-off 全量 | `core-off-final` | 152/0/0 | 0 |
| runtime-live 默认全量（lib） | `runtime-live-final` | 340/0/1 | 0 |

Core 两种构建的 doc-tests 均为 0/0/0，exit 0。runtime-live 唯一 ignored 是原有 `owner_probe_child`。Core feature-on 包括原有忽略的 native 测试（`--include-ignored`），包括两引擎的历史及颜色查询 replay 不写 PTY 测试。

Desktop 默认见 `desktop-off-final.log` L303–309、L332–336、L437–441、L624；缺 DLL 见 `desktop-on-missing.log` L224–230、L249–253、L281–288。两者的禁用、精确回退原因、单次日志、内存 replay 和重启结构验收均通过。feature-on 结果见上一节；最终全量结尾为 L623。

### 复现方式

在仓库根执行以下离线命令。使用现有固定产物，不下载或重建 native。

```powershell
$native = (Resolve-Path "docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install").Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
$cargo = "C:/Users/Bry/.cargo/bin/cargo.exe"
$dll = "target/debug/deps/ghostty-vt.dll"
if (Test-Path $dll) { throw "A DLL already exists; do not overwrite it" }
$env:CODUX_T3_EXPECT_CAPABILITY = "on"
$env:CODUX_T26_EXPECT_GHOSTTY = "1"
Copy-Item "$native/bin/ghostty-vt.dll" $dll -ErrorAction Stop
try {
    & $cargo test -p codux --bin codux --locked --offline --features codux-terminal-core/ghostty-vt -- --nocapture --test-threads=1
} finally {
    Remove-Item -LiteralPath $dll
}
Remove-Item Env:CODUX_T26_EXPECT_GHOSTTY
$env:CODUX_T3_EXPECT_CAPABILITY = "missing"
& $cargo test -p codux --bin codux --locked --offline --features codux-terminal-core/ghostty-vt terminal_vt -- --nocapture --test-threads=1
$env:CODUX_T3_EXPECT_CAPABILITY = "off"
& $cargo test -p codux --bin codux --locked --offline -- --nocapture --test-threads=1
Remove-Item Env:CODUX_T3_EXPECT_CAPABILITY
& $cargo test -p codux-terminal-core --locked --offline --features ghostty-vt -- --include-ignored --nocapture --test-threads=1
& $cargo test -p codux-terminal-core --locked --offline
& $cargo test -p codux-runtime-live --locked --offline --lib
```

原 DLL SHA-256：`ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6`。原件运行前后与本轮临时副本一致，见 `dll-integrity.log`。临时副本在每轮实际 native 回归后移除，最终读回 `target/debug/deps/ghostty-vt.dll` 不存在。

## 6. 剩余缺口及发布边界

- T2.6 仍未勾选：A3.2、A3.4、A3.5、A3.6、A3.8、A3.11 几何差异由专项修复链负责。Core 全绿不证明跨引擎几何等价。A3.10/A3.12 的真实设备专项安全拒绝、完整负载和差异清单后续复审仍开放。
- G9 及 T3.6 仍开放。本轮只证明 Windows 原生/headless 夹具的本地创建、设置、复用与布局恢复，以及本地 hosted renderer 构造。真实新新/新旧设备互操作、完整产品场景、适用平台/WSL 和移动端覆盖仍按已确认条件补齐。
- Debian 10/Linux 基线和完整 agent 链接、macOS 双架构原生运行及可信 XCFramework 仍为待测试，不计为通过，不阻断当前 Windows 测试及发布准备。
- 旧跨进程磁盘 marker 0/预期 1 的失败证据仍留在 [T3.6 历史报告](phase3-lifecycle-regression.md)。现行合同不要求跨进程输出历史从磁盘恢复；已有 proof、候选验证、安全拒绝、原画面保留义务不变。
- G8、G9、Phase 2/3/4 未关闭。U10/T4.3 性能仍待实测及用户另行决定；T5.1 的实际发布执行仍需独立确认。本次完成四条夹具并不等于全部 Windows 兼容性测试完成，不构成发布授权。

Alacritty 默认、Ghostty feature 默认关闭、系统 PTY、500/2000/200k 留存策略、Windows no-pull、固定源码离线构建路线均不变。未新增生产输出或输入历史落盘、扩展选项 a、修改 A3 断言、提交、推送或发布。
