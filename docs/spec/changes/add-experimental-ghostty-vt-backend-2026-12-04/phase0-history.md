# Phase 0 / T0.1：v1.9.0 Ghostty 迁离历史调查与 libghostty-vt 1.0.2 对策矩阵

> 任务：[tasks.md](tasks.md) T0.1（调查 v1.9.0 迁离 Ghostty 的动机）；对应 [design.md](design.md) D7 / U1。
> 日期：2026-12-04。性质：**只读历史调查 + 公开版本对策评估**（AFK 补齐书面证据）。
> 边界：不重做已通过的 T0.5 安全版本核验（见 [phase0-version-safety.md](phase0-version-safety.md)）；不重做泛化架构调研；不执行 PoC、不改生产代码/依赖、不提交、不推送、不切换分支、不安装工具。任务清单及其余 Spec 文件本轮不改动。
>
> **证据等级定义**：
> - 【直接】＝commit 原文、diff、文件内容可直接引用复核（附 hash/日期/路径锚点）。
> - 【推断】＝由时间线、上下文与迁移方陈述归因得出，**不是显式决策记录**；本报告中所有因果归因均按此标注。
> - 【已验证事实（引用）】＝本 Workbench 此前 PASSED 调查结论中已核验的官方文档事实，本轮直接复用，未重复调查。

---

## 0. 结论摘要（U1 判定）

1. **迁离对象与窗口已查明**【直接】：v1.9.0 迁离的是 **Rust vendored `libghostty-vt`/`libghostty-vt-sys` crate**（`crates/third_party/`，非 Swift 时代的 GhosttyKit SPM 栈）。该引擎是一次**短暂尝试**：2026-06-12 由 `33c9066e` 把 `codux-terminal-core` 从 `alacritty_terminal 0.25.1` 切换到 vendored libghostty-vt 0.1.1，随 1.8.0-prep/1.8.1/1.8.3 发布；**引入后约 2 天内（06-12～06-14）出现 11 个 Windows/Android 构建、链接、启动崩溃与 FFI 生命周期修复**；2026-06-18 由 `53612b15` 迁回 `alacritty_terminal 0.26` 并在同日清理全部 Zig/ghostty 构建残留（`c335ccd4`/`b5bf0361`/`f8c97a94`/`14d36e8b`），随 1.9.0 发布。vendored 引擎存活约 **5.3 天**。
2. **迁离动机（证据支持的原因清单，详见 §3）**：
   - R1 Windows 原生构建/ABI/CRT 脆弱性（含 **MinGW 静态库混链 MSVC exe 导致启动崩溃 0xc0000005** 的直接事故记录）；
   - R2 构建期网络获取 ghostty main 快照 + Zig 0.15.2 工具链锁 + 上游源码补丁（uucode vendoring/patch、Windows 断言 workaround）；
   - R3 vendored FFI 维护面大（删除时 **-8680 行**，含 1250 行 build.rs、2472 行生成 bindings）且存在 **callback userdata 生命周期 bug**（移动 Terminal 后指针失效）；
   - R4 跨平台产物/打包复杂度（Android .so 发现、iOS 嵌入框架 codesign、Windows ghostty-vt.dll 随包分发）；
   - R5 迁移方明确陈述的收益：**pure-Rust、静态链接进单二进制、无独立 DLL**；
   - R6 引擎语义差异适配成本（ED 2 语义、OSC 颜色查询被引擎忽略）——差异存在为【直接】，但**不构成迁离动机的证据**。
   - **因果归因等级**：R1–R4 的"问题存在"是直接证据；"这些问题驱动了迁回决策"是**强推断**（时间邻近、同一作者、修复簇密集、迁移提交强调 pure-Rust、清理提交记录"every Windows build failed"）。仓库内**无显式"因为 X 所以迁回"的决策文本**，上游公开 issue/PR 亦无相关讨论（§4）。
3. **未发现**性能、内存占用或渲染质量作为迁离动机的任何证据【反例检索，§4】。相反，迁移时为 alacritty **手工重写键鼠编码器**（"alacritty provides no input encoding"）付出了额外功能成本，支持"构建/维护驱动而非功能驱动"的归因。
4. **对照 1.0.2 逐条对策（§5 矩阵）**：历史根因中，构建期 main 快照/工具链断言/源码补丁/OSC 颜色查询缺口等已被官方稳定 release + 预编译产物 + 稳定 C ABI **解决或大幅缓解**；Windows MSVC 链接/CRT、Linux Zig 源构建、Android 产物、DLL 打包、安全封装维护面**仍存在或待 PoC**，但均已有 Spec 内对策（D7/D8、T0.2–T0.4、U2–U5/U9/U11）或明确的可接受降级路径。**未发现"无法对策的根因"**。
5. **U1 判定：放行（有条件），不触发用户决策阻塞**（§6）。条件：T0.2–T0.4 PoC 门槛不变；历史 CRT/TLS 启动崩溃模式列为 T0.3 **必测项**；若 PoC 复现历史根因且无对策，回到 U1 用户决策。T0.2 的依赖（T0.1 无阻塞结论）由本报告满足；**本轮不进入 T0.2**。
6. **安全维度不重复调查**：pin `vt-1.0.2` 已含 GHSA-jqr7-69mm-v35h 修复（T0.5 PASSED，修复 commit `0af5c9e55` 为 `vt-1.0.2` 祖先，compare `behind_by=0`），安全门禁不阻塞该候选版本【已验证事实（引用）】。

---

## 1. 调查范围、方法与遗留核查

### 1.1 上次 T0.1 失败运行的遗留核查（先于一切写入）

- 失败记录：`work_result:partner_run:action_ecaa8a10-d601-48c0-b81d-ee3165bc8c40:UNKNOWN`（phase=ENGINE，reasonCode=unknown_error，sideEffectState=UNKNOWN，artifactCount=0，正文仅为失败元数据，无任何调查结论）。
- 本轮核查结果【直接】：
  - `git status`（含 `--untracked-files=all`）：工作区仅 5 个未跟踪文件，全部为既有 Spec 产物（design.md、proposal.md、tasks.md、specs/terminal-vt-backend/spec.md、phase0-version-safety.md）；**无任何已跟踪文件被修改**，无其他未跟踪遗留。
  - `git stash list`：空。当前分支 `main`（与 origin/main 无偏离标记），未切换分支。
  - 全仓 find `*phase0*`：仅命中 `phase0-version-safety.md`；**`phase0-history.md` 不存在**，docs 内 grep `T0.1|phase0-history|迁离` 仅命中 Spec 自身引用。
- 结论：**上次失败运行未留下可识别的工作区副作用或可复用的调查产物**；本报告为全新补齐，不覆盖、不删除任何既有内容。

### 1.2 调查方法（收敛式，非无边界考古）

- 本地 Git：`main` + 全部 remote-tracking 分支（`--all`）；关键词 log 检索（ghostty / alacritty / libghostty / zig / vendor / pure，大小写不敏感）；迁移簇与修复簇 commit 全文（`--format=%B`）与 `--stat`；关键文件历史版本读取（vendored build.rs / README / Cargo.toml / headless_screen.rs 首版）；Cargo 依赖 pickaxe（`-S`）；发布包含关系（`merge-base --is-ancestor`）。
- 当时版本说明：[CHANGELOG.md](../../../../CHANGELOG.md) v1.9.0（:450）、v1.8.x 相邻条目；迁移前后 README 定位陈述（`254d294f`）。
- 已有分支：`upstream/migrate-alacritty-vt`（含完整迁移簇，已并入 main，`main..upstream/migrate-alacritty-vt` 为空）；`upstream/chore/update-libghostty-shift-command-replay`（Swift 时代 AppKit 输入修复，与本次迁离无关）；`feat/vendor-conpty`（ConPTY vendoring，另一条 native 依赖线，非 VT 引擎）。
- 公开记录（定点、有界）：上游 `duxweb/codux` 仓库页（确认 **2026-10-19 归档**，只读）；GitHub issue/PR 搜索 `repo:duxweb/codux alacritty` → **0 条**；`repo:duxweb/codux ghostty` → **1 条**（PR #2 "Update libghostty AppKit input fixes"，2026-04-23 合并，Swift/SPM 时代，与 Rust vendored 迁离无关）；commit→PR 关联 API 返回 403（**该项未核验**）。
- 1.0.2 对策事实来源：复用本 Workbench 已 PASSED 的《libghostty-vt 官方 API、PTY 边界与 Rust 集成成熟度调研》（下称"上游调研"，引用官方 installing/stability/release-notes/effects/scrollback 页与 Paneflow 案例）与《T0.5 安全修复版本核验》（[phase0-version-safety.md](phase0-version-safety.md)）。本轮**未重复**上述调查，未安装/编译/运行任何包。
- 未穷尽项（诚实声明）：2026-06-09 monorepo 化（`afe64f44`）之前的前仓历史；Swift 时代 GhosttyKit 栈的更替史（与 CHANGELOG:450 所指 vendored bindings 非同一对象）；上游归档仓库的全部 issue/PR 正文。

---

## 2. 历史时间线（证据锚点，均为 2026 年，+0800）

| 日期 | Commit | 事件 | 等级 |
|---|---|---|---|
| 06-09 | `afe64f44` | desktop 迁入 monorepo；`apps/desktop/Cargo.toml` 含 `alacritty_terminal = "0.25.1"`（pickaxe：desktop Cargo **从未**出现 libghostty 依赖） | 直接 |
| 06-09~11 | `ceee2c3f` / `25a93192` / `ce43407f` | 远端协议/终端运行时统一；`codux-terminal-core` 建立；`headless_screen.rs` 于 `ce43407f`（06-11）创建，**首版即 alacritty**（首行 `use alacritty_terminal::{...}`；core Cargo 为 `alacritty_terminal = "0.25.1"`） | 直接 |
| 06-12 18:10 | `33c9066e` | "Unify terminal runtime core and worktree selection"：core 依赖 **alacritty 0.25.1 → vendored `libghostty-vt 0.1.1`**；新增 `crates/third_party/libghostty-vt[-sys]`（`--diff-filter=A` 确认两 crate 关键文件均在此引入）；desktop/runtime Cargo 移除 alacritty；根 Cargo 增加 `[patch.crates-io]` 指向 vendored 路径 | 直接 |
| 06-12 18:55 | `e9429a04` | "Fix Android Ghostty VT dynamic linking"（引入后 **45 分钟**即修 Android 链接） | 直接 |
| 06-14 01:21 | `c6b03338` | "ci: use ghostty compatible zig version"：release-gpui.yml / release-macos-formal.yml 的 setup-zig **0.16.0 → 0.15.2** | 直接 |
| 06-14 01:59 | `9c6b0de2` | "fix: support windows ghostty vt release build"（build.rs +157/-53） | 直接 |
| 06-14 09:57 | `c97171f4` | "fix: stabilize windows ghostty vt build"（build-windows.ps1 +65、CI、build.rs +47） | 直接 |
| 06-14 10:22/10:38/10:45 | `ba89e03b` / `187641aa` / `f196ae1a` | uucode 依赖 Windows 构建补丁 → vendoring → 跨行尾补丁（三连修） | 直接 |
| 06-14 13:39 | `39dbf9c6` | **"build with the MSVC ABI on Windows to stop startup crash"**：zig 未指定 `-Dtarget` 时默认 gnu/MinGW，`ghostty-vt-static.lib` 以 MinGW CRT/TLS 约定静态链入 MSVC `codux.exe` → 启动时 `0xc0000005 in __dyn_tls_init_callback` 崩溃；修复为显式 pin windows-msvc target | 直接 |
| 06-14 14:34 | `876ef68e` | "link windows runtime as dll"：Windows 改走 DLL（build.rs +154、package-gpui.mjs +13、release workflow、build-windows.ps1） | 直接 |
| 06-14 15:16 | `6b6a449e` | **"stabilize callback userdata"**：vendored 安全封装把 vtable 内联存于 `Terminal` 结构体并将指针作为 userdata 传给 C 侧；Terminal 被移动后指针失效。修复为 `Option<Box<VTable>>` 固定地址，并新增回归测试 `ghostty_pty_write_callback_survives_terminal_move`（DECRQM 应答在 move 后仍可达） | 直接 |
| 06-14 19:20 | `7a9960b3` | "fix: locate Android ghostty shared library in zig cache" | 直接 |
| 06-14 | `601cfd5c` | "chore: prepare v1.8.0 release"：`merge-base --is-ancestor` 确认 **ghostty 试用期代码包含于 v1.8.0-prep** | 直接 |
| 06-16~17 | `2afcc0c8` / `e7ac8be8` / `418f94e9` | Release 1.8.1 / 1.8.2 / 1.8.3：**均包含 ghostty 试用期代码**（ancestry 验证 1.8.1、1.8.3；1.8.2 位于两者之间）。CHANGELOG 1.8.x 条目**未记载引擎切换** | 直接 |
| 06-17 | `467a9a90` / `3dca9baf` / `db17dcc5` / `6446ba7a` / `8bbbb541` | 移动端自绘 cell-grid 渲染 + 引擎无关 keyframe 协议成熟；`db17dcc5` 原文："The keyframe's ESC[2J clears only the visible screen (**libghostty keeps scrollback**)" | 直接 |
| 06-18 01:33 | `53612b15` | **"Migrate terminal VT engine: libghostty-vt -> alacritty_terminal"**：换回 pure-Rust `alacritty_terminal 0.26`（default-features=false），保持 `HeadlessTerminalScreen` 公开 API/worker 线程/引擎无关 keyframe；查询应答经 EventListener → 既有 `TerminalPtyResponder`；**键鼠编码器手工重写（"alacritty provides no input encoding"）**；"94 core tests pass"；keyframe-on-baseline 测试按 alacritty ED 2 语义调整（清屏行滚入 scrollback 而非原地擦除） | 直接 |
| 06-18 01:50 | `c335ccd4` | 删除 vendored 两 crate 与 `[patch.crates-io]` 条目：**26 files, +8/-8680**（build.rs 1250 行、bindings.rs 2472 行、terminal.rs 1040 行、render.rs 767 行、key.rs 651 行等）；另修 alacritty 空白 cell 判定（' ' 而非 '\0'） | 直接 |
| 06-18 01:55 | `b5bf0361` | 内部标识 Ghostty* → Terminal*；刷新过期的 "libghostty keeps scrollback" 注释 | 直接 |
| 06-18 01:58 | `f8c97a94` | 从 Windows 打包/CI 移除 ghostty-vt.dll：**"alacritty_terminal links statically into the codux binary, so there is no separate ghostty-vt.dll to bundle"**；并注明 zig setup 与 build-windows.ps1 已不必要、留待真实 CI 验证后再删 | 直接 |
| 06-18 12:49 | `14d36e8b` | **"Strip Zig/ghostty leftovers from the build and CI"**：原文记录 **"tools/build-windows.ps1: required Zig 0.15.2 and threw on the never-produced ghostty-vt.dll -> every Windows build failed"**；删除 CI Zig 安装/ZIG_*_CACHE_DIR/zig_cache_suffix、package-gpui.mjs 死 DLL 拷贝助手、build-android.sh 过期 .so 清理、iOS "Patch and Sign Embedded Frameworks" codesign 阶段；"No ghostty/zig references remain in any workflow or build script" | 直接 |
| 06-18 14:42 | `9f1e5dc4` | Release 1.9.0（ancestry 确认迁移簇与 Zig 清理均包含）；[CHANGELOG.md:450](../../../../CHANGELOG.md)："Migrated the shared terminal VT engine from the vendored Ghostty bindings to `alacritty_terminal`, and removed the old Ghostty/Zig release build remnants." | 直接 |
| 10-19 | （上游事件） | 上游 `duxweb/codux` 被 owner 归档（GitHub 仓库页原文："This repository was archived by the owner on Oct 19, 2026. It is now read-only."）；团队转向 Sailry | 直接（公开页面） |
| 11-20 | `8dbecd4e`（本 fork） | README 致谢上游；[README.md:8](../../../../README.md) 记载上游归档与独立维护声明 | 直接 |
| v2.0 期 | `254d294f` | README 重写，commit 原文："**Fix a stale claim: the terminal engine is pure-Rust alacritty_terminal, not Ghostty VT**"；新定位："Desktop and mobile share one **pure-Rust `alacritty_terminal` engine**" | 直接 |

**试用期界定**【直接+推断】：vendored libghostty-vt 在 core Cargo 中的存在区间恰为 `33c9066e`（06-12，加入）→ `53612b15`（06-18，移除）（pickaxe `-S "ghostty"` 仅命中这两个提交）。"这是一次短暂尝试后被放弃"为推断，但区间与修复簇密度是直接证据。

---

## 3. 迁离原因清单（逐条证据与归因等级）

### R1 Windows 原生构建/ABI/CRT 脆弱性 —— 问题存在【直接】；驱动迁回【推断·强】

- **启动崩溃事故**（`39dbf9c6`，06-14）：zig 宿主自动探测 → Windows 默认 gnu/MinGW ABI → 静态库 CRT/TLS 约定与 MSVC exe 不匹配 → `0xc0000005 in __dyn_tls_init_callback`，"the window appears, then a thread/TLS callback faults and the process exits"。修复＝显式 pin `-Dtarget` windows-msvc。
- **同日改走 DLL**（`876ef68e`）：静态路线受挫后 1 小时内切换 Windows 运行时为 DLL 链接，牵连打包脚本与 release workflow。
- **发布构建反复抢修**（`9c6b0de2`/`c97171f4`，06-14）：release-gpui.yml、build-desktop-test.yml、build-windows.ps1、build.rs 多处修补，主题即"support/stabilize windows ghostty vt (release) build"。
- **迁离后仍构建阻塞**（`14d36e8b`，06-18）：build-windows.ps1 要求 Zig 0.15.2 并对"never-produced ghostty-vt.dll"抛错 → **every Windows build failed**（此为迁移后清理时的直接陈述，证明 native 脚手架与纯 Rust 产物已脱节且阻塞构建）。
- 归因说明：以上证明"Windows native 构建/链接在迁离前一周内持续失效并需要密集抢修"。将其认定为迁回决策的驱动因素是推断（无显式决策文本），但与 R2–R5 合并后一致性强。

### R2 构建期网络获取 + Zig 工具链锁 + 上游源码补丁 —— 【直接】

vendored `libghostty-vt-sys/build.rs`（1250 行，于 `c335ccd4^` 读取）与 README 原文：

- `GHOSTTY_REPO = "https://github.com/ghostty-org/ghostty.git"`，`GHOSTTY_COMMIT = "bebca84668947bfc92b9a30ed58712e1c34eee1d"`（**构建期 git clone main 快照**；注释 "Pinned ghostty commit. Update this to pull a newer version."）。该 pin 必然为 **pre-1.0**（libghostty-vt 1.0.0 发布于 2026-11-06，晚于试用期；上游调研 §1.1）——具体上游日期未核验（§7）。
- `UUCODE_URL = "https://deps.files.ghostty.org/uucode-0.2.0-....tar.gz"`：构建期额外网络 fetch；Windows 下 `vendor_uucode_for_windows` + `patch_uucode_build_for_windows` + `patch_ghostty_uucode_dependency`（把上游依赖表改指本地 vendor 路径）。
- 源码内补丁注释原文："**Codux: Zig 0.15.2 on Windows asserts** while converting the b.path(\"\") cwd for generated output arguments..."；build.rs 注释："**Zig 0.15's Windows build runner asserts** when some RunStep paths are rooted at an absolute prefix, so keep the install prefix relative..."。
- Zig 版本锁：build.rs 探测路径 `/opt/homebrew/opt/zig@0.15/bin/zig`、`C:\tools\zig-0.15.2\zig.exe`；CI 从 0.16.0 **降级**到 0.15.2（`c6b03338`，"ghostty compatible zig version"）。
- README（vendored sys）："Fetches and builds `libghostty-vt.so`/`.dylib` from ghostty sources **via Zig**"；`GHOSTTY_SOURCE_DIR` 可覆盖。
- 行尾敏感补丁（`f196ae1a` "patch ghostty uucode dependency across line endings"）：补丁机制本身脆弱到需要跨 CRLF/LF 兼容。

### R3 vendored FFI 维护面 + 内存安全 bug —— 【直接】

- 规模（`c335ccd4` --stat）：删除 **8680 行**，其中 build.rs 1250、生成 bindings.rs 2472、安全封装 terminal.rs 1040 / render.rs 767 / key.rs 651 / mouse.rs 406 / alloc.rs 342 等。全部为 in-repo 自维护代码（`[patch.crates-io]` 指向本地路径，crate 版本 0.1.1）。
- **FFI 生命周期事故**（`6b6a449e`）：userdata 指向内联 vtable，`Terminal` move 后 C 侧回调持悬垂指针；修复为 `Box<VTable>` 并加 move-后-应答回归测试。这是 vendored 安全封装自身的内存安全缺陷类别（非上游 C 库缺陷），直接证明自维护 FFI 层的风险与成本。
- 上游 C 库当时为 main 快照（R2），无 ABI 稳定承诺，bindings 需随 pin 手工再生成（`tools/gen_bindings.rs` 79 行，同被删除）。

### R4 跨平台产物/打包复杂度 —— 【直接】

- Android：`e9429a04`（动态链接修复）、`7a9960b3`（在 zig cache 中定位 .so）；build.rs 含 `find_android_shared_library` 及找不到即 panic 的路径。
- iOS：`14d36e8b` 删除 project.pbxproj 中为 libghostty/objective_c 嵌入框架专设的 "Patch and Sign Embedded Frameworks" codesign 阶段。
- Windows：ghostty-vt.dll 需随包分发并在 release workflow 中 stage/restore（`876ef68e` 加入、`f8c97a94` 移除）。
- macOS：dylib 经 zig 构建（vendored README），CI 需 setup-zig + zig 缓存（`14d36e8b` 移除）。

### R5 pure-Rust / 静态链接 / 单二进制收益 —— 迁移方陈述【直接】

- `53612b15`："Replace the vendored libghostty-vt FFI engine with the **pure-Rust** alacritty_terminal (0.26)..."。
- `f8c97a94`："alacritty_terminal **links statically into the codux binary**, so there is no separate ghostty-vt.dll to bundle."
- `254d294f`（v2.0 README）："the terminal engine is **pure-Rust alacritty_terminal**, not Ghostty VT"；产品定位把"one pure-Rust engine"作为卖点。
- 注意：这些是迁移**收益陈述**，与 R1–R4 的问题证据互为印证，但仍不等于显式决策记录。

### R6 引擎语义/能力差异 —— 差异存在【直接】；作为迁离动机【无证据】

- ED 2 语义：`53612b15` 记录 alacritty 把清屏行滚入 scrollback（保留完整 raw history）而非原地擦除，keyframe 测试随之调整；`db17dcc5` 记录 libghostty 的 ESC[2J 只清可见屏。两引擎语义不同是事实，但迁移提交将其作为**适配项**处理，未表述为迁离理由。
- OSC 颜色查询：`53612b15` 删除的旧注释原文："OSC color queries are intentionally NOT answered by the engine (**ghostty-vt ignores them**) — the embedder answers those from its theme palette."（当时 pin 的能力缺口，由 embedder  workaround）。
- 输入编码：迁移时为 alacritty **手工重写**键鼠编码器（alacritty 无输入编码；vendored ghostty 封装反而自带 key.rs/mouse.rs 编码器）。**迁移在功能面是净付出**，反证动机不在"ghostty 功能不足"。

---

## 4. 反例检索与未证实项（不把猜测当事实）

| 检索目标 | 结果 |
|---|---|
| 性能/内存/渲染质量作为迁离动机 | **未发现任何证据**。修复簇全部是构建/链接/启动崩溃/FFI 生命周期主题；无 profiling、卡顿、内存相关 commit 或陈述与迁离关联。（注意：这不能证明性能无关，只能证明无记录；1.0.2 的性能/内存仍须按 U10 实测。） |
| 显式迁离决策记录（commit body / docs / issue） | **未发现**。`53612b15` 只述"做了什么"；docs 在 `14d36e8b^` 无 zig/ghostty 文字（git grep 仅命中二进制图片）；CHANGELOG 1.8.x 未记载切入 ghostty，1.9.0 仅记载迁出事实。 |
| 上游公开讨论 | issue/PR 搜索 `alacritty` → 0 条；`ghostty` → 1 条（Swift 时代 PR #2，无关）。上游仓库 2026-10-19 归档。commit→PR 关联 API 403，**迁移提交是否经 PR 未核验**（本地证据显示为作者直推风格的连续提交簇）。 |
| ghostty 引擎是否曾随稳定版发布 | **是**【直接】：ancestry 确认试用期代码包含于 v1.8.0-prep、Release 1.8.1、Release 1.8.3。但**各平台 1.8.x 发布产物是否实际成功构建/分发（尤其 Windows）未核验**——06-14 的 release build 抢修暗示 Windows 发布链路当时不稳定。 |
| vendored pin `bebca846` 的上游日期/内容 | 未核验（必然 pre-1.0，见 R2）。 |
| Swift 时代 GhosttyKit（CHANGELOG:1473/1143，libghostty-spm）更替史 | 与本次 T0.1 对象（Rust vendored bindings）**非同一栈**，未展开；desktop Cargo pickaxe 证明 Rust monorepo 时代 desktop 从未直接依赖 libghostty。 |

---

## 5. 原因 × libghostty-vt 1.0.2 对策矩阵

> 1.0.2 现状事实均引自本 Workbench 已 PASSED 的"上游调研"（官方 installing/stability/release-notes/effects/scrollback 页、Paneflow 案例）与 T0.5 报告，本轮未重复调查。状态标记：**已解决 / 部分缓解 / 待PoC / 仍存在 / 未知**。"仍存在"不等于阻塞——凡 Spec 已接受为实验代价或有明确降级路径者均注明。

| # | 历史原因（证据） | 1.0.2 现状（引用来源） | 状态 | 对策与放行条件（任务/U 项） |
|---|---|---|---|---|
| R1 | Windows MinGW 静态库混链 MSVC exe → 启动 TLS 崩溃（`39dbf9c6`）；随后改 DLL（`876ef68e`）；发布构建反复抢修 | 官方 Windows 预编译为 **windows-gnu DLL + 静态库**，x64 发布时测试；**MSVC 可链接 DLL 的 import library**；**官方静态库被 MSVC link.exe 拒绝**（上游调研 §1.4/§5.5，官方 installing 原文）。DLL 路线不在 exe 内混合静态 CRT，历史"gnu 静态归档混链"组合在官方产物下**根本不可达**；Paneflow 已验证 Windows x64 MSVC + ConPTY + GPUI 生产落地（自建 MSVC 归档，/MT） | **部分缓解 / 待PoC** | T0.3/U3：`x86_64-pc-windows-msvc` feature 开启构建+运行+**启动冒烟（历史 0xc0000005 模式为必测反例）**；首选官方 DLL+import lib（随 exe 部署，参照 conpty.dll 模式）；若走自建 MSVC 静态归档，必须实测 Codux `/MD` 与归档 `/MT` 的 CRT 兼容；**禁止** zig 默认 gnu 静态归档链入 MSVC exe。任一路线失败且无替代 → 实验后端不进 Windows 发布路径（Alacritty 不受影响），并回到 U1 用户决策 |
| R2 | 构建期 git clone main 快照（`bebca846`，pre-1.0）+ zig fetch uucode + Zig 0.15.2 锁 + Windows 断言源码补丁（build.rs 原文；`c6b03338`/`ba89e03b`/`187641aa`/`f196ae1a`） | 1.0.2 为**稳定 release**（2026-11-24），C ABI 自 1.0 起 1.x 内稳定（stability 页；snapshot 字节格式除外）；官方 **release tarball 带 minisign + SHA256SUMS**（非 GitHub tag archive）；Windows/macOS 有官方预编译，**免 Zig、免源码补丁**；Linux/FreeBSD 无预编译，源构建需 **Zig 0.17**（上游调研 §1.2–1.4） | **大部分已解决（预编译平台）/ 待PoC（Linux 与自建路线）** | D7：pin 官方 1.0.2 签名产物 + 编译期 `GHOSTTY_VT_VERSION_AT_LEAST` + 运行期 `ghostty_version()`/`ghostty_build_info()` 双校验，**杜绝 build-time clone main 重演**；T0.2/U5：Debian 10 基线 + Zig 0.17 构建实测（耗时/glibc），失败则记录 Linux 实验后端缺席并获认可（可接受降级）；Zig 0.17 是否仍有 0.15.2 的 Windows RunStep/uucode 断言：**未知**——官方预编译路线绕过；自建归档路线在 T0.3 实测 |
| R3 | vendored FFI 8680 行自维护面 + callback userdata 悬垂指针 bug（`c335ccd4` --stat；`6b6a449e` diff 与回归测试） | **无官方 Rust 绑定**；社区分裂：`ghostty-vt-rs-sys 0.3.1`（2026-11-28，对齐 vt-1.0.2，raw FFI，Windows 无预编译）；`libghostty-vt 0.2.2` pin pre-1.0（D7 明确不采用）；官方头文件稳定 + bindgen 可再生成（上游调研 §5） | **部分缓解 / 仍存在（Spec 已接受）** | D7：最小 in-repo FFI（稳定 1.0.2 头文件生成声明）或 ghostty-vt-rs-sys + 自建安全层，维护面远小于历史 vendored（无 1250 行 build.rs——用预编译时）；T2.1 安全层合同直接吸收 `6b6a449e` 教训：**回调数据复制、userdata 地址固定（Box/pin）、匹配 destructor、panic 捕获、版本/ABI 双校验**；把"move 后回调仍可达"回归测试模式移植进 Ghostty 引擎测试；T0.2/U2 定路线 |
| R4 | Android .so 发现/动态链接（`e9429a04`/`7a9960b3`）、iOS 嵌入框架 codesign 阶段、Windows DLL 随包分发（`14d36e8b`/`f8c97a94`） | macOS/iOS 官方 **XCFramework 静态库**（macOS arm64/x86_64、iOS、iOS simulator）；Windows DLL 需随包分发（只导入 ntdll/kernel32/UCRT，无额外 redistributable）；**Android 无官方预编译**（installing 表未列；NDK 交叉编译未验证）；Linux 无预编译（上游调研 §1.4/§5.6） | **部分缓解；Windows 打包仍存在（可控）；Android 仍存在（本轮范围外）** | T0.4/U4：macOS 双架构官方静态库构建+签名/公证冒烟；T0.3/T4.4：Windows DLL 部署参照 conpty.dll 既有模式（build.rs 复制 + rename-park）；移动端本轮**固定 Alacritty**（D5），Android/iOS native 集成列 U11 后续范围，不阻塞本轮；Linux agent 缺席则降级 Alacritty（U5 放行条件允许） |
| R5 | pure-Rust/静态链接/单二进制为迁移方陈述的核心收益（`53612b15`/`f8c97a94`/`254d294f`） | 引入 Ghostty 即重新引入 native 依赖与（DLL 路线）随包产物；该收益在实验构建中**部分让渡**，1.0.2 无改变此权衡的机制 | **仍存在（设计已接受的权衡，非阻塞）** | Spec 既定约束消化：`ghostty-vt` feature **默认关闭**，feature 关闭产物与现状一致（pure-Rust 单二进制不变）；Alacritty 保持默认；稳定渠道不发布实验构建（T5.1）；T4.4 修正过期文档时保持"默认 pure-Rust alacritty"表述准确。**若用户不接受让渡该收益，属 U1/Phase 5 用户决策，而非技术阻塞** |
| R6 | ED 2 语义差异（`53612b15`/`db17dcc5`）；OSC 颜色查询被当时 pin 忽略（`53612b15` 删除注释原文） | 1.0.2 查询应答经 `WRITE_PTY` 回调覆盖 DA/DSR/DECRQM/XTWINOPS/**OSC 10/11/4**（上游调研 §2）→ 历史颜色查询缺口**已解决（待差分确认）**；ED2/reflow 等语义差异仍引擎特定；ConPTY 下官方要求 `RESIZE_PULL_SCROLLBACK=false`（上游调研 §4）；1.0.2 有原生 key/mouse encoders（本轮不接，Codex 编码器引擎无关） | **部分已解决 / 待差分验证** | D8：Codex keyframe/快照 DTO 为唯一权威，不持久化 native snapshot；T2.3/U8：responder 逐条差分（含 OSC 10/11/4）；T2.4/T2.6：跨引擎 keyframe 往返 + 语料差分，合同违反项清零；T2.7/U9：ConPTY resize 专项（`RESIZE_PULL_SCROLLBACK=false`） |
| 安全 | （非历史迁离原因；版本 pin 门禁） | T0.5 已核验：GHSA-jqr7-69mm-v35h 修复 commit `0af5c9e55` 是 `vt-1.0.2` 祖先（compare `status=ahead`、`behind_by=0`）；公告仅影响含 snapshot API 的 pre-fix main 构建 | **已解决（引用 T0.5，不重复调查）** | pin `vt-1.0.2`（peeled `573c4a21e023...`）不被该公告阻塞；T0.6 打包阶段补 minisign/SHA256 实际校验；后续安全升级按 T0.5 报告建议 |

**矩阵结论**：6 项历史原因中，无一项在 1.0.2 下属于"无法对策的根因"。R2/R6 的主体已解决；R1/R3/R4 的剩余部分全部落在既有 PoC/实施任务与 U 项门槛内；R5 是 Spec 已明示接受的实验代价（默认路径不受影响）。

---

## 6. U1 放行/阻塞结论

**判定：放行（有条件）。不触发 U1 的"需用户决策"阻塞分支。**

依据 design.md U1 放行条件逐项对照：

| U1 条件 | 本报告结论 |
|---|---|
| 动机已查明 | **已查明至证据允许的程度**：迁离对象、窗口、问题清单（R1–R4）、迁移方收益陈述（R5）均有直接证据；因果归因为明确标注的强推断；无显式决策文本与公开讨论（§4 诚实声明）。不存在"动机无法查明"的情形——问题证据充分且一致。 |
| 逐条有对策 | §5 矩阵：每条原因均有 1.0.2 现状对照 + 具体对策 + 放行条件 + 对应任务/U 项；无未覆盖项。 |
| 存在无法对策的根因 → 用户决策 | **未发现**。R5（pure-Rust 收益让渡）是 Spec 已接受的权衡而非无解根因；R1 的 Windows 链接若 PoC 失败，Spec 已定义"实验后端不发布、Alacritty 不受影响"的降级路径，届时**回到 U1 用户决策**（是否接受 Windows 缺席或放弃实验后端）。 |

**放行的附带条件（移交后续任务，不构成本轮阻塞）**：

1. T0.2–T0.4 PoC 门槛与 U2–U5 放行条件**不变**；本报告不替代任何 PoC。
2. **T0.3 必测项（历史事故回归）**：Windows MSVC 构建的**启动冒烟**必须覆盖历史 `0xc0000005 __dyn_tls_init_callback` 失败模式；明确禁止"zig 默认 gnu 静态归档链入 MSVC exe"组合；自建 MSVC 归档路线必须实测 `/MD` 兼容（U3）。
3. **T2.1 必测项（历史事故回归）**：Ghostty 安全封装必须包含"Terminal/句柄 move 或跨线程移交后回调仍可达"的生命周期回归（移植 `6b6a449e` 测试模式）。
4. 若任一 PoC 复现历史根因且无对策：停止推进，按 U1 提交用户决策，不擅自继续。
5. T0.2 的依赖（"T0.1 无阻塞结论"）自本报告落盘起满足；**本轮不进入 T0.2**，后续阶段由主控按 Spec 调度。

---

## 7. 仍需验证的事实（诚实清单）

1. **因果归因是推断**：R1–R4 问题存在为直接证据，"驱动迁回决策"无显式文本；上游 commit→PR 关联未核验（API 403）。若后续发现上游决策记录（如归档仓库 commit 评论），应更新本报告。
2. vendored pin `bebca84668947bfc92b9a30ed58712e1c34eee1d` 的上游日期/内容未核验（pre-1.0 为日期必然推断：1.0.0 发布 2026-11-06 晚于试用期）。
3. **Zig 0.17 是否仍存在 0.15.2 的 Windows RunStep 绝对路径断言 / uucode cwd 断言**：未知。官方预编译路线绕过该问题；自建 MSVC 归档路线需在 T0.3 实测（Paneflow 用 Zig 0.17.0 成功先例存在，但其 uucode 处理方式未核验）。
4. 官方 windows-gnu DLL 在 Codux MSVC exe 的实际加载、CRT 边界与启动行为：T0.3（官方文档支持 ≠ Codux 实测）。
5. Codux `/MD` 与 Paneflow 式 `/MT` 自建归档的兼容性：U3/T0.3。
6. Linux Debian 10 基线 + Zig 0.17 构建可行性/耗时/glibc 兼容：U5/T0.2。
7. `ghostty-vt-rs-sys 0.3.1` 的 Windows 源构建 + MSVC 链接：U2/T0.2–T0.3。
8. Android NDK 交叉编译：U11（后续范围，本轮移动端固定 Alacritty）。
9. 1.0.2 在 Codux 真实负载下的性能/内存（page ~400KB/终端、图片 10MB 上限）：U10/T4.3，**用户决策点**；历史无证据表明性能是迁离动机，但这不豁免实测。
10. 1.8.x 各平台稳定产物是否实际成功构建/分发了 ghostty 引擎（尤其 Windows）：未核验；不影响 U1 判定，仅影响历史叙事完整性。
11. OSC 10/11/4 应答、ED2/reflow、prompt_marks 等语义在 1.0.2 的逐条等价性：T2.3–T2.7 差分（上游调研确认机制存在，未逐条实测）。

---

## 8. 建议（移交 T0.2–T0.6 与 Phase 2，不在本轮执行）

1. **路线优先级维持 D7**：官方 1.0.2 签名 release 产物（Windows DLL+import lib / macOS XCFramework）+ 最小 in-repo 安全封装优先；`ghostty-vt-rs-sys 0.3.1` 备选；**绝不重演 build-time clone main 快照**（R2 根因）。Linux 若源构建成本过高，按 U5 记录缺席降级。
2. **把历史事故写成 PoC 反例测试**：T0.3 启动 TLS 冒烟（R1）、T2.1 回调生命周期回归（R3）。历史修复 commit（`39dbf9c6`/`6b6a449e`）的测试模式可直接移植，成本低、针对性强。
3. **Windows 分发沿用 conpty.dll 既有模式**（build.rs 复制 + 占用 rename-park + CI stage/restore），避免重造打包轮子（R4）；第三方 notices/SBOM 按 T4.4。
4. **文档准确性**：`crates/codux-terminal-core/README.md:12`、`apps/mobile/README.md:69` 的过期 libghostty 表述在 T4.4 修正；修正时保持"默认 pure-Rust alacritty、Ghostty 仅实验 feature"的准确定位（R5 的产品叙事约束）。
5. **T0.6 决策记录引用本报告**：历史根因 × 对策矩阵作为 pin/路线定案的输入之一；U1 状态可据本报告更新为"已查明（含推断标注），有条件放行"——**该更新属 T0.6/主控职责，本轮未改 design.md/tasks.md**。
6. 不提前进入 T0.2；不重做 T0.5；移动端/agent 宿主通道维持后续范围（U11/U13）。

---

## 9. 本轮真实变更与合规声明

- **唯一写入**：新增本文件 `docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/phase0-history.md`（写入前确认不存在，非覆盖）。
- 未改动：tasks.md、design.md、proposal.md、specs/、phase0-version-safety.md 及任何生产代码/依赖/构建脚本/CI；未提交、未推送、未切换分支、未安装工具、未执行构建或 PoC、未删除任何遗留物。
- 上次失败运行遗留核查见 §1.1：无已知副作用，无遗留调查产物。
- 公开网络访问仅限：上游归档仓库页确认、GitHub issue/PR 搜索（2 次）、commit→PR API（403）；未访问安全公告细节（T0.5 边界）、未复现任何漏洞、未构造攻击输入。
- 所有 1.0.2 事实均标注引用来源；所有推断均显式标注；未宣称任何已集成、已构建或已通过测试。

---

## 附录 A：证据锚点索引

**本地 Git（hash 均可 `git show` 复核；日期为 author date，+0800）**

| 锚点 | 内容 |
|---|---|
| `33c9066e`（06-12 18:10） | core Cargo：alacritty 0.25.1 → vendored libghostty-vt 0.1.1；vendored crates 引入（--diff-filter=A） |
| `c335ccd4^:crates/third_party/libghostty-vt-sys/build.rs` | GHOSTTY_COMMIT/UUCODE_URL/zig 路径/Windows 断言注释/uucode 补丁函数（1250 行） |
| `c335ccd4^:crates/third_party/libghostty-vt-sys/README.md` | "Fetches and builds ... via Zig"、GHOSTTY_SOURCE_DIR |
| `e9429a04`/`7a9960b3` | Android 动态链接/.so 定位 |
| `c6b03338` | CI zig 0.16.0 → 0.15.2（两 workflow 各 1 行） |
| `9c6b0de2`/`c97171f4`/`ba89e03b`/`187641aa`/`f196ae1a` | Windows 发布构建/uucode 补丁链 |
| `39dbf9c6`（06-14 13:39） | MinGW/MSVC CRT/TLS 启动崩溃全文（0xc0000005 __dyn_tls_init_callback） |
| `876ef68e`（06-14 14:34） | Windows 改 DLL 链接（build.rs +154） |
| `6b6a449e`（06-14 15:16） | vtable 内联→Box；userdata 生命周期修复 + move 回归测试 |
| `601cfd5c`/`2afcc0c8`/`418f94e9` | v1.8.0-prep/1.8.1/1.8.3 发布提交（ancestry 含试用期代码） |
| `db17dcc5`（06-17 23:29） | "libghostty keeps scrollback"（ESC[2J 语义） |
| `53612b15`（06-18 01:33） | 迁回 alacritty 0.26 全文；Cargo swap；编码器手工重写；ED2 调整；删除注释 "ghostty-vt ignores them" |
| `c335ccd4`（06-18 01:50） | -8680 行 vendored 删除 --stat；[patch.crates-io] 移除 |
| `b5bf0361`/`f8c97a94` | 标识改名；DLL 打包移除 + 静态链接陈述 |
| `14d36e8b`（06-18 12:49） | "every Windows build failed" 原文；CI/iOS/Android 脚手架清理 --stat |
| `9f1e5dc4`（06-18 14:42） | Release 1.9.0（ancestry 含迁移簇+清理） |
| `254d294f` | README "pure-Rust alacritty_terminal, not Ghostty VT" 修正 |
| `8dbecd4e`（11-20）/ README.md:8 | 上游归档与 fork 独立维护声明 |
| `upstream/migrate-alacritty-vt` | 迁移簇分支（已并入 main；tip 含无关 viewport revert `cf785ce7`） |
| pickaxe | desktop Cargo `-S libghostty` → 空；core Cargo `-S ghostty` → 仅 `33c9066e`/`53612b15` |

**文件锚点（当前工作区）**

- [CHANGELOG.md:450](../../../../CHANGELOG.md)（v1.9.0 迁离记载）；CHANGELOG.md:1473/1143（Swift 时代 GhosttyKit，非本次对象）
- [design.md](design.md) D7（:188-192）、U1（:263）；[tasks.md](tasks.md) T0.1（:9-14）、T0.2 依赖（:16）
- [phase0-version-safety.md](phase0-version-safety.md)（T0.5 结论，安全维度引用源）
- [headless_screen.rs](../../../../crates/codux-terminal-core/src/headless_screen.rs)（现 alacritty 引擎；`ce43407f` 首版即 alacritty）

**公开记录（本轮定点核验）**

- 上游仓库页：`https://github.com/duxweb/codux`（归档声明原文，2026-10-19）
- GitHub 搜索 API：`repo:duxweb/codux alacritty` → total_count=0；`repo:duxweb/codux ghostty` → total_count=1（PR #2，2026-04-23，Swift/AppKit 输入修复，merged，无关）
- commit→PR 关联 API：403（未核验项，见 §7.1）

**引用性已验证事实（本 Workbench PASSED 结论，未重复调查）**

- 《libghostty-vt 官方 API、PTY 边界与 Rust 集成成熟度调研》：§1（版本/ABI/stability）、§1.4（installing 平台矩阵、MSVC 静态库限制、签名 tarball）、§2（WRITE_PTY 查询应答/OSC 10/11/4）、§4（ConPTY RESIZE_PULL_SCROLLBACK）、§5（Rust 绑定矩阵、ghostty-vt-rs-sys 0.3.1、Paneflow /MT 先例）
- 《T0.5：libghostty-vt 安全修复版本核验》→ [phase0-version-safety.md](phase0-version-safety.md)：GHSA-jqr7-69mm-v35h 修复包含于 vt-1.0.2（祖先关系证明）
