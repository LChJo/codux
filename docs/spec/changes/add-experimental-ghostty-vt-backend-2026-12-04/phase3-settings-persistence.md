# T3.1 — VT 后端偏好持久化与 Windows 验证

> 2026-12-05：T3.1 设置键与归一已实现，Windows 设置定向测试及 Spec 指定全库单测复验均通过。仅 T3.1 放行；G9 仍开放，Phase 3 未完成。Ghostty 只是可保存的偏好，未接入引擎，不代表可用或批准发布。

## 1. 前置与范围

- 已确认 [tasks.md](tasks.md) T3.1、[design.md](design.md) D4 与 [设置持久化合同](specs/terminal-vt-backend/spec.md)，遵守 docs/spec/AGENTS.md。
- 继承 [Phase 1 回归报告](phase1-regression.md) §10、[B2 报告](phase1-pty-smoke-followup.md) 与已验收权威结果 `work_result:partner_run:action_4ec753f9-d270-4432-a6bc-73ac7bbb08ea:COMPLETED`：T1.3/G7 Windows-only 通过；B3 macOS 未执行。本次不重跑 Phase 0/1。
- 用户仅恢复 T3.1，T0.6 未放行。写入前 Git 状态含既有 agent smoke、core 三个源文件、core 测试目录及本 Spec 包；均保留。runtime 设置文件无既有 diff。

## 2. 修改清单

以下代码路径以 `apps/desktop/runtime/src/settings/` 为基准（实际 crate 为 `codux-runtime`）。

| 文件 | 变更 |
|---|---|
| `types.rs` | SettingsSummary 增加 String 字段，serde camelCase |
| `default_summary.rs` | Summary 默认 alacritty |
| `summary.rs` | 读取顶层键，按共享规则归一 |
| `sanitize.rs` | 共享默认值与 trim/大小写不敏感归一函数 |
| `service_preferences/terminal.rs` | SettingsService setter，归一后沿用 update_string 持久化 |
| `app_settings/types.rs` | AppSettings 字段、serde default、容错反序列化 |
| `app_settings/types/defaults_impl.rs` | AppSettings::default 同步 |
| `app_settings/sanitize.rs` | 类型化设置加载、update/replace 归一 |
| `app_settings/store.rs` | 有效空 JSON 对象不触发 seed 写回；保留新配置及无效配置的原 seed 路径 |
| `tests.rs` | 4 个新增行为测试，真实隔离文件 |

同目录文档：新增本报告，定向更新 tasks.md 与 implementation-gaps.md；无其他代码、夹具或 Spec 文件修改。现有显式结构体初始化已覆盖，无需跨 crate 修补。无 manifest、lockfile、native 依赖、feature 或 CI 改动。

## 3. 设置合同及证据

| 输入（JSON 顶层 terminalVtBackend） | 两条读取路径/写入规范值 |
|---|---|
| 缺失 | alacritty |
| alacritty、混合大小写及首尾空白 | alacritty |
| ghostty、混合大小写及首尾空白 | ghostty |
| 未知、空串、纯空白、非法字符串 | alacritty |
| null、数字、布尔、数组、对象 | alacritty |

SettingsSummary 与 AppSettings 使用共享归一函数；类型化 deserializer 先取 JSON Value 的字符串表示（非字符串采用默认），不会因该键的类型错误而丢失其他合法设置。保存使用规范小写字符串。设置层不查询引擎 capability，也不会因 Ghostty 不可用改写偏好。

四个测试（`settings::tests::terminal_vt_backend_*`）：

1. `defaults_to_alacritty`：Summary、AppSettings 默认构造、serde 缺失键及空 raw 均一致。
2. `normalizes_both_read_paths`：13 个输入矩阵，经 SettingsService::summary、AppSettingsStore::snapshot/reload_snapshot；同文件的 language=ja 保留，ConfigStore revision 保持 0，读取文件原字节不变。
3. `legacy_config_load_does_not_write_back`：旧非空配置及有效空对象 `{}` 均读取 alacritty，revision=0 且文件内容逐字节相等；没有新增键或迁移写回。文件格式采用 ConfigStore 的规范 pretty JSON 和换行，避免其他并行测试全局 flush 的格式干扰；revision 校验明确读取未安排更新。
4. `setter_persists_normalized_preference`：真实隔离 settings.json 内切换 5 次（混合大小写 Ghostty/Alacritty、合法 Ghostty、未知、纯空白），检查返回 Summary 的 camelCase 序列化、flush 后磁盘 JSON 的规范值、其他字段保留、从磁盘 JSON 反序列化及新 SettingsService 与 AppSettingsStore reload 读取一致；额外检查 AppSettingsStore::update 归一 Ghostty 并保存。未集成 Ghostty 的构建也能持久化 ghostty。测试用既有 temp_dir 夹具及 ConfigStore flush，不使用真实用户配置或 mock。

## 4. Windows 测试实际执行

从仓库根以 PowerShell 执行。初次 PATH 未包含 cargo（PowerShell CommandNotFound，无 Cargo 退出码，未运行测试）。仅当前进程 PATH 加入已安装 `C:/Users/Bry/.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin`，`CARGO_NET_OFFLINE=true`；cargo 1.97.0 (c980f4866 2026-06-30)，rustc 1.97.0 (2d8144b78 2026-07-07)，host x86_64-pc-windows-msvc。沿用现有缓存与工具链，不下载、不安装。

| 轮次 | 实际 Cargo 命令 | 退出码 / 结果 |
|---|---|---|
| RED（仅新增测试，无实现） | `cargo test --locked --offline -p codux-runtime --lib settings::tests::terminal_vt_backend` | 101；E0609 / E0599，17 个缺少字段及方法的预期编译错误；0 测试运行 |
| GREEN 定向 | `cargo test --locked --offline -p codux-runtime --lib settings::` | 0；28 passed / 0 failed / 0 ignored / 390 filtered out，0.33s，含 4 个新增测试 |
| 全库首轮 | `cargo test --locked --offline -p codux-runtime --lib` | 101；408 passed / 5 failed / 5 ignored / 0 filtered out，11.19s |
| 全库复验 | `cargo test --locked --offline -p codux-runtime --lib` | **0；413 passed / 0 failed / 5 ignored / 0 filtered out，11.08s**（418 项总数） |

全库首轮及定向测试使用工作区 target/t31-temp 作为 TEMP/TMP，首轮 5 项失败均在 Git/worktree 测试：测试夹具预期非仓库，但其临时目录位于 Codux Git 工作树内，GitRepository::discover 会向父目录查找仓库（见 crates/codux-git/src/repo_open.rs）。这属于执行环境选择问题，不是设置归一失败；未修改 Git/worktree 或测试代码。全库复验恢复 Windows 原始 TEMP/TMP（工程既有隔离临时目录），相同代码及同一测试 binary，5 项全部通过：

- app_commands::git::tests::git_remote_commands_delegate_to_runtime_git2_layer（原 !snapshot.is_repository 断言）
- app_commands::worktree::tests::worktree_commands_delegate_to_runtime_validation（原 Not a Git repository 断言）
- worktree::tests::tauri_snapshot_reports_non_git_repository_without_failing（原 snapshot.error.is_some 断言）
- runtime_state::app_runtime_ready_tests::project_select_worktree_marks_root_project_active_and_watches_worktree_workspace（原期望 worktree-1，实际 project-1）
- runtime_state::app_runtime_ready_tests::project_and_worktree_switch_loads_terminal_layout_for_selected_worktree（原期望 worktree-b，实际 project-1）

本地留存原始输出（仓库根相对路径）：`target/t31-runtime-full.log` 与 `target/t31-runtime-full-recheck.log`。测试二进制 `target/debug/deps/codux_runtime-4b1c1bc9224c99b2.exe`。构建为既有 unused/dead-code/linker 提示，无本次新增编译错误。

5 个既有 ignored：remote::controller::e2e 下 4 个 in-process iroh round trip（controller_pairs_and_drives_real_host、controller_reconnect_resumes_same_terminal_session、controller_streams_terminal_output_into_the_router、manager_pairs_from_ticket_and_browses）；runtime_state::app_runtime_ready_tests::actual_wsl_blackboard_requests_use_owner_store_and_controller_project_scope（需 Ubuntu WSL 和 native agent）。未新增 ignore/skip、未执行 ignored、未启动 WSL 或其他平台。定向与全库覆盖重叠，不累计数量。

## 5. 验收与剩余边界

T3.1 的设置持久化及指定 Windows 测试验收通过，可单独勾选。G9 只完成 T3.1 部分，仍开放；T3.2–T3.6 未启动，包括 RuntimeService 包装、settings_actions、UI/i18n、TerminalConfig/TerminalPtyConfig、新建路径、能力探测/实际后端回退诊断及生命周期回归。本次未改变系统 PTY、既有会话、VT 引擎、快照、协议或热切换行为；Alacritty 仍为默认及唯一实际接入的生产 VT 后端。

T0.6/G6 仍未放行，G3 Debian 10、G4 Windows 生产构建路线、G5 macOS 双架构及签名公证等独立缺口保留；T2.x、Phase 4/5 未启动，G8–G11 不关闭。Phase 5 仍需用户另行确认，未触发提交、推送、发布、下载/安装、远程 CI、签名、公证或其他平台执行。本 Work 于 T3.1 收口后停止。
