# Phase 0 / T0.3：Windows x86_64 MSVC 环境核查与普通功能 PoC 报告

> 任务：[tasks.md](tasks.md) T0.3（Windows x86_64 MSVC PoC）；对应 [design.md](design.md) U3 / D10、[implementation-gaps.md](implementation-gaps.md) G4。
> 执行时间：2026-12-04 16:16–16:35 +0800。
> 性质：**Windows 原生 MSVC 环境核查 + 有限普通功能实测**。未修改生产代码、依赖、CI、tasks.md/design.md、既有报告或 `poc-linux/`；未提交、未推送、未切分支。
>
> **重要限定（先读）**：官方预编译 `ghostty-vt-1.0.2-x86_64-windows-gnu.zip` **不在本地**，本轮按任务边界未下载。实际用于 MSVC 链接/运行验证的 DLL 与 import library，是用本地已哈希核验的官方 `libghostty-vt-1.0.2` 源码 + 既有 Zig 0.17.1 **离线交叉构建**得到的「离线适配构建」，**不是官方预编译产物**。因此本报告证明的是「官方 1.0.2 源码的 Windows GNU ABI DLL + import library 可被 MSVC 链接并正常运行」，**不等于**官方预编译 zip 已通过验证。两者区别在 §6、§7 明确标注。

> **证据等级定义**（全文沿用）：
> - 【实测】＝本轮实际执行命令/程序并观察到的输出、退出码、文件哈希、二进制解析结果。
> - 【独立核验】＝本轮以只读工具直接计算/观察（哈希、目录清单、文件 mtime、WSL 状态）。
> - 【引用已验收】＝复用本 Workbench 已 PASSED 结论（T0.1 [phase0-history.md](phase0-history.md)、T0.2 [phase0-linux-poc.md](phase0-linux-poc.md)、T0.5 [phase0-version-safety.md](phase0-version-safety.md)、G14 [phase0-supply-integrity.md](phase0-supply-integrity.md)）。
> - 【静态推断】＝由直接事实推出，显式标注。
> - 【未执行】＝因边界/材料/授权缺失未做，不猜测结果。

---

## 0. 结论摘要

1. **Windows 原生 MSVC 环境齐备【实测/独立核验】**：Rust `1.97.0` host/target `x86_64-pc-windows-msvc`；VS2022 Community 17.9.5，MSVC toolset `14.38.33130` 与 `14.39.33519` 均在；Windows SDK `10.0.19041.0` / `10.0.22621.0` 均在；`link.exe`、`dumpbin.exe` 可用。宿主**没有原生 Zig**；本地既有 Zig 0.17.1 位于 WSL Ubuntu 的 `poc-linux/vendor/`。
2. **材料完整性可确认【独立核验】**：`libghostty-vt-1.0.2.tar.gz`、`libghostty-vt-1.0.2-deps.tar.gz`、`zig-x86_64-linux-0.17.1.tar.xz` 的 SHA-256 与本地签名清单/固定值一致；源码 `LIB_VERSION` 与头文件版本均为 `1.0.2`。官方 Windows 预编译 zip 的哈希已在 `SHA256SUMS` 中列出，但**文件本体不在本地**。
3. **离线交叉构建成功【实测】**：显式 `-Dtarget=x86_64-windows-gnu`，`--system` 离线依赖，耗时 **428 秒**；产出 `ghostty-vt.dll`（2,574,336 B）、`ghostty-vt.lib` import library（57,268 B）、`ghostty-vt-static.lib`（12,977,182 B，**未链接**）及头文件/CMake/pkg-config。构建日志无 `fetch`/`download`/`http` 标记。
4. **MSVC 链接与普通功能 PoC 通过【实测】**：Rust 薄 FFI 程序以 `-l dylib=ghostty-vt` 链接 import library，生成 x64 MSVC exe；exe 导入 `ghostty-vt.dll`；DLL 复制到 exe 同目录后，程序从 `run\` 与父目录两种 cwd 均正常启动，实际加载路径为 `run\ghostty-vt.dll`；版本 `1.0.2`、文本 feed→快照、DA1/CPR 应答、resize、同线程释放全部通过，**退出码 0**。
5. **历史 TLS 启动崩溃模式未复现（也不应主动复现）【实测/边界】**：历史事故是「MinGW 静态归档混链 MSVC exe → `0xc0000005 __dyn_tls_init_callback`」（T0.1）。本 PoC 走 **DLL + import library**，exe 仅 187,392 B，未链接 12.98 MB 的 `ghostty-vt-static.lib`，不存在该混链组合；正常启动冒烟通过。按任务边界，未构造崩溃输入、未复现历史缺陷。
6. **G4 状态：核心门槛通过（离线适配构建路径），完整闭合未完成**。建议 **有条件放行**：Windows 路线技术可行，但生产 pin 前仍需取得并核验官方预编译 zip，或由 T0.6/用户明确接受本地可复现交叉构建作为固定路线。剩余材料与授权见 §7。
7. **边界遵守**：未下载、未安装工具链、未网络构建、未启动 CI/远程服务、未使用凭据、未扩大权限；未修改 `poc-linux/`；WSL Ubuntu 已恢复 **Stopped**；构建缓存无残留。

---

## 1. 核查范围与方法

- 回读：[tasks.md](tasks.md) T0.3 验收原文、[design.md](design.md) U3/D10、[phase0-history.md](phase0-history.md) 的 R1/历史事故与 T0.3 必测项、[phase0-linux-poc.md](phase0-linux-poc.md) §14 的路线 A 事实、[phase0-version-safety.md](phase0-version-safety.md) 的 1.0.2 pin 结论、[implementation-gaps.md](implementation-gaps.md) G4/G14。
- 宿主工具：`rustup show`、`rustc -vV`、`cargo -vV`、`rustup target list --installed`、`vswhere`、VS/MSVC/SDK 目录清单、`where link`、`where dumpbin`、`link.exe`/`dumpbin.exe` 版本、Zig 搜索（`where`、scoop/choco/tools、`C:\Users\Bry` 与 `I:\` 有界搜索）。
- 材料：`sha256sum` 重算源码/依赖/Zig 包；对照 `poc-linux/vendor/SHA256SUMS`；核对 `LIB_VERSION` 与 `include/ghostty/vt/version.h`。
- WSL：只读探测（`uname`、Zig 版本、构建相关进程、`/tmp`、glibc、`/mnt/i` 可访问性）；构建后清理缓存、`wsl.exe --terminate Ubuntu`、`wsl.exe --list --verbose` 复核状态。
- 构建：在变更目录新建隔离 `poc-windows/`，用落盘脚本执行离线交叉构建；日志写入 `poc-windows/evidence/`。
- 二进制：`dumpbin /headers`、`/exports`、`/dependents`、`/imports`、`/linkermember:1`。
- PoC：手写 Rust 薄 FFI（正常功能），`rustc` 以 MSVC 目标编译，DLL 随 exe 部署，实际运行并记录退出码。
- **未做**：下载官方 Windows zip；安装任何工具链；网络构建；CI/远程服务；凭据；崩溃/漏洞复现；静态归档路线；aarch64 Windows；ConPTY/真实终端集成。

---

## 2. 宿主 Windows 原生环境核查

| 项 | 结果 | 等级 |
|---|---|---|
| 操作系统 | Windows 11 Professional，10.0.26200，64-bit | 实测（`rustc -vV` / `cargo -vV`） |
| Rust host | `x86_64-pc-windows-msvc` | 实测 |
| rustc | `rustc 1.97.0 (2d8144b78 2026-07-07)`，LLVM 22.1.6 | 实测 |
| cargo | `cargo 1.97.0 (c980f4866 2026-06-30)` | 实测 |
| rustup toolchain | `stable-x86_64-pc-windows-msvc`（active, default） | 实测 |
| 已安装 target | `x86_64-pc-windows-msvc`、`aarch64-linux-android` | 实测 |
| Visual Studio | VS2022 Community 17.9.5；另有 VS2019 Community/BuildTools | 独立核验（`vswhere`、目录） |
| MSVC toolset | `14.38.33130`、`14.39.33519` 均在；本次 `vcvars64` 选中 `14.38.33130` | 实测（`where link`、构建日志） |
| link.exe | `Microsoft (R) Incremental Linker Version 14.39.33523.0`（14.39 工具集直接调用）；本次构建使用 14.38 工具集，exe 链接器版本 14.38 | 实测 |
| Windows SDK | `10.0.19041.0`、`10.0.22621.0` 均已安装；`vcvars64` 初始化成功，链接通过（未单独记录最终选中的 SDK 版本） | 独立核验/实测 |
| dumpbin | 14.39.33523（直接路径）；14.38 工具集内亦可用 | 实测 |
| 宿主原生 Zig | **未找到**（`where zig` 无；scoop/choco/tools/用户目录/I:\ 有界搜索无） | 独立核验 |
| WSL 发行版 | `Ubuntu`，WSL2，执行前 **Stopped**；执行后已恢复 **Stopped** | 实测 |
| WSL guest | Ubuntu 24.04.4 LTS，kernel 6.6.87.2-microsoft-standard-WSL2，glibc 2.39 | 实测（只读探测） |
| 既有 Zig | `poc-linux/vendor/zig-x86_64-linux-0.17.1/zig`，版本 **0.17.1** | 实测 |
| 构建相关进程 | 探测时无 zig/rustc/cargo/tar/curl/wget/git/make/cc1/ld 残留 | 实测（`ps` 过滤） |
| `/tmp` 残留 | 无 codux/zig/ghostty 残留 | 实测 |

**操作注意**：Git Bash 的 `PATH` 中 `C:\Program Files\Git\usr\bin\link.exe` 是 coreutils 的 `link`，不是 MSVC 链接器。本轮通过 `vcvars64.bat` 把 MSVC `link.exe` 置于 `PATH` 前端，避免误用；`where link` 在 vcvars 环境中首先命中 `...\MSVC\14.38.33130\bin\Hostx64\x64\link.exe`。这是 Windows 原生构建的必要防护，记录为后续 T4.4/CI 的注意项。

**环境冲突结论**：宿主无构建进程、无 rustup 冲突、无 `/tmp` 构建残留；WSL Ubuntu 在执行前为 Stopped，guest 内无既有 rustup toolchain 冲突（T0.2 §14.2 已核验，本轮只读复核无进程/无残留）。**未新增环境**，仅启动既有 WSL 发行版使用其既有 Zig。

---

## 3. 材料完整性与来源

| 材料 | SHA-256 | 对照 | 结果 |
|---|---|---|---|
| `libghostty-vt-1.0.2.tar.gz` | `1dcafa8a3357f3a6bbf4f2696e61de611400c5469518716793dfffd35f008b3e` | `poc-linux/vendor/SHA256SUMS` 同值 | ✅ 一致 |
| `libghostty-vt-1.0.2-deps.tar.gz` | `c56156dbea82fdf71f13bf0d704cdf4393b6a04208d7f9691e0d7f60c7f9ca4d` | 同上 | ✅ 一致 |
| `zig-x86_64-linux-0.17.1.tar.xz` | `3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a` | T0.2 已对照 ziglang.org 官方索引；本轮本地重算同值 | ✅ 一致 |
| 源码版本 | `LIB_VERSION` = `1.0.2`；`include/ghostty/vt/version.h` = 1.0.2 | 源码包与安装头文件 | ✅ 一致 |
| 官方 Windows 预编译 zip | `f16ec4c167631e7feb24b9793d1f4b8e9b922e959c900dee984b111bb94a8fa8`（x86_64） | `SHA256SUMS` 已列；**文件本体未下载、未在本地** | ⚠️ 仅哈希已知，未验证本体 |
| 官方 aarch64 Windows zip | `463f092cd94540580b1e4d3b3e57661b60eceafbf9f74f53ecb2db5eb05cbdd9` | 同上 | ⚠️ 未下载、不在本地 |

- minisign 验签与公钥锚：本轮**未重做**密码学复核，直接复用 G14 已 PASSED 结论（[phase0-supply-integrity.md](phase0-supply-integrity.md)）；本轮只做哈希重算与源码版本核对。
- **来源边界**：本轮只使用本地既有 `poc-linux/vendor/` 与 `poc-linux/build/` 中的源码/依赖；未访问网络获取任何材料。官方 Windows zip 的缺失是 §7 的剩余材料项。

---

## 4. 离线交叉构建（官方 1.0.2 源码 → x86_64-windows-gnu）

### 4.1 为什么采用交叉构建

- 宿主无原生 Zig；官方 Windows 预编译 zip 不在本地且任务禁止下载。
- 本地已有：哈希核验的官方 1.0.2 源码、离线依赖包、Zig 0.17.1（WSL 内）。
- 源码 `build.zig`/`Config.zig` 在 Windows 目标上**默认会把 ABI 切到 MSVC**（`Config.zig:132-142`，为避免 GNU ABI 的 COMDAT 被 MSVC linker 拒绝）；而官方 Windows 预编译产物是 **windows-gnu** ABI。为与官方产物 ABI 一致、并避免交叉环境缺少 MSVC SDK，本轮**显式指定 `-Dtarget=x86_64-windows-gnu`**。
- 该构建是「离线适配构建」：源码/依赖/Zig 均为本地固定版本；`--system` 指向离线依赖；构建日志无网络标记。

### 4.2 命令

```sh
ZIG_GLOBAL_CACHE_DIR=/tmp/codux-t03-zig-cache/global \
ZIG_LOCAL_CACHE_DIR=/tmp/codux-t03-zig-cache/local \
zig build \
  --prefix <change>/poc-windows/build/install \
  --system <change>/poc-linux/build/libghostty-vt-1.0.2-deps \
  -Dtarget=x86_64-windows-gnu \
  -Doptimize=ReleaseFast \
  -Dcpu=baseline \
  -Demit-lib-vt=true
```

- 脚本：[poc-windows/build-libghostty-windows.sh](poc-windows/build-libghostty-windows.sh)
- 日志：[poc-windows/evidence/build-libghostty-windows.log](poc-windows/evidence/build-libghostty-windows.log)
- 耗时：**428 秒**【实测】
- 离线性：日志 `grep -i -E "fetch|download|https?://"` 命中 **0**【实测】；构建前删除并重建 `/tmp/codux-t03-zig-cache`，确保不是旧缓存直接命中。
- 源码树保护：构建后 `find poc-linux -newermt "2026-12-04 16:16:00"` 命中 **0**；`poc-linux/build/libghostty-vt-1.0.2/zig-out` 不存在【独立核验】。构建只读使用 `poc-linux` 的源码/依赖，输出写入隔离的 `poc-windows/build/install`。

### 4.3 产物

| 文件 | 大小 | 说明 |
|---|---:|---|
| `poc-windows/build/install/bin/ghostty-vt.dll` | 2,574,336 B | Windows GNU ABI DLL，x64 |
| `poc-windows/build/install/bin/ghostty-vt.pdb` | 8,417,280 B | 调试符号 |
| `poc-windows/build/install/lib/ghostty-vt.lib` | 57,268 B | **import library**（MSVC 链接用） |
| `poc-windows/build/install/lib/ghostty-vt-static.lib` | 12,977,182 B | 静态归档；**本 PoC 未链接** |
| `poc-windows/build/install/include/ghostty/vt.h` + `vt/*.h` | — | C 头文件，版本 1.0.2 |
| `poc-windows/build/install/lib/cmake/ghostty-vt/*.cmake` | — | CMake package config |
| `poc-windows/build/install/lib/pkgconfig/*.pc` | — | pkg-config |

- DLL SHA-256：`915fa8dfa5e88466d760589b4f714553981d0a2592ab3280366d2059b229815e`
- import library SHA-256：`718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227`
- static archive SHA-256：`6aedd1511936bef24e5f3a0d49a6f3838515fae1249f6cea897bbdaa5d97f992`
- **这些哈希仅代表本次本地交叉构建产物，不是官方预编译 zip 的哈希。**

---

## 5. 二进制与链接核验

### 5.1 DLL（`ghostty-vt.dll`）【实测：dumpbin】

| 项 | 结果 |
|---|---|
| 文件类型 | `PE32+ executable for MS Windows 6.00 (DLL), x86-64, 7 sections` |
| Machine | `8664 (x64)` |
| 入口 | `DllMainCRTStartup` |
| Image base | `0x180000000` |
| Subsystem | `2 (Windows GUI)` |
| DLL characteristics | `Dynamic base`、`NX compatible`、`High Entropy Virtual Addresses` |
| 节 | `.text`、`.rdata`、`.data`、`.pdata`、`.reloc`、`.buildid`、`.tls`（`.tls` 大小 0x1000） |
| 导出 | **209 个 `ghostty_*` 函数**（与 Linux 构建的 209 个一致） |
| 依赖 | `ntdll.dll`、`KERNEL32.dll`、`api-ms-win-crt-heap-l1-1-0.dll`、`api-ms-win-crt-runtime-l1-1-0.dll`、`api-ms-win-crt-environment-l1-1-0.dll`、`api-ms-win-crt-private-l1-1-0.dll`、`api-ms-win-crt-stdio-l1-1-0.dll`、`api-ms-win-crt-string-l1-1-0.dll` |
| 额外运行时 | **无** `libgcc_s_seh-1.dll`、`libwinpthread-1.dll`、`libstdc++-6.dll` 等 GNU 运行时 DLL 依赖 |

- 关键导出（PoC 使用）：`ghostty_version`、`ghostty_build_info`、`ghostty_terminal_new/set/get/vt_write/resize/free`、`ghostty_formatter_terminal_new/format_buf/free`。
- `.tls` 节存在是正常的（DLL 自身 TLS）；**正常启动已通过**。历史崩溃不是「有 `.tls` 就崩」，而是「MinGW 静态归档的 CRT/TLS 约定被静态链入 MSVC exe」导致的加载器/TLS 初始化冲突；本 PoC 不走该组合。

### 5.2 Import library（`ghostty-vt.lib`）【实测：dumpbin】

| 项 | 结果 |
|---|---|
| 文件类型 | `LIBRARY`（COFF 归档），machine `8664 (x64)` |
| 结构 | `.idata$2`、`.idata$6` 等导入节；`__IMPORT_DESCRIPTOR_ghostty-vt`、`__NULL_IMPORT_DESCRIPTOR`、`ghostty-vt_NULL_THUNK_DATA` |
| 公共符号 | **421** 个；其中 `ghostty_*` 相关 **418** 个（209 函数 × `__imp_` + 裸名） |
| 关键符号 | `__imp_ghostty_terminal_new`、`__imp_ghostty_version`、`ghostty_terminal_new`、`ghostty_version` 等 |
| 结论 | 这是标准 COFF import library，**不是**静态归档；MSVC `link.exe` 14.38 已成功消费（见 §5.3） |

### 5.3 PoC exe（`poc-route-a-windows.exe`）【实测】

| 项 | 结果 |
|---|---|
| 编译命令 | `rustc --edition 2021 -O poc\poc-route-a-windows.rs -o run\poc-route-a-windows.exe -L native=build\install\lib -l dylib=ghostty-vt` |
| 目标 | host `x86_64-pc-windows-msvc`（未传 `--target`，即默认 host target） |
| 文件类型 | `EXECUTABLE IMAGE`，machine `8664 (x64)`，subsystem `3 (Windows CUI)` |
| 链接器 | `14.38`（MSVC） |
| 大小 | **187,392 B** |
| 导入 DLL | `KERNEL32.dll`、`ghostty-vt.dll`、`api-ms-win-core-synch-l1-2-0.dll`、`ntdll.dll`、`VCRUNTIME140.dll`、`api-ms-win-crt-*` |
| 导入的 ghostty 函数 | 11 个：`ghostty_terminal_vt_write`、`ghostty_terminal_new`、`ghostty_formatter_terminal_new`、`ghostty_build_info`、`ghostty_formatter_format_buf`、`ghostty_terminal_free`、`ghostty_terminal_set`、`ghostty_formatter_free`、`ghostty_version`、`ghostty_terminal_resize`、`ghostty_terminal_get` |
| SHA-256 | `459dcbf34812c54af6176dd8259c37e1373e027623a848b3924339362b27ae42` |

**链接方式结论**：
- exe 通过 **import library** 链接 `ghostty-vt.dll`，运行时动态加载；exe 仅 187 KB，而静态归档为 12.98 MB，**证明未把 GNU 静态归档链入 MSVC exe**。
- exe 依赖 `VCRUNTIME140.dll`（Rust MSVC 默认动态 CRT），DLL 依赖 UCRT API set；两者通过 Windows 加载器隔离，不涉及 `/MD` 与 `/MT` 的静态归档 CRT 混链。**`/MD` vs `/MT` 兼容性测试不适用于本路线**；仅在改走 `ghostty-vt-static.lib` 时才需要（见 §8）。
- 构建脚本显式使用 `-l dylib=ghostty-vt`，未引用 `ghostty-vt-static.lib`。

---

## 6. 普通功能 PoC 实测

### 6.1 程序与运行方式

- 源码：[poc-windows/poc/poc-route-a-windows.rs](poc-windows/poc/poc-route-a-windows.rs)。手写 `extern "C"` 薄 FFI；单 worker 线程；回调复制借用数据；仅正常文本、文档化查询、resize、释放；**无 bindgen、无异常输入、无崩溃构造**。
- 运行目录：`poc-windows/run/`，其中 `ghostty-vt.dll` 与 exe 同目录；另从父目录 `poc-windows/` 以 `run\poc-route-a-windows.exe` 运行一次，验证 DLL 搜索来自 exe 目录而非 cwd。
- 日志：
  - [poc-windows/evidence/poc-route-a-windows.log](poc-windows/evidence/poc-route-a-windows.log)（`run\` 内运行，含 `RUN_EXIT=0`）
  - [poc-windows/evidence/poc-route-a-windows-direct.log](poc-windows/evidence/poc-route-a-windows-direct.log)（Git Bash 直接运行，`DIRECT_EXIT=0`）
  - [poc-windows/evidence/poc-route-a-windows-from-parent.log](poc-windows/evidence/poc-route-a-windows-from-parent.log)（父目录 cwd，`PARENT_CWD_EXIT=0`）

### 6.2 实际输出（`run\` 内运行）

```text
arch=x86_64
pointer_width=64
exe_dir=I:\AI\codux\docs\spec\changes\add-experimental-ghostty-vt-backend-2026-12-04\poc-windows\run
dll_beside_exe=true
loaded_dll_path=I:\AI\codux\docs\spec\changes\add-experimental-ghostty-vt-backend-2026-12-04\poc-windows\run\ghostty-vt.dll
worker_thread=ThreadId(2)
library_version=1.0.2
build_info_simd_result=0 simd=true
terminal_new_result=0 nonnull=true
set_userdata_result=0
set_write_pty_result=0
fed_text_bytes=39
write_pty_len=15
write_pty_escaped=\e[?62;22c\e[3;1R
write_pty_has_da1=true
write_pty_has_cpr=true
formatter_new_result=0
format_size_result=-3 needed=25
format_result=0 written=25
screen_begin
Hello, world!
Second linescreen_end
screen_has_hello=true
screen_has_second=true
resize_result=0
after_resize_get_results=(0,0) cols=100 rows=30
cursor_after_feed=(0,2)
terminal_freed_on_thread=ThreadId(2)
ROUTE_A_POC_OK
RUN_EXIT=0
```

### 6.3 逐项判读

| 验证项 | 预期 | 实际 | 判定 |
|---|---|---|---|
| 正常启动 | 进程启动、无 TLS/加载器崩溃 | 三次运行（批处理、Git Bash 直接、父目录 cwd）均正常进入 `main`；`RUN_EXIT=0`；`DIRECT_EXIT=0`；`PARENT_CWD_EXIT=0` | ✅ |
| 架构 | x86_64 / 64-bit | `arch=x86_64`、`pointer_width=64`；exe/DLL 均 PE32+ x64 | ✅ |
| 版本 pin | 头文件 1.0.2 = 运行库 1.0.2 | `library_version=1.0.2` | ✅ |
| 构建能力 | SIMD 可用 | `build_info_simd_result=0 simd=true` | ✅ |
| 创建 | 80×24 成功 | `terminal_new_result=0 nonnull=true` | ✅ |
| 回调设置 | userdata + WRITE_PTY 成功 | `set_userdata_result=0`、`set_write_pty_result=0` | ✅ |
| 文本 feed | 39 字节（含 SGR 颜色）被接受 | `fed_text_bytes=39` | ✅ |
| 常规查询应答 | DA1 + CPR 经回调复制 | 15 B：`\e[?62;22c`（Ghostty DA1 格式）+ `\e[3;1R`（CPR 行3列1）；`write_pty_has_da1=true`、`write_pty_has_cpr=true` | ✅ |
| 快照读回 | 含两行文本 | formatter 输出 25 B；`screen_has_hello=true`、`screen_has_second=true` | ✅ |
| Resize | 100×30 生效 | `resize_result=0`；`get` 回读 `cols=100 rows=30` | ✅ |
| Resize 后 feed | 光标位置合理 | `cursor_after_feed=(0,2)` | ✅ |
| 同线程生命周期 | 创建/feed/resize/释放同一线程 | `worker_thread=ThreadId(2)`、`terminal_freed_on_thread=ThreadId(2)` | ✅ |
| 正常释放 | 退出码 0、无崩溃 | `ROUTE_A_POC_OK`、`RUN_EXIT=0` | ✅ |
| DLL 随 exe 部署 | DLL 在 exe 同目录并被加载 | `dll_beside_exe=true`；`loaded_dll_path=...\run\ghostty-vt.dll` | ✅ |
| DLL 搜索来源 | 应用目录优先，不依赖 cwd | 父目录 cwd 运行仍加载 `run\ghostty-vt.dll`，退出 0 | ✅ |

**说明**：
- `write_pty_has_da1` 的检查值改为 Ghostty 的 `?62;22c`；T0.2 Linux 报告中旧检查项 `?1;2c` 为 false 是因为 Ghostty 的 DA1 应答格式不同，不是应答缺失。本轮直接按 Ghostty 格式判定。
- Windows 未测量线程数量（Linux 报告用 `/proc/self/task`）；本轮以 `ThreadId` 验证创建/释放同线程，未声称「库不建线程」。
- 未测试多线程并发、异常回调、恶意输入；这些不在 T0.3 普通功能范围。

---

## 7. G4 放行状态、剩余材料与授权

### 7.1 状态判定

| 层次 | 状态 | 依据 |
|---|---|---|
| G4 核心门槛：`x86_64-pc-windows-msvc` 下 DLL + import library 链接并运行 | ✅ **通过（离线适配构建路径）** | §4 构建成功；§5 链接核验；§6 普通功能 + 正常启动 + 退出 0 |
| G4 历史事故回归（启动冒烟） | ✅ **正常启动通过**；历史崩溃未复现（按边界不主动复现） | §6 三次运行均正常；本路线不混链 GNU 静态归档 |
| G4 完整闭合（官方预编译产物验证） | ⚠️ **未完成** | 官方 `ghostty-vt-1.0.2-x86_64-windows-gnu.zip` 不在本地，未下载、未验证、未运行 |
| **综合建议** | **有条件放行** | 技术路线可行；生产 pin 前需官方产物复核或明确接受本地交叉构建 |

### 7.2 放行条件（二选一，供 T0.6/用户决策）

**条件 A（推荐，符合官方产物优先原则）**：
1. 取得官方 `ghostty-vt-1.0.2-x86_64-windows-gnu.zip`（SHA-256 `f16ec4c167631e7feb24b9793d1f4b8e9b922e959c900dee984b111bb94a8fa8`）。
2. 复核 SHA-256 与 minisign 签名（复用 G14 的公钥/流程）。
3. 解压出 `bin/ghostty-vt.dll` 与 `lib/ghostty-vt.lib`，用本轮同一 PoC 源码、同一 `rustc`/MSVC 环境、同一检查项重跑，记录退出码与 DLL 加载路径。
4. 通过后，G4 才可记为「完整闭合」；官方产物成为生产 pin 的候选。

**条件 B（若官方 zip 暂不可得，且用户接受本地构建路线）**：
1. 明确接受「本地可复现交叉构建」作为固定路线，而不是官方预编译产物。
2. 固定并记录：源码哈希 `1dcafa8a…`、依赖哈希 `c56156db…`、Zig `0.17.1` 哈希 `3581863e…`、目标 `x86_64-windows-gnu`、`-Doptimize=ReleaseFast -Dcpu=baseline -Demit-lib-vt=true`、`--system` 离线依赖。
3. 在受控构建环境复现一次并比对 DLL/import lib 的导出符号与依赖；不要求字节级可复现（Zig 构建可能嵌入路径/时间戳），但要求功能与 ABI 一致。
4. 通过后，G4 可按「离线适配构建路线」闭合；生产分发需把该 DLL 随 exe 部署，并保留许可证/来源记录。

### 7.3 剩余所需材料/授权

| 项 | 状态 | 需要的用户动作 |
|---|---|---|
| 官方 Windows x86_64 预编译 zip | 哈希已知，文件不在本地 | **授权下载**（网络）或提供本地副本；下载后按条件 A 验签/重跑 |
| 官方 Windows aarch64 预编译 zip | 哈希已知，文件不在本地 | 仅在需要 aarch64 Windows 时提供；T0.3 范围为 x86_64，不阻塞 |
| 工具链安装 | **不需要**：Rust MSVC、VS、SDK、link.exe、dumpbin 均已存在；WSL Zig 0.17.1 已存在 | 无 |
| CI/远程服务 | **不需要**：本轮全部本地执行 | 无 |
| 凭据/权限提升 | **不需要** | 无 |
| 生产代码/依赖修改 | **不需要**：本轮仅 PoC | 无 |

### 7.4 对 T0.6 的输入

- Windows x86_64 的 **技术可行性已有实测证据**：DLL + import library 可被 MSVC 链接，正常启动与普通功能通过。
- 但 **G14 对官方 Windows 产物的「文件本体」仍未闭合**：哈希在签名清单中，文件未下载、未验签、未运行。T0.6 不能把「本地交叉构建通过」写成「官方预编译通过」。
- 若 T0.6 选择条件 B，应在决策记录中明确写清「生产 DLL 来源为本地可复现交叉构建，而非官方预编译 zip」，并保留来源/许可证/构建参数。

---

## 8. 未执行项及原因

| 未执行项 | 原因 | 影响 |
|---|---|---|
| 下载/验签/运行官方 `ghostty-vt-1.0.2-x86_64-windows-gnu.zip` | 任务边界禁止下载材料；文件不在本地 | G4 完整闭合未完成；条件 A 待用户授权 |
| 官方 aarch64 Windows zip | T0.3 范围为 x86_64；文件不在本地 | 不影响 x86_64 结论；aarch64 Windows 仍无运行证据 |
| 在 Windows 上原生构建 libghostty-vt（windows-msvc ABI） | 宿主无原生 Zig；本轮用 WSL Zig 交叉构建 windows-gnu，以匹配官方预编译 ABI | 未验证 MSVC ABI 静态库路线；但 DLL 路线不需要 |
| `ghostty-vt-static.lib` 的 `/MD` vs `/MT` CRT 兼容 | 本轮未链接静态归档；任务明确禁止 GNU 静态归档混链 MSVC exe | 不适用于 DLL+import lib 路线；若未来改走静态归档，必须另测 |
| 历史 `0xc0000005 __dyn_tls_init_callback` 崩溃复现 | 任务边界禁止主动触发异常/复现历史缺陷 | 已用正常启动冒烟作为防御性检查；崩溃复现不在本报告范围 |
| ConPTY / 真实终端 / Codux 集成 | T0.3 是库级 PoC；集成属 Phase 2/4 | 未验证 Codux 端到端行为 |
| 多线程/异常回调/恶意输入 | 非普通功能范围 | 未验证 |
| Windows 线程计数 | 未实现 `/proc` 等价测量；仅验证同线程创建/释放 | 不影响 T0.3 验收项 |
| Debian 10 / Linux 基线 | 属 T0.2/U5，未重复 | U5 仍开放（T0.2 已记录） |
| macOS 双架构 | 属 T0.4 | 未执行 |

---

## 9. 实际写入与执行清单

### 9.1 新增文件（全部位于变更目录内）

| 文件 | 说明 |
|---|---|
| `docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/phase0-windows-poc.md` | 本报告（新增） |
| `poc-windows/build-libghostty-windows.sh` | 离线交叉构建脚本（新增） |
| `poc-windows/build-and-run-poc.bat` | VS 环境 + rustc 编译 + DLL 部署 + 运行脚本（新增） |
| `poc-windows/poc/poc-route-a-windows.rs` | Rust 薄 FFI PoC 源码（新增） |
| `poc-windows/build/install/**` | 交叉构建安装树：DLL、PDB、import lib、static lib、头文件、CMake/pkg-config（新增） |
| `poc-windows/run/ghostty-vt.dll` | 随 exe 部署的 DLL（新增） |
| `poc-windows/run/poc-route-a-windows.exe` | MSVC PoC 可执行文件（新增） |
| `poc-windows/run/poc-route-a-windows.pdb` | PoC 调试符号（新增） |
| `poc-windows/evidence/build-libghostty-windows.log` | 构建日志（新增） |
| `poc-windows/evidence/dumpbin-exports.log` | DLL 导出表（新增） |
| `poc-windows/evidence/dumpbin-headers-dll.log` | DLL PE 头（新增） |
| `poc-windows/evidence/dumpbin-dependents-dll.log` | DLL 依赖（新增） |
| `poc-windows/evidence/dumpbin-imports-exe.log` | exe 导入表（新增） |
| `poc-windows/evidence/dumpbin-headers-exe.log` | exe PE 头（新增） |
| `poc-windows/evidence/dumpbin-dependents-exe.log` | exe 依赖（新增） |
| `poc-windows/evidence/dumpbin-linkermember-importlib.log` | import library 符号（新增） |
| `poc-windows/evidence/poc-route-a-windows.log` | PoC 运行日志（`run\` 内，含 `RUN_EXIT=0`） |
| `poc-windows/evidence/poc-route-a-windows-direct.log` | Git Bash 直接运行日志（`DIRECT_EXIT=0`） |
| `poc-windows/evidence/poc-route-a-windows-from-parent.log` | 父目录 cwd 运行日志（`PARENT_CWD_EXIT=0`） |

### 9.2 实际执行命令（摘要）

```text
# 宿主环境
rustup show
rustc -vV
cargo -vV
rustup target list --installed
vswhere -all -products '*' -format value -property installationPath
where link
where dumpbin
find ... -iname "zig.exe"（宿主无命中）

# 材料哈希
sha256sum poc-linux/vendor/libghostty-vt-1.0.2.tar.gz \
          poc-linux/vendor/libghostty-vt-1.0.2-deps.tar.gz \
          poc-linux/vendor/zig-x86_64-linux-0.17.1.tar.xz

# WSL 只读探测
wsl.exe -d Ubuntu -- bash -lc 'uname -a; .../zig version; ps ...; ls /tmp; ldd --version'

# 离线交叉构建（脚本内）
zig build --prefix poc-windows/build/install \
  --system poc-linux/build/libghostty-vt-1.0.2-deps \
  -Dtarget=x86_64-windows-gnu -Doptimize=ReleaseFast -Dcpu=baseline -Demit-lib-vt=true

# 二进制核验
dumpbin /headers .../ghostty-vt.dll
dumpbin /exports .../ghostty-vt.dll
dumpbin /dependents .../ghostty-vt.dll
dumpbin /linkermember:1 .../ghostty-vt.lib
dumpbin /imports .../poc-route-a-windows.exe
dumpbin /headers .../poc-route-a-windows.exe
dumpbin /dependents .../poc-route-a-windows.exe

# PoC 编译/部署/运行（VS 开发者环境）
rustc --edition 2021 -O poc\poc-route-a-windows.rs \
  -o run\poc-route-a-windows.exe -L native=build\install\lib -l dylib=ghostty-vt
copy /y build\install\bin\ghostty-vt.dll run\ghostty-vt.dll
run\poc-route-a-windows.exe
# 父目录 cwd 再运行一次
```

### 9.3 非实质性修正（过程记录）

- 首次 WSL 调用因 Git Bash → WSL 的引号展开导致脚本变量为空，**未执行构建**；该次误建了 WSL 根目录下的空目录 `/global`、`/local`，已用 `rmdir` 删除，确认 `cleanup_exit=0`。随后改为落盘脚本 `poc-windows/build-libghostty-windows.sh`，避免引号问题。
- PoC 首次编译遇到 Rust 1.97 API 差异：`std::env::consts::POINTER_WIDTH` 不存在，改为 `std::mem::size_of::<usize>() * 8`；`String::from_utf16_lossy` 直接返回 `String`，移除多余的 `.into_owned()`。
- 批处理首次用 `echo RUN_EXIT=%RC%>> log` 时，`0>>` 被 `cmd` 解析为句柄重定向，日志缺少退出码；改为 `>> log echo RUN_EXIT=%RC%` 后，日志正确记录 `RUN_EXIT=0`。直接运行另记录 `DIRECT_EXIT=0`，不依赖批处理解析。
- 以上均为 PoC 自身迭代，不影响结论；未触碰生产代码或既有报告。

### 9.4 未修改/未执行

- 未修改生产代码、Cargo workspace、依赖、既有构建脚本、CI、`tasks.md`、`design.md`、既有报告、共享 `implementation-gaps.md`、`poc-linux/` 任何文件。
- 未提交、未推送、未切分支、未安装工具链、未下载材料、未网络构建、未启动 CI/远程服务、未使用凭据、未扩大权限。
- 未主动触发异常、未构造崩溃输入、未复现历史缺陷或漏洞、未进行攻击测试。
- WSL Ubuntu 已 `wsl.exe --terminate Ubuntu`，复核为 **Stopped**；`/tmp/codux-t03-zig-cache` 已不存在，`/tmp` 无 codux/zig/ghostty 残留。

---

## 10. 证据等级与限制

- 【实测】宿主工具版本、WSL 只读探测、交叉构建耗时与产物、dumpbin 解析、PoC 编译/运行/退出码、DLL 加载路径。
- 【独立核验】源码/依赖/Zig 哈希、源码版本、`poc-linux` mtime 未变、WSL 状态、`/tmp` 残留。
- 【引用已验收】T0.1 历史事故归因、T0.2 路线 A Linux 实测、T0.5 1.0.2 安全版本、G14 签名链。
- 【静态推断】官方预编译 zip 的 ABI/部署形态与本轮交叉构建一致（均 windows-gnu、DLL+import lib），但**未做字节级/运行级对比**，不能当作已验证事实。
- **限制**：
  1. 本轮 DLL 是本地交叉构建，不是官方预编译产物；其哈希、PDB、构建路径均与官方 zip 不同。
  2. 未验证官方 zip 的签名、哈希本体、导出符号、依赖和运行行为。
  3. 未验证 aarch64 Windows、MSVC ABI 静态库、ConPTY/Codux 集成、多线程/异常路径。
  4. 交叉构建在 WSL Linux 上完成，不是 Windows 原生 Zig 构建；产物是 Windows PE，但构建环境不是 Windows 原生。
  5. 构建可复现性仅记录到源码/依赖/Zig 哈希与命令参数；未做跨机器字节级复现对比。

---

## 11. 结论

1. **T0.3 核心验收项已通过（离线适配构建路径）**：`x86_64-pc-windows-msvc` 下，官方 1.0.2 源码的 windows-gnu DLL + import library 可被 MSVC `link.exe` 链接；Rust 薄 FFI 程序正常启动，完成 feed→快照→DA1/CPR 应答→resize→释放，退出码 0；DLL 随 exe 部署并从 exe 目录加载。
2. **历史 TLS 启动崩溃模式未复现**：本路线不混链 GNU 静态归档；正常启动冒烟通过。按任务边界未主动复现历史缺陷。
3. **G4 建议：有条件放行**。Windows 路线技术可行；但官方预编译 zip 未在本地、未下载、未验证，G4 完整闭合仍需条件 A（官方产物复核）或条件 B（用户明确接受本地交叉构建路线）。
4. **对 Spec 约束的影响**：Alacritty 仍为默认 VT 后端，Ghostty 仍为实验后端；系统 PTY、Codux 生产代码、依赖、CI 均未改变。本报告仅为 T0.3 证据，不构成发布决策。

## 12. 2026-12-06 路线选择后继说明

2026-12-06，用户选定 T0.6 的 Windows 生产构建路线为「固定版本源码离线交叉构建」。该选择对应 §7.2 的条件 B，不采用条件 A 的官方预编译 zip 路线。路线记录、输入 pin/哈希、构建与分发约定见 [phase0-windows-route.md](phase0-windows-route.md)。

本节只补充决策状态，不改写 2026-12-04 的历史事实：

- §4–§6 的构建、链接和运行结果仍为当时的实测；本次没有重跑。
- 本地 DLL 仍是离线交叉构建产物，不是官方预编译资产。官方 `ghostty-vt-1.0.2-x86_64-windows-gnu.zip` 仍未取得、未核验本体；选择本地源码路线后，它不再作为该路线的前提。
- §7.1 的「G4 完整闭合未完成」和 §7.2 的二选一是当时的结论。路线选择现已完成；2026-12-06 后继工作已完成原条件 B 的受控复现比对，见 [phase0-windows-reproduction.md](phase0-windows-reproduction.md)：一次隔离重建 385 秒、exit 0；209 个导出及序号、421 个 import-library 公共符号、8 项依赖一致；36 份头文件一致，同一 MSVC PoC 链接新 import library，两种 cwd 的功能输出在归一化部署路径后与原日志逐行一致，均 exit 0。新 DLL 等长且仅 20 B 构建身份字段差异，import library 字节相同；原脚本、产物、evidence 未改。
- **G4 受控复现比对 PASS，已按离线适配构建路线闭合**；不要求用户在官方 zip 与本地源码路线之间重复选择。产品级集成、打包和回归仍未执行，归属 T2.1/T4.4；G3/G5 仍开放，T0.6/G6 仍不放行，T2.1 仍阻塞，非 Ghostty 集成或发布批准。
