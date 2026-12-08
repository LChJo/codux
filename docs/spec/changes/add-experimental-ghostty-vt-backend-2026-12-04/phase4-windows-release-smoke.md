# T4.4 Windows 正式构建、安装包与许可证原文核验

> 2026-12-07。离线 Windows x64 MSVC 实测。此报告记录具体子项，不关闭 T4.4 或 G10，不构成发布授权。

## 1. 范围和输入

沿用 [Windows 打包报告](phase4-packaging-windows.md) 的产物身份和判据。在当前 2.1.5 工作树构建，不递增版本、不发布。Desktop 的 `ghostty-vt` 默认关闭，系统 PTY 不变。固定 Ghostty 1.0.2 DLL SHA-256 为：

`AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6`

本次核对 vendor DLL 哈希与固定值一致。不重建 native，不下载，不签名，不调用远程 CI。Cargo 1.97.0 经本机路径调用，所有构建及 metadata 使用 `--locked --offline` 和 `CARGO_NET_OFFLINE=true`。NSIS 实测版本为 3.12（`makensis-version.log/.exit`，exit 0）。

全部日志位于 `target/t44-release-smoke/`。每项命令和退出状态记在同名 `.command` / `.exit` 中。构建与打包具体结果见 §5。

## 2. 正式安装、启动与卸载：未执行（环境隔离阻断）

实际安装前只读查询：

- `HKCU\Software\Codux`：`InstallDir = D:\Program Files\Codux`。
- `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Codux`：存在，值如下。

| 值 | 安装前 | 回读 |
|---|---|---|
| DisplayName | Codux | 同前 |
| DisplayVersion | 2.1.5 | 同前 |
| DisplayIcon | D:\Program Files\Codux\Codux.exe | 同前 |
| Publisher | duxweb | 同前 |
| InstallLocation | D:\Program Files\Codux | 同前 |
| UninstallString | "D:\Program Files\Codux\Uninstall.exe" | 同前 |
| QuietUninstallString | "D:\Program Files\Codux\Uninstall.exe" /S | 同前 |
| NoModify | 1 | 同前 |
| NoRepair | 1 | 同前 |
| EstimatedSize | 264598 | 同前 |

已存在桌面 `Codux.lnk` 和开始菜单 Programs/Codux 目录。正式 NSIS 使用固定 HKCU 登记键和快捷方式，卸载会删除它们。仅指定 `/S /D=<dir>` 无法隔离这些共享对象。当前执行权限限定于工作区写入，不能保证恢复外部既有注册表和快捷方式，且不得触碰用户既有安装或数据。因此 off/on 均未执行安装、已安装 exe 启动或卸载；没有安装/启动/卸载退出码，不宣称冒烟通过。

计划在隔离 Windows 用户或虚拟机中执行真实 `setup.exe /S /D=<无空格外部目录>`（/D 最后一项），核对安装布局与进程窗口存活、受控关闭，随后 `Uninstall.exe /S`，检查包文件、登记键和残留。此项不以解包替代。

`registry-before.log` 与 `registry-after.log` 的 SHA-256 均为 `1427B615FB8F0769E76B8EF17F32BBC093FA5482AEA107F5CAB5581A959A6444`，回读字节一致（`registry-compare.log`）。没有安装导致的登记值覆盖，不需要恢复。`install-smoke.exit` 为 NOT_RUN，而非 0。

## 3. Rust 组件原文清单核验

实际执行：

```powershell
cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-pc-windows-msvc
cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-pc-windows-msvc --features codux/ghostty-vt
```

两次 exit 0。off/on 的第三方 Rust 包按名称、版本、来源、license、license_file、manifest_path 比较，均为 881 项，集合完全相同。对同一份集合核验一次，两个模式都适用。

方法：读取各 metadata manifest 所在的本机固定 Cargo registry/src 或 git checkout。先检查显式 license_file、包目录 LICENSE/COPYING/NOTICE 等，再对缺失项检索包内子目录和 README；Git 相对路径引用核对其实际原文，未明确关联的仓库根原文只作为候选。记录候选文件路径、大小、SHA-256、条款特征和声明中未定位的项。例如 Apache-2.0 只出现短版权声明或 URL 不算完整原文，MIT 需有授权及免责声明特征。对 registry 例外再从对应版本本机 .crate 归档核对文件名，未使用其他包的同名许可证替代。

| 分类 | 组件数 | 判据 |
|---|---:|---|
| MARKERS_ALL | 800 | 声明中的各标识均找到包内原文特征或明确 Git 引用 |
| REVIEW | 68 | 部分或全部声明未找到原文特征，含仅 README/短通知/失效引用 |
| NO_TEXT | 8 | 未定位原文候选 |
| ROOT_CANDIDATE | 2 | 仅仓库根候选，需确认适用关系 |
| UNDECLARED | 3 | manifest 缺 license expression，保留原始值 |
| 合计 | 881 | 逐项核验记录完整 |

`rust-license-audit.json` 含 881 条逐项记录；`rust-license.log/.exit`（0）及 `rust-exception-archives.log/.exit`（0）含例外。分类是本地清单级文本特征核验，不是对全部许可证逐字等价、SPDX 正确性、链接范围、转授权条件或法律合规的结论。包括 build/dev 的目标平台 workspace resolution 也不等于最终二进制链接清单。声明使用 OR 的包即使有一个原文，也保守记录其他选项未定位；不视为许可证违规。

三个无声明项保持原样：`gpui_shared_string`、`gpui_util`（license/ license_file 均为 null，存在相对路径引用但不据此填入表达式），`tree-sitter-graphql`（license=null，license_file=LICENSE，文件存在且有 MIT 原文特征，但不推断 manifest）。详细例外见附录。

## 4. uucode 引用原文：离线缺口

固定 deps 解包目录的 `uucode-0.2.0-ZZjBPm6FVgBcY-79AHV8ckQj86z0JwOyVyj89VeZrEiv/LICENSE.md` 存在，含 MIT 原文并引用以下两个文件：

- `licenses/LICENSE_Bjoern_Hoehrmann`
- `licenses/LICENSE_unicode`

检索 `apps/desktop/resources`、Windows 固定源码及 deps 树、本机 Cargo registry/src 与 git/checkouts、本地 vendor 目录，脚本 `search-uucode.py` exit 0，`uucode-search.log` 无对应文件名匹配；Cargo registry/cache 也没有 uucode 包。固定解包目录没有 licenses 子目录。固定源码与 vendor 的 LICENSE.md SHA-256 均为 `312E901E142BE2477B4CA859E9311F9E3F80D33372991759B7921C1893605F33`（`uucode-source.log`）。上一轮固定归档文件列表亦未包含这两个路径。

因此不修改 `ghostty-third-party/` 或原 notices 输入，不伪造、不使用其他组件的许可证替代、不下载。两个文件仍缺，需用户提供可核验材料或另行授权取得固定来源原文。正式 on 包仍应含现有 LICENSE.md 及其他已有 native 许可证。

## 5. 正式构建及包体验证

构建入口：

```powershell
cargo build --locked --offline -p codux -p codux-wrapper-helper --release --target x86_64-pc-windows-msvc
cargo build --locked --offline -p codux -p codux-wrapper-helper --release --target x86_64-pc-windows-msvc --features codux/ghostty-vt
```

同一 release profile 依次构建两套。off 打包在 on 构建前完成，各自输出目录隔离。正式入口 `node apps/desktop/scripts/release/package-gpui.mjs`，设置 `CARGO_BUILD_TARGET=x86_64-pc-windows-msvc`、`CODUX_PACKAGE_VERSION_PREPARED=2.1.5`（本次现版本已重新构建）、`RELEASE_STAGE_DIR=target/t44-release-smoke/installers`、`RELEASE_BUILD_ID=windows-off/on`、`RELEASE_ARTIFACT_SUFFIX=off/on`、`RELEASE_WRITE_SHA256=true`、`RELEASE_WRITE_STABLE_ALIAS=false`。off 未设 `CODUX_PACKAGE_GHOSTTY_VT`；on 设为 true。未设 `CODUX_TEST_SKIP_MAKENSIS`、`CODUX_PACKAGE_GPUI_TEST_MODE` 或 binary override。使用 `CODUX_TEST_PACKAGE_DIR` 仅复制实际 staging 以便比对，仍执行真正 makensis。未设签名变量，不访问凭据。

| 项目 | feature-off | feature-on |
|---|---|---|
| release build | exit 0，4m 41s | exit 0，3m 31s |
| 正式 NSIS package | exit 0 | exit 0 |
| 7z 实际安装包解包 | exit 0 | exit 0 |
| 解包与 staging 逐文件哈希核验 | exit 0，529 个文件无差异 | exit 0，541 个文件无差异 |
| SBOM 组件数 | 882 | 888 |
| Ghostty 材料 | 无 DLL、LICENSE、third-party 或 import library | 固定 DLL、Ghostty LICENSE、5 个 linked 依赖许可证和清单；无 import library |

off 实际产物 `installers/windows-off/codux-2.1.5-windows-x86_64off-setup.exe`：
- 安装包 80,658,306 字节，SHA-256 `4F44CF596C43FCB3CDECE00C059D5B4E8F8E5269D1F9013E6631BC072C13A79D`。
- Codux.exe 190,920,704 字节，SHA-256 `D069D29E0A0D4CA4A163799B182E42D0E0A20A5F8AC061E87A391EE6504A7C3F`。
- wrapper helper 16,730,624 字节，SHA-256 `C8AEF365B293DDD6AE53708D2C2A78BE45C93881A3A7AB989ABC13486E7BB7B8`。
- SBOM SHA-256 `56B956BF05B38DB10136E75048F3A831107473F7B7D551EBFF2823C49158BB1C`，与上一轮基线一致。Notices SHA-256 `224E18F5DED52933D823C86E9E0D0A6CA774D57F4C07CD09BEFFE6B494C53864`。
- 7z 识别为 NSIS-3 Unicode、LZMA 实际安装包，531 个归档文件；实际 payload 529 个文件逐字节哈希均与 staging 一致，ConPTY 三件与 wrapper 保留。

on 实际产物 `installers/windows-on/codux-2.1.5-windows-x86_64on-setup.exe`：
- 安装包 81,540,878 字节，SHA-256 `6634573A3A098BD3EC65E2E6137088576D47F6A165E39603B423B4346BCEFE06`。
- Codux.exe 191,049,728 字节，SHA-256 `3BD589F8E1430EEA13CEA62A3D1AD49F6ABAC2426043C1BCA926578333AE9EC0`。
- wrapper helper 16,730,624 字节，SHA-256 `AB8C8770400CDB298F5123E06DA30739F3ECA5B327FD8E152F9870B5C0872676`。
- SBOM SHA-256 `57F79B24F23A81408564503709736F04A0B84D7BDA90D4F7BC71575660BF057D`，与上一轮基线一致。Notices SHA-256 `555E5C7881F0D31BDC4F3050EAE8906A850E974D2DEFFA8B449AA14470D51CB9`。
- 7z 识别为 NSIS-3 Unicode、LZMA 实际安装包，543 个归档文件；payload 541 个文件逐一大小、SHA-256 均与 staging 一致。DLL 2,574,336 字节，解包、release 部署及 vendor SHA-256 均为 §1 固定值。Ghostty 主 LICENSE 和 highway、simdutf、translate_c、uucode、wuffs 许可证文件及 native 清单存在；未包含 import library。uucode 两个引用缺口仍在（§4）。

真实 makensis 输出记录在 `package-off.log` 与 `package-on.log`；两个 .exit 均为 0，脚本报告未配置签名密钥并跳过签名（符合离线不签名约束）。安装包哈希由正式入口生成 sidecar，并由 Get-FileHash 独立回读（`installer-off.log`、`installer-on.log`）。两套实际包都含 Uninstall.exe，解包不执行它。

复现核验：`7z x <setup.exe> -o<workspace>/target/t44-release-smoke/extract-<mode> -y`；再运行 `python target/t44-release-smoke/check-package.py <mode>`。日志 `extract-{off,on}.log/.exit`、`check-package-{off,on}.log/.exit`，均 exit 0。与 mock installer 无关。

两套构建出现既有 unused/dead_code/linker 信息和 proc-macro-error2 未来兼容性 warning，没有构建失败。包体断言无 RED；安装冒烟仍未执行，许可证仍有缺口。归档自检首轮因退出码文件编码识别错误而 exit 1，区分 UTF-8/UTF-16 后复验 exit 0（`report-verify-red.log/.exit`、`report-verify.log/.exit`）；此错误不是产品断言失败。

## 6. 结论与后续门槛

- 安装冒烟 off/on 均待真实隔离环境执行，不计通过。
- Rust 81 项原文/声明例外及 uucode 两个确切缺失文件均保留。后续进行原文补齐与清单复核。
- T4.2 真实工作负载仍为 1 通过、1 已知差异、10 待测试；T4.3 的 U10 性能接受待用户决定。
- v20 六条 A3 严格几何 RED，v23 Ghostty 宿主 origin 恢复缺口仍开放，不计通过。
- Linux/Debian 10 完整 agent 链接、macOS 双架构原生运行及可信 XCFramework、真实设备互操作及适用平台/WSL 仍待测试，本轮未执行。
- 保持默认 Alacritty、系统 PTY、500/2000/200k 留存限制、不新增历史落盘；不改 VT/PTY/wrapper 逻辑和原测试断言，不新增 ignore/skip 或合同例外。
- 不勾选 T4.2/T4.3/T4.4，不关闭 G10，台账由后继 Work 同步。Windows 测试完毕后的条件性发布决策和 T5.1 独立确认仍适用，不执行发布。

## 附录：Rust 逐项例外

以下 81 项在本地原文特征核验中未达到 MARKERS_ALL；完整来源、路径和文件哈希见 JSON 记录。未定位不代表违规，也不自动将其他包原文视为适用。

| 组件 | 版本 | manifest 声明 | 分类 | 未定位特征 |
|---|---|---|---|---|
| acto | 0.8.2 | Apache-2.0 OR MIT | REVIEW | Apache-2.0, MIT |
| asn1-rs-impl | 0.2.0 | MIT/Apache-2.0 | NO_TEXT | Apache-2.0, MIT |
| binary-merge | 0.1.2 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | REVIEW | Apache-2.0, MIT-0 |
| dwrote | 0.11.5 | MPL-2.0 | REVIEW | MPL-2.0 |
| enum-assoc | 1.3.0 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| etagere | 0.2.15 | MIT/Apache-2.0 | REVIEW | Apache-2.0 |
| eventsource-stream | 0.2.3 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| genawaiter | 0.99.1 | MIT | REVIEW | MIT |
| genawaiter-macro | 0.99.1 | MIT/Apache-2.0 | NO_TEXT | Apache-2.0, MIT |
| genawaiter-proc-macro | 0.99.1 | MIT/Apache-2.0 | NO_TEXT | Apache-2.0, MIT |
| gpui-component-assets | 0.5.1 | Apache-2.0 | ROOT_CANDIDATE | Apache-2.0 |
| gpui-wry | 0.5.0 | Apache-2.0 | ROOT_CANDIDATE | Apache-2.0 |
| gpui_shared_string | 0.1.0 | null | UNDECLARED | ? |
| gpui_util | 0.1.0 | null | UNDECLARED | ? |
| ident_case | 1.0.1 | MIT/Apache-2.0 | REVIEW | Apache-2.0 |
| inplace-vec-builder | 0.1.1 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| iroh | 1.0.2 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| iroh-base | 1.0.2 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| iroh-dns | 1.0.2 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| iroh-mdns-address-lookup | 0.4.0 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| iroh-metrics-derive | 1.0.1 | MIT OR Apache-2.0 | NO_TEXT | Apache-2.0, MIT |
| iroh-relay | 1.0.2 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| irpc-derive | 0.17.0 | Apache-2.0/MIT | NO_TEXT | Apache-2.0, MIT |
| lyon | 1.0.19 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| lyon_algorithms | 1.0.20 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| lyon_geom | 1.0.19 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| lyon_path | 1.0.19 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| lyon_tessellation | 1.0.20 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| mac | 0.1.1 | MIT/Apache-2.0 | REVIEW | Apache-2.0, MIT |
| n0-error-macros | 1.0.0 | MIT OR Apache-2.0 | NO_TEXT | Apache-2.0, MIT |
| netwatch | 0.19.1 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| pathfinder_geometry | 0.5.1 | MIT/Apache-2.0 | NO_TEXT | Apache-2.0, MIT |
| pathfinder_simd | 0.5.6 | MIT OR Apache-2.0 | NO_TEXT | Apache-2.0, MIT |
| portmapper | 0.19.1 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| profiling | 1.0.18 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| profiling-procmacros | 1.0.18 | MIT OR Apache-2.0 | REVIEW | Apache-2.0, MIT |
| rust-i18n-macro | 4.0.0 | MIT | REVIEW | MIT |
| rust-i18n-support | 4.0.0 | MIT | REVIEW | MIT |
| seahash | 4.1.0 | MIT | REVIEW | MIT |
| serial2 | 0.2.37 | BSD-2-Clause OR Apache-2.0 | REVIEW | Apache-2.0 |
| shlex | 1.3.0 | MIT OR Apache-2.0 | REVIEW | Apache-2.0 |
| simd_helpers | 0.1.0 | MIT | REVIEW | MIT |
| siphasher | 1.0.3 | MIT/Apache-2.0 | REVIEW | Apache-2.0, MIT |
| stacksafe | 0.1.4 | Apache-2.0 | REVIEW | Apache-2.0 |
| stacksafe-macro | 0.1.4 | Apache-2.0 | REVIEW | Apache-2.0 |
| sval_nested | 2.19.0 | Apache-2.0 OR MIT | REVIEW | Apache-2.0, MIT |
| svg_fmt | 0.4.5 | MIT/Apache-2.0 | REVIEW | Apache-2.0, MIT |
| taffy | 0.10.1 | MIT | REVIEW | MIT |
| tagptr | 0.2.0 | MIT/Apache-2.0 | REVIEW | Apache-2.0 |
| tree-sitter-astro-next | 0.1.1 | MIT or Apache-2.0 | REVIEW | MIT |
| tree-sitter-bash | 0.23.3 | MIT | REVIEW | MIT |
| tree-sitter-cpp | 0.23.4 | MIT | REVIEW | MIT |
| tree-sitter-css | 0.23.2 | MIT | REVIEW | MIT |
| tree-sitter-diff | 0.1.0 | MIT | REVIEW | MIT |
| tree-sitter-embedded-template | 0.23.2 | MIT | REVIEW | MIT |
| tree-sitter-go | 0.23.4 | MIT | REVIEW | MIT |
| tree-sitter-graphql | 0.1.0 | null | UNDECLARED | ? |
| tree-sitter-html | 0.23.2 | MIT | REVIEW | MIT |
| tree-sitter-java | 0.23.5 | MIT | REVIEW | MIT |
| tree-sitter-javascript | 0.23.1 | MIT | REVIEW | MIT |
| tree-sitter-jsdoc | 0.23.2 | MIT | REVIEW | MIT |
| tree-sitter-json | 0.24.8 | MIT | REVIEW | MIT |
| tree-sitter-lua | 0.4.1 | MIT | REVIEW | MIT |
| tree-sitter-make | 1.1.1 | MIT | REVIEW | MIT |
| tree-sitter-md | 0.5.3 | MIT | REVIEW | MIT |
| tree-sitter-proto | 0.2.0 | MIT | REVIEW | MIT |
| tree-sitter-python | 0.23.6 | MIT | REVIEW | MIT |
| tree-sitter-ruby | 0.23.1 | MIT | REVIEW | MIT |
| tree-sitter-scala | 0.23.4 | MIT | REVIEW | MIT |
| tree-sitter-sequel | 0.3.11 | MIT | REVIEW | MIT |
| tree-sitter-toml-ng | 0.7.0 | MIT | REVIEW | MIT |
| tree-sitter-typescript | 0.23.2 | MIT | REVIEW | MIT |
| tree-sitter-zig | 1.1.2 | MIT | REVIEW | MIT |
| webview2-com | 0.38.2 | MIT | REVIEW | MIT |
| webview2-com-macros | 0.8.1 | MIT | REVIEW | MIT |
| webview2-com-sys | 0.38.2 | MIT | REVIEW | MIT |
| workspace-hack | 0.1.0 | CC0-1.0 | REVIEW | CC0-1.0 |
| zune-core | 0.4.12 | MIT OR Apache-2.0 OR Zlib | REVIEW | Apache-2.0, MIT, Zlib |
| zune-inflate | 0.2.54 | MIT OR Apache-2.0 OR Zlib | REVIEW | Apache-2.0, MIT, Zlib |
| zune-jpeg | 0.4.21 | MIT OR Apache-2.0 OR Zlib | REVIEW | Apache-2.0, MIT, Zlib |




