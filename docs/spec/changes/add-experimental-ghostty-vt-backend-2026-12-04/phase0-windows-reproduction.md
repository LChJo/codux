# G4：Windows 固定源码离线交叉构建受控复现比对

> 日期：2026-12-06。结论：**G4 受控复现比对 PASS**，按「离线适配构建路线」闭合 G4；不是官方预编译资产验收。**T0.6/G6 不放行，T2.1 不启动**，不构成 Ghostty 集成或发布批准，不勾选 T0.6。
> 范围：原 Windows 路线 §3.3/§6、原 PoC §7.2 条件 B 第 3 步；一次受控重建，原/新 DLL、COFF import library、依赖、普通功能及所覆盖 C ABI 一致。无需新的路线决策，不要求 bit-for-bit。

## 1. 证据等级与执行范围

- 【实测】：本轮本地命令、重算哈希、原/新二进制的只读 dumpbin、隔离构建、MSVC 链接、两种 cwd 普通 PoC、收尾及程序化回读。
- 【引用实测】：2026-12-04 原 PoC 的 428 秒构建、原功能基准，以及 G14 已闭合的签名链。本次重算指定三包哈希，但没有重做 minisign 或下载官方 zip。
- 【未执行】：产品集成/打包/CI、真实 PTY 矩阵、Debian 10、完整 agent 链接、macOS 双架构、aarch64 Windows、签名公证、漏洞/崩溃复现、发布及跨机器字节级复现。

以下简写 `R` = [poc-windows/reproduction-20261206/](poc-windows/reproduction-20261206/)，所有新源码解压树、脚本、日志和产物均在该隔离根内。原脚本、原 install/run/evidence、原 Linux 解压树及工具链只读；`tasks.md`、`design.md`、`Cargo.lock` 未改。

## 2. 执行前状态、固定输入与身份

### 2.1 状态检查【实测】

| 项 | 观察与处置 | 证据 |
|---|---|---|
| 宿主进程 | 首次只读观察有 3 个非本次启动的 git fetch 进程；未操作 PID，复核时已自然结束。正式 preflight 无指定构建/Git 进程 | `R/evidence/host-before.json`（空输出）、`preflight-host.json`；过程记录见 §8 |
| WSL 启动前 | 仅 Ubuntu / VERSION 2 / **Stopped** | `R/evidence/wsl-before.txt` |
| guest | Ubuntu 24.04.4 LTS / glibc 2.39 / x86_64；无 zig/rustc/cargo/ld/link/cc/gcc/make/tar/curl/wget/git 冲突；`/tmp` 四层检查无锁/PID 文件 | `R/evidence/guest-before.log` |
| 挂载与 BASE | `/mnt/i` = `I:\\` 的 9p/drvfs；脚本 BASE 与当前 `I:\AI\codux` 对应；guest 重算三包哈希与宿主一致 | 同上 |
| 旧锁 | 原源码 `flake.lock` 是固定依赖清单；仓库 `target/debug/.cargo-lock`、`target/release/.cargo-lock` 为零字节旧文件（mtime 分别为 2026-07-21、07-20）。本次直接 rustc 到隔离 run，不用 Cargo/仓库 target，安全隔离，未删除或改变锁 | `R/evidence/host-locks.json`、`host-lock-classification.json`、`final-state.json` |
| 缓存 | `/tmp/codux-g4-repro-20261206-df75d5c8` 在 preflight 不存在，构建只使用此 guest-local 路径；无 `/mnt/i` 构建缓存 | `guest-before.log`、`build-script.diff` |

指令中的两个 `poc-linux/build/*.tar.gz` 路径不存在；实际官方包位于 `poc-linux/vendor/`，与原 PoC §9.2、Linux 报告及 G14 布局一致。本轮使用下表中**现存且重算同哈希**的包；未创造替代输入，也未搬移/覆盖原材料。

### 2.2 输入哈希重算【实测】

| 实际输入路径（相对变更目录） | 大小 B | SHA-256 | 结果 |
|---|---:|---|---|
| `poc-linux/vendor/libghostty-vt-1.0.2.tar.gz` | 4,549,025 | `1dcafa8a3357f3a6bbf4f2696e61de611400c5469518716793dfffd35f008b3e` | 与 route §2.1 一致 |
| `poc-linux/vendor/libghostty-vt-1.0.2-deps.tar.gz` | 5,865,305 | `c56156dbea82fdf71f13bf0d704cdf4393b6a04208d7f9691e0d7f60c7f9ca4d` | 一致 |
| `poc-linux/vendor/zig-x86_64-linux-0.17.1.tar.xz` | 57,411,036 | `3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a` | 一致 |

来源签名链为【引用实测】[phase0-supply-integrity.md](phase0-supply-integrity.md)。本次证据：[inputs.json](poc-windows/reproduction-20261206/evidence/inputs.json)、[guest-before.log](poc-windows/reproduction-20261206/evidence/guest-before.log)。原 DLL/import library 的哈希及大小也在构建前核验成功，见 §4。

## 3. 一次隔离构建【实测】

重新解压同一源码包和 deps 包到 `R/source/`，不使用或修改原 Linux 解压树。新源码 `LIB_VERSION=1.0.2`。Zig 使用原固定 `poc-linux/vendor/zig-x86_64-linux-0.17.1/zig`，实测版本 0.17.1。

[脚本副本](poc-windows/reproduction-20261206/build-libghostty-windows.sh)与原脚本的[差异](poc-windows/reproduction-20261206/evidence/build-script.diff)仅为 SRC/DEPS（全新解压目录）和 PREFIX/LOG/CACHE（隔离路径）。原参数和其余脚本内容不变：

```sh
ZIG_GLOBAL_CACHE_DIR=/tmp/codux-g4-repro-20261206-df75d5c8/global \
ZIG_LOCAL_CACHE_DIR=/tmp/codux-g4-repro-20261206-df75d5c8/local \
<固定 Zig 0.17.1>/zig build \
  --prefix <R>/install \
  --system <R>/source/libghostty-vt-1.0.2-deps \
  -Dtarget=x86_64-windows-gnu \
  -Doptimize=ReleaseFast -Dcpu=baseline -Demit-lib-vt=true
```

- 开始：2026-12-06 20:18:15 +08:00。
- **Zig build 耗时 385 秒，exit 0，`BUILD_COMPLETE`**；含解压及 WSL 驱动的 wall time 397.352 秒。
- 仅调用一次 `zig build`，未重建第二次，未 aarch64 构建。原 428 秒为【引用实测】，不是本轮性能基准。
- `--system` 使用全新离线依赖树；未下载/安装/联网构建。构建日志中 `fetch|download|http` 不区分大小写匹配 **0 行**，不是网络抓包意义的证明。
- 日志：[build-libghostty-windows.log](poc-windows/reproduction-20261206/evidence/build-libghostty-windows.log)、[build-result.json](poc-windows/reproduction-20261206/evidence/build-result.json)、[驱动完整日志](poc-windows/reproduction-20261206/evidence/build-driver.log)、[实际驱动命令](poc-windows/reproduction-20261206/evidence/build-command.json)。

## 4. 原/新产物与字节差异【实测】

| 产物 | 位置 | 大小 B | SHA-256 |
|---|---|---:|---|
| 原 DLL | `poc-windows/build/install/bin/ghostty-vt.dll` | 2,574,336 | `915fa8dfa5e88466d760589b4f714553981d0a2592ab3280366d2059b229815e` |
| 新 DLL | `R/install/bin/ghostty-vt.dll` | 2,574,336 | `ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6` |
| 原 import library | `poc-windows/build/install/lib/ghostty-vt.lib` | 57,268 | `718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227` |
| 新 import library | `R/install/lib/ghostty-vt.lib` | 57,268 | `718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227` |

原两项完全匹配 route §2.2。新 import library 字节相同；DLL 等长但有 **20 个字节**不同，位于 PE COFF timestamp 和 `.buildid` 内的 debug timestamp/RSDS 身份。其余六个 section（`.text/.rdata/.data/.pdata/.tls/.reloc`）各自 SHA-256 全同。原/new 头的 timestamp 字段分别为 `15466196` / `9412D777`，两者都有 REPRO debug entry，不将该字段解释成真实墙钟时间。观察到 RSDS GUID 变化；不臆断所有差异必然来自路径或时间，不宣称 bit-for-bit 复现。固定路线允许此类字节差异，符号、依赖、ABI/功能要求未放宽。

证据：[byte-differences.json](poc-windows/reproduction-20261206/evidence/byte-differences.json)、原/新 `*-dll-headers.log`、[comparison.json](poc-windows/reproduction-20261206/evidence/comparison.json)。新 PDB 为 8,433,664 B（原 8,417,280 B），不是本子项验收对象。

## 5. 符号、依赖与 ABI 验收逐项映射【实测】

用原 bat 相同的 `vcvars64.bat` 初始化 MSVC x64，实测 `dumpbin/link` 来自 MSVC 14.38.33130，COFF/PE Dumper 14.38.33135.0。对原/新产物分别重新执行只读命令，不覆盖旧 evidence：

```text
dumpbin /exports <DLL>
dumpbin /dependents <DLL>
dumpbin /headers <DLL>
dumpbin /linkermember:1 <ghostty-vt.lib>
dumpbin /headers <ghostty-vt.lib>
```

| 验收项 | 原 → 新 | 判定 | 运行证据（均在 R/evidence） |
|---|---|---|---|
| DLL 导出集合与序号 | 209 → 209 个 `ghostty_*`；名称集合、ordinal 映射均全同；增删 0 | PASS | `original-dll-exports.log` / `new-dll-exports.log`；`exports-original.json` / `exports-new.json` |
| import library 公共符号 | 421 → 421；其中函数/`__imp_` 对共 418 → 418，公共符号集合全同 | PASS | `original-lib-linkermember.log` / `new-lib-linkermember.log`；`symbols-original.json` / `symbols-new.json` |
| library 性质 | 两者均 COFF x64 import library；都有 `.idata$2`、`.idata$6`，不是 GNU 静态归档 | PASS | `original-lib-headers.log` / `new-lib-headers.log` |
| DLL 依赖 | 同一 8 项依赖；没有 GNU runtime DLL | PASS | `original-dll-dependents.log` / `new-dll-dependents.log` |
| C 头文件及 MSVC FFI ABI | 36 份安装头文件大小/哈希全同；同一未修改 Rust PoC 链新 import library 成功，exe 的 11 个 `ghostty_*` 导入与原 exe 相同，均在新 DLL 导出中；两次运行 exit 0 | PASS（所覆盖 ABI） | `headers-comparison.json`、`compile-and-inspect.log`、`compile-result.json`、`original-exe-imports.log` / `new-exe-imports.log` |
| 字节差异记录 | DLL 同大小、20 B 身份字段差异；import library 字节全同 | PASS（不要求字节一致） | §4、`byte-differences.json` |

相同的 8 项 DLL 依赖为：`ntdll.dll`、`KERNEL32.dll`、`api-ms-win-crt-heap-l1-1-0.dll`、`api-ms-win-crt-runtime-l1-1-0.dll`、`api-ms-win-crt-environment-l1-1-0.dll`、`api-ms-win-crt-private-l1-1-0.dll`、`api-ms-win-crt-stdio-l1-1-0.dll`、`api-ms-win-crt-string-l1-1-0.dll`。均无 `libgcc_s_seh-1.dll` / `libwinpthread-1.dll` / `libstdc++-6.dll`。依赖包括 Windows 系统 DLL，不将其简写为“只有 UCRT”。

这是固定 C 头文件、符号面及 PoC 实际调用面的 ABI 一致性证据，不声称逐个执行全部 209 个入口，也不替代产品兼容性矩阵。

## 6. 同一 PoC 功能复验【实测】

[隔离批处理](poc-windows/reproduction-20261206/inspect-and-compile.bat)复用原 bat 的 VS 环境方式，不改原 bat。实测 rustc 1.97.0（2d8144b78），host `x86_64-pc-windows-msvc`。编译命令：

```text
rustc --edition 2021 -O <change>\poc-windows\poc\poc-route-a-windows.rs \
  -o <R>\run\poc-route-a-windows.exe \
  -L native=<R>\install\lib -l dylib=ghostty-vt
```

编译 exit 0；仅消费新 `ghostty-vt.lib`，将新 DLL 复制到新 exe 同目录。`ghostty-vt-static.lib` 是原 zig build 同时生成的旁产物，**未链接、未改路线**。从 `R/run`（exe cwd）和 `R`（父 cwd）各运行一次：

| 检查项 | 两次实际输出 | 与原 PoC 比较 |
|---|---|---|
| 架构与版本 | `arch=x86_64`、`pointer_width=64`、`library_version=1.0.2` | 相同 |
| 文本 feed / 快照 | 39 B；format 25 B；`Hello, world!`、`Second line` 均存在 | 相同 |
| DA1/CPR | 15 B，`\e[?62;22c\e[3;1R`；两项 true | 相同 |
| resize | `resize_result=0`；`after_resize_get_results=(0,0) cols=100 rows=30` | 相同 |
| resize 后 feed / 光标 | `cursor_after_feed=(0,2)` | 相同 |
| 同线程创建/释放 | worker 与 freed 都是 `ThreadId(2)` | 相同 |
| 正常结束 | `ROUTE_A_POC_OK`；两次 **exit 0** | 相同 |
| DLL 搜索 | `dll_beside_exe=true`，两次 `loaded_dll_path=...\reproduction-20261206\run\ghostty-vt.dll`；部署 DLL 哈希等于新 DLL | 来自新 exe 目录，不依赖 cwd |

基准为【引用实测】原 `poc-windows/evidence/poc-route-a-windows.log`，本轮只读。比对只归一化预期变化的 `exe_dir`、`loaded_dll_path` 两行，**不删除线程/功能/退出码行**；其余输出（包括 `format_size_result=-3 needed=25` 的既有 buffer-size 查询结果）逐行一致。

证据：[exe cwd 日志](poc-windows/reproduction-20261206/evidence/poc-exe-cwd.log)、[父 cwd 日志](poc-windows/reproduction-20261206/evidence/poc-parent-cwd.log)、两份 `*-result.json`、`*-functional-normalized.txt`、两份空 `*-functional.diff`、[compare.py](poc-windows/reproduction-20261206/compare.py)。**29/29 项比对检查通过，compare exit 0**；只重算过静态比对，未额外重建或重跑 PoC。

## 7. 结论、剩余门槛与收尾

**G4 受控复现比对 PASS。** 原条件 B 第 3 步满足，G4 按离线适配构建路线闭合。官方 Windows zip 仍未取得/核验，已非此路线前提；不将本地 DLL 写成官方预编译资产。

- **T0.6/G6 不放行，T2.1 不启动**：G3 的 Debian 10 真机/完整 agent 链接、G5 的 macOS 双架构仍未满足；本轮不豁免缺席、不增加签署要求、不改变 Spec 决策。
- 产品级 feature 构建、集成、打包、许可证部署及回归继续归属 T2.1/T4.4；G9 重启显示、真实设备互操作不在本轮范围。
- Alacritty 默认、Ghostty 实验、系统 PTY 保留；不改生产源码、Cargo/CI、tasks 勾选或 design 决策。不提交、推送、发布、签名/公证，不访问凭据，不触发远程 CI。
- 【实测】guest 收尾无指定构建进程、`/tmp` 无残留锁；本轮缓存最终探测时**已经不存在**，未宣称由本轮显式 rm 删除。脚本再次确认 `CACHE_ABSENT`。未删未知目录或旧锁。
- 【实测】执行 `wsl.exe --terminate Ubuntu`（exit 0）后复核 Ubuntu **Stopped**，恢复启动前状态；宿主无指定构建/Git 进程。见 [final-state.json](poc-windows/reproduction-20261206/evidence/final-state.json)、[guest-final.log](poc-windows/reproduction-20261206/evidence/guest-final.log)、[wsl-after.txt](poc-windows/reproduction-20261206/evidence/wsl-after.txt)。
- [独立程序化回读脚本](poc-windows/reproduction-20261206/verify.py)重新读取原材料、原脚本/日志及 tasks/design 等 **21,411** 份保护文件基线、原/新 dumpbin、PoC 日志与本报告/关联文档；结果与退出码保存在 [verification.json](poc-windows/reproduction-20261206/evidence/verification.json)、[verify.log](poc-windows/reproduction-20261206/evidence/verify.log)。这是独立读回检查，不代表外部验收人签署。

## 8. 过程差异与失败保留

以下均发生于本次探针/收尾脚本，不是库构建或功能 RED，不据此删除既有失败：

1. 最初宿主枚举命令 30 秒超时；改为分开执行状态/进程检查成功，未启动构建、未杀旧 PID。
2. preflight 首次按指令 `build/*.tar.gz` 读取报 FileNotFoundError；确认实际 vendor 布局后重算同一固定哈希通过，没有替换版本或材料。
3. preflight 曾因仓库 target 的旧 `.cargo-lock` 保守停止；确认零字节旧 mtime、无 Cargo 进程且本次不使用仓库 target 后，以隔离路径安全规避，原文件保留。
4. guest preflight 的 `ldd --version | head -1` 在 pipefail 下 exit 141（SIGPIPE），修正为消费完整输出的 awk 后 exit 0，未触发构建重试；原日志保留为 `guest-before-pipefail141.log`。
5. 收尾首次要求缓存仍存在，实际已不存在而 exit 1；保留 `guest-final-cache-presence-exit1.log`，改为“存在则只清理本次独占缓存，不存在则确认 absence”，最终 exit 0。可能有 WSL 空闲/重启清理，**未验证其原因**；不把 absence 记录为手动删除成功。
6. 首次独立回读的实质校验均通过，仅本报告指向该次回读自身尚未写出的 `verification.json` / `verify.log` 的 4 个链接标为缺失，exit 1。该次输出留存为 `verification-initial-output-order.json` / `verify-initial-output-order.log`；输出实际落盘后重做只读回读，不放宽链接或功能标准。

所有历史 RED/UNKNOWN（旧磁盘 marker 0/预期 1、CodexSandboxDesktop、r51 等）及旧报告正文保持原样，不重放、不追认成功。本轮构建及两次功能运行无失败，不需要修正重试构建。

## 9. 证据索引与变更声明

- 执行前：[preflight.py](poc-windows/reproduction-20261206/preflight.py)、[guest 探针](poc-windows/reproduction-20261206/preflight-guest.sh)、`R/evidence/inputs.json`、`preflight-host.json`、`host-lock-classification.json`、`guest-before.log`。
- 构建：[run-build.py](poc-windows/reproduction-20261206/run-build.py)、[构建脚本副本](poc-windows/reproduction-20261206/build-libghostty-windows.sh)、`R/evidence/build-command.json`、`build-script.diff`、`build-result.json`、`build-libghostty-windows.log`。
- 原始 dumpbin：`R/evidence/{original,new}-dll-{exports,dependents,headers}.log`、`{original,new}-lib-{linkermember,headers}.log`、`{original,new}-exe-imports.log`、`new-exe-headers.log`、`new-exe-dependents.log`。
- 比对：[comparison.json](poc-windows/reproduction-20261206/evidence/comparison.json)、[headers-comparison.json](poc-windows/reproduction-20261206/evidence/headers-comparison.json)、[byte-differences.json](poc-windows/reproduction-20261206/evidence/byte-differences.json)、`exports-*.json`、`symbols-*.json`、`compare.log`。
- 功能：[run-poc.py](poc-windows/reproduction-20261206/run-poc.py)、`R/evidence/compile-and-inspect.log`、`compile-result.json`、两份 `poc-*-cwd.log`/`*-result.json`、归一化结果和空 diff。
- 产物：[新 DLL](poc-windows/reproduction-20261206/install/bin/ghostty-vt.dll)、[新 import library](poc-windows/reproduction-20261206/install/lib/ghostty-vt.lib)、[新 exe](poc-windows/reproduction-20261206/run/poc-route-a-windows.exe)，均保留在隔离根。
- 收尾：[finalize.py](poc-windows/reproduction-20261206/finalize.py)、[cleanup-guest.sh](poc-windows/reproduction-20261206/cleanup-guest.sh)、`R/evidence/final-state.json`、`guest-final.log`、`host-final.json`、`wsl-terminate.txt`、`wsl-after.txt`。
- 回读：[verify.py](poc-windows/reproduction-20261206/verify.py)、[verification.json](poc-windows/reproduction-20261206/evidence/verification.json)、[verify.log](poc-windows/reproduction-20261206/evidence/verify.log)。

本轮新增本报告与隔离根；增量同步 [implementation-gaps.md](implementation-gaps.md) §0/G4/G6 关联表述/§4 和 [phase0-windows-route.md](phase0-windows-route.md) §3.3/§6/关联状态、[phase0-windows-poc.md](phase0-windows-poc.md) §12。保留旧阶段事实与既有工作树改动；未修改 tasks.md、design.md、生产源码、Cargo、CI 或原构建脚本/产物/evidence。
