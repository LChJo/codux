# T4.4 Windows 部署、许可证清单与打包验证

> 2026-12-07。Windows 子项实施及定向测试完成；T4.4 未勾选，G10/Phase 4 不关闭。T4.2/T4.3 未勾选。本报告不构成发布授权。

## 1. 固定产物及部署

沿用 [Windows 固定源码路线](phase0-windows-route.md)、[供应链核验](phase0-supply-integrity.md)、[受控复现](phase0-windows-reproduction.md) 与 [T4.2 实测](phase4-realworkload-regression.md)。本次只复制现有产物，不下载、不重建 native。

| 产物 | 原件/复制件 | SHA-256 |
|---|---|---|
| DLL | `poc-windows/reproduction-20261206/install/bin/ghostty-vt.dll` | `AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6` |
| COFF import library | 同一 install 的 `lib/ghostty-vt.lib` | `718A83DC52AEB5A4B4638C4FEDEE6010956783A4C2B28151D39729F0C1C2B227` |
| MIT LICENSE | 固定源码树的 `LICENSE` | `386211873E5B7A02F663AE4D7ADF96285999F91608F8F9F31FECFD0F4095E6F1` |

三件复制至 `apps/desktop/resources/ghostty/x64/`。DLL 使用 12-06 复现身份，而不是 12-04 初次 PoC 的不同 DLL 哈希；import library 两次构建字节相同。产品仍通过绝对路径动态加载 DLL，import library 仅留作构建材料，不入安装包，不链接静态 GNU 归档。

**Gating**：选择 feature-gated 部署。新增 Desktop 的 `ghostty-vt` 转发 feature（开启 Core 同名 feature）。仅 Windows x64 且显式开启 Desktop feature 时，build.rs 把 DLL 放到 Cargo profile 目录及 deps 目录。复用 ConPTY 的占用文件改名、复制、过期文件清理机制。原 ConPTY 部署不变。使用以前的依赖级 feature 命令可做隔离测试，但不会触发 Desktop 自动部署。缺 DLL 时正式 runtime 的安全回退不变；默认 Alacritty、系统 PTY 和配置留存上限不变。

打包必须明确设置 `CODUX_PACKAGE_GHOSTTY_VT=true` 并使用上述 feature-on 构建。脚本对已经部署的 DLL 和 vendor DLL 都核验固定 SHA-256；缺失、非 x64 MSVC 或哈希不符则报错。未设置开关时不含 Ghostty DLL、许可证或 native 依赖材料；不能把现存 DLL 当作 feature 开关。安装脚本在切回 feature-off 后移除旧实验 DLL/许可证材料，卸载时删除新增包文件。ConPTY 三件、wrapper helper 和 runtime-assets 保持原布局。构建 profile 可能共享旧 DLL；运行缺库测试应使用未部署 DLL 的目录，不将自动部署当作回退测试通过。

原件、vendor、实际 Cargo 部署的 profile/deps 两个副本测前/部署后/测后哈希一致。记录在 `target/t44-windows/dll-{before,deployed,after}.sha256`。

## 2. Notices / SBOM

`apps/desktop/scripts/release/windows-notices.mjs` 使用本机 Cargo 缓存，运行：

```powershell
cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-pc-windows-msvc
cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-pc-windows-msvc --features codux/ghostty-vt
```

按类型、名称、版本、来源排序，无时间戳。两个文件写入 Windows 包根：`THIRD-PARTY-NOTICES.txt`、`SBOM.json`。后者含 Cargo.lock 哈希、组件来源、版本、许可证声明及 native 文件哈希。ConPTY MIT 原文为 `conpty-LICENSE`；Ghostty MIT 原文为 `ghostty-LICENSE`。固定源码的 `deps/libghostty-vt-third-party.json` 与标记 linked 的 highway、simdutf、translate_c、uucode、wuffs 本地许可证文件放入 `ghostty-third-party/`；aro 在原清单标为 build，不计入 linked 清单。

实际离线生成：off 882 项，on 888 项（881 个第三方 Rust 包 + ConPTY；on 增加 Ghostty 与 5 个 native 依赖）。`gpui_shared_string`、`gpui_util`、`tree-sitter-graphql` 无 manifest license expression，后者声明 LICENSE 文件，保留原始信息而不猜测许可证。生成结果是目标平台过滤后的 workspace 依赖清单（包括 build/dev），不是精确的链接分析或许可证合规结论。Rust 原文许可证及未声明项的最终合规审查仍待发布前核验。固定 deps 归档内 uucode 只含 `LICENSE.md`，该文件引用的 `licenses/LICENSE_Bjoern_Hoehrmann`、`licenses/LICENSE_unicode` 未随归档提供（已核对解包目录与 tar 文件列表）。保留上游声明，不以别的包许可证替代；原文补齐列为最终核验缺口。

生成命令与产物：`target/t44-windows/generate-notices.mjs`、`notices.log/.exit`、`notices-off/`、`notices-on/`。打包脚本测试验证 on/off 内容、顺序确定性、显式开关、缺 DLL 拒绝、错误哈希拒绝、原有 wrapper/ConPTY 文件和卸载条目。未签名、未发布；mock installer 不是可安装发布产物。

另用真实离线 metadata 调用 Windows 正式 staging 入口（桌面 exe/helper 为 fixture，makensis 未执行）。`target/t44-windows/stage-package.mjs` exit 0，`package-off/` 含 882 组件、无 Ghostty DLL，`package-on/` 含 888 组件及固定 DLL。单独生成与包内 SBOM 字节一致：off SHA-256 `56B956BF05B38DB10136E75048F3A831107473F7B7D551EBFF2823C49158BB1C`，on `57F79B24F23A81408564503709736F04A0B84D7BDA90D4F7BC71575660BF057D`。包内 DLL SHA-256 与 §1 一致。

## 3. G13 文档修正

| 文件 | 本次核实及修正 |
|---|---|
| `crates/codux-terminal-core/README.md:12` | 默认 Alacritty、实验 Ghostty 由 `ghostty-vt` feature 控制。 |
| `apps/mobile/README.md:69`、`README.zh-CN.md:69` | 移动端 RemotePtySession + Alacritty headless 模型。 |
| 中英文 CHANGELOG Unreleased 第 18 行 | `codux-handoff` 不在当前 workspace；名称最小替换为 `codux-memory::transcript` 模块。核实 `crates/codux-memory/src/transcript.rs` 与 `transcript/read.rs` 的读尾部、窗口化和清洗入口，以及 `transcript/parse.rs`。不改已发布历史。 |
| `headless_screen.rs` 旧 2664 行 | 对照 HEAD 中旧注释，现位于约 3700 行的共同 responder 路径已无 Ghostty 专属描述（仅 CPR/DECRQM/DA1 和 worker queue barrier）。已修正，无需再改。 |

## 4. Windows 离线回归

日志根为 `target/t44-windows/`。Cargo 统一 `--locked --offline`，`CARGO_NET_OFFLINE=true`，串行测试。Core on 在未部署 DLL 的 profile/deps 目录运行，使用固定 DLL 的显式 `CODUX_T21_TEST_DLL`、固定 include 路径和既有 `CODUX_T21_EXPECT_REASON` 缺库判据。Desktop 显式 feature-on 编译触发部署。每个入口的 .log/.exit 和 .command（首轮）保留。

| 入口 | passed / failed / ignored | exit |
|---|---:|---:|
| Core off | 152 / 0 / 0 | 0 |
| Core on 隔离（include-ignored） | 257 / 0 / 0 | 0 |
| Runtime-live off，terminal_pty::tests | 61 / 0 / 1 | 0 |
| Runtime-live on，缺 DLL（CODUX_T42_EXPECT_MISSING_DLL=1） | 61 / 0 / 1 | 0 |
| Desktop off，terminal::tests | 141 / 0 / 0 | 0 |
| Desktop on（--features ghostty-vt），terminal::tests | 141 / 0 / 0 | 0 |
| Core 已部署 facade（CODUX_T22_EXPECT_DEPLOYED=1） | 1 / 0 / 0 | 0 |
| Runtime-live on，已部署（初轮未设置 CODUX_T26_EXPECT_GHOSTTY） | 60 / 1 / 1 | 101 |
| Runtime-live on，已部署（CODUX_T26_EXPECT_GHOSTTY=1，复验） | 61 / 0 / 1 | 0 |
| Build-script 部署专项（旧产物 RED；新产物 GREEN） | 0 / 1 / 0；1 / 0 / 0 | 1；0 |

Runtime-live 初轮实际 Ghostty 与旧夹具 Alacritty 预期不符；用既有显式环境变量重新运行整套，未改断言。唯一 ignored 是既有安装 CLI help 夹具（T4.2 已实测）。本次没有新增 ignore/skip。Core/desktop 无失败。Desktop 测试不是所有实际应用场景的通过证据。

对本轮 Core on 日志复用 `target/t26-a3-geometry/strict_geometry.py`（PowerShell 原日志为 UTF-16，先另存 UTF-8 副本）。A3.2/.4/.5/.6/.8/.11 严格几何仍为 0 passed / 6 failed / 0 ignored、exit 1（`a3-strict.log/.exit`）。不计 Cargo 通过或新增例外。

部署专项：`python apps/desktop/scripts/release/test-deploy-ghostty.py <compiled build-script-build.exe>`。旧产物无 DLL（RED）；新产物在隔离 profile 检查 off 不部署、on profile/deps 哈希、相同内容不重复覆盖、真实映射中的 DLL 改名安全替换、释放后清理（GREEN）。日志 `deploy-red.log`、`deploy-green.log`。测试使用 12-06 缓存的旧 build script 及本次 Desktop on 编译的 build script，不修改已安装应用。

Node release-scripts：现有六个脚本直接执行时，package-gpui 最终 exit 0；其余五个因本宿主 Node spawnSync 管道 EPERM（status=null）退出 1。保持判据不变，使用仅在 target 下的 `file-stdio.cjs` 将管道捕获改为文件描述符捕获，再跑全部原命令，6/6 exit 0。无 GitHub 发布，全部 dry-run/fixture。各脚本不是计数式测试框架，按入口统计。

| 脚本 | 直接 exit | 文件 stdio 复验 exit |
|---|---:|---:|
| test-bump-local-version | 1 | 0 |
| test-prepare-release | 1 | 0 |
| test-package-gpui | 0 | 0 |
| test-publish-github-release | 1 | 0 |
| test-render-homebrew-cask | 1 | 0 |
| test-agent-release-scripts | 1 | 0 |

原始日志 `test-*.log/.exit`，复验 `test-*-file-stdio.log/.exit`。新增 package 断言最终独立执行结果 `test-package-gpui-final.log/.exit`（0）。原 wrapper/agent 正式执行路径未改，既有 mock package 检查 helper 原样入包。

## 5. Linux CI 草案（不启用）

仅为后续准备，不放到自动触发 workflow 中，不改现有 CI。见 [Linux feature-on job 草案](phase4-ghostty-ci-draft.md)。

## 6. 留存的待测试项与门槛

- T4.2：[真实负载报告](phase4-realworkload-regression.md) 12 场景 = 1 通过 + 1 已知差异 + 10 待测试，新增合同违反 0、例外 0。不勾选。
- T4.3：[性能对比报告](phase4-performance-comparison.md) 18/18 个基准 exit 0；U10 A/B/C 仍待用户决定，未接受性能差异。不勾选。
- T4.4：Windows 实际发布安装/卸载与三平台 feature 开/关正式产物冒烟、macOS 双架构原生运行及可信 XCFramework/签名/公证、Linux agent 包与 Debian 10 完整链接、CI feature-on/off 实跑、许可证最终合规核验待测试。按 v16 不尝试其他环境。T4.4 保持未勾选。
- T3.6/G9/Phase 3：真实设备新新/新旧互操作、适用平台及 WSL 待测试。
- v20 六条 A3 严格几何 RED、v23 Ghostty 宿主 origin 未证恢复缺口保持开放，不计通过。精确几何使用默认 Alacritty。无新增合同例外。
- U10、T5.1 独立确认、Windows 测试完成后的条件性发布决策均不变。无运行时 VT/PTY/wrapper 逻辑改动、无新增历史落盘。
