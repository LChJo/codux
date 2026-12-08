# Linux Debian 10 链接基线定向修正（G3 子项）

> 日期：2026-12-06
> 范围：仅 G3 的 Rust 可执行文件链接基线子项。不是 T0.2 重放，不是 Debian 10 真机验收，不改变支持基线。
> 变更包：`docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/`
> 隔离目录：`poc-linux/debian10-linkage/20261206-1910/`

## 0. 结论摘要

| 项 | 结果 |
|---|---|
| 目标 | 用现有离线材料把 Rust 薄 FFI PoC 的 glibc 链接基线从 GLIBC_2.34 降到 Debian 10 的 2.28 |
| 链接结果 | **成功**：新二进制最高 **GLIBC_2.28**，**GLIBC_2.34 符号 0 个**；旧二进制为 13 个 |
| 构建耗时 | rustc 编译+链接 **15 秒**，退出码 0 |
| 普通运行 | **Ubuntu 24.04 / glibc 2.39 上一次通过**：版本 1.0.2、feed→快照、DA1/CPR、resize、同线程创建/释放、exit 0；功能输出与旧二进制逐行一致 |
| Debian 10 真机 | **未验证**：当前获准环境没有 Debian 10 容器/基线机；不模拟、不声称通过 |
| 阶段影响 | G3 的 Rust 链接基线子项取得静态+Ubuntu 证据；**G3、T0.2 整体、T0.6 仍开放**，真实 Debian 10 环境验收条件保留 |

**一句话结论**：Rust PoC 的 GLIBC_2.34 依赖来自“用宿主 glibc 2.39 做最终链接”的默认符号版本绑定，不是 Rust 1.97 标准库的硬性新接口；改用现有 Zig 0.17.1 的 `x86_64-linux-gnu.2.28` 目标做最终链接后，同一源码和同一 libghostty-vt 静态库可以产出最高 GLIBC_2.28 的可运行二进制。**这只是 ABI/链接基线子项通过，不等于 Debian 10 真机运行通过。**

## 1. 范围与写入边界

本项只处理 G3 暴露的 Rust 链接基线缺口，执行以下动作：

- 复用既有 `build/install-glibc228/lib/libghostty-vt.a`（已通过官方 `-Dtarget=x86_64-linux-gnu.2.28` 构建）。
- 复用既有 `poc/poc-route-a.rs` 与 Rust 1.97.0 / Zig 0.17.1 离线工具链。
- 只重新链接 PoC，不重建 libghostty-vt、不重解包工具链、不重做六包校验或 minisign 复核。
- 不修改生产源码、Cargo workspace/依赖/lock、CI、系统包或系统配置；不下载、不启动产品/PTY 服务、不提交/推送/发布。

写入仅限：

- 新隔离子目录 `poc-linux/debian10-linkage/20261206-1910/`（脚本、证据、产物）。
- 新报告本文件。
- `phase0-linux-poc.md` 追加后继说明（§15）。
- `implementation-gaps.md` 增量更新 G3 及确受影响的摘要行。

## 2. 执行前只读状态核查

### 2.1 宿主与 guest

| 项 | 观察结果 |
|---|---|
| 宿主 WSL（启动前） | 仅 `Ubuntu`，**Stopped**，VERSION 2 |
| 宿主相关进程 | 仅 `wslservice.exe`；无 `wsl.exe`/`vmmemWSL`/`zig`/`rustc`/`cargo`/`tar`/`curl` 构建进程 |
| 启动方式 | `wsl.exe -d Ubuntu -- bash <script>`，正常启动已安装的 Ubuntu；未新增发行版、未提权 |
| guest 发行版 | Ubuntu 24.04.4 LTS (noble)，kernel 6.6.87.2-microsoft-standard-WSL2，x86_64 |
| guest glibc | **2.39**（Ubuntu GLIBC 2.39-0ubuntu8.12） |
| guest 构建进程 | **无**（按 comm 精确匹配 zig/rustc/cargo/ld/cc/gcc/make/tar/curl/wget/git） |
| guest `/tmp` | 仅 systemd 私有目录；无 rust/zig/cargo/ghostty/`*.lock` 残留 |
| guest rustup/cargo | `/root/.rustup` 仅 `settings.toml`；`/root/.cargo` 不存在 |
| 工作区锁文件 | 无 `*.lock`/`*.pid`/`.cargo-lock`（源码包内 `flake.lock` 不属于构建锁） |
| 工作区挂载 | `/mnt/i` 为 9p drvfs，读写可用 |

证据：`evidence/probe-readonly.log`、`evidence/probe-zig.log`、`evidence/probe-zig-targets.log`。

### 2.2 复用输入身份

| 输入 | 身份 |
|---|---|
| Rust 编译器 | `rustc 1.97.0 (2d8144b78 2026-07-07)` |
| Cargo | `cargo 1.97.0 (c980f4866 2026-06-30)`（本项不使用 cargo 构建） |
| Zig | `0.17.1` |
| libghostty-vt 静态库 | `build/install-glibc228/lib/libghostty-vt.a`，22,471,778 B，SHA-256 `9785d167b747b336718fe42f6820f9f984e56072962c6e80fa1131cb906e5b05` |
| libghostty-vt 动态库（对照） | `libghostty-vt.so.1.0.2`，12,438,816 B |
| 源包身份 | `build/libghostty-vt-1.0.2/build.zig.zon`：`.minimum_zig_version = "0.17.0"` |
| PoC 源码 | `poc/poc-route-a.rs`（未修改） |
| 旧 PoC 二进制 | `poc/poc-route-a-glibc228`，18,256,784 B，SHA-256 `a7f2cbd68cb42798422d5cef2a174b75b7e19cbe593281fa6734bb316071fa9b` |

## 3. 旧二进制 GLIBC_2.34 的具体来源

对旧二进制 `poc/poc-route-a-glibc228` 执行 `objdump -T` 与 `readelf -V`，**13 个** `GLIBC_2.34` 未定义符号为：

```text
__libc_start_main
shm_open
shm_unlink
pthread_attr_setstacksize
pthread_create
dlsym
pthread_join
pthread_attr_getstack
pthread_key_create
pthread_key_delete
pthread_setspecific
pthread_attr_getguardsize
pthread_setname_np
```

这些正是 glibc 2.34 把 libpthread/libdl 并入 libc 后获得新默认版本的符号。原 PoC 的最终链接使用宿主默认链接器（rustc 传入 `-fuse-ld=lld`，宿主为 Ubuntu glibc 2.39）；Rust rlib 中的引用在最终链接时绑定到宿主 libc 的默认版本，因此出现 `GLIBC_2.34`。**这不是 Rust 1.97 标准库要求新接口**：同一组 rlib 在 glibc 2.28 stub 上可以绑定到旧版本。

证据：`evidence/probe-readonly.log`（旧二进制符号表）、`evidence/abi-compare.log`（旧/新对比）。

## 4. 链接方案与精确命令

### 4.1 最小 linker wrapper

新增 `scripts/zig-linker.sh`：

```bash
#!/usr/bin/env bash
set -u
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
ISO="$BASE/debian10-linkage/20261206-1910"
Z="$BASE/vendor/zig-x86_64-linux-0.17.1/zig"
CACHE=/tmp/codux-g3-20261206-zig-cache
mkdir -p "$CACHE/global" "$CACHE/local"
export ZIG_GLOBAL_CACHE_DIR="$CACHE/global"
export ZIG_LOCAL_CACHE_DIR="$CACHE/local"
{
  printf 'zig_linker_args_begin\n'
  printf '%s\n' "$@"
  printf 'zig_linker_args_end\n'
} >> "$ISO/evidence/rustc-link-args.log"
exec "$Z" cc -target x86_64-linux-gnu.2.28 "$@"
```

说明：Zig 缓存使用 guest `/tmp`，因为 9p/drvfs 不支持 Zig 缓存所需的目录 rename（既有 G15 约束）。缓存是临时的，不进入工作区；最终状态见 §10。

### 4.2 rustc 命令

`scripts/build-poc-glibc28.sh` 的核心命令：

```bash
"$RUSTC" --edition 2021 -O "$BASE/poc/poc-route-a.rs" \
  -o "$ISO/out/poc-route-a-glibc28-ziglink" \
  -L native="$BASE/build/install-glibc228/lib" \
  -l static=ghostty-vt \
  -C linker="$ISO/scripts/zig-linker.sh"
```

rustc 实际传给 wrapper 的参数记录在 `evidence/rustc-link-args.log`，包括：

- `-m64`、全部 Rust 对象文件与 rlib；
- `-lgcc_s -lutil -lrt -lpthread -lm -ldl -lc`；
- `-fuse-ld=lld`、`-nodefaultlibs`、`-Wl,--gc-sections`、`-pie`、`-Wl,-z,relro,-z,now`、`-Wl,-O1`；
- `-L build/install-glibc228/lib` 与 Rust sysroot 的 `-L`。

在链接 Rust 前，先用同一 Zig 目标链接了一个最小 C 探针（`pthread_create`、`dlopen`、`dlsym`）：产物最高 GLIBC_2.28，Ubuntu 运行输出 `link-probe-ok`、exit 0，证明该链接器与 2.28 stub 可用（`evidence/link-probe.log`）。

### 4.3 Zig 目标能力的一个注意点

`zig cc -target x86_64-linux-gnu.2.28` 在 `-print-file-name` 路径会报：

```text
zig: error: version '.2.28' in target triple 'x86_64-unknown-linux-gnu.2.28' is invalid
```

但**实际编译/链接路径有效**：`zig cc -target x86_64-linux-gnu.2.28 -v -c` 显示 `__GLIBC_MINOR__=28`，且最终链接产物的最高符号版本为 GLIBC_2.28。因此不能以 `-print-file-name` 的报错判断目标无效；本项以实际 ELF 符号版本为准。证据：`evidence/probe-zig-glibc-list.log`、`evidence/build-poc-glibc28.log`、`evidence/abi-compare.log`。

## 5. 构建与静态 ABI 结果

### 5.1 构建结果

| 项 | 值 |
|---|---|
| rustc 退出码 | 0 |
| 耗时 | 15 秒 |
| 产物 | `out/poc-route-a-glibc28-ziglink` |
| 大小 | 18,416,304 B |
| SHA-256 | `e404c6efbf1ce3dbccaecc095f916654660d1521990169591e7e3178e5307f2c` |
| ELF | ELF64、little endian、x86-64、PIE（DYN）、interpreter `/lib64/ld-linux-x86-64.so.2` |
| 安全段 | `GNU_STACK` 为 RW（不可执行）；`GNU_RELRO` 存在 |
| BuildID | 未显示（Zig 链接未写入 note） |

### 5.2 旧/新 ABI 对比

| 项 | 旧 `poc-route-a-glibc228` | 新 `poc-route-a-glibc28-ziglink` |
|---|---|---|
| 最高 GLIBC 符号版本 | **GLIBC_2.34** | **GLIBC_2.28** |
| `GLIBC_2.34` 符号数 | **13** | **0** |
| `GLIBC_2.28` 符号 | `statx`（weak） | `statx`（weak） |
| NEEDED | `libgcc_s.so.1`、`libc.so.6`、`ld-linux-x86-64.so.2` | `libc.so.6`、`ld-linux-x86-64.so.2`、`libpthread.so.0`、`libdl.so.2`、`librt.so.1` |
| libghostty-vt | 静态链接（无 NEEDED） | 静态链接（无 NEEDED；`ghostty_version`/`ghostty_terminal_new`/`ghostty_terminal_free` 在 `.symtab`） |
| Rust unwinding | 动态 `libgcc_s.so.1`，引用 `_Unwind_*@GCC_3.0/3.3/4.2.0` | 静态 `rust_eh_personality`、`_Unwind_RaiseException`、`_Unwind_Resume`；无 libgcc_s 依赖 |
| GCC 版本符号 | GCC_3.0/3.3/4.2.0 | 无 |

旧二进制中的 13 个 `GLIBC_2.34` 符号，在新二进制中分别绑定到旧版本，例如：

```text
__libc_start_main@GLIBC_2.2.5
dlsym@GLIBC_2.2.5
pthread_create@GLIBC_2.2.5
pthread_join@GLIBC_2.2.5
shm_open@GLIBC_2.2.5
shm_unlink@GLIBC_2.2.5
```

这是**真实的符号版本重绑定**：链接器针对 glibc 2.28 的 stub 解析了未带版本的引用，没有重命名目标、没有伪造符号版本、没有使用无依据的 shim。

### 5.3 静态/动态组成

- **静态**：libghostty-vt 1.0.2（`libghostty-vt.a`）、Rust std/core/alloc 等 rlib、Zig 提供的 libunwind/compiler-rt（替代 libgcc_s 的 `_Unwind_*`）。
- **动态**：glibc 2.28 兼容的 `libc.so.6`、`libpthread.so.0`、`libdl.so.2`、`librt.so.1`、`ld-linux-x86-64.so.2`。
- **没有**动态 `libghostty-vt` 依赖；`ldd` 与 `readelf -d` 均未列出 libghostty-vt。

证据：`evidence/abi-compare.log`、`evidence/extra-static-checks.log`。

## 6. Ubuntu 普通功能 PoC 验证（仅一次）

构建脚本在新二进制生成后立即执行**一次**普通功能验证，输出保存在 `evidence/poc-run-glibc28-ziglink.log`。关键结果：

| 验证项 | 实际输出 | 判定 |
|---|---|---|
| 库版本 | `library_version=1.0.2` | ✅ |
| 普通文本 feed | `fed_text_bytes=39` | ✅ |
| 快照读回 | `screen_has_hello=true`、`screen_has_second=true` | ✅ |
| DA1/CPR WRITE_PTY 应答 | `write_pty_len=15`，`write_pty_escaped=\e[?62;22c\e[3;1R`，`write_pty_has_cpr=true` | ✅（Ghostty 的 DA1 应答为 `?62;22c`） |
| resize | `resize_result=0`，`cols=100 rows=30` | ✅ |
| 同线程创建/释放 | `terminal_freed_on_thread=ThreadId(2)`，`task_count_after_free=2` | ✅ |
| 退出 | `ROUTE_A_POC_OK`，`run_rc=0` | ✅ |

与旧二进制的 25 行功能输出做规范化 diff：**逐行一致**（`evidence/extra-static-checks.log` 中 `FUNCTIONAL_OUTPUT_IDENTICAL`）。

**必须明确**：这次运行发生在 **Ubuntu 24.04 / glibc 2.39**，不是 Debian 10。它证明新二进制在当前 WSL 上可正常加载并完成普通功能，不证明 Debian 10 真机可运行。

## 7. Debian 10 判定

| 层次 | 状态 |
|---|---|
| 静态符号版本基线 | ✅ 最高 GLIBC_2.28 ≤ Debian 10 glibc 2.28；`GLIBC_2.34` 0 个 |
| 动态依赖 | ✅ 静态上与 Debian 10 glibc 2.28 的库布局一致：`libc.so.6`、`libpthread.so.0`、`libdl.so.2`、`librt.so.1`、`ld-linux-x86-64.so.2`（未在 Debian 10 实测） |
| ELF 架构/解释器 | ✅ x86-64、little endian、`/lib64/ld-linux-x86-64.so.2` |
| Debian 10 真实运行 | ❌ **未验证**：当前获准环境没有 Debian 10 容器或基线机；未下载、未安装、未新增发行版/VM |
| agent 完整链接 | ❌ **未验证**：本项只链接薄 FFI PoC；完整 agent 可能引入更多 std 符号，需单独按同一基线验证 |

因此：

- **G3 的 Rust 链接基线子项：通过（静态 + Ubuntu 普通运行）。**
- **G3 整体：仍开放**，真实 Debian 10 环境验收条件保留。
- **T0.2 整体：仍开放**；最低功能门槛已由路线 A 满足，U5 未闭合。
- **T0.6：不放行。**

## 8. 对剩余缺口的影响与最小释放条件

| 缺口 | 本项影响 | 最小释放条件 |
|---|---|---|
| G3 / U5 Debian 10 基线 | Rust PoC 已不再要求 GLIBC_2.34；静态 ABI 满足 2.28 | 在获准 Debian 10 基线环境用同一源码/库/链接命令构建并运行 PoC，记录 glibc 版本、退出码与功能输出；或用户明确接受 U5 降级路径（Linux 实验后端缺席，agent 保持 Alacritty） |
| T0.2 整体 | 最低功能门槛仍满足；U5 仍未定案 | 同 G3；路线 B 仍未实测，但不阻塞路线 A |
| T0.6 | 不放行 | G3/G5 及 G4 剩余验证未齐；T0.3/T0.4 未执行 |
| agent 完整链接 | 未覆盖 | 对 agent 完整 target 重复同一 2.28 链接检查，确认没有更高版本符号 |

**建议补救**：优先在已有获准 Debian 10 基线环境（容器或基线机）复用本报告的 `zig-linker.sh` 与 `build-poc-glibc28.sh`，只替换路径；不要重新下载或重建 libghostty-vt。若环境仍不可得，按 Spec 的 U5 二选一记录降级，不擅自把本项 ABI 结果写成 Debian 10 通过。

## 9. 实际变更清单

### 新增（均在隔离目录内）

| 类别 | 路径 |
|---|---|
| 只读探测 | `scripts/probe-readonly.sh`、`scripts/probe-zig.sh`、`scripts/probe-zig-targets.sh`、`scripts/probe-zig-glibc-help.sh`、`scripts/probe-zig-glibc-list.sh` |
| 链接/构建 | `scripts/zig-linker.sh`、`scripts/link-probe.sh`、`scripts/build-poc-glibc28.sh` |
| 静态检查 | `scripts/inspect-abi.sh`、`scripts/extra-static-checks.sh`、`scripts/final-state.sh`、`scripts/final-state2.sh` |
| 产物 | `out/poc-route-a-glibc28-ziglink`（18,416,304 B）、`out/link-probe`、`out/link-probe.c` |
| 日志 | `evidence/probe-readonly.log`、`evidence/probe-zig*.log`、`evidence/link-probe.log`、`evidence/build-poc-glibc28.log`、`evidence/rustc-link-args.log`、`evidence/abi-compare.log`、`evidence/extra-static-checks.log`、`evidence/poc-run-glibc28-ziglink.log`、`evidence/final-state*.log` |
| 报告 | `docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/phase0-linux-debian10-linkage.md`（本文件） |

### 修改的既有文档

- `phase0-linux-poc.md`：追加 §15 后继说明，保留 §0–§14 历史记录。
- `implementation-gaps.md`：增量更新 G3 与受影响摘要行；保留历史失败/未验证记录。

### 未执行/未修改

- 未重建 libghostty-vt；未重解包 Rust/Zig；未重做六包哈希或 minisign 验签。
- 未下载、未安装系统包、未新增发行版/容器/VM、未访问远程系统/凭据。
- 未修改生产源码、Cargo workspace/依赖/lock、CI、系统 PTY、默认 Alacritty、Ghostty 实验定位、留存/历史落盘合同。
- 未启动产品/PTY 服务；未执行畸形输入、漏洞复现或 fuzz。
- 未提交/推送/发布；未勾选 T0.2/T0.6 或其他未验收任务。

### 偏差记录（透明性）

- Zig 缓存按 G15 使用 guest `/tmp/codux-g3-20261206-zig-cache`，未写入工作区；最终只读检查时该目录已不存在（`/tmp` 仅见 systemd 目录），未留下持久构建缓存。
- 一次只读 `zig cc -v` 探针使用了 Zig 默认缓存 `/root/.cache/zig`（19:10–19:12），属于 guest 用户级缓存，不是系统配置；未清理未知内容。后续构建均显式设置 `ZIG_GLOBAL_CACHE_DIR`/`ZIG_LOCAL_CACHE_DIR` 到 guest `/tmp`。
- 未强停 WSL、未杀进程、未清除锁、未覆盖未知内容。

## 10. 最终可观察状态

- 宿主：`wsl.exe --list --verbose` 显示 `Ubuntu` **Running**（VERSION 2）；仅此一个发行版。
- guest：Ubuntu 24.04.4 LTS，glibc 2.39；最终检查 68 个进程，**无** zig/rustc/cargo/ld/cc/gcc/make/tar/curl/wget/git 构建进程。
- 工作区：无 `*.lock`/`*.pid`/`.cargo-lock`（源码包 `flake.lock` 除外）。
- `/tmp`：仅 systemd 私有目录；`/tmp/codux-g3-20261206-zig-cache` 已不存在。
- `/root/.cache/zig`：存在（上述只读探针产生的缓存）；未手动清理。
- 未手动终止任何进程，未修改 WSL 配置。

## 11. 证据索引

| 证据 | 路径 |
|---|---|
| 执行前只读状态 | `evidence/probe-readonly.log` |
| Zig 版本/目标能力 | `evidence/probe-zig.log`、`evidence/probe-zig-targets.log`、`evidence/probe-zig-glibc-help.log`、`evidence/probe-zig-glibc-list.log` |
| 最小 C 链接探针 | `evidence/link-probe.log` |
| Rust 构建/链接 | `evidence/build-poc-glibc28.log`、`evidence/rustc-link-args.log` |
| 旧/新 ABI 对比 | `evidence/abi-compare.log` |
| 静态组成与功能 diff | `evidence/extra-static-checks.log` |
| 新二进制普通运行 | `evidence/poc-run-glibc28-ziglink.log` |
| 最终状态 | `evidence/final-state.log`、`evidence/final-state2.log` |

---

**最终判定**：Rust 薄 FFI PoC 的 glibc 链接基线已定向修正到 **≤ 2.28**，Ubuntu 普通功能 PoC 通过；**Debian 10 真实运行仍未验证，G3/T0.2 整体/T0.6 保持开放**。本报告不构成 Debian 10 验收、平台缺席批准、Ghostty 集成或发布放行。
