# T2.1 最小安全 FFI 层与版本校验

日期：2026-12-06。**Windows 验收通过，Linux、macOS 待测试。** 本次只完成 T2.1，不实现 GhosttyEngine，不改变系统 PTY、协议、设置键或已有会话。

依据：[T0.6 定案](phase0-route-decision.md)、[Windows 固定源码路线](phase0-windows-route.md)、[G4 复现比对](phase0-windows-reproduction.md)、[实施任务](tasks.md)。

## 1. 实现

- `codux-terminal-core/Cargo.toml` 新增默认关闭的 `ghostty-vt` feature，无新增 Rust 依赖，不改 Cargo.lock。
- `build.rs` 固定 tag `vt-1.0.2`，peeled commit `573c4a21e02311ae87844af26b6a7a179f82858e`。feature 开启时读取固定版 `version.h`，校验 major、minor、patch 和版本字符串必须精确匹配。检查比仅要求 `GHOSTTY_VT_VERSION_AT_LEAST(1,0,2)` 更严格。可用 `GHOSTTY_VT_INCLUDE_DIR` 指向实际安装头文件目录；默认使用仓内同 pin 头文件和附带的 MIT 许可证。feature 关闭时不读取头文件，也不链接 native 库。
- `src/ghostty_ffi.rs` 只绑定 version、build_info、terminal_new/free/set/vt_write。Rust 编译期断言 C 整数及指针宽度；运行时先解析两个版本查询符号，再检查完整版本字符串及 build_info 数值 1/0/2。发现缺库、缺符号或版本不符，立即返回明确错误，不调用终端创建函数。版本校验不是二进制来源认证；构建及分发仍按 T0.6 核验材料。
- `src/ghostty_ffi/native.rs` 封装库的加载与释放。Windows 使用绝对路径加载 exe 同目录的 DLL，仅从 DLL 目录和 System32 解析依赖。T0.6 仍交付 DLL 和 COFF import library；本层采用显式加载而非无条件导入 `ghostty-vt.lib`，否则缺 DLL 时 Windows loader 会在 Rust 代码执行前失败，无法回退。未混链 GNU 静态归档。Linux 使用 exe 同目录 `libghostty-vt.so` 和 `dlopen(RTLD_NOW | RTLD_LOCAL)`；macOS 采用 XCFramework 的静态库，设置 `GHOSTTY_VT_MACOS_LIB_DIR` 指向含 `libghostty-vt.a` 的 macOS 切片目录。未配置或缺静态库时返回 capability 不可用。已配置但不兼容的静态归档可能在链接阶段失败，不能在运行时回退。两平台源码已写完，未构建或运行。
- API 和 terminal handle 不可跨线程共享或移动（`Rc` 标记、借用关系）；库持有期覆盖所有 terminal。terminal 析构先调用配对的 `ghostty_terminal_free`，再释放回调 userdata。回调在 native 调用期间将借用字节复制为 Rust 所有的 Vec，使用 catch_unwind 隔离 Rust panic，随后返回 CallbackPanicked，不向 C 展开栈。终端初始化设置失败也走同一析构路径。该边界依赖可信 native 库遵守同步回调和指针有效期合同，不声称能隔离任意 native 崩溃或 abort。
- `headless_screen.rs` 保持原 facade。仅 Ghostty 请求在 feature 开启时探测 native 版本、符号与最小终端初始化。缺库等失败返回 `ghostty-init-failed: ...`；即使 FFI 探测成功，仍返回 `backend-unavailable`，因为 T2.2 尚未实现。实际 VT 引擎始终为 Alacritty；feature 关闭保留既有 `backend-unavailable`。构造期回退不改写请求偏好，并且发生在首字节处理前。

## 2. Windows 实测

环境：x86_64-pc-windows-msvc，Rust/Cargo 1.97.0。所有 Cargo 命令使用 `--locked --offline`。未下载、未重建 native 库、未启动 WSL。

复用 `poc-windows/reproduction-20261206/install/` 内现存产物，重算 SHA-256 与 G4 报告一致：

| 文件 | SHA-256 |
|---|---|
| bin/ghostty-vt.dll | `ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6` |
| lib/ghostty-vt.lib | `718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227` |

### 2.1 命令与结果

从仓库根目录运行。以下是 Windows 实测的环境设置，`$native` 指向既有复现产物。

```powershell
$native = (Resolve-Path "docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install").Path
$env:GHOSTTY_VT_INCLUDE_DIR = "$native/include"
$env:CODUX_T21_TEST_DLL = "$native/bin/ghostty-vt.dll"
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
```

定向测试和 feature-on 全量测试的 exe 目录不放 DLL；真实 native 测试从上述绝对路径加载。两项依赖外部部署夹具的测试标注 ignore，实测显式使用 `--include-ignored`，未跳过任何测试。日志位于仓库根目录 `target/t21-ffi-20261206/`，每个命令保留同名 `.log` 与 `.exit`。

| 日志前缀 | 实际命令 | Exit | Passed / Failed / Ignored |
|---|---|---:|---|
| red | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib ghostty_ffi -- --include-ignored` | 101 | 未运行；测试先写，缺 FFI 声明编译失败 |
| green1 | 同上，完成最小 FFI 后 | 0 | 4 / 0 / 0 |
| header-red | `cargo check -p codux-terminal-core --locked --offline --features ghostty-vt` | 101 | 不适用；隔离测试头文件 patch=3，编译期拒绝 |
| check-off | `cargo check -p codux-terminal-core --locked --offline --no-default-features` | 0 | 不适用；仍指向错误头文件，证明 feature 门控 |
| check-on | `cargo check -p codux-terminal-core --locked --offline --features ghostty-vt` | 0 | 不适用；恢复实际 1.0.2 头文件后同命令复验 |
| green-final | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib ghostty_ffi -- --include-ignored` | 0 | 5 / 0 / 0 |
| test-off | `cargo test -p codux-terminal-core --locked --offline --no-default-features --lib` | 0 | 152 / 0 / 0 |
| test-on | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib -- --include-ignored` | 0 | 157 / 0 / 0 |
| test-on-final | 同上，增加析构计数、失败初始化释放及缺符号断言后复验 | 0 | 157 / 0 / 0 |
| green-final-v2 | `cargo test -p codux-terminal-core --locked --offline --features ghostty-vt --lib ghostty_ffi -- --include-ignored` | 0 | 5 / 0 / 0 |
| check-on-vendored | `cargo check -p codux-terminal-core --locked --offline --features ghostty-vt`（清除 GHOSTTY_VT_INCLUDE_DIR） | 0 | 不适用；仓内固定头文件 |
| check-default | `cargo check -p codux-terminal-core --locked --offline` | 0 | 不适用 |
| test-default | `cargo test -p codux-terminal-core --locked --offline --lib` | 0 | 152 / 0 / 0 |

首轮 RED 原因是缺少 FFI 声明，共 21 个编译错误。没有执行测试，不能计为 21 个测试失败。头文件 RED 使用合成错误头文件，不修改真实安装目录。两类 RED 均保留，随后同一 Cargo 命令复验通过。计数按每轮独立记录，不累加重复测试。

### 2.2 行为核验

| 测试 | 实际验证 |
|---|---|
| rejects_wrong_version_and_build_info | 合成版本查询函数分别返回错误字符串、正确字符串但错误数值；均返回 VersionMismatch。未伪造或重建 DLL。 |
| missing_native_library_is_unavailable | 不存在的绝对路径、存在但非 native 镜像的文件均返回 LibraryUnavailable；缺库和版本不符有明确回退原因。 |
| callback_copies_borrowed_bytes_and_contains_panic | 修改原始借用缓冲区后，回调收到的 Vec 仍为原数据；Rust panic 被捕获。 |
| pinned_native_lifecycle_and_callback | 实际固定版 DLL 双重版本校验；缺符号返回错误；创建 20×4 terminal，输入普通字符与 CPR 查询，收到 `ESC[1;3R`；真实回调 panic 后返回 CallbackPanicked。正常、panic、模拟 set 失败路径各调用一次真实 free，共 3 次；检查回调捕获资源已释放。 |
| deployed_windows_facade_fallback | Ghostty 请求在创建前回退，实际引擎 Alacritty，明确原因，普通输出快照等同显式 Alacritty，偏好仍序列化为 `"ghostty"`。 |
| unavailable_ghostty_falls_back_before_processing_without_rewriting_preference | 既有 feature-off 测试保留：首字节前回退，replay 无应答/事件，实时 CPR/Bell 与 Alacritty 对齐，偏好保留。feature-on 全量也运行。 |

另将同一 feature-on 测试 exe 复制到隔离目录 `target/t21-ffi-20261206/deploy/t21-tests.exe`。从仓库根目录执行以下命令。第一轮不放 DLL，第二轮仅复制已有固定 DLL 到 exe 同目录（复制件哈希与上表一致）。

```powershell
$env:CODUX_T21_EXPECT_REASON = "ghostty-init-failed: native library unavailable"
& target/t21-ffi-20261206/deploy/t21-tests.exe --ignored --exact ghostty_ffi::tests::deployed_windows_facade_fallback
Copy-Item "$native/bin/ghostty-vt.dll" target/t21-ffi-20261206/deploy/ghostty-vt.dll
$env:CODUX_T21_EXPECT_REASON = "backend-unavailable"
& target/t21-ffi-20261206/deploy/t21-tests.exe --ignored --exact ghostty_ffi::tests::deployed_windows_facade_fallback
```

缺 DLL（deploy-missing）：exit 0，1 passed / 0 failed / 0 ignored。存在 DLL（deploy-present）：exit 0，1 passed / 0 failed / 0 ignored。两个场景均保留 Alacritty，且保存偏好不变。第二个场景证明实际 exe 同目录加载和 probe 成功，不代表 GhosttyEngine 可用。

最终测试二进制在新的 `deploy-final/` 目录重复上述两条 exe 命令（仅将路径替换为 `deploy-final/t21-tests.exe`）。`deploy-final-missing` 与 `deploy-final-present` 均 exit 0，各 1 passed / 0 failed / 0 ignored。

## 3. 待测试（未执行，不计为通过）

按用户 2026-12-06 决策，待用户安排环境后重启：

| 平台 | 验证清单 |
|---|---|
| Linux x86_64 | feature 开/关 `cargo check --locked --offline -p codux-terminal-core`；使用可信同 pin 的共享库及头文件，运行普通单元测试和 `pinned_native_lifecycle_and_callback`（CODUX_T21_TEST_DLL 指向绝对 .so 路径）；验证 exe 同目录加载、缺库、缺符号、版本不符、析构与回调。Debian 10 glibc 2.28 真实基线和完整 agent 离线链接仍待 G3。 |
| macOS arm64 / x86_64 | 两架构分别 feature 开/关 check、验证可信 XCFramework 本体和 macOS 切片、配置 GHOSTTY_VT_MACOS_LIB_DIR 与实际头文件；运行普通单元测试及显式 `pinned_native_lifecycle_and_callback --ignored`，验证静态链接、缺归档回退、运行期版本校验、回调与析构。双架构原生运行 0/2，签名及公证冒烟待 G5/T4.4。 |

本轮没有 Linux/macOS Rust check、native 链接或运行结果。真实新新/新旧互操作、适用平台/WSL 覆盖继续按原台账待测试。

## 4. 边界与回滚

T2.1 按 Windows 当前验收范围勾选。T2.2 及以后仍按原依赖实施；快照映射、引擎核心、查询应答接入 PTY、跨端协议、真实 Ghostty 产品回归及打包均未完成。本次不关闭 G3、G5、G8、G9 或 Phase 2/3/4/5。

回滚方式：关闭 `ghostty-vt`（默认）。FFI 模块和 native 依赖不参与构建，Alacritty 默认可用，设置中的 Ghostty 偏好不改写。Windows 后续发布仍遵循产品测试和 T5.1 独立确认条件，本次不是发布授权。未提交、推送或发布。
