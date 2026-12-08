# Phase 1 实施记录：Alacritty 引擎抽象（T1.1 / T1.2）

> 日期：2026-12-04（用户授权日期）。范围：Codux 工作区 `I:/AI/codux`，本地 Windows x86_64 MSVC 普通功能测试。
> 判定：**T1.1、T1.2 本地任务验收通过；T1.3 独立全量回归未执行、未勾选。T0.6 仍不放行。** 此记录不是双后端产品验收或发布批准。

## 1. 用户决策与门槛

2026-12-04 用户明确“批准 Phase 1 先行”：解除 T1.1 对 T0.6 的原先依赖，仅允许纯 Alacritty 引擎抽象重构与正常功能回归。该决策不等于批准 Linux 实验后端缺席、Windows 固定生产构建路线、macOS 缺席、Ghostty 版本 pin 定案或实验发布。

- `T1.1 → T1.2 → T1.3`；T1.2 依赖 T1.1、T1.3 依赖 T1.2，验收命令及平台门槛不降级。
- `G3/G4/G5 → T0.6` 仍阻塞；候选路线 A（官方 C ABI + Rust 薄 FFI）+ `vt-1.0.2` 仍是候选；T2.1 原依赖 `T1.3、T0.6` 不变。
- Phase 3 各任务原依赖不变：T3.1←T1.3，T3.2←T3.1，T3.3←T3.2，T3.4←T3.1/T1.2（Ghostty 实际生效另需 Phase 2），T3.5←T3.4/T2.1，T3.6←T3.4。
- Phase 4/5 既有技术及用户决策门槛不变；T5.1 须另行明确用户确认，T5.2 仍须用户拍板。
- [tasks.md](tasks.md) 只勾选 T1.1/T1.2；[design.md](design.md)、[proposal.md](proposal.md) 同步历史 Spec 状态与用户决策；[implementation-gaps.md](implementation-gaps.md) 更新 G6/G7、阻塞链及阶段结论；[行为规范](specs/terminal-vt-backend/spec.md) 内容不改。

Phase 0 历史报告和 PoC 产物均不重跑、不覆盖。保留 [Linux](phase0-linux-poc.md)、[Windows](phase0-windows-poc.md)、[macOS](phase0-macos-poc.md)、[供应链](phase0-supply-integrity.md) 的已知证据和限制。

## 2. T1.1 实际结构

```text
HeadlessTerminalScreen
  └─ TerminalScreenEngine（mpsc Sender；原 facade / command / request 合同）
      └─ codux-terminal-screen worker thread
          └─ TerminalScreenWorker
              ├─ Box<dyn VtEngine> → AlacrittyEngine
              │   Term<HeadlessEventProxy> / AlacrittyConfig / Processor
              │   event queue / title / responder / event_sink
              └─ 共享 OSC 133/1337 拦截、prompt marks、图片和快照装饰
```

- `VtEngine` 是 `headless_screen.rs` 内私有、可对象分发的 trait，不含 Send/Sync 约束；worker 的 spawn 闭包内部构造 `AlacrittyEngine` 和 `Box<dyn VtEngine>`，worker 线程独占并运行至命令 channel 断开，退出时在该线程销毁。未引入 unsafe Send/Sync。
- `AlacrittyEngine` 承担原 term/parser/config、event drain、title、color/size query、输入模式、resize、scrollback、选择、清屏、可见网格、快照与 parsed-history 等具体操作。映射、编码与原 Alacritty 算法保持。trait 方法仅来自现有 worker 命令与共享拦截层所需操作，无 native handle、通用 FFI 或未来功能扩张。
- worker 保留原命令队列、reply channel、连续 resize 合并、原子 seek/恢复 offset、visible keyframe 切屏/清网格顺序、64 KiB facade 分块与 live/replay 区分。引擎 `advance` 可以在一个 feed 内按拦截位置分段，只有整个 feed 完毕才 `finish_feed` 并按 live/replay 合同处理事件；replay 仍更新 title，但不应答、不发 transient events。
- OSC 133/1337 的 carry、识别、预算、行锚定与图片生命周期留在共享 worker。通过引擎的尺寸、绝对 buffer cursor 坐标与模式取得所需状态；每次快照（含 overscan 临时快照）装饰 prompt marks/images 后再组合，保持原先的快照时序。Clear 在同一线程内重置具体引擎（保留 responder、event sink 和已有查询配色合同）并清空拦截状态。
- 原有公开 DTO、事件、命令 enum、消费者接口均未改。代码核对未发现 worker 直接访问 Alacritty term/parser/type；原公开和 crate 可见方法签名集合保留（28 项），新增三个公开 facade 方法；快照 DTO 区段与 command enum 区段逐字符一致。未新增 ignore/skip。

## 3. T1.2 构造与回退合同

`VtBackendKind` 由 crate 根导出，派生 Copy、Default、Serialize/Deserialize 等；默认 Alacritty，serde 名称严格为 `"alacritty"` / `"ghostty"`。

| 请求 | 实际 | `backend_fallback_reason()` |
|---|---|---|
| `new` / `new_with_responder` | Alacritty | None |
| `new_with_backend(Alacritty, ...)` | Alacritty | None |
| `new_with_backend(Ghostty, ...)` | Alacritty | Some("backend-unavailable") |

新方法签名按 D1：`new_with_backend(kind, cols, rows, scrollback, responder) -> Self`、`backend_kind(&self) -> VtBackendKind`、`backend_fallback_reason(&self) -> Option<String>`。Phase 1 仅有 Alacritty 实际引擎，构造时即可确定实际后端及原因，在接受任何 live/replay 命令前完成选择；worker 在自身线程创建该引擎。不存在先运行 Ghostty 再回退、重复 feed/应答、设置写回或热切换。偏好值按值传入，实例报告与 caller 偏好分离。暂不添加 `ghostty-vt` feature 占位（没有 native 代码需要 gating），不引入库、依赖或构建脚本；Phase 2 才落地真实能力门及 native 初始化。

## 4. 测试驱动执行记录（实际本地输出）

环境：已安装的 `stable-x86_64-pc-windows-msvc` 目录加入当前 PowerShell 进程 PATH（不改变系统配置）；`cargo 1.97.0 (c980f4866 2026-06-30)`、`rustc 1.97.0 (2d8144b78 2026-07-07)`。使用现有依赖，`CARGO_NET_OFFLINE=true`，命令使用 `--locked --offline`，没有下载或安装。

| 时点 | 实际命令（从工作区根执行） | 退出状态与输出 |
|---|---|---|
| 旧实现基线（未改源码） | `cargo test -p codux-terminal-core --locked --offline` | 0；138 passed, 0 failed, 0 ignored, 0 measured, 0 filtered out；doc-tests 0；构建 14.49 s，单测 0.03 s |
| 表征测试 red（旧实现，采集固定期望） | `cargo test -p codux-terminal-core --locked --offline legacy_screen_snapshot_baseline_and_responder_contract -- --nocapture` | 101；0 passed, 1 failed, 0 ignored, 138 filtered out；断言打印实际历史/快照/应答 JSON。将旧实现真实输出固定为夹具 |
| 表征测试 green（旧实现） | `cargo test -p codux-terminal-core --locked --offline legacy_screen_snapshot_baseline_and_responder_contract` | 0；1 passed, 0 failed, 0 ignored, 138 filtered out |
| T1.1 初次编译 | `cargo test -p codux-terminal-core --locked --offline` | 101；机械移动时重复定义（E0428 等），未运行测试；在本轮修正后重新运行 |
| T1.1 green | `cargo test -p codux-terminal-core --locked --offline` | 0；139 passed, 0 failed, 0 ignored, 0 measured, 0 filtered out；doc-tests 0；构建 4.81 s |
| T1.2 red（选择接口测试先于实现） | `cargo test -p codux-terminal-core --locked --offline vt_backend_defaults_and_serde_names` | 101；编译失败，E0425/E0433/E0599：缺少枚举和新构造/诊断接口，符合新增行为的 red |
| T1.2 green | `cargo test -p codux-terminal-core --locked --offline` | 0；142 passed, 0 failed, 0 ignored, 0 measured, 0 filtered out；doc-tests 0；构建 4.14 s |
| 格式初查 | `rustfmt --edition 2024 --config skip_children=true --check`（以下三份改动 .rs 文件） | 1；仅新改动的排版差异，已修正 |
| 定向格式化及复查 | `rustfmt --edition 2024 --config skip_children=true [--check] crates/codux-terminal-core/src/headless_screen.rs crates/codux-terminal-core/src/lib.rs crates/codux-terminal-core/src/tests.rs` | 格式化退出 0，复查退出 0；未递归格式化其他模块 |
| 编译检查 | `cargo check -p codux-terminal-core --locked --offline` | 0；Finished dev profile in 3.33 s |
| 最终回归（格式化后） | `cargo test -p codux-terminal-core --locked --offline --quiet` | 0；142 passed, 0 failed, 0 ignored, 0 measured, 0 filtered out；doc-tests 0；单测 0.03 s |
| diff 检查 | `git --no-optional-locks diff --check` | 0；仅 Git LF/CRLF 工作区提示，无空白错误 |
| 依赖检查 | `git --no-optional-locks diff --exit-code -- Cargo.lock Cargo.toml crates/codux-terminal-core/Cargo.toml` | 0，无差异。Cargo.lock SHA256：288FDDFEBDC2F8227E9C1D75901634F7860A96428636D1AD3E644201833DD254 |
| 源码/阶段门槛回读 | 本地 Python 只读比较 HEAD、工作区文件和 tasks.md | 0；28 个既有公开/crate 可见方法签名保留、DTO/command 区段不变、worker 无具体类型访问、29 个任务中仅 T1.1/T1.2 勾选、T1.3/T2.1/T3.x 依赖核对通过 |

最终测试摘要原文：

```text
running 142 tests
test result: ok. 142 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
FINAL_TEST_EXIT=0
FMT_CHECK_EXIT=0
CHECK_EXIT=0
MANIFEST_DIFF_EXIT=0
```

## 5. 普通功能覆盖与等价性证据

| 新增测试 | 验证内容 |
|---|---|
| `legacy_screen_snapshot_baseline_and_responder_contract` | 重构前真实输出固定到 `crates/codux-terminal-core/tests/fixtures/phase1_legacy_screen.json`：15 个序列化快照字段（cells/style、cursor、mode、title、wrapped rows、prompt mark、历史/offset 等）；精确 keyframe 85 字节、parsed baseline 44 字节、CPR 6 字节；replay 的查询不应答。旧实现和两阶段改后均通过同一夹具。DTO 比较按 JSON 值，字符串及应答字节精确一致；不主张所有输入穷尽差分。 |
| `vt_backend_defaults_and_serde_names` | enum 默认和两个规定 serde 名称/往返 |
| `legacy_constructors_use_alacritty_without_fallback` | 两旧构造和显式 Alacritty 的实际后端、无回退原因、普通渲染快照一致 |
| `unavailable_ghostty_falls_back_before_processing_without_rewriting_preference` | 构造诊断、空初始 screen、无构造应答；普通 replay 不应答不发事件，与显式 Alacritty 快照一致；live CPR 精确应答一次、BEL 一次；保存偏好值仍序列化为 ghostty、实例诊断不变（此处仅 core 偏好值，不是尚未实施的 settings.json 接线测试） |

现有 138 项全保留，特别包括：标题、SGR 4:x/58、OSC 8、宽字符、kitty mode、OSC 133 跨 chunk、OSC 1337 普通 inline 图片、replay/query color、事件、alt-screen/keyframe/resize、clear_keep_prompt、scroll/offset/overscan、parsed baseline/历史预算、remote output router 基线恢复等普通功能覆盖。新增 4 项；headless 内嵌测试计数 39→40，crate 根 tests.rs 77→80。不增加 ignore/skip。实际快照 fixture 与原合同源码比对提供有限但可执行的行为等价证据；T1.3 负责更广的独立回归。

## 6. 未验证项与继续门槛

- **T1.3（未执行，独立 Work）**：`cargo test -p codux-terminal-core -p codux-terminal-pty -p codux-runtime-live --lib`、`cargo test -p codux --lib`、`cargo run -p codux-agent -- smoke pty`；需要现有本地可信依赖和工具链，在获准的 Windows 及 macOS 原生环境各一轮。当前仅验证 Windows terminal-core，未启动 WSL/缺席环境或外部 CI；未验证 macOS、真实 PTY、桌面或 agent 全链路。
- **G3 / U5**：Debian 10 基线真实运行仍未执行；需获准真实基线环境或独立用户接受 Linux 实验后端缺席。现存 glibc 线索不等同运行通过。
- **G4 / U3**：Windows 原生 PoC 已有证据，但生产构建/分发路线未最终确认；需可信实际官方 zip（并核验运行）或用户另行明确确认固定本地可复现源码路线。
- **G5 / U4**：macOS 原生普通功能 0/2；需获准 Apple Silicon 和 Intel、SDK/linker/Rust、实际可信 XCFramework，签名公证须另行授权。
- **G6 / T0.6**：未定案；保持候选 A + vt-1.0.2，不降低 T2.1、Phase 4 或实验发布门槛。
- **Phase 2–5**：未启动；无 Ghostty native、设置持久化/UI、跨引擎/跨平台兼容性、性能、包或发布证据。Phase 5 另行用户确认；用户此次批准仅限 Phase 1。

## 7. 文件、diff 与回滚范围

起始 `git --no-optional-locks status --short`：仅已有未跟踪 Spec 目录，已跟踪文件无改动。结束状态：已跟踪修改仅如下三份（git diff --stat：831 insertions / 582 deletions，主要为原方法移动）；额外新增普通功能表征夹具一份，Spec 目录内按授权同步 4 份既有文档并新增本报告。

| 路径（仓库相对） | 性质 |
|---|---|
| `crates/codux-terminal-core/src/headless_screen.rs` | 私有引擎抽象、worker 共享拦截、facade API、表征测试 |
| `crates/codux-terminal-core/src/lib.rs` | 仅导出 VtBackendKind |
| `crates/codux-terminal-core/src/tests.rs` | 3 项 T1.2 普通功能测试 |
| `crates/codux-terminal-core/tests/fixtures/phase1_legacy_screen.json` | 重构前固定表征数据 |
| 本目录 `tasks.md`、`proposal.md`、`design.md`、`implementation-gaps.md` | 仅阶段授权/依赖/状态及缺口同步 |
| 本目录 `phase1-implementation.md` | 本实施报告 |

未改系统 PTY、协议/wire、GPUI、设置、remote/mobile/agent 生产路径、Cargo 清单/lockfile、CI、Phase 0 报告/PoC 产物；未执行漏洞复现、攻击型输入、下载、安装、跨平台启动、外部 CI、签名、公证、发布、提交或推送。已有 .harness 组件级模型仍描述 terminal-core 使用 Alacritty、无进程启动，内部私有拆分不改变该组件或关系；未修改其模型文件，不声称 HarnessL3 同步证明。

回滚（如另行要求）：只反向撤销上述三份源码中的本轮代码/测试变更及新增夹具，并将四份文档的本轮授权/执行状态变更恢复或记录撤回决定。本报告保留实际执行证据。不得覆盖既有 Spec/Phase 0 文件、用户其他改动或通过 destructive git 操作恢复。当前未执行回滚或 Git 提交。
