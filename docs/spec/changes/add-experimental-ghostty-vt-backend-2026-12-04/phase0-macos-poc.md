# Phase 0 / T0.4：macOS 双架构原生环境与材料可行性核查

> 日期：2026-12-04；候选路线 A：官方 `libghostty-vt 1.0.2` C ABI + Rust 薄 FFI。
> 性质：**本地可行性核查完成，原生 PoC 未执行；G5/U4 不放行。** 不是 macOS 构建、运行或签名/公证通过记录。
> 合同：[tasks.md](tasks.md):27–31（T0.4）、39–43（T0.6）；[design.md](design.md):207–218（D10）、266（U4）；[implementation-gaps.md](implementation-gaps.md):69–76（G5）。
> 证据标识：[代码事实] 为本轮实际读取的源码/配置；[既有证据] 为已验收记录及本轮直接观察的本地事实（后者另标「本轮观察」）；[推断] 为建议、判断或估算；[未验证] 为无运行证据或超出可观察范围的事项。

## 1. 结论与边界

- [既有证据] T0.2 的路线 A 已在 Linux x86_64 完成普通功能 PoC（[phase0-linux-poc.md](phase0-linux-poc.md) §14.5–14.7、14.11–14.12），主控已确认为 T0.3/T0.4 候选。不可沿用其 §0–13 中断准备态的旧判定。正式版本及绑定路线仍由 T0.6 定案。Debian 10（U5）与路线 B 未实测不阻塞此次核查。
- [既有证据/本轮观察] 当前执行宿主为 Windows x86_64/Git Bash，WSL 仅 Ubuntu、Stopped；未找到现有可用且已获准的 macOS arm64 或 Intel x86_64 原生运行载体。两架构均无本地原生工具链实测。现有 CI 文件不是已获准环境或成功日志。
- [既有证据/本轮观察] 官方 `ghostty-vt-1.0.2.xcframework.zip` 期望 SHA-256 已在签名清单中固定；清单及签名文件本轮重算与此前 G14 核验完全一致。但在本轮可观察的候选材料位置未发现 zip 或解包后的 XCFramework，无法核对实际结构、静态库切片、头文件或最低系统版本。
- [推断] 路线 A 在 macOS 有清晰的静态集成路径（预编译 universal archive），没有发现必须改变 Spec 的静态障碍；**实际可链接/可运行性未知**。G5 的运行验收为 **0/2 架构**，U4 的签名/公证也无证据。不能以 Windows/Linux PoC、交叉产物、Rosetta 或 CI 配置代替。
- [推断] 当前只能向主控提交准备态缺口；不勾选 T0.4，不关闭 G5/U4，不进入 T0.6 正式定案。保持 Alacritty 默认、Ghostty 实验且 feature 默认关闭、系统 PTY 不变。

本轮只读核查限定于指定 Spec 包、既有 PoC 材料、工作区常规产物目录、本机命令解析与目录存在性、现有 CI/打包代码。没有搜索用户私有目录、密钥链、SSH 配置、凭据或内部网络，没有连接/启停任何外部机、VM、WSL 或 CI。没有下载/安装、解包、编译、运行测试或 PoC；没有签名、公证、发布动作，不进行漏洞复现或攻击输入。

## 2. 原生环境逐架构核查

### 2.1 本轮直接观察

| 检查 | 结果（非执行性可用性探测，除宿主识别及只读 WSL 列表外） |
|---|---|
| `uname -srm` | `MINGW64_NT-10.0-26200 3.6.4-b9f03e96.x86_64 x86_64`，不是 Darwin |
| `wsl.exe --list --verbose` | 仅 `Ubuntu`，`Stopped`，VERSION 2；未启动 |
| `command -v`：`sw_vers`、`xcodebuild`、`xcrun`、`clang` | 均未在当前 shell PATH 解析到 |
| `command -v`：`lipo`、`otool`、`vtool`、`plutil` | 均未在当前 PATH 解析到 |
| `command -v`：`codesign`、`spctl`、`notarytool`、`stapler` | 均未在当前 PATH 解析到（后两者在 macOS 通常可经 xcrun 解析） |
| `command -v`：`rustc`、`cargo`、`rustup` | 均未在当前 shell PATH 解析到。不能据此认定 Windows 本机未安装 Rust；既有 T0.3 有 Windows MSVC Rust 运行证据 |
| 常规 macOS 路径存在性 | `/Applications/Xcode.app`、`/Library/Developer/CommandLineTools`、`/System/Library/CoreServices/SystemVersion.plist` 在当前文件系统视图不可见 |
| 工作区 `target/` 顶层目录 | 可见 Windows x86_64、Android aarch64 与普通 debug/release 等目录；无 `aarch64-apple-darwin/`、`x86_64-apple-darwin/` 顶层目录 |

[既有证据/本轮观察] 以上由本机 shell 只读命令解析/存在性检查、`ls` 实际输出取得。PATH 不可解析不等于机器全盘不存在相关工具；Windows/MSVC 或 Linux Rust 工具即使可用，也不能执行原生 macOS 验收。

### 2.2 原生环境及材料矩阵

| 项目 | Apple Silicon arm64 | Intel x86_64 |
|---|---|---|
| Rust 目标 | `aarch64-apple-darwin` | `x86_64-apple-darwin` |
| 获准原生宿主 | **未发现** | **未发现** |
| Darwin OS/CPU、SDK、Xcode/CLT 实测 | 无 | 无 |
| 对应 Rust host/target/std、Apple linker 可执行性 | 无 | 无 |
| 预期库 | macOS universal archive 中 arm64 切片（源码线索） | 同一 archive 中 x86_64 切片（源码线索） |
| 官方 zip/实际 Mach-O 静态切片 | 期望哈希已知；文件未发现；切片未核对 | 同左 |
| 最小 Rust FFI 静态链接、版本、正常启动、feed/快照/应答/resize/释放 | **全部未运行** | **全部未运行** |
| 签名、Gatekeeper、公证与 stapling | 未授权、未执行 | 未授权、未执行 |
| G5 原生运行验收 | 未满足 | 未满足 |

[未验证] 此矩阵描述本轮可观察范围内没有可用、获准环境，不表示用户没有其他 Mac、合法环境或未共享的材料。没有远程连接、runner 查询、全盘搜索或虚拟机枚举；实际外部机器的可用性未知。x86_64 Rust target 在 arm64 Mac 上编译成功只说明交叉链接；即使有 Rosetta 运行记录也应单独记为转换执行，不计作本任务要求的 Intel 原生运行通过。

## 3. 官方固定版本材料与信任链

### 3.1 本地材料清单

[既有证据/本轮观察] 定向列出本变更目录、`poc-linux/vendor/`、`poc-windows/`、`target/`、`release-artifacts/`、`release-artifacts-local/`；在变更目录与两个 release 目录内对 `*xcframework*`、相关 Apple/macOS 名称做有界查找（遵守 ignore 规则；不是全盘或所有忽略目录的完整扫描）。变更目录内 XCFramework 名称命中仅为源码 `XCFrameworkStep.zig`、`xcframework.zig`、`GhosttyXCFramework.zig`，不是发布库；未发现 zip 或展开 bundle。两个 release 目录无可见 XCFramework/macOS 名称命中。vendor 清单实际包含以下材料：

| 材料（相对本报告） | 状态 |
|---|---|
| `poc-linux/vendor/SHA256SUMS`、`SHA256SUMS.minisig` | 已在本地，既有独立验签证据；本轮重算文件哈希一致 |
| `poc-linux/vendor/libghostty-vt-1.0.2.tar.gz`、`libghostty-vt-1.0.2-deps.tar.gz` | 在本地，G14 已核验；已有 Linux 解包树及头文件，非 Apple 预编译库 |
| `poc-linux/vendor/zig-x86_64-linux-0.17.1.tar.xz` 与 Rust 1.97.0 Linux 三组件及解包目录 | 在本地，目标 Linux x86_64；不是 macOS SDK/Rust host 工具链 |
| `poc-windows/` | Windows PoC 源码、构建和运行产物；不是 Apple 材料 |
| `ghostty-vt-1.0.2.xcframework.zip` | **未发现**；无实际 zip 哈希、档案清单或内含静态库检查 |

### 3.2 固定值与可复用供应链证据

[既有证据] [phase0-supply-integrity.md](phase0-supply-integrity.md) §3–5、7–9 已独立闭合路线 A 现存材料的签名→清单→文件→版本链；签名公钥 key ID `25023242db7d78f5`，签名时间戳 `2026-11-24T18:35:29Z`，公钥来源为官方 Installing 页并与签名源包内文档一致。复用该证据，不重新验签、不运行旧脚本、不访问网络。

[既有证据/本轮观察] 实际执行 `sha256sum`（仅两个小清单文件），以此前报告 §2 和本地清单内容对照：

| 文件 | 本轮实测 SHA-256 | 判定 |
|---|---|---|
| [SHA256SUMS](poc-linux/vendor/SHA256SUMS) | `1d898a3addba3e69014768eddbb3450eed242c87c563e2f43eaf573acc449f62` | 与已独立验签的清单一致 |
| [SHA256SUMS.minisig](poc-linux/vendor/SHA256SUMS.minisig) | `f61c37a02188af078ee59091b138c4c13b62b810625912500ff2cfb1a1296e5d` | 与此前签名文件一致 |

`SHA256SUMS`:3 记录的 macOS/iOS 官方资产：

- 文件名：**`ghostty-vt-1.0.2.xcframework.zip`**。
- **期望** SHA-256：`15477209ce86ad1c944f217e925c84acf796ecc51aba7a935aaa1a7769890bd6`。
- [既有证据] 发行目录：`https://release.files.ghostty.org/libghostty-vt/1.0.2/`（G14 §7；本轮仅记录来源，不请求 URL）。本地源包打包指南 `PACKAGING-LIBGHOSTTY.md`:23–48 说明此为发布目录及 XCF 资产名。

**重要区别**：[推断] 签名清单固定了正确资产的期望摘要；因为 zip 本体缺席，尚不能建立该 zip 的实测字节→摘要→版本链，亦不能做实际静态切片检查。G14 路线 A 已关闭的现存材料缺口不必重开，但新增 macOS 发布资产的文件级完整性必须在收到文件后核验。原 G14 §8 的限制仍保留（单通道公钥锚、未逐文件验签、工具链签名链等）。不给缺失资产任何完整性通过结论。

## 4. 双架构静态库形态、SDK 与最低系统版本线索

[代码事实] 本轮实际读取的固定版本解包源码位于 `poc-linux/build/libghostty-vt-1.0.2/`（下表相对该目录）。这些是**源码布局与构建意图**，不是对尚未取得的官方 zip 内容的实测结果。

| 源码锚点 | 可确认的设计 | 对补验的意义 |
|---|---|---|
| `src/build/GhosttyLibVt.zig`:163–205 | `initStaticAppleUniversal` 分别创建 aarch64、x86_64 两个 macOS static archive，经 `LipoStep` 合为 `libghostty-vt.a`，登记 `.macos_universal` | 不应假设 zip 内必须有两个单独 macOS 库目录；应从 plist 选 macOS library 并检查 fat archive 两个切片 |
| 同文件 :207–231、921–961 | 其他 Apple platform 按 SDK 检测添加，XCFramework 附 `ghostty/*.h` 与 `GhosttyVt` module map，安装名 `lib/ghostty-vt.xcframework` | 选择 `SupportedPlatform=macos`，不得误选 iOS/device/simulator；module map 不是 Rust ABI 验证 |
| `src/build/Config.zig`:998–1022、1029–1038 | `osVersionMin(.macos)` 为 13.0.0，generic macOS target 使用该最低版本 | 与 Codux 14.0 最低版本静态方向一致，实际 archive/object 的 minos 与符号仍需检查 |
| `PACKAGING-LIBGHOSTTY.md`:253–255、432–436 | 上游文档称 XCFramework 源构建需要开启 `emit-xcframework`，普通 macOS 库构建不强制 Xcode；列 macOS 13+ 为 Tier 1 | 使用官方预编译路线时原则上不需要为 Ghostty 安装 Zig；不能据此证明官方压缩包具体部署目标或本机 Xcode 就绪 |
| `include/ghostty/vt/version.h`:35–60、77–84 | 头文件宏为 1.0.2，并提供版本检查宏 | 后续用 zip 自带头文件与同一 pin 的 FFI，检查运行库报告版本，不能仅使用源包版本代替运行检查 |

[推断] 官方预编译路线避免 Zig 源构建工具链进入日常发布，但消费者仍需可用 macOS SDK、Rust 标准库目标、Apple clang/linker 及 Mach-O 检查工具。实际 XCFramework 的 plist `AvailableLibraries`、`LibraryIdentifier`、`LibraryPath`、`HeadersPath`、`SupportedArchitectures`、平台及最小 OS 版本均未读到；不预填目录名，也不假定没有额外 system libraries/frameworks。源包自建 macOS 库、交叉编译或路线 B（此前仅 arm64 预编译线索，x86_64 需源构建）不作为本轮替代验收，改变路线另行决策。

## 5. 现有 CI / 打包入口（静态配置，不等于 runner 运行能力）

| 文件（仓库根相对路径） | 实际读到的配置 | 对 T0.4 的限制/复用点 |
|---|---|---|
| `.github/workflows/ci.yml`:17–40 | OS 矩阵 `windows-latest, macos-26`；macOS/CMake deployment target `14.0`；stable Rust，cargo check、terminal runtime test | 通用 CI 不显式拆分 macOS 两种 CPU，也没有本轮 XCFramework 验收日志 |
| `.github/workflows/build-desktop-test.yml`:20–47、86–107 | 允许 unsigned；macOS 仅 `macos-aarch64`/`aarch64-apple-darwin`，另有 Windows；构建并检查 DMG/EXE 文件非空 | 不是双架构签名/运行冒烟，不能用 DMG 非空代替执行证据 |
| `.github/workflows/release-gpui.yml`:20–22、64–79 | 桌面发布矩阵有 arm64 与 x86_64，均用 `macos-26` | 可继承目标及分发粒度；runner label 相同不足以证明实际物理 CPU、x86_64 原生运行或 runner 可用性 |
| `.github/workflows/release-macos-formal.yml`:29–30、76–87、113–141、164–175、190 起 | 两目标均 `macos-26`，Rust target 安装、打印 OS/Xcode/SDK、导入签名证书、构建打包、上传且另有 publish job | 有 formal 打包入口，**不是本轮可执行 PoC**；发布工作流涉及受限动作，不触发，不查看实际凭据 |
| `.github/workflows/release-agent.yml`:80–108 | agent 有 `macos-aarch64`/`macos-x86_64` 两个 target，均为 `macos-26` | agent 支持目标不意味着可开启实验 Ghostty；本轮 agent 保持 Alacritty |
| `apps/desktop/scripts/release/package-gpui.mjs`:42–69、107–148、367–368 | `.app`/DMG 打包、codesign/notarytool/stapler 入口；`LSMinimumSystemVersion=14.0` | Codux SDK/部署合同应保持 14.0；签名公证需另行授权及实际验收 |

[代码事实] 上述配置定义的两个 macOS target 与 deployment target 是确定的，未读取任何 CI 运行结果或实机 OS 信息。没有触发 workflow、改 CI、访问或核对 secrets 是否已配置。不能以同一 `macos-26` 标签断言 runner 原生架构，尤其 Intel 运行证据必须单列。

[推断] 不用现有正式 release 工作流作 PoC（其包含证书导入、签名/公证及发布步骤）。若未来授权使用 CI 或远端环境，须另行明确两个原生环境的来源及权限，使用不发布的隔离验证；本任务不发起或配置该执行路径。

## 6. 最小补充条件与后续验收（待授权，非本轮执行命令）

### 6.1 用户需提供或确认的最小条件

| 编号 | 条件/交付 | 现状 | 依赖与限制 |
|---|---|---|---|
| M1 | 可供隔离执行的原生 Apple Silicon Mac（arm64） | 无获准可用环境 | 用户提供可用环境或由用户/其授权执行方在该原生机上产生验证记录；明确只读探测、构建/运行范围 |
| M2 | 可供隔离执行的原生 Intel Mac（x86_64） | 无获准可用环境 | 同上；不把 Rosetta、Windows 交叉编译或同一 arm64 runner 的 x86_64 target 代替 Intel 原生 |
| M3 | 两台环境具备已安装/获准使用的 Apple CLT/Xcode 与 macOS SDK，Rust host + 同架构 target/std（优先复用经核验的现有工具链，例如与 Linux PoC 同版本 Rust 1.97.0），Apple linker、文件/哈希/plist/Mach-O 检查工具 | 未核实 | 必须先做只读探测；记录版本、SDK 路径及 deployment target=14.0。缺少工具则停止，另行取得安装或提供已配置环境的授权；不要求本任务安装 Zig |
| M4 | 官方 `ghostty-vt-1.0.2.xcframework.zip` 本地副本，配合已核验清单与签名 | 未发现 zip；摘要已固定 | 优先由用户放入指定隔离材料目录，或另行明确授权仅取得该官方资产；收到后验证摘要/来源（见 §3）；不得从不明缓存或第三方库替换 |
| M5 | 后续独立隔离 PoC 写入、解包、链接、普通功能执行与保存日志授权 | 当前仅核查授权 | M1–M4 满足并无环境冲突才执行；无生产代码或 CI 修改，无网络构建 |
| M6 | Developer ID 签名/Apple 公证工作流与专用测试产物的明确授权，由获准环境管理者提供受控签名能力 | **未授权、未验证** | 在双架构普通功能通过后，独立签名/公证冒烟；不要求在聊天中提交私钥、密码、令牌，不使用生产发布流程 |

[推断] 即使用户现阶段只能提供 M1，仍可在后续单独验证 arm64 并保留 Intel 缺口；不能由单架构通过关闭 G5。若用户无法提供两种原生环境，应由主控保留/延期实验后端的 macOS 发布，不擅自把主平台缺席改作 U5 的 Linux 降级例外。本次报告已能完成核查任务，不因缺少执行授权而发起新运行。

### 6.2 验收记录模板（仅列应收集的证据）

每架构均须独立出具记录；下列项目全部是 [未验证]，不是已执行的命令或通过结果：

| 阶段 | 记录与退出条件 | 当前 arm64 / x86_64 |
|---|---|---|
| A 环境探测 | 原生 CPU/OS（`uname -m`、`sw_vers`、必要时硬件/转换状态确认）、`xcodebuild -version` 或 CLT 信息、`xcrun --sdk macosx --show-sdk-path` / `--show-sdk-version`，Apple clang/ld、`rustc -vV` host、cargo、所需 target/std。确认未使用 Rosetta，配置满足 14.0 部署目标；发现缺项停止 | 无 / 无 |
| B 材料核验 | 对实际 zip 重算 SHA-256 等于 §3 期望值，清单/签名哈希保持匹配；只在隔离目录安全解包，列出 `Info.plist` `AvailableLibraries`，核对 macOS archive 路径、头文件版本 1.0.2 与 license。`file`/`lipo -archs` 断言 macOS archive 含 arm64 与 x86_64。`otool -l`/`vtool`（适用时检查 archive 内 Mach-O 对象）确认平台、minos、必要符号/依赖；不凭名称或源码宣称切片通过 | 无 / 无 |
| C 原生链接 | 使用实际 macOS 静态 `.a`（不是 dylib/Windows `.lib`/iOS），同 pin 头文件及 T0.2 薄 FFI 普通功能探针。分别以 `aarch64-apple-darwin` / `x86_64-apple-darwin` 显式目标构建；记录工具版本、部署目标、链接参数、耗时、产物哈希/架构、退出状态；`file`/`lipo`/`otool -L` 证明目标架构且无 libghostty-vt 动态依赖，必要系统库实际链接成功 | 无 / 无 |
| D 正常启动与功能 | 原生目标程序运行退出 0；头文件版本与 `ghostty_version()` 一致，记录 `ghostty_build_info()` 可用信息；feed 正常文本→formatter/快照读回两行→普通 DA1/CPR 的 WRITE_PTY 应答→resize 100×30 回读→同线程正常释放。回调复制借用数据，确认线程归属与无重入；对照 Linux §14.6 的正常功能证据，不宣称整个 Codux 快照/应答合同已经实现 | 无 / 无 |
| E 部署与签名公证 | 在明确授权后使用独立测试产物完成对应两架构签名与验证、提交公证并记录 Accepted 状态、对适用的 app/DMG stapling 与验证、Gatekeeper/正常启动冒烟；记录脱敏结果及签名后产物哈希。无发布动作。无签名/仅 ad-hoc 签名不等于 Developer ID 和公证通过 | 无 / 无 |

[推断] T0.4/G5 原文运行门槛为 C+D 两架构可运行的最小记录，前置 A+B 必须具备；U4 还要求签名/公证冒烟（E）。普通运行完成但 E 未授权时应分别写明「两架构功能门槛满足、U4 尚未闭合」，不把签名归为自动通过。T0.4 的最小验证不等同 Phase 2 全量契约回归或 T4.4 正式打包完成。对最低 OS 的 Mach-O 静态检查仍不是 macOS 14 实机运行证明；若要声明最低 OS 支持，后续需原生 macOS 14 基线验证并记录实际 OS 版本，保持 U4/T4.4 的发布语义。

## 7. 职责、契约与兼容边界（继承 Spec，无新增架构）

下表是 [既有证据] Spec 的 D1–D8、D10 设计合同，不表示这些设计已实施。本轮核查面向**执行宿主静态链接并运行 VT 内核的准备条件**，未验证实际链接/运行，也不是 PTY 或渲染迁移。

| 角色 | 本轮方案约束 | 契约落点（Spec） |
|---|---|---|
| 交互端：macOS 桌面 pane | 设置选择默认 VT 后端，偏好仅作用于新 VT 实例；默认 Alacritty，Ghostty 实验。GPUI 继续消费相同 DTO | `terminalVtBackend` → `SettingsSummary` → `TerminalConfig` → pane model；design §1.2、D1/D3/D4/D5；本轮不接线 |
| 执行宿主：本地桌面会话及 pane worker | 在 worker 线程独占 VT engine；macOS feature 开启通过官方静态 C ABI + 最小安全 FFI 实现 Ghostty；系统 PTY 不被替换 | `HeadlessTerminalScreen` facade / `VtEngine` / `TerminalPtyResponder`，D1/D2/D7/D10；原生 PoC 只证明 C ABI 链接与普通功能 |
| 资源宿主：本机操作系统及终端输出/历史存储 | 保留系统 PTY、进程管理、RingHistory、CaptureReader 和现有 keyframe/baseline；native 静态库为固定版本构建输入，不把 native snapshot 上 wire 或持久化 | D5/D8/D10；OS PTY resize 与 VT resize 分离；worker 回调接现有 responder |
| 远端/agent/移动控制路径 | 远端宿主自主决定（本轮 Alacritty），移动端固定 Alacritty，桌面远端 pane 后续可按本地偏好；不引入新网络端口或远程后端选择 | D5 `TerminalPtyConfig.vt_backend` 拟 `serde(skip)`；现有 DTO/keyframe 协议保持 |

[推断] macOS 原生验收只决定 D7/D10 的平台可行性，不引入新端口、线协议、UI、PTY 能力或资源宿主持久化方式。构建层面应保持 `ghostty-vt` feature 关闭的发布路径完全不依赖 Apple Ghostty 资产；feature 开启的静态链接失败须作为构建失败处理，不能声称运行时回退可修复链接失败。若初始化/版本探测失败，后续依 D6 在首字节前回退 Alacritty 并报告原因，不改写偏好、不热切既有实例。运行期严重问题则停发实验构建/切回 Alacritty 后新建终端，既有实例按 Spec 处理。

## 8. 阶段依赖、灰度/回滚与人日粗估

[既有证据/推断] 依赖关系：T0.2 候选确认 → T0.4（M1–M5 后 A–D、M6 后 E）→ T0.6（汇总 T0.1–T0.5、版本/平台决策）→ T1.1 → Phase 2/3 → T4.4 双架构发布回归 → Phase 5 用户确认。按 tasks T0.6/T4.4/T5.1 及 design §6–7：

| 门槛/触发条件 | 当前判定/动作 |
|---|---|
| 候选路线 A / T0.2 功能前置 | 满足；不要求重复 Linux PoC |
| T0.4 本次准备态核查 | 已形成记录；缺环境/材料/权限即止步 |
| G5 两原生架构运行 | **不放行**（0/2，有证据缺口，不是已运行失败） |
| U4 两架构签名/公证 | **不放行**（未授权、未执行） |
| T0.6 | **仍不放行**。G5/U4 未闭合；另有 U5；T0.3/G4 核心通过但官方 Windows zip 或接受本地固定构建路线仍待决定（[phase0-windows-poc.md](phase0-windows-poc.md) §7）；路线 B 未实测不假装已通过。G14 路线 A 现存材料已验签，不重复阻塞其 pin 证据 |
| Phase 2 以后实验后端发布路径 | 主平台缺口保持阻塞；不把缺席视为通过，未确认不得灰度；Phase 1 的前置 T0.6 也未满足 |
| 后续若 archive 不可信、切片缺失、minos 高于 14.0 或链接/启动/功能失败、签名/公证不通过 | 停止当次路线放行，保存记录，隔离产物；不得降级信任检查或静默扩大范围。若无可行对策，提交主控/用户决策，不改 Spec |
| 回滚/灰度 | 本轮只有报告，无代码回滚；不删除现有材料。未来 PoC 可在获准后删除其隔离产物。生产保持 feature 关闭且 Alacritty 默认稳定；仅在 Phase 4 通过且获用户同意后受控实验发布；严重问题停止实验发布、用户设置切回 Alacritty 仅作用新实例 |

[推断] 仅估算本次缺口补齐的**后续**投入，不是已经发生的耗时，也不是整个 Phase 0/双 VT 实施工期。假设已提供两台可用、无冲突原生宿主及同一可信 zip，工具已配置可离线使用，复用 T0.2 探针，不新增生产代码；1 人日按一个工程师完整工作日计。范围如下：

| 工作 | 人日区间 |
|---|---:|
| M1–M5 到位后的双方环境/材料核验与记录 | 0.5–1 |
| arm64 最小原生链接/功能复验及记录 | 0.5–1 |
| x86_64 最小原生链接/功能复验及记录 | 0.5–1 |
| M6 授权后的两架构签名/公证冒烟及证据整理 | 1–2 |
| 汇总门槛与失败/差异记录供主控 T0.6 | 0.5–1 |
| **合计** | **3–6 人日** |

不含签名公证的部分合计 **2–4 人日**，只完成 G5 运行检查，不代表 U4 已过。排除项：申请/获取真实 Mac、环境安装/迁移、资产下载等待、签名账户/证书申请、Apple 公证排队等待、CI/远程资源开通、重大 ABI 修复或改换库、自建 XCFramework、正式 Codux 全量回归、Phase 1–5 实施、最低 macOS 版本专项环境获取。上述条件失败时须先重新估工；日历工期取决于用户授权及环境可用性，不把等待时间伪算成人日。两架构可并行执行但总人日不变。

## 9. 未验证清单及本轮变更

1. [未验证] 原生 arm64/Intel Mac 的实际访问授权、CPU/OS（含是否转换执行）、SDK/Apple linker、Rust target/std 与工具版本及环境冲突情况。
2. [未验证] 官方 XCFramework zip 本体、实际文件哈希、plist、静态 Mach-O 双切片、头文件/许可证、minos、系统依赖、符号/ABI；签名清单相同不是该 zip 文件已验签。
3. [未验证] 两架构原生链接、版本运行检查、正常启动、快照、WRITE_PTY、resize、线程归属、资源释放、macOS 14 运行基线；均未尝试。
4. [未验证] 两架构签名、Gatekeeper、公证、stapling 与打包运行；明确另需授权，未读取签名凭据。CI runner 实际硬件、可用性与历史实测记录未知。
5. [未验证] 源构建备选与路线 B 的 macOS 验证、移动平台、真实 Codux 集成/性能/回归均排除。本地搜索范围以 §2/§3 为限，并不证明其他机器或不可见目录不存在材料。

**唯一写入**：本报告 `docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/phase0-macos-poc.md`（新建，开始前目录列表确认无该文件）。不修改 `tasks.md`、`design.md`、现有报告、共享 `implementation-gaps.md`、PoC 目录、任何生产代码、依赖、CI 或配置；不提交、推送。Git 初始状态为 `main...origin/main`，仅 Spec 目录既有未跟踪。由主控汇总 G5；本报告不改变原任务勾选或台账。

**最终建议：[推断] 准备态核查交付完成；T0.4 原生 PoC 尚未执行，G5/U4 未满足，不放行 T0.6。** 最小后续输入为两种获准的原生 Mac 环境、已配工具链、官方 1.0.2 XCFramework zip 与隔离 PoC 执行授权；签名/公证另行授权。保留 Alacritty 稳定默认路径。
