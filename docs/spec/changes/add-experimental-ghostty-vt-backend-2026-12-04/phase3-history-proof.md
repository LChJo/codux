# T3.6：正式历史完整性证明、能力协商和有限恢复

**2026-12-06 结论：Rust 离线纵向链路已实施并定向通过；整体本 Work 部分通过。** Dart/Flutter 官方 SDK cache 权限及分析子进程阻断移动 UI 回归。本轮不是完整 T3.6/G9/Phase 3 或 Ghostty 集成/发布验收。用户已批准 `bounded-safe-history-recovery`，不再待决，不是签署。

## 1. 范围、合同与前序证据

同一 BOUND dirty 工作区，保留前序 core/runtime 原子元数据、全部既有改动、旧同形 24 行反例、line accepted-truncated 父 101、磁盘 marker 0 vs 1 RED（见 [retention §11–15](phase3-retention-boundary.md)、[生命周期](phase3-lifecycle-regression.md)）。保留 500 idle / 2000 active/export / 200000 chars、默认 Alacritty、系统 PTY/ConPTY、逻辑会话复用和设置。既有无落盘重启合同不变，不新增历史持久化、依赖、Cargo.lock、native Ghostty FFI/feature、平台构建或 CI。未启动产品、PTY、图形、跨设备网络或真实会话，未提交推送发布。

## 2. wire 与实际生产链

精确协议：[docs/protocol.md](../../../protocol.md#terminal-history-recovery-proof-v1)。v3.2 additive：

- `host.info.capabilities.terminalBuffer.historyProofVersion=1`；客户端在实际 baseline 请求（session resource subscribe / terminal.buffer）使用 `payload.historyProofVersion=1`、非空 `payload.requestId`。成功响应每 chunk 带同一 `historyProof`，请求与版本响应构成逐请求双向协商；已缓存 host.info 不授权未知证明。
- V1 proof：`version, sessionId, sessionInstanceId, requestId, baselineId, cols, rows, marginRows, marginRowsBelow, bufferEnd, bufferLength, outputSeq, primaryOriginComplete, lineLimitTruncated, charLimitTruncated`。实际 hosted 既有确定性 v5 session/AI ID 可跨 PTY 生命周期复用，因此独立增加每个 TerminalPtySession 生成一次的内存 UUID（sessionInstanceId 只用于证明，不改变原 identity）。baselineId 每次投影 UUID；requestId 为恢复代次；旧 ack cancellation 防过期事务安装。geometry 是同次 keyframe 的物理 cols/rows（V1 正式发送 plain keyframe，margin=0）；消费者核对现有 grid/wrap。viewport overscan rows 不当作物理行。独立真实布局代次和实际 viewport 事件尚需后继实测。
- origin true、line/char 截断均显式 false 才有候选资格；origin false 表示未证，含保守失效，不能反推真实淘汰；null/缺失 export 是未知，不等于未截断；V1 不证明 alt/raw。原有 hasPrevious/truncated/bufferEnd/outputSeq 语义不借用，flush count 非绝对行 ID。
- runtime `PendingTerminalBaseline::queue/finish` 保留原 output_commit 边界，一次 raw tail + 唯一 worker reply，锁外等待；`TerminalBaselineSnapshot::into_history_window` 由 desktop host 与 agent host 共用，将同次 screen/export 和 raw 水位投影至 wire；sequence 仍按原安全规则先取。 `protect_terminal_history` 在正式 `terminal_buffer_payloads` 前门控。逐 chunk 核对同一 proof/request/snapshot、offset/count、重复一致和总字符数，screen/wrap 仅第一 chunk。
- 新 host 对未知/旧请求返回非渲染失败：`terminal.output` buffer，`baselineFailed=true`、`baselineError`、空 data、无 screenData；已协商时可附失败 proof（false/null 与缺失可区分），绝不可安装。旧 offset 历史无法安全区分分页与恢复，也拒绝，避免退回不受保护历史路径。非历史 live-only/list/create/input/resize 不门控；恢复失败后冻结该 pane 不明 live 衔接以保原画面，不封禁其他会话。
- Desktop 正式 `ControllerInner::route → TerminalRecovery::accept → RuntimeTerminalBaseline → drain_pending_output/apply_verified_hosted_baseline → apply_hosted_baseline`：proof/分块/事务验证先于候选 ack 转发；模型验证本地 geometry、实例/水位、旧前缀、容量/饱和和隐藏 primary，先验证独立候选，再原 screen 安装；失败使用既有用户可见 title，不改变原历史/选择/滚动，不给成功 ack。保留两个尝试的有界重试、原 live/ack 及 replay 无输入应答。
- Mobile 正式 C ABI `codux_output_router_accept → FfiOutputRouter → RemoteTerminalOutputRouter::install_proven_history → RemotePtySession::install_proven_history`：先核对 proof/请求/分块及 held raw interval，再校验位置 primary prefix（normal 还比较 cells/wrap）、本地 geometry、容量、实例/水位；成功才改 screen/cache 并保持阅读位置。失败无 markBufferReceived/ack、旧画面保持且不放出未知 live。Dart 发送 V1 request、识别 historyRecoveryFailed、停止 loading/retry 并 toast；去除无限 heartbeat，保留既有有限超时 budget，明确失败后不因 stale viewport/gap 自动循环；新 bind/connection 可发起新事务。Dart 运行未验收。

## 3. 双向组合与实际覆盖

| 组合 | 当前隔离证据及限界 |
|---|---|
| 新新 | 同次原子 runtime projection + host gate/生产 serializer → desktop controller/parser/ack & 独立实际模型；mobile FFI 真 JSON ABI → core candidate；可信正常正例可恢复、按 raw 水位衔接 live（不是同一个真实设备会话） |
| 新 host/旧 client | 无 V1 请求模拟进入正式 gate/serializer；显式 failure、无 data/keyframe，不发送可误装载历史。旧 client 自己的失败 UI、旧 retry/live 不承诺 |
| 旧 host/新 client | 旧形无 proof serializer 进入实际 desktop recovery 和 mobile FFI；拒绝，无成功 ack，新 pane 不装载；相关晚到旧请求不安装 |
| 旧旧 | legacy serializer + 保留的 legacy router 模拟，旧形仍接受，其残留风险不变，非已部署旧二进制互操作 |

core/runtime 真实 600→500 淘汰扩2000、独立 line/char、clear/reflow、alt/raw 未知、同形窗口、锁外回复、无输入应答；桌面模型缺失/false/geometry/instance mismatch，确认前后 snapshot、primary history、selection/scroll/anchor 不变，正常正例；FFI 四组合、乱序 chunk、旧 request、held/live、冲突 proof、旧 cache/screen 完全不变且无成功 effect，未知新 pane 不装载。原 Unix host 的 keyframe 断言保留为内部 projection 校验，新增正式 wire 拒绝断言；本轮不启动它们的 PTY。真实产品/移动 UI/跨设备/全平台不能由这些结果外推。

## 4. 文件清单

- `crates/codux-protocol/src/lib.rs` schema/validate/protect/serializer、`docs/protocol.md`。
- `crates/codux-runtime-live/src/terminal_pty/{session.rs,tests/baseline_integrity.rs}`。
- desktop host `apps/desktop/runtime/src/remote/host/{mod.rs,terminal_buffer.rs,terminal_state.rs,terminal_dispatch.rs,tests/{mod.rs,terminal_buffer.rs,terminal_viewport.rs,terminal_input.rs}}`；agent `apps/agent/src/terminals.rs`。
- desktop controller `apps/desktop/runtime/src/remote/controller.rs`、`runtime_terminal.rs`；model `apps/desktop/src/terminal/{model.rs,tests/output_protocol.rs,tests/pty_binding.rs}`。
- mobile Rust `crates/codux-protocol-ffi/src/output_router_exports.rs`（协议 FFI，不是 Ghostty FFI）、`crates/codux-terminal-core/src/{remote_output_router.rs,remote_pty.rs}`；Dart `apps/mobile/lib/services/{remote_capabilities.dart,remote_protocol.dart,remote_terminal_binding_coordinator.dart,remote_terminal_output_controller.dart}`、`screens/home/{home_controller.dart,state/{terminal.dart,protocol.dart,transport.dart}}`、`apps/mobile/test/{remote_capabilities_test.dart,remote_terminal_binding_coordinator_test.dart}`。
- Spec 本报告、retention §16、G9 原位、design D8、新 requirement/scenarios。未调整阶段勾选。

## 5. 实际命令与证据

Windows 现有工具链；所有 Cargo 命令均带 `--locked --offline`。日志 `target/t36-history-proof-*.log`（本报告相对 `../../../../target/`），退出码文件 `target/t36-history-proof-exits.txt`。初次 cargo PATH 未包含现有工具链，补入 %USERPROFILE%/.cargo/bin 后运行。失败记录保留，无新增 ignore/skip。

| 实际命令（均含 --locked --offline） | exit | 结果 / 日志后缀 |
|---|---:|---|
| cargo test -p codux-protocol history_proof | 101 | RED 缺 proof API，red.log |
| cargo test -p codux-protocol | 0 | 17 passed，protocol-final.log |
| cargo test -p codux-runtime-live --lib wire_proof_preserves_origin | 101 | RED 缺 history_proof，runtime-red.log |
| cargo test -p codux-runtime-live --lib baseline_integrity_tests | 0 | 8→9→10 passed，runtime-green.log、runtime-final.log、runtime-epoch.log |
| cargo test -p codux-runtime --lib terminal_output_recovery_rejects_unknown_history_before_ack | 101 | 行为 RED：无 proof 被接受，controller-red.log |
| cargo test -p codux-runtime --lib terminal_output_recovery | 0 | 7→8 passed，controller-green.log、controller-final.log |
| cargo test -p codux --bin codux hosted_verified_history | 101 | RED 缺 verified install API，model-red.log |
| 同命令 | 0 | 1 passed；加强 selection/anchor 后 1，model-green.log、selection-final.log |
| cargo test -p codux --bin codux terminal::tests::output_protocol:: | 0 | 21 passed，model-final.log |
| cargo test -p codux --bin codux terminal::tests::pty_binding:: | 0 | 9 passed，binding-final.log |
| cargo test -p codux-protocol-ffi mobile_history_proof | 101 | 行为 RED：legacy 被 FFI 接受，mobile-red.log |
| 同命令 | 0 | 1 passed，mobile-green.log |
| cargo test -p codux-protocol-ffi --lib | 0 | 12 passed 含真实 ABI 夹具四组合，mobile-final.log |
| cargo test -p codux-terminal-core --lib | 0 | 152 passed，core-final.log |
| cargo test -p codux-runtime --lib terminal_history_proof_missing_session_returns_explicit_failure | 0 | 1 passed，真实 host send/captured envelope 无 PTY，host-final.log |
| cargo test -p codux-runtime --lib terminal_input_capabilities_only_advertised_by_supporting_desktop_host | 0 | 1 passed，host-capability.log |
| cargo check -p codux --bin codux | 0 | 默认 feature-off，feature-off-final.log、feature-off-epoch.log |
| cargo check -p codux-agent --bin codux-agent | 0 | agent-final.log、agent-epoch.log |

Dart/Flutter：`flutter test --no-pub test/remote_capabilities_test.dart test/remote_terminal_binding_coordinator_test.dart` 长时间无输出，取消 exit 1（dart-red.log 0 bytes，不冒称测试 RED）。直接现有 `dart.exe flutter_tools.snapshot --no-version-check test --no-pub test/remote_capabilities_test.dart --reporter expanded` exit 1：SDK 外部 `C:/Users/Bry/scoop/apps/flutter/current/bin/cache/lockfile` 无法打开（dart-capability.log）。直接 `dart.exe analyze --no-fatal-warnings <changed Dart files>` exit 1：启动 SDK dartaotruntime.exe 分析器拒绝访问（dart-analyze.log）。`dart.exe format --output=none <10 Dart files>` exit 0，仅语法解析（dart-parse.log），非 typecheck/test。未改 ACL、下载安装或用仓内旧 DLL 冒充新版。相关旧 Dart mock 成功夹具仍可能依赖无 proof 旧形，后续须用合法 V1 夹具复验并修复，不放宽新消费者、不删除旧负例。

Spec 结构校验（Python 检查 first delta heading、每条 requirement 描述/至少一个四级 Scenario）exit 0，11 requirements，spec-validation.log。Cargo.lock SHA-256 288fddfebdc2f8227e9c1d75901634f7860a96428636d1ad3e644201833dd254 未变。

## 6. 剩余缺口与释放条件

- 需要可写且已缓存的 Flutter SDK 及现有分析器/Flutter tester 可启动的授权环境、当前 FFI binary，运行移动新增和直接影响回归、合法 V1 fixture；再按 Spec 真实隔离新新/新旧设备/PTY/live/重连与实际 selection/geometry/UI 验证。无需再签署有限恢复合同。
- 旧旧残留风险；证明绑定实际内存实例/事务，不是绝对行身份、无限期设备身份或整体验收。独立 viewport resize 和新旧实际布局代次需验证。真正超留存缺失数据不可制造；500→2000 不恢复证明；clear/reflow 保守拒绝、alt/raw 未证拒绝。若另要求窗口外成功，才需用户确认数据来源/行身份/reflow/资源取舍。现合同不改变内存或持久化。
- 已有限通过的真实入口 split/双项目/跨进程布局身份恢复保留；重启断开会话的像素/实际几何仍未验，不重跑独立已通过项。其他平台/跨引擎/跨设备/WSL、T0.6、T2.1/T3.5、G3–G6、Phase2/4/5 及发布门槛仍保持，T3.6/G9/Phase3 不关闭。

## 7. 2026-12-06 中断对账与移动直接补验增量

以[中断对账报告](phase3-history-proof-reconciliation.md)为本轮证据与限制的完整说明。原 Work 正文为 watchdog timeout / sideEffectState UNKNOWN，不能依据外层 COMPLETED/PASSED 或本报告开头的阶段性表述认定正式恢复整体完成。本轮保留全部既有源码/测试/锁文件和旧 RED；无旧 Dart/Cargo 编译/测试 owner 存活，无进程强杀，无产品/PTY/真实网络启动。

- **旧日志核定**：34 项日志/exit 身份及 UTF-16 解码见 `target/t36-proof-reconcile/old-log-summary.json`。最终 controller 修改在 06:23:28 UTC，较早 controller-final 的8项不能代表最终 held-batch；应参看 held-green 的9项及 feature-off-held。mobile-final 内容为12 passed，但旧 exits 摘要无此项，不补造原exit。旧日志无运行时源hash，复用限于局部历史结果。
- **环境已释放**：当前 Pi 的 Flutter3.41.9/Dart3.11.5、analysis server、tester 实际可用。SDK/Pub及189个相同项目输入文件复制至 `target/t36-proof-reconcile/`；仅副本package_config重定位。未改外部SDK/Pub、ACL/设置，未下载或pub get；无需用户另提供环境或签署。
- **当前 FFI**：仅 `cargo build --locked --offline -p codux-protocol-ffi --lib --message-format=json-render-diagnostics`，exit0、features=[]。测试DLL SHA256 `c7e1998e6ce8e3af2e88593b04b5e01f490e7297f3d3d4ebd305d30796adbbe6`，不使用旧仓内DLL。
- **移动功能有限通过**：两个target内验收探针最终合跑 **17 passed / 0 failed，exit0**（`proof-combined-final.log/json`）。合法V1经实际binding/FFI安装并成功ack，cached重绑走live；实际Home新旧pane的missing/false/mismatch/显式拒绝均停止loading/retry、显示失败，旧cache/screen保留，新pane不装未知历史，失败无成功mark/ack。5轮晚到旧request/live gap/stale viewport、累计25秒测试时钟不产生新baseline循环。仅fake transport/Flutter widget/真实FFI数据层，不是设备/像素/host互操作证明。
- **实际类型检查**：8个修改生产Dart、home part入口、原直接测试及2个探针的 `dart analyze` 最终 **exit0 / No issues found**（`analyze-final2.log/json`）；首次探针编译、观测边界和lint RED亦保留。
- **原测试仍未全绿**：必跑两文件 **19 passed / 1 failed，exit1**；output controller等8个直接影响文件 **54 passed / 30 failed，exit1**（`required` / `affected`日志及`red-test-index.json`）。失败位于binding 1、output controller29、home runtime1，旧形无proof成功fixture/旧截断与ack断言需按合同迁移。不能把17个补充GREEN覆盖31个RED。
- **未修代码的边界**：本轮职责为验收/回归，不直接修改代码；仅修正target内观察夹具，未迁移仓内3个测试或修改生产Dart。该用户交付项仍缺，下一实施应迁移合法V1正例、保留拒绝负例并重跑相关测试/analyze，不放宽消费者。未证实需要Rust/协议扩张修复，无需新增用户决策。

本轮完成对账和有限功能补验但有缺口，T3.6/G9/Phase3与Ghostty/发布均不关闭；既有平台、真实产品、重启像素/实际几何和旧RED保持原状态。

## 8. 2026-12-06 r53 后继：真实 host 生成到消费端本地分段补证

详见 [host→消费专项报告](phase3-host-proof-consumption.md)，证据根 `target/t36-host-proof-20261206/`。前序三文件迁移67 PASS/0 FAIL及r52的17探针保持原身份；本次不重跑旧UNKNOWN、产品main或平台矩阵，不更改仓内生产/测试代码。

- 全新真实Windows NoProfile shell/ConPTY输出，经生产`baseline_snapshot → into_history_window → protect_terminal_history → terminal_buffer_payloads → send_terminal_data`捕获4块完整V1：同session/instance/request/baseline，80×24、end54；正式host live推进end75/seq1。真实resize至100×28/generation2后origin=false、显式baselineFailed，符合安全优先合同；proof不含独立layout epoch，V1不使用overscan viewport。
- 实跑host1、desktop controller2、独立实际model1项Rust用例；同批成功envelope到mobile binding/真实FFI/Dart20项、Home负例widget3项，均通过，两个新入口analysis零诊断。成功marker与live各一次、重复不重放；缺失/false/不匹配/旧未知能力与失效事务安全拒绝，旧画面/cache/selection保护；Home负例仅改绑当前request，25秒测试时钟无恢复循环/成功ack。扰动来源和所有观察器RED/0-tests/未完成日志明确保留。
- 当前FFI精确复用`c7e1998e…`，host-observer为`d45f6580…`；478原输入不变、600源码/插件副本对账通过，新增观察模块只在target副本。受控shell/wrapper各exit0，manager正式收尾；Job关闭前total4/active0/terminated0、四个本次PID原身份均消失，独立verify exit0。未新增生产输入/输出落盘，不改500/2000/200k、Alacritty默认、Ghostty实验feature门或系统PTY。
- **本层边界**：host直接生产send函数，不是网络dispatcher/授权请求往返；desktop controller ack门与model为分段实跑，不称产品同次事件循环联动；非零阅读anchor、更多resize竞争及真实新新/新旧设备互操作未验。后继本地联动补验不需新签署/权限，设备/图形/平台材料仍按原台账条件。未确证需生产修复的合同缺陷；整体完成但保留缺口，T3.6/G9/Phase3及Ghostty集成/发布仍开放。
