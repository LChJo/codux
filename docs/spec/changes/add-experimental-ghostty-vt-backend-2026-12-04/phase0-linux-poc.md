# Phase 0 / T0.2：中断后现存环境与产物核对报告（Linux x86_64 PoC 准备态）

> 任务：[tasks.md](tasks.md) T0.2（Linux x86_64 最小 PoC + 绑定路线对比）的中断恢复核对；对应 [design.md](design.md) D7 / U2 / U5。
> 核对时间：2026-12-04 14:53 +0800（本轮实际执行只读核对的时间；产物时间线见 §2）。
> 性质：**有界中断恢复核对，不是重新执行 PoC**。本轮未运行任何旧脚本、未下载、未安装、未解包到磁盘、未执行任何目标产物或工具链二进制、未启动/停止任何环境或进程。
> 配套缺口台账：[implementation-gaps.md](implementation-gaps.md)（本轮同批新增）。
>
> **证据等级定义**（全文沿用）：
> - 【独立核验】＝本轮以只读工具直接计算/观察得到（宿主侧哈希、目录清单、档案清单、进程/WSL 状态查询、官方公开页面实时对照）。
> - 【日志声称】＝中断运行的日志/脚本记载，本轮未重新执行该动作，仅审阅其内容并与独立事实交叉。
> - 【引用已验收】＝本 Workbench 已 PASSED 结论（T0.1 [phase0-history.md](phase0-history.md)、T0.5 [phase0-version-safety.md](phase0-version-safety.md)、上游调研、源码架构调研），本轮直接复用。
> - 【推断】＝由直接事实推出，显式标注。
> - 【未知】＝无适用只读工具或不可安全确认，不猜测。

> **续步更新（2026-12-04 15:12–15:42 +0800）**：§0–§13 是续步前的准备态核对，保留原样；授权后的实际状态检查、工具链修复、离线构建、路线 A 功能 PoC、ABI 线索与门槛复核见 **§14**。T0.2 功能门槛的最新判定以 §14.11 为准（准备态结论不再代表当前状态）。

---

## 0. 结论摘要

1. **T0.2 判定：未通过（NOT PASSED）。** 两条绑定路线均无任何真实 Linux x86_64 运行证据；原 Spec 门槛（feed→快照→WRITE_PTY 应答→resize、Zig 0.17 构建耗时、Debian 10 基线、线程归属实测）一项也未满足。本报告是准备态核对记录，**不是 PoC 通过记录**。
2. **中断点已定位【独立核验+日志声称交叉】：** 前次运行在 `fetch-artifacts.sh` 第 5 步「Extract」合并 Rust 组件时失败——`cp: cannot stat 'vendor/rust-std-1.97.0-x86_64-unknown-linux-gnu/rust-std/.'`。根因是脚本假设组件内层目录名等于组件名，而 rust-std 包的内层目录实为 `rust-std-x86_64-unknown-linux-gnu/`（§6）。失败发生在 rustc 合并成功之后、cargo 解包之前；第 6 步工具链 sanity 与「ALL ARTIFACTS VERIFIED」从未执行/打印。
3. **材料完整性：已独立核验通过（哈希链闭合）。** 6 个 tarball 的 SHA-256 本轮在宿主侧重新计算，全部与官方清单/固定值一致；Zig 0.17.1 哈希与大小另与 ziglang.org 官方索引**实时**对照一致；Ghostty minisign 公钥与官方 Installing 页**实时**对照一致（§5）。minisign 验签动作本身为【日志声称】，本轮按边界未重新执行。
4. **工具链布局：不完整【独立核验】。** Zig 0.17.1 已完整解包；rustc 已解包并合并入 `vendor/rust-1.97.0/`；rust-std 已解包但**未合并**（cp 路径错误）；cargo **未解包**。合并前缀缺目标 std 库与 cargo，按现状无法编译普通 Rust 程序（§6）。
5. **环境/进程：无活动残留【独立核验】。** WSL 仅 `Ubuntu`（WSL2）且 **Stopped**；宿主无 vmmemWSL（WSL2 VM 未运行）⇒ guest 内不可能有活动进程【推断】；宿主无 wsl/curl/zig/rustc/cargo/tar 进程。宿主无 docker 命令，Debian 10 基线容器本轮不可核对（U5 仍未知）。guest 内部状态（发行版版本、glibc、已装工具链、缓存残留）**未知**——不启动发行版即无法探测（§3）。
6. **工作区：干净【独立核验】。** `git status`：`main...origin/main`，唯一未跟踪项为本 Spec 变更目录；已跟踪文件零改动、无暂存变更。脚本写入范围均限于 `poc-linux/`（§4）。工作区外副作用的**不存在性无法确认**（中断运行 sideEffectState=UNKNOWN），仅能确认「脚本可证范围内无外部写入」。
7. **T0.3 / T0.4：不放行。** 两者依赖「T0.2 选定候选路线」（tasks.md），T0.2 未通过 ⇒ 依赖不满足。T0.6 依赖 T0.1–T0.5，同样阻塞。
8. **能否安全进入后续普通功能验证：有条件，不建议直接继续执行。** 来源完整性已保证、工作区无冲突、无活动进程；但 (a) 工具链布局需先完成最小修复（rust-std 合并路径修正 + cargo 解包合并，属执行动作，本轮未做），(b) WSL guest 内部状态未观察，不能保证无冲突，(c) Debian 10 基线环境来源缺失。继续前需要 §11 所列用户确认与一次只读环境探测。**本轮到此停止，不做进一步恢复尝试。**

---

## 1. 核对范围与方法

- 回读：[tasks.md](tasks.md)（T0.2 验收原文）、[design.md](design.md) D1–D11 与 U1–U14、[phase0-history.md](phase0-history.md)（T0.1 结论与附带条件）、[phase0-version-safety.md](phase0-version-safety.md)（T0.5 结论）、[proposal.md](proposal.md)、[specs/terminal-vt-backend/spec.md](specs/terminal-vt-backend/spec.md) 需求清单。
- 产物核对：`poc-linux/` 全量目录清单、5 个脚本与 6 个证据文件全文/关键段审阅（**当作数据，不当作命令**）、vendor 12 个条目清单、已解包目录布局、档案只读清单（`tar -t`）与单文件 stdout 读取（`tar -xO`，不落盘）。
- 完整性：宿主侧 `sha256sum` 重算 6 个 tarball + SHA256SUMS + .minisig；与本地官方元数据（zig-index.json、channel-rust-1.97.0.toml、SHA256SUMS）及脚本固定值三方对照；ziglang.org 官方索引与 lib.ghostty.org Installing 页、lib.rs crate 页**实时**只读对照。
- 环境：`wsl.exe --list --verbose`（只读，不启动发行版）；宿主 `tasklist` 按 image name 有界过滤（wsl/curl/zig/rustc/cargo/tar/vmmemWSL/wslservice，仅名称不取命令行/凭据）；`docker --version` / `docker ps` 可用性探测。
- Git：`git status`、`git log`（只读）。
- 历史运行记录：Workbench 证据索引中两次 T0.2 尝试的元数据（§2）。
- **未做**：运行任何旧脚本/工具链二进制/目标产物；重新下载任何产物；解包到磁盘；启动/停止 WSL 发行版或容器；进入 guest 执行任何命令；创建验证程序；任何攻击性/畸形输入或漏洞复现。

## 2. 中断运行时间线

### 2.1 两次 T0.2 尝试的 Workbench 记录【引用已验收（元数据）】

| 运行 | 结果 | 关键信息 |
|---|---|---|
| `work_9eaf08a1`（T0.2 Linux PoC 与绑定路线比较） | FAILED（verification_file_missing） | 运行时禁用 shell/apply_patch 且无本地文件替代工具，未能回读 Spec/检查环境/落盘报告；自述「T0.2 尚未通过，不能据此放行 T0.3/T0.4 或 T0.6」。无产物。 |
| `work_c567cb40`（补齐 T0.2 正常功能验证及 Linux 环境报告） | UNKNOWN（phase=RECOVERY，pi_execution_interrupted，sideEffectState=UNKNOWN，retryable=false） | 执行中断，副作用状态未知；要求先核对现存产物再决定补充工作。无验收产物。 |

本轮即该「先核对」工作。另：T0.1 曾有一次 UNKNOWN 失败运行（`work_64fe4cb3`），其遗留核查已由 T0.1 补齐报告 §1.1 完成（无副作用），本轮不重复。

### 2.2 产物文件时间线【独立核验：文件 mtime，2026-12-04 +0800】

| 时间 | 事件（文件） |
|---|---|
| 13:21:09 | `probe-env.sh` 创建（**其输出未保存到 evidence/，guest 环境探测结果缺失**） |
| 13:22:27 / 13:22:47 | `verify-sources.sh` / `verify-sources2.sh` 创建（后者注释：GitHub API 对该网络返回 403，改走 expanded_assets HTML） |
| 13:22:35 | `evidence/crates-ghostty-vt-rs-sys-0.3.1.json`（crates.io 元数据） |
| 13:22:58 | `evidence/github-vt-1.0.2-assets.html`（4525 字节，内容不完整，见 §5.4） |
| 13:23:00 / 13:23:01 | `evidence/zig-index.json` / `evidence/channel-rust-1.97.0.toml` |
| 13:23:49 / 13:24:56 | `fetch-artifacts.sh` / `verify_minisign.py` 创建 |
| 13:25:02–03 | `vendor/SHA256SUMS` + `.minisig` 下载；minisign 验签日志（声称成功） |
| 13:25:07 / 13:25:12 | Ghostty 源包（4,549,025 B）/ 离线依赖包（5,865,305 B）下载，日志声称 sha256 OK |
| 13:26:22 | Zig 0.17.1 tarball（下载 71s【日志声称】） |
| 13:28:12 / 13:28:45 / 13:28:58 | rustc（109s）/ rust-std（32s）/ cargo（13s）tarball（下载耗时【日志声称】） |
| 13:30:27 | `vendor/rust-1.97.0/` 创建（合并目标前缀） |
| 13:30:40 | `evidence/fetch-artifacts.log` 最后写入：zig extract 84s 后 **rust-std cp 失败**，脚本终止（`set -eu`） |

【推断】执行环境为 WSL Ubuntu guest：脚本内路径为 `/mnt/i/AI/codux/...`，日志首行 `OpenSSL 3.0.13 30 Jan 2024`（Ubuntu 22.04/24.04 家族版本），且 bash/curl/python3/tar/xz/sha256sum/stat/tee 均成功运行。guest 发行版具体版本与 glibc **未知**（probe 输出未保存）。

## 3. 环境与进程状态（本轮只读查询）

| 项 | 结果 | 等级 |
|---|---|---|
| WSL 发行版 | `wsl --list --verbose`：仅 `Ubuntu`，**Stopped**，VERSION 2（默认发行版标记 `*`） | 独立核验 |
| WSL2 VM | 宿主无 `vmmemWSL` 进程；`wslservice.exe`（PID 5936）在运行（正常系统服务） | 独立核验 |
| guest 内活动进程 | 不可能有：发行版 Stopped 且 VM 未运行 | 推断（由上两项） |
| 宿主相关进程 | `tasklist` 按名过滤：wsl.exe / curl.exe / zig.exe / rustc.exe / cargo.exe / tar.exe 均「No tasks are running」 | 独立核验 |
| 与任务相关的下载/构建/PoC 进程 | 宿主与 guest 两侧均无可见活动 | 独立核验 + 推断 |
| Docker（Debian 10 基线载体） | 宿主 `docker: command not found`；`docker ps` 不可用 | 独立核验 |
| guest 内部状态 | 发行版版本、glibc、系统工具链、`~/.cargo`/`~/.rustup`、zig 缓存、中断运行可能的临时残留：**未知**。不启动发行版无法探测，本轮边界禁止启动 | 未知 |
| guest 可用工具（日志可证） | bash、curl、python3、tar、xz、sha256sum、stat、tee、openssl 3.0.13、`/mnt/i` 挂载可用 | 日志声称 |
| 宿主工具 | bash（Git Bash 环境）、python、sha256sum、tar（支持 -t/-xO 只读操作）、wsl.exe 可用 | 独立核验 |

**观察限制声明**：guest 处于 Stopped，本轮未进入 guest 执行任何命令（包括只读命令），因此「guest 内无冲突状态」**不能保证**；仅能保证宿主侧与 WSL 运行态无活动残留。工作区外（guest 文件系统、系统配置）的旧动作副作用，仅核实到「脚本可证写入范围均在 `poc-linux/` 内」（§4），不推断不存在其他副作用。

## 4. 工作区与外部副作用核对

### 4.1 Git 工作树【独立核验】

- `git status`：`## main...origin/main`，唯一条目 `?? docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/`。**已跟踪文件零改动，无暂存变更，无分支偏离。** HEAD `fe7606f8`（fix(worktree): Show detached commit labels）。
- 变更目录现存内容：`design.md`、`proposal.md`、`tasks.md`、`specs/terminal-vt-backend/spec.md`、`phase0-history.md`、`phase0-version-safety.md`、`poc-linux/`。核对开始时 `phase0-linux-poc.md` 与 `implementation-gaps.md` **均不存在**（本轮新增，见 §13）。
- `tasks.md` 全部任务框未勾选（含已验收的 T0.1/T0.5——其验收以两份报告为准；勾选状态更新属 T0.6/主控职责，本轮不改）。

### 4.2 poc-linux/ 全量清单【独立核验】

```
poc-linux/
├── fetch-artifacts.sh      # 下载+验签+解包+合并脚本（中断于第5步）
├── probe-env.sh            # guest 环境只读探测脚本（输出未保存）
├── verify-sources.sh       # 官方元数据获取 v1（GitHub API 403）
├── verify-sources2.sh      # 官方元数据获取 v2（HTML 替代端点）
├── verify_minisign.py      # openssl Ed25519 复现 minisign 验签（纯 stdlib+openssl）
├── evidence/
│   ├── fetch-artifacts.log             # 主日志，止于 rust-std cp 失败
│   ├── minisign-sha256sums.log         # 验签成功日志（声称）
│   ├── crates-ghostty-vt-rs-sys-0.3.1.json
│   ├── github-vt-1.0.2-assets.html     # 4525B，不完整（§5.4）
│   ├── zig-index.json
│   └── channel-rust-1.97.0.toml
└── vendor/
    ├── SHA256SUMS / SHA256SUMS.minisig
    ├── libghostty-vt-1.0.2.tar.gz / libghostty-vt-1.0.2-deps.tar.gz
    ├── zig-x86_64-linux-0.17.1.tar.xz + zig-x86_64-linux-0.17.1/（已解包）
    ├── rustc-1.97.0-x86_64-unknown-linux-gnu.tar.xz + 同名目录（已解包）
    ├── rust-std-1.97.0-x86_64-unknown-linux-gnu.tar.xz + 同名目录（已解包，未合并）
    ├── cargo-1.97.0-x86_64-unknown-linux-gnu.tar.xz（未解包）
    └── rust-1.97.0/（合并前缀，仅含 rustc 组件）
```

### 4.3 脚本写入范围分析【独立核验：脚本全文审阅】

| 脚本 | 写入范围 | 外部副作用 |
|---|---|---|
| `fetch-artifacts.sh` | `cd /mnt/i/.../poc-linux`；仅写 `vendor/`、`evidence/`（tee 日志）；解包 `-C vendor` | 脚本可证范围内无工作区外写入 |
| `verify-sources.sh` / `verify-sources2.sh` | 仅写 `evidence/`（curl -o） | 同上 |
| `verify_minisign.py` | `tempfile.TemporaryDirectory()` 临时文件（guest /tmp，自动清理）；只读目标文件 | guest 临时目录短暂写入【日志声称+代码审阅】，运行后自动删除；残留与否未知 |
| `probe-env.sh` | 纯只读（uname/ls/cat/apt-cache policy/curl HEAD 式探测） | 无写入；curl 探测产生网络请求（4 个官方源） |

**结论**：可证范围内所有持久写入均在本 Spec 变更目录内；guest /tmp 短暂临时文件与中断运行可能的其他动作（如未保存的控制台输出、guest 缓存）**无法确认不存在**，按 UNKNOWN 对待，不推断无副作用。

## 5. 现存材料完整性独立核验

### 5.1 哈希链（本轮宿主侧重算）【独立核验】

| 文件 | 大小（字节） | 本轮重算 SHA-256 | 对照基准 | 结果 |
|---|---|---|---|---|
| `libghostty-vt-1.0.2.tar.gz` | 4,549,025 | `1dcafa8a3357f3a6bbf4f2696e61de611400c5469518716793dfffd35f008b3e` | vendor/SHA256SUMS 第 1 行；T0.5 报告 E4 同值 | ✅ |
| `libghostty-vt-1.0.2-deps.tar.gz` | 5,865,305 | `c56156dbea82fdf71f13bf0d704cdf4393b6a04208d7f9691e0d7f60c7f9ca4d` | vendor/SHA256SUMS 第 2 行 | ✅ |
| `zig-x86_64-linux-0.17.1.tar.xz` | 57,411,036 | `3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a` | 脚本固定值 = 本地 zig-index.json = **ziglang.org 实时索引**（0.17.1 x86_64-linux，size 57411036，date 2026-11-02） | ✅ |
| `rustc-1.97.0-x86_64-unknown-linux-gnu.tar.xz` | 81,045,896 | `0a8787303c88b018af61b5c53a0c7024d516d175e623eeab35a35eab11dbcad0` | 脚本固定值 = 本地 channel-rust-1.97.0.toml `[pkg.rustc.target.x86_64-unknown-linux-gnu]` xz_hash | ✅ |
| `rust-std-1.97.0-x86_64-unknown-linux-gnu.tar.xz` | 30,076,456 | `0c43618128a7a6b96b0b04c04cf7b28dd52fb0991a74c9615fbd1a684ff88712` | 同上（rust-std） | ✅ |
| `cargo-1.97.0-x86_64-unknown-linux-gnu.tar.xz` | 11,147,356 | `5c5bc94af02797b699bb7d4e85b356192eab9fb50376053a1e6edf509fcf7129` | 同上（cargo） | ✅ |

- 本地 `channel-rust-1.97.0.toml`：`date = "2026-07-09"`，三个组件 `available = true`，xz_url 均指向 `static.rust-lang.org/dist/2026-07-09/`，与脚本下载 URL 一致。【独立核验（本地证据文件）；该 manifest 的实时重取本轮未做】
- 源包/依赖包大小与日志声称一致（4549025 / 5865305）。【独立核验 ↔ 日志声称交叉】
- `vendor/SHA256SUMS`（780 B）内容与日志打印的 8 行清单逐字一致；`SHA256SUMS.minisig`（305 B）存在。【独立核验】

### 5.2 minisign 验签状态

- 【日志声称】`evidence/minisign-sha256sums.log` 与主日志均记载：file signature / trusted-comment signature 两项 `Signature Verified Successfully`，`MINISIGN VERIFIED (openssl Ed25519, official ghostty public key)`。
- 【独立核验】`verify_minisign.py` 代码审阅：实现与 minisign 格式一致（Ed/ED 算法分支、keyid 匹配、global sig 覆盖 sig||trusted_comment、Blake2b-512 prehash 分支），调用 openssl pkeyutl 验签，逻辑无明显缺陷；脚本使用的公钥 `RWQlAjJC23149WL2sEpT/l0QKy7hMIFhYdQOFy0Z7z7PbneUgvlsnYcV` 与 **lib.ghostty.org/vt/installing.html 实时页面公布的官方公钥逐字一致**，亦与 T0.5 报告 §6.2 一致。
- 【边界】本轮**未重新执行验签**（不运行旧脚本、不创建新验证程序、不在两份报告外写文件）。因此「SHA256SUMS 本身可信」这一环的等级为：日志声称 + 脚本审阅 + 公钥实时对照，**非本轮独立密码学复核**。哈希链下游（tarball ↔ SHA256SUMS）已独立闭合。
- 残余风险：若中断运行的 guest openssl 被篡改则验签日志不可信——无证据支持该假设，但按 UNKNOWN 保留；T0.6 打包阶段应在可信环境重验（已列入缺口台账 G14）。

### 5.3 源包身份与离线构建材料【独立核验（档案只读清单 + stdout 单文件读取）】

| 事实 | 证据 |
|---|---|
| 源包是**官方 libghostty-vt release tarball**，非 GitHub 自动 tag archive | 顶层目录名 `libghostty-vt-1.0.2/`；含 **`LIB_VERSION` 文件，内容 `1.0.2`**；`build.zig:31-36` 读取 VERSION（app）/LIB_VERSION（libghostty-vt）决定构建目标——官方 Installing 页所述「GitHub archive 缺少 telling the build to make the library 的文件」即此标记。实时 Installing 页确认 release tarball 要求 |
| 库版本 1.0.2 | `include/ghostty/vt/version.h`：`GHOSTTY_VT_VERSION "1.0.2"`（MAJOR 1 / MINOR 0 / PATCH 2） |
| 应用版本与库版本分离 | `build.zig.zon`：`.name = .ghostty, .version = "1.4.1-dev"`（tag 处的主仓应用版本），与官方「libghostty-vt 独立发布、自有 vt-X.Y.Z tag」一致；**不构成版本错位** |
| 头文件齐备 | `include/ghostty/vt.h`、`include/ghostty/vt/terminal.h`、`include/ghostty/vt/version.h` 在包内 |
| 离线依赖包完整（数量级） | deps 包 491 个条目，顶层 5 个 Zig 包哈希目录：`aro-0.0.0-JSD1…`、`translate_c-2.0.0-Q_BU…`、`uucode-0.2.0-ZZjB…`、`N-V-__8AAGmZhAB…`、`N-V-__8AAP5JWg…`；源包 `deps/libghostty-vt.txt` 恰列 5 个 URL（aro/highway/translate_c/uucode/wuffs）。**数量一致；逐包「URL↔Zig 包哈希」映射未核验**（需计算包哈希，属执行动作） |
| 离线构建路径存在 | 包内 `PACKAGING-LIBGHOSTTY.md`：`zig build --system ../libghostty-vt-VERSION-deps -Doptimize=ReleaseFast -Dcpu=baseline`；deps 目录布局即 Zig 包缓存布局。源包与 deps 包同版本配套（官方要求不混版） |
| CMakeLists.txt / Makefile / flake 等构建入口在包内 | 档案清单 |

### 5.4 元数据证据的缺口

- `github-vt-1.0.2-assets.html` 仅 4525 字节，只含 GitHub 自动源码 archive 链接（`/archive/refs/tags/vt-1.0.2.tar.gz|.zip`），**不含 release 资产清单**（expanded_assets 端点未返回完整内容；verify-sources2.sh 注释记载 GitHub API 403）。⇒ 「vt-1.0.2 release 资产列表」的独立元数据**缺失**；现有资产清单权威来源为官方 release.files.ghostty.org 的 SHA256SUMS（已核验）。不影响材料完整性结论，影响 T0.6 决策记录的证据完备性（缺口 G14）。
- `crates-ghostty-vt-rs-sys-0.3.1.json`【独立核验（本地文件解析）】：num 0.3.1，created 2026-11-28T12:26:34Z，yanked=false，checksum `05204e27a53dae7b0a6aa1a7d231c3b1b75e1f3c645367bdc7704ad1c5ec826c`，crate_size 123010。**crate 本体未下载**（仅元数据）。
- 本轮 crates.io API 实时重取返回 403（fetch 工具侧）；改用 **lib.rs/crates/ghostty-vt-rs-sys 实时页面**对照：0.3.1（2026-11-28）为最新版、5 个 0.x unstable 发布、MIT、自述「Wraps libghostty-vt 1.0.2 (Ghostty tag vt-1.0.2)」，与本地元数据及上游调研一致。【独立核验（实时公开页面）】

## 6. 工具链布局核对与中断根因

### 6.1 实际布局【独立核验】

| 组件 | tarball | 解包目录 | 合并入 rust-1.97.0/ | 状态 |
|---|---|---|---|---|
| Zig 0.17.1 | ✅ 哈希核验 | `zig-x86_64-linux-0.17.1/`：`zig`（185,530,576 B）、`lib/`、`doc/`、LICENSE、README.md | 不适用（独立前缀） | **完整解包**（日志：extract 84s）；二进制未执行 |
| rustc 1.97.0 | ✅ | `rustc-1.97.0-…/`，内层 `rustc/` | ✅ 已合并 | `rust-1.97.0/bin/`：rustc（646,344 B）、rustdoc（13,690,656 B）、rust-gdb/gdbgui/lldb；`lib/`：librustc_driver、libLLVM；`manifest.in` 仅列 rustc 组件文件 |
| rust-std 1.97.0 | ✅ | `rust-std-1.97.0-…/`，内层 **`rust-std-x86_64-unknown-linux-gnu/`**（含 `lib/rustlib/x86_64-unknown-linux-gnu/lib/` + manifest.in） | ❌ **未合并** | cp 源路径错误（§6.2） |
| cargo 1.97.0 | ✅ | **无解包目录** | ❌ | 循环在 rust-std 处终止，未轮到 cargo；档案只读清单确认内层为 `cargo/`（若执行到该步路径本可匹配） |

- `rust-1.97.0/lib/rustlib/x86_64-unknown-linux-gnu/` 下**只有 `bin/`，没有 `lib/`** ⇒ 目标标准库（std/core rlib）缺失。【独立核验】
- 【推断】按现状该前缀无法编译链接普通 Rust 程序（缺 std、缺 cargo）；Zig 前缀结构完整，原则上可用（未执行验证）。
- 日志第 6 步（`zig version` / `rustc --version` / `cargo --version`）与「ALL ARTIFACTS VERIFIED」**从未出现** ⇒ 工具链可执行性无任何运行证据。【独立核验（日志全文）】

### 6.2 中断根因（静态定位，未执行复现）

`fetch-artifacts.sh` 第 5 步合并循环：

```bash
for c in rustc rust-std cargo; do
  tar -xJf "vendor/$c-1.97.0-x86_64-unknown-linux-gnu.tar.xz" -C vendor
  cp -a "vendor/$c-1.97.0-x86_64-unknown-linux-gnu/$c/." vendor/rust-1.97.0/
done
```

- 假设「内层目录名 == 组件名」对 rustc（`rustc/`）、cargo（`cargo/`）成立，对 **rust-std 不成立**：Rust dist  tarball 的内层前缀是 `rust-std-x86_64-unknown-linux-gnu/`（本轮以 `tar -tJf` 档案清单与已解包目录清单双重确认）。
- 于是 `cp -a vendor/rust-std-…/rust-std/.` 报 `No such file or directory`，`set -eu` 使脚本终止。与日志最后一行逐字吻合。【独立核验 ↔ 日志声称交叉】
- 正确合并源应为 `vendor/rust-std-1.97.0-x86_64-unknown-linux-gnu/rust-std-x86_64-unknown-linux-gnu/.`（其下 `lib/rustlib/…` 与合并前缀的 `lib/rustlib/…` 布局兼容）。**本轮仅定位，未执行任何修复。**

## 7. 两条绑定路线静态事实对比（T0.2 比较项的准备态）

> 运行证据两者皆缺（§8）；本表仅为已核验材料 + 官方公开文档/元数据的静态对照，**不构成路线定案**。路线定案属 T0.6，依赖真实 PoC。

| 维度 | 路线 A：官方 1.0.2 C ABI + 最小 in-repo 薄 FFI（D7 首选） | 路线 B：ghostty-vt-rs-sys 0.3.1 + 自建安全层（D7 备选） |
|---|---|---|
| native 来源与供应链 | 官方 release.files.ghostty.org 签名 release tarball；**本地已备且哈希链独立核验**（§5）；minisign 公钥实时对照一致 | crate 自有 GitHub release `ghostty-<commit12>` 的预编译归档，**构建期 curl 下载**、SHA-256 pin 于 crate `prebuilt.rs`（live lib.rs 自述）；非官方 minisign 签名链；**crate 本体与归档本轮均未下载/未核验** |
| Linux x86_64 构建 | 无官方预编译；Zig 0.17 源构建（官方 Installing 实时确认）。**本地 zig + 源包 + 5 包离线 deps 已备**，`--system` 离线路径有官方文档（§5.3） | 有 `x86_64-unknown-linux-gnu` / `musl` 预编译（默认路线，免 Zig，但构建期联网）；或 `GHOSTTY_VT_RS_SYS_BUILD=source` + Zig 0.17；支持 `GHOSTTY_ZIG_SYSTEM_DIR` 离线源构建、`GHOSTTY_VT_RS_SYS_PREBUILT_DIR` 离线预编译 |
| Windows x86_64 MSVC（T0.3） | 官方 windows-gnu DLL + import library（官方文档支持 MSVC 链接 DLL；静态库被 link.exe 拒绝）；本地 SHA256SUMS 已含该 zip 哈希（zip 本体未下载） | **无任何 Windows 预编译目标**（live 目标清单确认）⇒ 只能 Zig 源构建，T0.3 复杂度更高 |
| macOS 双架构（T0.4） | 官方 XCFramework 含 arm64 + x86_64 静态库（SHA256SUMS 已含哈希；zip 未下载） | 预编译仅 `aarch64-apple-darwin`；**x86_64-apple-darwin 需源构建**（与上游调研一致，live 确认） |
| ABI 对齐 | 头文件即本地 1.0.2 源包（version.h 已核验）；手写/bindgen extern 声明与 native 同 pin；编译期 `GHOSTTY_VT_VERSION_AT_LEAST` + 运行期 `ghostty_version()` 双校验（D7） | bindings 自述由 vt-1.0.2 头文件生成、`[package.metadata.ghostty]` 记录版本/commit（live 确认）；同样需运行期版本校验；crate 版本节奏与 C 版本非一一对应（自述） |
| 线程模型 | C API 约定：handle 非线程安全、库不创建线程、回调同步触发需复制借用数据、vt_write 不可重入【引用已验收】；D2 worker 线程独占适用 | raw FFI，同一 C 约定；安全层（回调复制、userdata 固定、destructor 匹配、panic 捕获）两条路线**均需自建** |
| 维护面 | in-repo 最小 FFI + 安全封装，规模可控；吸收历史 R3 教训（T0.1 §6 附带条件：move 后回调回归必测） | 额外依赖第三方 0.x crate（5 个 unstable 发布、自有版本节奏、约 2.4k 月下载【引用已验收+live】）+ 自建安全层 |
| 历史根因对照（T0.1） | R2「build-time clone main」可完全避免：本地已核验源包 + 离线 deps，全离线可行 | 默认预编译路线仍**构建期联网**（GitHub release）；可用 PREBUILT_DIR 离线化但需先取得并核验归档；源构建路线同样需 Zig 0.17 |
| 本轮材料就绪度 | **源包/deps/Zig 已备且完整性独立核验**；Rust 工具链布局待修复（§6） | 仅元数据核验；crate 本体、预编译归档均未获取 |
| Debian 10 基线（U5） | 源构建产物 glibc 兼容性待实测；`-Dcpu=baseline` 选项存在（官方打包指南） | 预编译归档的 glibc 基线与 CPU 目标（自述「target's default CPU」、Zig fast mode）**未知**，需实测 |

**静态结论**：已核验材料支持 D7 的优先级排序（A 的材料链完整、供应链可离线闭合；B 在 Linux 有免 Zig 便利但供应链与 Windows/macOS 覆盖较弱）。**但「哪条路线能通过运行门槛」无任何实测证据，不能定案**；U2 仍开放。

## 8. T0.2 验收门槛逐项对照（tasks.md 原文）

| 门槛 | 状态 | 证据/缺口 |
|---|---|---|
| 至少一条路线产出**可复现的最小验证记录**（构建步骤、版本 pin、快照/应答正确性） | ❌ 未满足 | 无任何构建/运行记录；版本 pin 材料已就绪（§5），构建步骤未执行 |
| feed 字节 → 快照读回 | ❌ 未满足 | 无运行证据 |
| WRITE_PTY 查询应答 | ❌ 未满足 | 无运行证据 |
| resize | ❌ 未满足 | 无运行证据 |
| Zig 0.17 构建耗时记录 | ❌ 未满足 | 仅有下载/解包耗时（日志声称：zig 下载 71s、解包 84s 等），**不是构建耗时** |
| Debian 10 基线兼容性（U5） | ❌ 未满足且本轮不可核对 | 宿主无 docker；guest  stopped 不可探测；基线环境来源缺失 |
| 线程模型实测 | ❌ 未满足 | 无运行证据；D2 拟议方案未验证 |
| 两条路线对比 | 🟡 仅静态对比（§7） | 运行对比缺失 |
| 不合并进主构建 | ✅ 满足 | 工作区零生产改动（§4.1）；所有材料隔离在 poc-linux/ |

**T0.2 总判定：未通过。** 准备态（材料获取+完整性核验）大部分完成，验证态（构建+运行+记录）完全未开始。

## 9. T0.3 / T0.4 / T0.6 放行判定

| 任务 | 依赖（tasks.md） | 判定 |
|---|---|---|
| T0.3 Windows x86_64 MSVC PoC | T0.2 选定候选路线 | **不放行**：T0.2 未通过、路线未定案。T0.1 附带条件（历史 0xc0000005 TLS 启动崩溃必测反例、禁止 gnu 静态归档混链 MSVC exe、/MD vs /MT 实测）继续有效 |
| T0.4 macOS 双架构 PoC | T0.2 | **不放行**：同上 |
| T0.6 绑定路线与版本 pin 决策 | T0.1–T0.5 | **不放行**：T0.2/T0.3/T0.4 未通过。T0.1（U1 有条件放行）、T0.5（U6 放行）已验收，安全维度不阻塞 1.0.2 候选 pin |

## 10. 已验收结论的复用（不重复调查）

- **T0.1**（[phase0-history.md](phase0-history.md)，PASSED）：迁离动机 R1–R6 查明（因果归因为标注的强推断），1.0.2 对策矩阵无「无法对策的根因」，U1 有条件放行；附带条件：T0.3 启动 TLS 冒烟必测、T2.1 回调生命周期回归必测、PoC 复现根因且无对策则回到 U1 用户决策。
- **T0.5**（[phase0-version-safety.md](phase0-version-safety.md)，PASSED）：GHSA-jqr7-69mm-v35h 修复 commit `0af5c9e55` 是 `vt-1.0.2` 祖先（compare behind_by=0），U6 放行；pin 候选 `vt-1.0.2`（peeled `573c4a21e023…`）。本轮源包 version.h/LIB_VERSION 与该 pin 一致（§5.3）。
- **上游调研 / 源码架构调研**（PASSED）：libghostty-vt 无 PTY 能力、替换边界为 VT 引擎层；C API 约定、ConPTY `RESIZE_PULL_SCROLLBACK=false`、平台矩阵、Rust 绑定分裂等事实直接引用。

## 11. 下一步可行性与安全条件（本轮不执行）

### 11.1 已就绪（可复用，无需重做）

- 全部 6 个 tarball 完整性独立核验通过；Zig 前缀完整；源包/离线 deps 配套且身份确认；rustc 已合并；官方元数据（zig 索引、Rust manifest、crates 元数据）在档。
- 无活动下载/构建/PoC 进程；工作区干净；材料全部隔离在 poc-linux/，未污染主构建。

### 11.2 最小剩余准备动作（需授权后执行，本轮未做）

1. **修复 rust-std 合并**：以 `vendor/rust-std-1.97.0-x86_64-unknown-linux-gnu/rust-std-x86_64-unknown-linux-gnu/.` 为源合并入 `vendor/rust-1.97.0/`（修正 §6.2 路径假设；不重新下载）。
2. **解包并合并 cargo**（tarball 已在档且哈希核验；内层 `cargo/` 路径与脚本假设匹配）。
3. **工具链 sanity**：`zig version`、`rustc --version`、`cargo --version`（首次执行工具链二进制，属执行动作）。
4. **guest 环境只读探测先行**：运行既有 `probe-env.sh`（或等价只读查询）确认发行版/glibc/已有工具链/缓存残留，输出保存到 evidence/，排除冲突后再构建。
5. 之后才是 T0.2 正式最小 PoC（两路线各一：feed→快照→WRITE_PTY→resize + 构建耗时 + 线程归属记录），以及 Debian 10 基线验证（U5）。

### 11.3 需要用户具体确认/提供的事项

| # | 事项 | 原因 |
|---|---|---|
| C1 | **授权启动并使用 WSL Ubuntu guest 执行构建/运行**（当前 Stopped；启动属状态变更，本轮边界禁止） | 所有 Linux 运行证据只能在 guest 或等价 Linux 环境产生 |
| C2 | **guest 内部状态未知的风险确认**：同意先做只读探测（C1 授权后），探测发现冲突（如残留进程/缓存/半安装工具链）时停止并报告 | 不能保证 guest 无冲突状态 ⇒ 按任务边界不得建议直接继续执行 |
| C3 | **Debian 10 基线环境来源**：宿主无 docker；提供可用容器环境/远程基线机，或明确接受 U5「Linux 实验后端缺席降级」路径（记录并认可） | U5 放行条件二选一：基线构建通过，或明确记录缺席并获认可 |
| C4 | **路线 B 的供应链策略**：是否接受 ghostty-vt-rs-sys 默认「构建期从 crate 自有 GitHub release 下载预编译归档」；若不接受，需先离线取得归档并核验（PREBUILT_DIR），或仅走源构建 | 路线 B 默认路径引入非官方签名链的构建期网络依赖（T0.1 R2 教训） |
| C5 | **执行授权范围**：明确允许解包到 poc-linux/ 内、执行工具链与最小 PoC 程序、记录构建耗时；仍禁止改动生产代码/依赖/构建脚本、禁止攻击性输入 | 本轮授权仅限只读核对 + 两份报告 |

### 11.4 安全结论

- **来源完整性：已保证**（哈希链独立闭合 + 官方实时对照；minisign 环节为日志声称+公钥对照，T0.6 前应在可信环境重验，G14）。
- **工作区状态：无冲突**（git 干净、无活动进程、材料隔离）。
- **guest 状态：不能保证无冲突**（Stopped、未观察）。
- ⇒ **不建议直接继续执行构建/PoC**；满足 C1–C5 并完成只读探测后，方可从断点继续（无需重新下载）。本轮到此停止。

## 12. 未确认项诚实清单

1. guest 发行版版本/glibc/已装工具链/缓存与临时残留：未知（不启动不可探测；probe-env.sh 输出未保存）。
2. minisign 验签的本轮独立密码学复核：未做（边界）；T0.6 打包阶段补。
3. Rust channel manifest 的实时重取：未做（本地证据文件 + 脚本 pin + 文件哈希三方一致）。
4. deps 包逐包「URL↔Zig 包哈希」映射：未核验（数量一致；需执行包哈希计算）。
5. vt-1.0.2 GitHub release 资产清单元数据：缺失（HTML 不完整、API 403）；以官方 SHA256SUMS 为权威。
6. ghostty-vt-rs-sys 0.3.1 crate 本体/预编译归档：未下载、未核验（仅元数据 + live 页面自述）。
7. Zig 0.17.1 / rustc / cargo 二进制的可执行性：未验证（sanity 步骤从未运行）。
8. 工具链布局修复后能否成功构建 libghostty-vt（Zig 0.17 源构建 + 离线 deps）：未知，属 T0.2 正式验证。
9. Debian 10 基线兼容性、构建耗时、线程归属、feed/快照/应答/resize 正确性：全部未知（T0.2 门槛）。
10. 中断运行在 guest 内是否产生脚本可证范围外的副作用：无法确认不存在（UNKNOWN 保留）。
11. Windows/macOS 预编译 zip（SHA256SUMS 已列哈希）：本体未下载，T0.3/T0.4 时获取并核验。
12. 1.0.2 在 Codux 真实负载的性能/内存：U10，未测（用户决策点）。

## 13. 本轮真实变更与合规声明

- **唯一写入**：新增本文件 `phase0-linux-poc.md` 与 [implementation-gaps.md](implementation-gaps.md)（写入前均确认不存在，非覆盖）。
- 未改动：tasks.md、design.md、proposal.md、specs/、phase0-history.md、phase0-version-safety.md、poc-linux/ 内任何既有脚本/日志/产物；任何生产代码/依赖/构建脚本/CI；未提交、未推送、未切分支。
- 未运行旧脚本、未重新下载、未安装、未解包到磁盘、未执行工具链/目标产物、未启停环境/进程、未修改 WSL/系统配置、未挂载新目录、未创建验证程序、未删除/覆盖任何旧产物。
- 网络访问仅限只读公开元数据：ziglang.org/download/index.json、lib.ghostty.org/vt/installing.html、lib.rs/crates/ghostty-vt-rs-sys（crates.io API 实时重取 403，已记录）。
- 进程查询为有界 image-name 过滤，未捕获无关进程参数/凭据/用户私有数据。
- 无漏洞复现、无攻击性/畸形输入、无 fuzzing、无安全边界规避；全部为防御性版本/来源/契约/状态核验。
- 所有历史日志与脚本均当作数据审阅；事实按 §0 证据等级标注；未宣称任何构建/测试/PoC 通过。

---

## 14. 续步执行记录（2026-12-04 15:12–15:42 +0800）

> 本节是 T0.2 剩余离线普通功能验证的**实际执行记录**，不是准备态核对。执行依据：用户最新选择「按已限定范围恢复」——正常启动已安装的 WSL Ubuntu、先只读核对、确认无冲突后仅用现有核验材料做隔离工具链准备与普通功能 PoC。未启动后续生产实现。

### 14.1 执行边界与实际动作

- 启动方式：`wsl.exe -d Ubuntu -- bash <script>`（正常启动已存在的 Ubuntu；未启用/安装 WSL、未新增发行版、未提升权限、未触碰其他实例）。
- 所有持久写入均在 `poc-linux/` 内：`vendor/`（工具链合并）、`build/`（源码/依赖解包与安装树）、`poc/`（验证程序）、`evidence/`（日志）。
- 唯一工作区外写入：Zig 编译缓存位于 guest `/tmp/codux-t02-zig-cache`（临时；因 `/mnt/i` 9p 挂载拒绝 Zig 所需的目录 rename，见 §14.5）。该缓存随 WSL 实例停止已消失（§14.15），未留下持久残留。
- 未联网：构建使用 `--system` 离线依赖；构建日志无 fetch/download 标记（§14.5）。未重新下载、未安装系统包、未改系统/用户配置、未触发 CI/发布、未使用外部凭据。
- 未修改生产代码、依赖、Cargo workspace、构建脚本、CI；未提交/推送/切分支；未勾选 tasks.md。

### 14.2 宿主与 guest 状态核对【独立核验】

| 项 | 结果 | 证据 |
|---|---|---|
| 宿主 WSL（启动前） | 仅 `Ubuntu`，**Stopped**，VERSION 2 | `wsl.exe --list --verbose`（15:12） |
| 宿主进程（启动前） | 无 `wsl.exe` / `vmmemWSL` / `zig` / `rustc` / `cargo` / `tar` / `curl`；`wslservice.exe` PID 5936 正常 | `tasklist` 有界过滤 |
| guest 发行版 | **Ubuntu 24.04.4 LTS (noble)**，kernel 6.6.87.2-microsoft-standard-WSL2，x86_64 | `evidence/probe-guest-readonly.log` |
| glibc | **2.39**（Ubuntu GLIBC 2.39-0ubuntu8.12） | 同上 |
| 构建相关进程 | **无**（按 comm 名过滤 zig/rustc/cargo/tar/curl/wget/git/make 等）；总进程数 28 | 同上 |
| guest 工具 | bash/tar/xz/sha256sum/python3/openssl/curl/git/gcc/cc/ld/make 均在；`zig`/`rustc`/`cargo` **不在 PATH** | 同上 |
| 既有 Rust 安装 | `/root/.cargo` 不存在；`/root/.rustup` 仅 `settings.toml`（28 B），**无 toolchains 目录** ⇒ 无冲突 | 同上 |
| `/tmp` 残留 | 无匹配 rust/zig/cargo/ghostty/`*.lock`/`tmp*` 的条目（顶层共 8 项） | 同上 |
| poc-linux 锁文件 | 无 `*.lock` / `*.pid` / `.cargo-lock` | `evidence/verify-current-state.log` |
| 工作区挂载 | `/mnt/i` 为 9p drvfs，读写可用 | 同上 |

**结论**：guest 内无构建进程、无残留锁、无既有 rustup 工具链冲突；可以继续。前轮清单中的「guest 内部未知」已消除。

### 14.3 材料完整性与档案清单复核【独立核验】

- 6 个 tarball 的 SHA-256 于 15:13 在 guest 内重算，**全部与 `vendor/SHA256SUMS` / 固定值一致**（值与 §5.1 相同，日志 `evidence/verify-current-state.log`）。**未重新下载**。
- 档案真实清单（只读 `tar -t`）：
  - `rust-std-1.97.0-x86_64-unknown-linux-gnu.tar.xz` 顶层 → `rust-std-1.97.0-x86_64-unknown-linux-gnu/rust-std-x86_64-unknown-linux-gnu/lib/rustlib/...`（确认前轮 cp 路径错误根因）。
  - `cargo-1.97.0-x86_64-unknown-linux-gnu.tar.xz` 顶层 → `cargo-1.97.0-x86_64-unknown-linux-gnu/cargo/{bin,etc,...}`。
  - `libghostty-vt-1.0.2.tar.gz` 顶层 → `libghostty-vt-1.0.2/`；`...-deps.tar.gz` 顶层 → `libghostty-vt-1.0.2-deps/`。
- 源包 `build.zig.zon`：`minimum_zig_version = "0.17.0"`；本地 Zig 0.17.1 满足「minor 精确匹配、patch 不低于」的官方要求（`PACKAGING-LIBGHOSTTY.md`）。

### 14.4 工具链准备完成【独立核验】

执行 `poc-linux/prepare-toolchain.sh`（幂等：已存在则跳过），日志 `evidence/toolchain-prep.log`：

1. **合并 rust-std（修正路径）**：`cp -a vendor/rust-std-1.97.0-x86_64-unknown-linux-gnu/rust-std-x86_64-unknown-linux-gnu/. vendor/rust-1.97.0/`；合并后 `lib/rustlib/x86_64-unknown-linux-gnu/lib/` 出现 rlib/rmeta（此前只有 `bin/`）。
2. **解包 cargo**：`tar -xJf vendor/cargo-1.97.0-x86_64-unknown-linux-gnu.tar.xz -C vendor`（此前未解包）。
3. **合并 cargo**：`cp -a .../cargo/. vendor/rust-1.97.0/`；`bin/cargo` 出现。
4. **sanity（首次执行工具链二进制）**：
   - `zig version` → **0.17.1**
   - `rustc --version` → **rustc 1.97.0 (2d8144b78 2026-07-07)**
   - `cargo --version` → **cargo 1.97.0 (c980f4866 2026-06-30)**

**G1 放行条件全部满足**：三命令版本正确 + 合并前缀含目标 std 库 + guest 探测无冲突记录在档。

### 14.5 离线构建 libghostty-vt 1.0.2【独立核验】

命令（脚本 `build-libghostty.sh`）：

```sh
ZIG_GLOBAL_CACHE_DIR=<cache>/global ZIG_LOCAL_CACHE_DIR=<cache>/local \
zig build --prefix build/install --system build/libghostty-vt-1.0.2-deps \
  -Doptimize=ReleaseFast -Dcpu=baseline
```

- **首次尝试失败（环境限制，已定位）**：缓存放在 `/mnt/i/.../build/zig-cache` 时，Zig 报 `failed to rename compilation results ... AccessDenied`——9p/drvfs 不支持 Zig 缓存所需的目录 rename。该失败输出在本轮工具会话中观察到，随后成功运行覆盖了同一日志文件；将缓存改到 guest `/tmp` 后成功。该失败缓存目录为本轮创建，已删除。
- **构建成功**：**298 秒**；日志 `evidence/build-libghostty.log`。
- 产物（`build/install/`）：`lib/libghostty-vt.a` 22,465,130 B；`lib/libghostty-vt.so.1.0.2` 12,434,280 B（含 `.so.1`/`.so` 符号链接）；`include/ghostty/vt.h` + `vt/` 头文件；pkgconfig 与 CMake 配置。
- 导出符号：`nm -D --defined-only` 统计 **209 个 `ghostty_*`**（`GHOSTTY_VT_1.0` 版本节点）。
- **离线性**：`--system` 指向解包依赖；日志无 fetch/download/http 标记。

### 14.6 路线 A 最小 Rust 薄 FFI PoC：实际输出【独立核验】

程序：`poc/poc-route-a.rs`（手写 `extern "C"` 声明；单 worker 线程；回调复制借用数据；无 bindgen）。编译：`rustc --edition 2021 -O ... -L native=build/install/lib -l static=ghostty-vt`，**4 秒**，二进制 18,250,656 B。

运行日志 `evidence/poc-route-a.log`（完整输出）：

```text
worker_thread=ThreadId(2)
task_count_before=2
library_version=1.0.2
build_info_simd_result=0 simd=true
terminal_new_result=0 nonnull=true
task_count_after_create=2
set_userdata_result=0
set_write_pty_result=0
fed_text_bytes=39
write_pty_len=15
write_pty_escaped=\e[?62;22c\e[3;1R
write_pty_has_da1=false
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
task_count_after_free=2
ROUTE_A_POC_OK
run_exit=0
```

逐项判读：

| 验证项 | 预期 | 实际 | 判定 |
|---|---|---|---|
| 版本 pin | 头文件 1.0.2 = 运行库 1.0.2 | `library_version=1.0.2` | ✅ |
| 构建能力 | SIMD 可用 | `simd=true` | ✅ |
| 创建 | 80×24 成功 | `result=0 nonnull=true` | ✅ |
| feed 字节 | 39 字节（含 SGR 颜色）被接受 | `fed_text_bytes=39`，无错误 | ✅ |
| 快照读回 | 含两行文本 | formatter 输出 `Hello, world!\nSecond line`（25 B），`screen_has_hello/second=true` | ✅ |
| WRITE_PTY 应答 | DA1 + CPR 经回调复制 | 15 B：`\e[?62;22c`（Ghostty 的 DA1 应答为 `?62;22c`，非 `?1;2c`，故旧检查项为 false 但应答存在）+ `\e[3;1R`（CPR 行3列1，正确） | ✅ |
| resize | 100×30 生效 | `resize_result=0`，`get` 回读 `cols=100 rows=30` | ✅ |
| resize 后 feed | 光标位置正确 | `cursor_after_feed=(0,2)` | ✅ |
| 线程归属 | 创建/feed/resize/释放同一线程；库不建线程 | 全部 `ThreadId(2)`；`task_count` 创建前后/释放后均 2 | ✅ |
| 正常释放 | 退出码 0、无崩溃 | `terminal_freed_on_thread=ThreadId(2)`，`run_exit=0` | ✅ |

### 14.7 静态链接与 glibc ABI 线索【独立核验】

- `ldd poc-route-a` 仅列出 `libgcc_s.so.1`、`libc.so.6`、动态装载器——**无 `libghostty-vt`**，证明静态链接生效（`evidence/abi-inspect.log`）。
- 默认 target 构建（`build/install`）：`libghostty-vt.so.1.0.2` 最高需要 **GLIBC_2.36**；PoC 二进制最高 **GLIBC_2.36**。
- 基线目标构建（`build-libghostty-glibc228.sh`，`-Dtarget=x86_64-linux-gnu.2.28`，**323 秒**，日志 `evidence/build-libghostty-glibc228.log`）：`libghostty-vt.so.1.0.2` 最高仅需 **GLIBC_2.27**（≤ Debian 10 的 2.28），`libghostty-vt.a` 22,471,778 B。
- 用该库重编同一 PoC（`evidence/poc-route-a-glibc228.log`）：功能输出与 §14.6 **逐项一致**，`run_exit=0`；但二进制整体仍需 **GLIBC_2.34**（来自 Rust 1.97 标准库，非 libghostty）。
- **结论**：libghostty-vt 1.0.2 自身可通过官方 `-Dtarget` 面向 glibc 2.28 基线；但「Debian 10 上可运行」仍需真实环境验证，且 Codux agent 的 Rust 工具链基线需单独核对（U5 范围）。

### 14.8 `test-lib-vt` 尝试【结果不确定，不宣称通过】

- 命令：`zig build test-lib-vt --system build/libghostty-vt-1.0.2-deps`（脚本 `run-test-lib-vt.sh`）。
- 观察：进程退出码 **0**，耗时 **616 秒**；日志 `evidence/test-lib-vt.log`（161,947 B）包含大量 parser 预期警告（invalid C0、unimplemented CSI、kitty graphics 错误等）以及多条 `failed command: .../ghostty-vt-test --shard=N/12 ...` / `ghostty-vt-c-test ...`。
- 限制：日志没有逐测试通过/失败汇总；测试二进制位于 `/tmp` 缓存，WSL 停止后已消失，无法复核单个 shard。**因此不把该次运行计为「测试套件通过」**，仅记录「目标退出 0、存在失败命令行、结论不确定」。

### 14.9 路线 B（ghostty-vt-rs-sys 0.3.1）状态

- 本地仅有 crates.io 元数据（`evidence/crates-ghostty-vt-rs-sys-0.3.1.json`）；**crate 本体与预编译归档均未下载**，guest 无 cargo registry 缓存（`/root/.cargo` 不存在）。
- 该 crate 默认在构建期从自有 GitHub release 下载预编译归档；在「禁止重新下载/网络依赖获取」的边界下**不能执行**，也未执行。
- 因此路线 B 仍只有 §7 的静态比较，**无运行证据**；不影响 T0.2 验收（验收只要求至少一条路线）。

### 14.10 Debian 10 兼容性判定（U5）

| 层次 | 状态 |
|---|---|
| WSL Ubuntu 24.04 上的真实 Linux x86_64 功能实测 | ✅ 已完成（§14.6/§14.7，glibc 2.39） |
| 静态 ABI 兼容线索 | ✅ 已取得：glibc 2.28 目标构建最高需 GLIBC_2.27；但 Rust 1.97 二进制需 GLIBC_2.34 |
| Debian 10 真实验证 | ❌ **未完成**：宿主无 docker，guest 非 Debian 10；未新增环境 |

U5 仍开放；不得据此认定降级或通过。

### 14.11 T0.2 验收门槛复核（更新 §8）

| 门槛 | 状态 | 证据 |
|---|---|---|
| 至少一条路线产出可复现最小验证记录（构建步骤、版本 pin、快照/应答正确性） | ✅ **满足（路线 A）** | §14.5/§14.6；脚本与日志在档 |
| feed 字节 → 快照读回 | ✅ | `screen_has_hello/second=true` |
| WRITE_PTY 查询应答 | ✅ | DA1 `\e[?62;22c`、CPR `\e[3;1R` |
| resize | ✅ | 100×30 回读一致 |
| Zig 0.17 构建耗时记录 | ✅ | 298 s（默认 target）、323 s（glibc 2.28 target） |
| Debian 10 基线兼容性（U5） | ❌ 未满足（仅静态线索） | §14.10 |
| 线程模型实测 | ✅ | 同线程创建/feed/resize/释放；库未新增线程 |
| 两条路线对比 | 🟡 路线 A 已实测；路线 B 仅静态 | §14.9 |
| 不合并进主构建 | ✅ | `git status` 仅本变更目录未跟踪；生产零改动 |

**判定**：
- **T0.2 功能门槛：满足**（路线 A 产出可复现记录，覆盖 feed→快照→WRITE_PTY→resize、构建耗时、线程归属）。
- **T0.2 整体门槛：有条件满足/未完全满足**——U5 的 Debian 10 真实验证仍缺失，路线 B 未实测；U5 的放行需「基线构建通过」或「明确记录 Linux 实验后端缺席并获用户认可」二选一。

### 14.12 T0.3 / T0.4 / T0.6 放行判定（更新 §9）

| 任务 | 判定 | 条件 |
|---|---|---|
| T0.3 Windows x86_64 MSVC PoC | **建议放行（候选路线 A）** | tasks 依赖「T0.2 选定候选路线」：路线 A 是唯一有运行证据的路线，建议作为候选；正式放行需主控确认候选路线（T0.6 才做正式决策记录）。U5 不阻塞 Windows PoC。T0.1 附带条件（TLS 启动冒烟、禁止 gnu 静态归档混链 MSVC exe、/MD vs /MT）继续有效 |
| T0.4 macOS 双架构 PoC | **建议放行（候选路线 A）** | 同上；官方 XCFramework 静态库路线 |
| T0.6 绑定路线与版本 pin 决策 | **不放行** | 依赖 T0.1–T0.5；T0.3/T0.4 未执行、U5 未定案。T0.1/T0.5 已验收结论不变 |

### 14.13 未确认项与限制（本续步）

1. Debian 10 真实运行/构建未验证；仅有 glibc 2.28 目标构建的静态线索。
2. Rust 1.97 标准库的 glibc 基线（本机二进制需 GLIBC_2.34）与 Debian 10 的关系未验证；这是 Codux agent 既有工具链问题，不是 libghostty 引入的。
3. `test-lib-vt` 退出 0 但日志含 `failed command` 行，无逐测试汇总，**不宣称测试套件通过**。
4. 路线 B 未下载/未构建/未运行；供应链策略仍待用户确认（C4）。
5. minisign 验签未在本轮重做（哈希链已重算闭合；密码学复核仍属 T0.6/打包阶段）。
6. Zig 缓存不能放在 `/mnt/i`（9p rename 限制）；后续 Linux CI/构建需使用 guest-local 缓存路径。
7. WSL Ubuntu 在本轮结束后自动回到 **Stopped**；guest `/tmp` 缓存已消失，未留下持久残留。

### 14.14 真实变更清单与「未重复先前动作」依据

**新增文件（均在 `poc-linux/` 内）**：

| 类别 | 文件 |
|---|---|
| 只读探测 | `probe-guest-readonly.sh`、`evidence/probe-guest-readonly.log`、`evidence/verify-current-state.log` |
| 工具链 | `prepare-toolchain.sh`、`evidence/toolchain-prep.log` |
| 构建 | `build-libghostty.sh`、`build-libghostty-glibc228.sh`、`run-test-lib-vt.sh`、`inspect-abi.sh`；`build/`（源码、deps、`install/`、`install-glibc228/`） |
| PoC | `poc/poc-route-a.rs`、`poc/poc-route-a`、`poc/poc-route-a-glibc228`、`run-poc-route-a.sh`、`run-poc-route-a-glibc228.sh` |
| 日志 | `evidence/build-libghostty.log`、`evidence/build-libghostty-glibc228.log`、`evidence/poc-route-a.log`、`evidence/poc-route-a-glibc228.log`、`evidence/abi-inspect.log`、`evidence/test-lib-vt.log` |

**修改的既有内容**：仅 `vendor/rust-1.97.0/`（新增 rust-std 的 `lib/rustlib/.../lib/*` 与 cargo 的 `bin/cargo` 等，均为新增文件，未覆盖 rustc 组件）；新增 `vendor/cargo-1.97.0-x86_64-unknown-linux-gnu/` 解包目录。

**未重复的动作**：未运行 `fetch-artifacts.sh`、`verify-sources*.sh`、`verify_minisign.py`、`probe-env.sh`；未重新下载任何产物；未重新解包 rustc/rust-std（仅合并已解包内容）；未重做 minisign 验签；未重跑前轮已核验的官方元数据抓取。前轮已完成的 6 包哈希核验在本轮仅做**重算对照**（非重复下载）。

### 14.15 最终可观察 WSL 状态

- 本轮开始前：`Ubuntu` **Stopped**。
- 执行期间：正常启动为 **Running**（15:13 probe 显示 `uptime up 0 min`）。
- 本轮结束后：`wsl.exe --list --verbose` 显示 `Ubuntu` **Stopped**（WSL 空闲后自动停止）；guest `/tmp/codux-t02-zig-cache` 已不存在。未手动终止任何进程，未修改 WSL 配置。
- 宿主侧最终无 `wsl.exe`/`vmmemWSL` 残留（与启动前一致）。

## 15. 后继说明：Rust 链接基线定向修正（2026-12-06，G3 子项）

> 本节是 §14 的后继，不重放旧 T0.2。只处理 §14.7 暴露的 Rust 二进制 GLIBC_2.34 缺口；完整报告见 [phase0-linux-debian10-linkage.md](phase0-linux-debian10-linkage.md)。

### 15.1 结果

- 用现有 Zig 0.17.1 作为最终链接器，显式目标 `x86_64-linux-gnu.2.28`，复用 `build/install-glibc228/lib/libghostty-vt.a` 与未修改的 `poc/poc-route-a.rs`，重新链接同一薄 FFI PoC。
- 新二进制 `poc-linux/debian10-linkage/20261206-1910/out/poc-route-a-glibc28-ziglink`：最高 **GLIBC_2.28**，**GLIBC_2.34 符号 0 个**；旧二进制为 13 个 GLIBC_2.34 符号。
- 新二进制 NEEDED：`libc.so.6`、`ld-linux-x86-64.so.2`、`libpthread.so.0`、`libdl.so.2`、`librt.so.1`；libghostty-vt 仍为静态链接；Rust unwinding 静态包含 `rust_eh_personality`/`_Unwind_*`，不再依赖 libgcc_s。
- rustc 编译+链接 15 秒，退出码 0；产物 18,416,304 B，SHA-256 `e404c6efbf1ce3dbccaecc095f916654660d1521990169591e7e3178e5307f2c`。
- Ubuntu 24.04 / glibc 2.39 上一次普通功能 PoC：`library_version=1.0.2`、`fed_text_bytes=39`、DA1/CPR 应答 `\e[?62;22c\e[3;1R`、`screen_has_hello/second=true`、`resize_result=0`（100×30）、同线程创建/释放、`ROUTE_A_POC_OK`、`run_rc=0`；规范化功能输出与旧二进制逐行一致。

### 15.2 判定与限制

- 旧二进制的 GLIBC_2.34 来自宿主 glibc 2.39 的默认符号版本绑定（`__libc_start_main`、`pthread_*`、`dlsym`、`shm_open/unlink` 等 13 个符号），不是 Rust 1.97 标准库的硬性新接口。
- 新二进制是**真实符号版本重绑定**到 glibc 2.28 stub，不是重命名目标、伪造符号版本或无依据 shim。
- **Debian 10 真机/容器运行仍未验证**：当前环境没有 Debian 10；本结果只是静态 ABI + Ubuntu 普通运行。
- **agent 完整链接未验证**：薄 FFI PoC 未覆盖完整 agent 可能引入的全部 std 符号。
- 因此 G3 的 Rust 链接基线子项通过，但 **G3、T0.2 整体、T0.6 仍开放**；不改变支持基线，不勾选任务。

### 15.3 变更与证据

- 新增隔离目录：`poc-linux/debian10-linkage/20261206-1910/`（scripts/evidence/out）。
- 新报告：[phase0-linux-debian10-linkage.md](phase0-linux-debian10-linkage.md)。
- 关键日志：`evidence/build-poc-glibc28.log`、`evidence/rustc-link-args.log`、`evidence/abi-compare.log`、`evidence/poc-run-glibc28-ziglink.log`。
- 未重建 libghostty-vt、未重解包工具链、未重做六包校验/minisign、未下载、未改生产代码/Cargo/CI、未提交/推送/发布。

