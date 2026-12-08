# T3.5 回退报告与诊断

日期：2026-12-06。环境：Windows x86_64 MSVC，默认 feature 关闭。

**结论：T3.5 的 Windows 验收通过。** 保存 Ghostty 偏好后，真实新宿主和渲染 screen 均回退到 Alacritty，日志、创建提示和设置行同源报告 `backend-unavailable`，保存偏好不变。T3.6、G9、Phase 3 仍开放。

本次范围为 T3.5。前置 T3.4 和 T2.1 已完成，见[创建路径接线](phase3-creation-wiring.md)及 [FFI 层报告](phase2-ffi-layer.md)。按 design.md D4、D5、D6 和 §5 执行。

## 1. 实现

| 路径 | 修改 |
|---|---|
| `crates/codux-runtime-live/src/terminal_pty/session.rs` | 宿主 screen 构造后、首字节处理前读取实际后端和回退原因，经原有 `runtime_log_line("terminal", ...)` 记录。 |
| `apps/desktop/src/terminal/model.rs` | 桌面 renderer 构造后、restored tail replay 前同样记录。用 `source=host` 和 `source=desktop` 区分两条创建链。 |
| `apps/desktop/src/terminal/view.rs` | 将既有只读实例后端报告开放给生产 UI。 |
| `apps/desktop/src/app/terminal_worktree_actions/terminal_mount.rs`、`terminal_actions.rs` | 注册新 pane 时读取真实 renderer 报告。仅存在回退原因时设置 `status_message` 并调用既有 `show_toast`；同一已注册 view 不重复提示。拆分成功反馈保留回退状态。 |
| `apps/desktop/src/app/settings/panes/general.rs` | 复用 T3.3 实际本地宿主诊断行，保留既有本地化解释，并附实例原始原因。无实际实例时仍只展示构建能力，不假称已观测实例。 |
| `apps/desktop/runtime-assets/i18n/locales/settings.json` | 创建回退提示一个模板，补齐 en、zh-Hans、ja、ko；既有选择器和保存流程不变。 |
| `apps/desktop/src/app/settings/panes/general/vt_backend_native.rs` | 扩展 Windows 原生隔离测试：真实 PTY、真实 screen、创建反馈、原生设置行、日志次数及文件读回。 |

日志只在构造返回回退原因时写入，使用实际实例值，不从偏好推断。原因来自 facade；feature-off 为 `backend-unavailable`，feature-on 探测失败的 `ghostty-init-failed: ...` 也沿同一路径传递，不硬编码为 feature-off 原因。日志中的 CR/LF 归一为空格，保持单行。宿主与桌面 renderer 是独立实例，日志不是重复处理同一个 screen。没有回退时不产生该类日志或提示。

设置页继续显示保存的 Ghostty 偏好与禁用选项，同时显示本地宿主的实际后端与原因；不是远端宿主后端声明。保存值仍由原设置服务控制，诊断不写入设置。

## 2. 可复现的 Windows 验收

在仓库根目录使用已安装的 Windows MSVC Rust 工具链。若 Cargo 不在 PATH：

```powershell
$env:PATH = "C:\Users\Bry\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin;$env:PATH"
cargo test --locked --offline -p codux --bin codux terminal_vt_backend_ui_native_window -- --nocapture
```

该命令复用 T3.3 的 Windows 原生窗口夹具。没有开启 Ghostty feature，也不使用真实用户配置。父测试为子进程生成 UUID 隔离目录，设置 HOME、USERPROFILE、APPDATA、LOCALAPPDATA、TEMP 和 TMP。子进程使用正式 GPUI 行 renderer、RuntimeService、TerminalPane 和 TerminalManager。

1. 首先验证原有 T3.3 可用预览、实际禁用和菜单跳过。可用预览只注入 UI capability，不计为 Ghostty 引擎可用。
2. 通过隔离 RuntimeService 保存 `ghostty`，回读文件和 summary。未创建实例时，选择器显示 Ghostty，禁用 Ghostty，说明构建不可用；不显示实际本地会话。
3. 从该 summary 生成配置，通过 `TerminalPane::spawn_with_pty_config` 创建真实 cmd PTY、新宿主 screen 和桌面 screen。注册新 pane，断言两实例均为 Alacritty，原因均为 `backend-unavailable`；创建状态和 toast 文案一致。重复注册同一 pane 不增加 toast revision。
4. 刷新真实原生设置窗口，核对同一行的选择值、禁用状态、实际本地后端和原始原因。读取隔离的真实 `live-rust.log`，宿主和桌面回退各恰好一条。对比回退前后 settings.json 字节，确认未被改写。
5. 仅关闭该测试创建的 PTY，继续原生选择切回 Alacritty、真实保存失败验证，最后写入完成回执并退出。

## 3. 实际证据

RED 在尚未增加报告逻辑时运行，真实窗口已创建。在创建新终端并注册后，实际状态为 `settings window ready`，期望值为 `New terminal uses Alacritty (backend-unavailable)`。子进程断言失败，父测试退出 101。保留原始日志。

GREEN 同命令复验成功，真实 Win32 可见窗口 HWND=`0x6cb1cbc`，逻辑尺寸 900×360。原生行实际渲染状态及创建反馈：

```text
T3.5 creation status and toast: New terminal uses Alacritty (backend-unavailable)
native row rendered: selected=ghostty, ghostty_disabled=true | New terminals only. Existing terminals are unaffected. Ghostty is experimental. | Preference: Ghostty | Ghostty is not included in this build. | New terminals use Alacritty in this build. | Actual local session backend: Alacritty · Ghostty is not included in this build. (backend-unavailable)
```

以上为真实窗口行 renderer 和 toast 状态字段的程序化断言，不是像素截图。主窗口复用已有 toast renderer，不新增渲染机制。

真实运行日志摘录（来自隔离 `live-rust.log`，不是测试拼造的日志）：

```text
[1796568875.751] [terminal] VT backend fallback source=host actual=Alacritty reason=backend-unavailable
[1796568875.812] [terminal] VT backend fallback source=desktop actual=Alacritty reason=backend-unavailable
```

两条日志分别恰好出现一次。回退前后文件字节相等，`service.reload_settings().terminal_vt_backend` 为 `ghostty`。实际读取：

```json
{
  "language": "english",
  "terminalVtBackend": "ghostty"
}
```

夹具随后验证切回与写失败。最终回读 `saved-settings.json` 仍为上述合法 Ghostty 设置，故意不可写的 `settings.json` 为目录。完成回执：`available preview, disabled, saved preference fallback, switch back, save failure verified`。

## 4. 命令与结果

所有 Cargo 命令均使用 `--locked --offline`。原始日志及同名退出码见仓库根 `target/t35-fallback-20261206/`。

| 日志前缀 | 实际命令 | Exit | Passed / Failed / Ignored |
|---|---|---:|---|
| native-red | `cargo test --locked --offline -p codux --bin codux terminal_vt_backend_ui_native_window -- --nocapture` | 101 | 0 / 1 / 0 |
| native-green | 同上，增加最小报告链后 | 0 | 1 / 0 / 0 |
| libs-full | `cargo test --locked --offline -p codux-runtime-live -p codux-terminal-core --lib` | 0 | runtime-live 340 / 0 / 1；core 152 / 0 / 0 |
| desktop-full | `cargo test --locked --offline -p codux --bin codux` | 0 | 339 / 0 / 0 |

两套全量均无 filtered tests。唯一 ignored 为 runtime-live 既有 `blackboard::terminal_owner::tests::owner_probe_child`，未新增 ignore 或 skip。桌面全量再次执行原生夹具，实际回退日志时间戳为 `1796569087.694` 和 `1796569087.703`，创建反馈、实际设置行和文件读回均通过。计数按每次运行记录，不重复累加定向与全量测试。

文件证据：[RED](../../../../target/t35-fallback-20261206/native-red.log)、[GREEN](../../../../target/t35-fallback-20261206/native-green.log)、[原始运行日志](../../../../target/t35-fallback-20261206/fixture-runtime.log)、[隔离夹具回读](../../../../target/t35-fallback-20261206/fixture-readback.log)、[两库全量](../../../../target/t35-fallback-20261206/libs-full.log)、[桌面全量](../../../../target/t35-fallback-20261206/desktop-full.log)。各同名 `.exit` 已回读。git diff --check exit 0，Cargo.lock 无改动。

## 5. 边界与待测试

- Alacritty 继续作为默认后端，Ghostty 为实验后端。本次只报告构造期回退，不改引擎选择机制。
- 不改系统 PTY、协议 DTO、wire、持久化键或 RequestedTerminalIdentity；不改变既有 pane/PTY，不新增输出或输入历史落盘。
- 不新增 Rust 依赖，不改 Cargo.lock，不下载、不重建 native、不启动 WSL。
- Windows feature-off 为本轮验收范围。Linux（含 Debian 10 基线和完整 agent 链接）、macOS 双架构和可信 XCFramework、跨设备新新/新旧、适用平台及 WSL 覆盖仍待测试，未执行、不计通过。Feature-on 真实 Ghostty 产品测试仍按 Phase 2/4 门槛。
- T3.6、G9、Phase 3 保持开放。回滚仅移除报告、状态提示及测试增量，既有安全回退不依赖报告逻辑。
- 未提交、推送或发布。本项不构成发布授权；实际发布仍按 Spec 独立确认。
