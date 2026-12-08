# Phase 0 / T0.6 Windows 子决策：固定源码离线交叉构建路线

> 状态：已确认（2026-12-06 用户选择）。本文只记录 T0.6 的 Windows 生产构建路线，不是 T0.6 整体完成，也不放行 Ghostty 集成或发布；该选择不替代签名、公证或本人签署。
> 性质：初次路线记录为纯文档交付，引用 2026-12-04 原实测；2026-12-06 后继 G4 受控复现比对已通过（§3.3/§6），实际重建、链接与功能证据见 [phase0-windows-reproduction.md](phase0-windows-reproduction.md)。初次文档核对声明保留其历史含义。
> 关联：[tasks.md](tasks.md) T0.3/T0.6；[design.md](design.md) D7/D10/U3；[implementation-gaps.md](implementation-gaps.md) G4/G6/G14；[phase0-windows-poc.md](phase0-windows-poc.md)；[phase0-supply-integrity.md](phase0-supply-integrity.md)。

本文的证据标记：

- 【引用实测】：2026-12-04 原报告的实际执行结果，本文不重跑。
- 【本次核对】：2026-12-06 只读对照报告、脚本和清单的文本一致性；未重算哈希，未执行构建。
- 【未来约定】：选定路线的后续构建、链接和分发要求，尚未执行。
- 【未执行】：本次没有做，也不在本次范围。

## 1. 决策结论

Windows x86_64 的生产构建采用固定版本源码离线交叉构建。输入是官方 `libghostty-vt` 1.0.2 源码、离线依赖包和 Zig 0.17.1；构建环境是 WSL Ubuntu；目标是 `x86_64-windows-gnu`；产物是 DLL 和 COFF import library。

官方预编译 `ghostty-vt-1.0.2-x86_64-windows-gnu.zip` 不再是这条路线的前提。该 zip 仍未取得、未核验本体。本地构建的 DLL 不是官方预编译资产，文档和发布材料不得这样称呼它。

这个选择只确定 Windows 路线。2026-12-06 后继受控复现比对已通过，G4 按离线适配构建路线闭合；T0.6 的整体路线 A 和 `vt-1.0.2` 定案仍受 Debian 10 基线（G3）、macOS 双架构（G5）约束；T0.6/G6 不放行，T2.1 仍阻塞。Alacritty 仍是默认 VT 后端，Ghostty 仍是实验后端，系统 PTY 保留。

## 2. 输入 pin 与哈希

### 2.1 构建输入

| 输入 | 固定值 | SHA-256 | 依据 |
|---|---|---|---|
| 源码包 | `libghostty-vt-1.0.2.tar.gz`，4,549,025 B | `1dcafa8a3357f3a6bbf4f2696e61de611400c5469518716793dfffd35f008b3e` | 签名清单第 1 行；T0.3 重算一致 |
| 离线依赖 | `libghostty-vt-1.0.2-deps.tar.gz`，5,865,305 B | `c56156dbea82fdf71f13bf0d704cdf4393b6a04208d7f9691e0d7f60c7f9ca4d` | 签名清单第 2 行；T0.3 重算一致 |
| Zig | `zig-x86_64-linux-0.17.1.tar.xz`，57,411,036 B | `3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a` | Zig 官方索引；T0.3 重算一致 |
| 源码版本 | `LIB_VERSION` = `1.0.2`；`include/ghostty/vt/version.h` = 1.0.2 | — | T0.3 核对 |
| 版本关联 | `vt-1.0.2` → annotated `4e09d42384dfb538e2700ac31d9ba8568dfc7bc5` → peeled `573c4a21e02311ae87844af26b6a7a179f82858e` | — | 引用 T0.5，本次未重验 |
| 签名清单 | `SHA256SUMS` | `1d898a3addba3e69014768eddbb3450eed242c87c563e2f43eaf573acc449f62` | G14 记录 |
| 清单签名 | `SHA256SUMS.minisig` | `f61c37a02188af078ee59091b138c4c13b62b810625912500ff2cfb1a1296e5d` | G14 记录 |

签名链由 G14 在 2026-12-04 独立核验：minisign 文件签名和 trusted-comment 签名通过，6 份本地材料哈希闭合。本文只引用该结论，没有重做验签。

官方预编译 zip 的期望哈希是 `f16ec4c167631e7feb24b9793d1f4b8e9b922e959c900dee984b111bb94a8fa8`。该值来自签名清单，文件本体未取得、未核验。选择本地源码路线后，它不再作为本路线的前置条件。

### 2.2 本次 PoC 产物

| 产物 | 大小 | SHA-256 | 说明 |
|---|---:|---|---|
| `ghostty-vt.dll` | 2,574,336 B | `915fa8dfa5e88466d760589b4f714553981d0a2592ab3280366d2059b229815e` | Windows GNU ABI DLL，x64 |
| `ghostty-vt.lib` | 57,268 B | `718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227` | COFF import library |
| `ghostty-vt-static.lib` | 12,977,182 B | `6aedd1511936bef24e5f3a0d49a6f3838515fae1249f6cea897bbdaa5d97f992` | 静态归档，本路线不链接 |
| `poc-route-a-windows.exe` | 187,392 B | `459dcbf34812c54af6176dd8259c37e1373e027623a848b3924339362b27ae42` | MSVC 薄 FFI PoC |
| `ghostty-vt.pdb` | 8,417,280 B | 原报告未记录 | 调试符号 |

这些哈希是 2026-12-04 本地构建的观察身份，不是官方预编译产物的哈希，也不证明跨环境 bit-for-bit 可复现。原报告指出，Zig 构建可能嵌入路径或时间戳；原报告只要求功能与 ABI 一致，没有做字节级复现对比。

## 3. 构建约定

### 3.1 环境

- 宿主 Windows 没有原生 Zig。构建在既有 WSL `Ubuntu`（24.04.4 LTS，glibc 2.39）内执行，Zig 来自 `poc-linux/vendor/zig-x86_64-linux-0.17.1/`。
- 源码和依赖只读使用 `poc-linux/build/` 下的已核验材料；输出写入隔离的 `poc-windows/build/install`。
- 构建缓存使用 guest 本地路径 `/tmp/codux-t03-zig-cache`。`/mnt/i` 的 9p/drvfs 挂载拒绝 Zig 需要的目录 rename，缓存不能放在工作区挂载上（G15）。脚本每次删除并重建该缓存。

### 3.2 命令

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

`<change>` 指变更目录 `docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04`。

- 显式指定 `-Dtarget=x86_64-windows-gnu`。源码在 Windows 目标上默认会切到 MSVC ABI；官方预编译产物是 windows-gnu ABI，显式指定才能保持一致。
- `--system` 指向离线依赖树，构建不访问网络。原构建日志中 `fetch`、`download`、`http` 等网络标记的匹配数为 0。
- 原实测耗时 428 秒。这是单次观察值，不是性能承诺。
- 脚本 [poc-windows/build-libghostty-windows.sh](poc-windows/build-libghostty-windows.sh) 把 `BASE` 固定为 `/mnt/i/AI/codux/...`。这条路径绑定当前工作区，不能假设脚本可直接移植；换路径需要改脚本并重新核对输入与产物。

### 3.3 后续约定

【未来约定】生产构建应固定上述输入、命令参数和 guest-local 缓存约束，保存构建日志、产物哈希和导出/依赖清单；不要求字节级一致。

【实测，2026-12-06 后继】受控复现比对已通过：同一固定源码、deps 和 Zig 0.17.1，重新解压后隔离构建一次（385 秒，exit 0）；209 个导出及序号、421 个 import-library 公共符号、8 项依赖一致，36 份 C 头文件一致；MSVC 同一 PoC 链接新 import library，exe/父目录两种 cwd 运行 exit 0，归一化部署路径后与原功能输出逐行一致。新 DLL 等长且仅 20 B 构建身份字段不同，import library 字节相同。G4 按离线适配构建路线闭合；不改变路线选择，不是新的用户决策。报告与原始证据见 [phase0-windows-reproduction.md](phase0-windows-reproduction.md)；原脚本/产物/日志未改，T0.6/G6 不放行。

## 4. 链接与分发约定

### 4.1 链接方式

Rust 薄 FFI 使用 MSVC 目标编译，链接命令如下：

```text
rustc --edition 2021 -O poc\poc-route-a-windows.rs \
  -o run\poc-route-a-windows.exe \
  -L native=build\install\lib \
  -l dylib=ghostty-vt
```

- `-l dylib=ghostty-vt` 让链接器消费 `ghostty-vt.lib`。该文件是 COFF import library，包含 `.idata$2`、`.idata$6` 等导入节和 421 个公共符号，其中 418 个与 `ghostty_*` 函数相关。它不是静态归档。
- `ghostty-vt.dll` 随 exe 部署到同一目录。原实测从 `run\` 和父目录两种 cwd 运行，加载路径都是 `run\ghostty-vt.dll`，说明 DLL 搜索来自 exe 目录，不依赖 cwd。
- exe 依赖 `VCRUNTIME140.dll`；DLL 依赖 UCRT API set，没有 `libgcc_s_seh-1.dll`、`libwinpthread-1.dll`、`libstdc++-6.dll` 等 GNU 运行时 DLL。

### 4.2 禁止混链 GNU 静态归档

`ghostty-vt-static.lib` 是 GNU 静态归档，不属于本路线。禁止把它链入 MSVC exe。历史事故是 MinGW 静态归档混链 MSVC exe 后启动崩溃，错误为 `0xc0000005 __dyn_tls_init_callback`。本路线只使用 DLL + import library，exe 仅 187,392 B，没有链入 12.98 MB 的静态归档。

如果未来改走静态归档路线，必须单独验证 `/MD` 与 `/MT` 的 CRT 兼容性。该验证不属于本路线，也没有执行。

### 4.3 分发约定

【未来约定】产品打包时把 `ghostty-vt.dll` 放在 exe 同目录，参照 `apps/desktop/build.rs:30-76` 的 `conpty.dll` 部署和占用处理模式。随包保留 MIT 许可证、源码来源和构建参数记录。具体打包和回归属于 T4.4，本次未执行。

## 5. 已证明范围

以下均为【引用实测】，来自 2026-12-04 的 [phase0-windows-poc.md](phase0-windows-poc.md)。

| 范围 | 结果 |
|---|---|
| 离线交叉构建 | 成功，耗时 428 秒；日志无网络标记 |
| DLL 二进制 | PE32+ x64 DLL，209 个 `ghostty_*` 导出；无 GNU 运行时 DLL 依赖 |
| import library | COFF import library，57,268 B；MSVC `link.exe` 14.38 成功消费 |
| PoC exe | 187,392 B，x64 MSVC；导入 `ghostty-vt.dll` 和 11 个 `ghostty_*` 函数 |
| 正常启动 | 三次运行均进入 `main`，退出码 0；历史 TLS 崩溃模式未复现 |
| 版本 | `library_version=1.0.2` |
| 普通功能 | 文本 feed 39 B；DA1/CPR 应答 15 B；快照 25 B，含两行文本；resize 到 100×30；同线程创建和释放 |
| DLL 部署 | DLL 在 exe 同目录并被加载；父目录 cwd 运行仍加载 `run\ghostty-vt.dll` |

未证明的范围见 §6。

【本次核对】逐字对照了原报告 §3 的输入哈希、§4.3 的产物哈希与大小、§4.2 的构建参数和 §5.3 的链接命令，并与 G14 记录的清单值互链。未发现哈希、大小或构建参数不一致。本次没有重算哈希，也没有执行构建、链接或测试。

## 6. 剩余门槛

| 项 | 状态 | 归属与影响 |
|---|---|---|
| 官方预编译 zip 的取得、验签和运行 | 【未执行】；不再是本路线前提 | 如未来改用官方产物，按 `SHA256SUMS` 核验并重跑同一 PoC |
| 受控环境复现并比对导出符号/依赖 | 【实测】PASS（2026-12-06），含 MSVC 功能与所覆盖 ABI 一致性 | 原报告条件 B 第 3 步已完成，G4 按离线适配构建路线闭合；见 [复现报告](phase0-windows-reproduction.md)；不改变路线选择 |
| Codux feature 开启的产品级构建与运行 | 【未执行】 | T2.1–T2.7；产品级集成未开始 |
| DLL 随产品打包、许可证和 CI | 【未执行】 | T4.4；本次只记录约定 |
| 真实 PTY/ConPTY/Codux 集成回归 | 【未执行】 | T2.7、T4.4；库级 PoC 不替代产品回归 |
| aarch64 Windows | 【未执行】 | T0.3 范围为 x86_64；aarch64 仍无运行证据 |
| Debian 10 基线 | 【未执行】 | G3；阻止 Linux 路线定案 |
| macOS 双架构和签名公证 | 【未执行】 | G5；阻止 macOS 路线定案 |
| 跨环境 bit-for-bit 可复现 | 【未执行】 | 原报告只要求功能与 ABI 一致；本次产物哈希不构成复现证明 |

## 7. 与 T0.6 的关系

本文是 T0.6 的 Windows 输入，不是 T0.6 的完成记录。T0.6 还需要汇总 T0.1–T0.5、G14 和平台缺席清单，正式确定绑定路线与版本 pin。当前 G3 和 G5 未闭合；G4 的受控复现比对已通过并按离线适配构建路线闭合，产品级集成、打包和回归仍未执行（属 T2.1/T4.4），因此 T0.6/G6 不放行，T2.1 仍阻塞。

Phase 1 的 Windows-only 验收只对 Phase 1 有效，不扩展到 native PoC、T0.6 或发布。Phase 5 发布仍需用户明确确认。

## 8. 证据索引

- 原实测报告：[phase0-windows-poc.md](phase0-windows-poc.md)
- 构建脚本：[poc-windows/build-libghostty-windows.sh](poc-windows/build-libghostty-windows.sh)
- 构建日志：[poc-windows/evidence/build-libghostty-windows.log](poc-windows/evidence/build-libghostty-windows.log)
- PoC 编译与运行脚本：[poc-windows/build-and-run-poc.bat](poc-windows/build-and-run-poc.bat)
- PoC 运行日志：[poc-windows/evidence/poc-route-a-windows.log](poc-windows/evidence/poc-route-a-windows.log)
- 供应链核验：[phase0-supply-integrity.md](phase0-supply-integrity.md)
- 缺口台账：[implementation-gaps.md](implementation-gaps.md) G4/G6/G14

## 9. 本次变更声明

2026-12-06 后继：按 G4 受控复现比对实测同步顶部、§1/§3.3/§6/§7 状态；实际执行及变更声明见 [复现报告](phase0-windows-reproduction.md)。不修改 tasks/design、生产源码、Cargo/CI 或原脚本/产物/日志，不放行 T0.6、集成或发布。

以下为初次路线文档交付的历史声明：本次新增本文，并同步 [design.md](design.md) D7/D10/U3、[implementation-gaps.md](implementation-gaps.md) 当前摘要/G4/G6/G14、[phase0-windows-poc.md](phase0-windows-poc.md) 后继说明和 [tasks.md](tasks.md) 的 T0.3/T0.6 状态表述。未重跑构建、链接或功能测试；未启动 WSL；未修改生产源码、Cargo、CI 或构建脚本；未提交、推送、签名、公证或发布。
