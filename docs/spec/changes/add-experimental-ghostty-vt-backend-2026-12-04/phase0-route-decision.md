# T0.6 绑定路线与版本 pin 决策记录

**2026-12-06 定案。** Codux 采用路线 A，在 `codux-terminal-core` 内以手写 Rust 薄 FFI 和安全封装调用官方 libghostty-vt 1.0.2 C ABI。T1.3 与 T0.6 两项依赖均已满足，后继工作可启动 T2.1。Windows 产品测试仍待完成。

## 背景、目标与架构边界

系统 PTY 负责启动子进程、传输字节和调整终端尺寸。libghostty-vt 负责解释这些字节并维护屏幕状态。Codux 保留 ConPTY / Unix PTY，在 `HeadlessTerminalScreen` 的 worker 内选择 VT 引擎。Alacritty 是默认后端，Ghostty 是实验后端，编译 feature `ghostty-vt` 默认关闭。[架构与模块职责](design.md)

设置页通过 `terminalVtBackend` 保存新建终端的默认偏好。实例创建时检查能力，Ghostty 不可用则回退 Alacritty，保留保存值和已有会话。实时 PTY 输出经共享拦截层进入选定引擎，渲染读取现有 `TerminalScreenSnapshot`。实时查询应答经 `WRITE_PTY` 和既有 responder 写回 PTY；历史 replay 抑制应答。跨端继续使用 Codux 的快照和 keyframe 合同。[设置、数据流与恢复合同](design.md)

## 绑定路线与版本依据

| 决策项 | 依据 |
|---|---|
| 路线 A（采用） | 头文件、FFI 声明与 native 库同 pin。Linux 与 Windows 的薄 FFI 程序均已验证 feed、快照、查询应答、resize 及同线程释放。官方源包、离线依赖与签名清单有完整性记录。[Linux 路线比较及实测](phase0-linux-poc.md) · [Windows PoC](phase0-windows-poc.md) · [G14 材料核验](phase0-supply-integrity.md) |
| 路线 B（备选） | `ghostty-vt-rs-sys 0.3.1` 提供 raw FFI，仍需自建安全层。默认预编译路径使用第三方归档，Windows 无对应预编译，macOS 只覆盖 arm64。已有比较限于元数据，本地未运行 B。T0.2 要求至少一条路线取得运行证据，A 已满足。[Linux PoC §7、§14.9](phase0-linux-poc.md) |
| 版本 pin | 库 tag `vt-1.0.2`，peeled commit `573c4a21e02311ae87844af26b6a7a179f82858e`。T0.5 核验 GHSA-jqr7-69mm-v35h 的修复提交 `0af5c9e55` 是该 tag 的祖先，U6 对该公告放行。固定输入及 SHA-256 见 [Windows 路线 §2](phase0-windows-route.md) 和 [T0.5 核验记录](phase0-version-safety.md)。 |
| 迁移约束 | T0.1 的历史原因与 1.0.2 对策矩阵支持 U1 有条件放行。保留 Windows 正常启动和回调生命周期回归。若再次发现无对策的迁离根因，按 U1 提交用户决策。[T0.1 历史调查](phase0-history.md) |

## 平台路线与已有证据

- **Windows x86_64 MSVC（G4）**。在 WSL Ubuntu 中用 Zig 0.17.1 将固定的官方 1.0.2 源码及离线依赖交叉构建为 `x86_64-windows-gnu` DLL 和 COFF import library。MSVC 链接 `ghostty-vt.lib`，运行时从 exe 同目录加载 `ghostty-vt.dll`。G4 受控复现比对 PASS。一次重建耗时 385 秒，209 个导出及序号、421 个公共符号、8 项依赖、36 份头文件一致。同一 PoC 从两个工作目录运行均退出 0。DLL 有 20 字节构建标识差异。该证据覆盖库级构建、链接与功能，产品构建、打包和 PTY 回归另列后续任务。[Windows 生产路线](phase0-windows-route.md) · [MSVC 运行证据](phase0-windows-poc.md) · [G4 复现报告](phase0-windows-reproduction.md)
- **Linux x86_64（G3）**。使用官方源码及离线依赖构建，以 Zig 0.17.1 面向 `x86_64-linux-gnu.2.28` 最终链接 Rust PoC。新 PoC 的最高符号版本为 GLIBC_2.28，旧产物的 13 个 GLIBC_2.34 符号在新产物中为 0。普通功能在 Ubuntu 24.04 / glibc 2.39 运行通过。guest 缺少 Cargo 缓存、vendor 和 Linux agent 产物，禁止下载，完整 agent 离线链接尚未执行。[Linux PoC](phase0-linux-poc.md) · [Debian 10 链接基线报告](phase0-linux-debian10-linkage.md)
- **macOS arm64、x86_64（G5）**。计划使用固定版本官方 XCFramework 的静态库。签名清单已有期望哈希，本体尚未核验，双架构原生运行 0/2，签名与公证冒烟未执行。[macOS 环境与材料核查](phase0-macos-poc.md)

## 平台缺席与延后清单

用户批准以下项目在对应编码完毕后标记**待测试**。它们可随编码、Windows 测试与发布准备独立排期。用户安排环境后重启测试，取得对应目标的实测记录后再更新结果。延后期间保留历史 RED 和未执行记录，延后不构成通过或永久豁免。

| 缺口 | 待测试项 | 用户安排环境后的验证 |
|---|---|---|
| G3 / U5 | Debian 10 真实基线、完整 agent 离线链接 | 在 Debian 10 基线机或容器备齐离线依赖，完成 agent 链接、确认最终 ELF 依赖并在基线上运行。Linux 实验能力待验证期间，agent 使用 Alacritty。[G3 证据](phase0-linux-debian10-linkage.md) |
| G5 / U4、T0.4 | 可信 XCFramework、本机 arm64 与 x86_64 原生运行 | 取得固定版本归档，对照签名清单核验哈希及两种切片。两架构分别链接并运行 PoC，各自记录结果。签名与公证按原 Spec 的授权条件执行。[G5 证据](phase0-macos-poc.md) |
| G9 / T3.6 | 真实新新、新旧设备互操作 | 在隔离网络使用对应版本的真实 host 与设备，验证重连、历史安装或拒绝、ack 后实时输出，以及选区与 viewport。分别记录版本组合和结果。[本机联调与证据边界](phase3-host-proof-consumption.md) |
| G9 / T3.6 | 适用平台及 WSL 宿主覆盖 | 按 D5 的宿主与创建路径，用安排的目标环境验证 PTY 创建、复用和恢复，逐项记录实际平台、引擎及结果。G4 的 WSL 交叉构建只证明构建路线。[生命周期矩阵](phase3-lifecycle-regression.md) |

## Windows 发布条件与执行确认

用户于 2026-12-06 答复 v16 阻断问题，原文如下。

> windows环境测试完毕后即批准发布，其他环境编码完毕后标记待测试，后续我安排环境后再重启即可

发布门槛为 **Windows 环境测试完毕后即批准发布**。上述答复是条件性任务决策，不替代本人签署。T5.1 保留为实际发布执行时的独立用户确认。执行时应列明 Windows 产品测试结果、实验构建、待测试平台与回滚方式。G4 的库级 PASS 不代表 Windows 产品测试完毕。[T5.1 及回滚流程](tasks.md)

## 实现步骤与阶段依赖

1. **T2.1 可启动，交由后继工作实施。** 在默认关闭的 feature 内实现版本校验和最小安全 FFI。worker 独占 native handle，回调复制借用数据并隔离 panic，资源由配对的析构函数释放。按原任务验证 feature 开关两种构建，以及缺库、版本不符的回退。
2. **按原依赖验证产品。** T2.1 完成后再推进依赖它的适配与 T3.5。Windows 按 Spec 完成真实后端、PTY、兼容性和打包回归，记录实际后端和回退路径。T3.6、G9 及 Phase 3 整体仍开放，清单中各环境分别补测。
3. **准备发布并确认执行。** 汇总 Windows 测试结果，按 T5.1 独立确认实际发布。稳定构建关闭 feature，实验构建也以 Alacritty 为默认。转正或移除 Alacritty 另由 T5.2 决策。[实施任务](tasks.md) · [实施缺口台账](implementation-gaps.md)
