# T3.6：移动端三文件 V1 夹具迁移与安全拒绝回归

**2026-12-06：本 Work 的三文件实施及定向实际测试通过。原 r52 的 31 项 RED 全部找到对应迁移后 PASS，未修改生产代码，不关闭 T3.6/G9/Phase 3。** 本轮实跑采用现成 Flutter 3.41.9 / Dart 3.11.5 的前端编译器及 headless flutter_tester 自带的直接测试运行方式；常规 Flutter CLI 本执行通道仍有子进程启动权限限制，不把该 CLI 的失败改记为成功。

## 1. 范围及实际修改

- 绑定仍为 I:/AI/codux，先读取 Git dirty 状态、Spec 工程规则、r52 对账报告、旧 RED 索引、V1 探针和现生产消费者。未移动绑定、未重放 UNKNOWN、未触碰其他 dirty 改动。
- 仅改变三个仓内 Dart 测试文件。binding 的 _cache 注册真实活动 request，再使用完整 V1 并断言 mark/ack/cache/request 完结；原缓存 bind 与 stale bind 均保留。Home runtime 原切换测试由实际 binding 发送 term-b baseline 请求，取其活动 request，成功后继续验证 term-a retry 取消、手动触发旧 timer 不发送、两 session 清理。
- output controller 30 个原测试逐项迁移（29 RED、1 原 PASS），保留原行为语义和坏历史输入，补 23 个用例（held 遇截断丢弃、完整 chunked transfer 去重、21 个 V1 新/旧 pane 拒绝组合）。合法完整窗口显式 request、session/instance/baseline ID、geometry、长度/水位/sequence、screenData/wrappedRows；长度使用 Unicode scalar count。明确区分历史完整性与 live 水位。截断、缺前缀、缺证明、空未证明窗口、错误恢复事务/身份/几何/水位、旧 peer、缺 keyframe 等不伪造完整证明。已有 pane compare cache/screen/renderGeneration/offset，拒绝 effect 必须含具体 error、无 mark/ack，request 结束；late 已过期请求/live 不再修改画面或发 ack。完整成功含 loading=false、sessionUpdated、mark 与 ack；chunk progress 测试不提前确认。
- 没有删减原用例、没有新增 skip/ignore/suppress，没有回退消费者。仅有 synthetic 文本，不新增生产历史存储。无证据表明需修 Dart 生产接线，因此生产 Dart、Rust、wire/schema、依赖/lock、CI、native 均不改。Alacritty 默认、Ghostty 实验偏好/安全回退、系统 PTY、500/2000/200k 不变。

## 2. RED 与运行方式

原始 r52 `required.log/json`（19 PASS / 1 FAIL）及 `affected.log/json`（54 PASS / 30 FAIL）和 `red-test-index.json` 原样保留；旧日志及探针身份与 r52 final-readback 一致。修改前仓库及原工作副本三文件 SHA 相同（`fixture-migration-before.json`），故旧 RED 可对应到本轮改前输入。新尝试 `fixture-migration-red` exit 255（Flutter 工具执行 where aapt 拒绝访问），显式指定现成只读 ANDROID_HOME 后 `fixture-migration-red-sdk` exit 1（vswhere 拒绝访问），未实际运行测试；并不否认 r52 Pi 通道已跑通。保留这两条启动失败，不伪造新 RED。迁移后常规 CLI `fixture-migration-green-attempt` exit 1 同 vswhere 边界，`analyze-fixture-migration-attempt` exit 1（Dart 无法创建分析 AOT 子进程）。这些外层命令全部保留。

实际替代执行方式是从同一授权 shell 直接启动已有 SDK 的前端编译器、flutter_tester 和 analysis server，不修改 SDK、配置、ACL、不用网络或新依赖、不创建假工具。Flutter 自带 `flutter_test/lib/src/test_compat.dart` 在直接运行 test main 时用 Declarer、Invoker、LiveTest 和 Reporter 调度原测试，**不是另写 target-only probe**。该直接 reporter 不保证失败时进程非零，因此同时核对实际子进程 exit、逐条测试日志和最后的 All tests passed! 及计数，不能仅据 exit 0 判断。没有产品窗口/PTY/图形捕获/连接设备。

从工作区根可复验（所有实际 cwd 是 `target/t36-proof-reconcile/mobile`；以下脚本与同名 JSON 记录完整 argv、真实 pid、时间、exit）：

```powershell
python target/t36-proof-reconcile/fixture-migration-direct-test.py fixture-migration-rerun-output remote_terminal_output_controller_test.dart
python target/t36-proof-reconcile/fixture-migration-direct-test.py fixture-migration-rerun-binding remote_terminal_binding_coordinator_test.dart
python target/t36-proof-reconcile/fixture-migration-direct-test.py fixture-migration-rerun-home home_runtime_coordinator_test.dart
# analysis server 直接执行命令及 JSON RPC 请求顺序见 fixture-migration-final-analyze.py
# 复验前另取新的输出模式名以免覆盖本轮证据
```

直接编译器 argv 由 `dartaotruntime.exe frontend_server_aot.dart.snapshot --sdk-root <flutter_patched_sdk>/ --target=flutter --packages <package_config.json> --output-dill <new.dill> --no-link-platform <actual test path>` 组成；tester 使用编译所得 dill、相同 package_config、已有 unit_test_assets、确定性软件渲染及非交互模式、禁用 VM service。分析直接启动 `dartaotruntime.exe analysis_server_aot.dart.snapshot --client-id=dart-analyze --disable-server-feature-completion --disable-server-feature-search --disable-status-notification-debouncing --disable-silent-analysis-exceptions --sdk <dart-sdk>`，执行 analysis.setAnalysisRoots、对三个实际文件分别 analysis.getErrors、server.shutdown。第一次直接分析发现迁移 helper 缺失及 lint（`fixture-migration-direct-analyze.json/log`，server exit 0 但 diagnostics 有错误）；补 helper 和清理 lint 后实际 Analyzer 返回零诊断。初次直接三文件测试 51/12/2 通过；补保留原 truncated held/完整 chunked 等边界后最终如下。

| 真实文件 | 前端编译 exit | tester exit | reporter | 证据 (target/t36-proof-reconcile/) |
|---|---:|---:|---|---|
| remote_terminal_output_controller_test.dart | 0 | 0 | 53 passed / 0 failed | fixture-migration-final-output.json、-compile.log、-test.log |
| remote_terminal_binding_coordinator_test.dart | 0 | 0 | 12 passed / 0 failed | fixture-migration-final-binding.json、-compile.log、-test.log |
| home_runtime_coordinator_test.dart | 0 | 0 | 2 passed / 0 failed | fixture-migration-final-home.json、-compile.log、-test.log |
| 三个实际文件 Dart 分析 | — | 0 | diagnostics=[] | fixture-migration-final-analyze.json/log/stderr |

合计 **67 passed、0 failed（原三文件 44 个用例 + 新 23 个）**。这些是直接 Flutter 测试运行结果，不宣称以 flutter test CLI 合跑成功。

## 3. 31 个原失败的逐项对应

下表为原 r52 RED 名称与迁移后最终日志的逐项对应；状态只代表此处本地验证。保留原 RED 文件、不能用新增加的 23 个测试或 r52 17 探针替代该表。

| 文件 | 原 r52 RED | 本轮对应测试 | 最终 |
|---|---|---|---|
| binding | gap-free cached bind keeps live session subscription without baseline | gap-free cached bind keeps live session subscription without baseline | PASS |
| output | truncated baseline renders as the retained terminal window | truncated baseline rejects the retained terminal window | PASS |
| output | retained tail history can start from a non-zero safe offset | retained tail history with non-zero offset is rejected | PASS |
| output | historical offset after retained window is acked and ignored | historical offset after rejected retained window is ignored without ack | PASS |
| output | historical offset is acked without restarting history restore | historical offset does not restart rejected history restore | PASS |
| output | future baseline offset is acked without a fresh restore loop | future baseline offset is ignored without a fresh restore loop | PASS |
| output | live output is held until baseline is restored | live output is held without ack until proven baseline is restored | PASS |
| output | tail baseline does not replay live output it already covers | tail baseline does not replay live output it already covers | PASS |
| output | live sequence gaps render but request a baseline resync | live sequence gaps render but request a baseline resync | PASS |
| output | stale request id baseline cannot replace current terminal state | stale request id baseline cannot replace current terminal state | PASS |
| output | completed restore request allows a later explicit restore | completed restore request allows a later explicit restore | PASS |
| output | empty active baseline stays pending for retry without clearing replay | empty unproved active baseline ends recovery without clearing replay | PASS |
| output | empty refresh baseline preserves cached content | empty refresh baseline preserves cached content | PASS |
| output | full buffer request replaces cache even when recent history offset is non-zero | full buffer request with non-zero recent history offset preserves cache | PASS |
| output | tail history window renders without requesting pages | tail history window with missing prefix rejects without requesting pages | PASS |
| output | tail history window realigns live output after a sequence gap | tail history window cannot realign live output after a gap without proof | PASS |
| output | tail history window replaces visible history without paging | complete tail history window replaces visible history without paging | PASS |
| output | terminal buffer uses screen baseline for visible screen while retaining raw history | terminal buffer uses screen baseline for visible screen while retaining raw history | PASS |
| output | live output with screen keyframe updates visible screen without waiting for baseline | live output with screen keyframe waits for proven baseline | PASS |
| output | live screen keyframe completes pending baseline and ignores stale buffer | live screen keyframe cannot complete pending baseline; stale buffer ignored | PASS |
| output | tail history window with previous history does not hydrate on ui mount | tail history window with previous history does not hydrate on ui mount | PASS |
| output | tail history window updates retained history watermark | tail history window cannot regress retained history watermark | PASS |
| output | inactive tail history window updates cache without rendering to ui | inactive complete tail history window updates cache without rendering to ui | PASS |
| output | many inactive project sessions hydrate cache without ui rendering | many inactive project sessions hydrate cache without ui rendering | PASS |
| output | fast project switching keeps all remote pty sessions hydrated in cache | fast project switching keeps proved sessions hydrated and rejects truncated peers | PASS |
| output | incremental buffer at offset zero appends when cache already exists | incremental buffer at offset zero cannot append unproved history to cache | PASS |
| output | duplicate baseline is acked without replaying cached session | duplicate baseline is ignored without replaying cached session | PASS |
| output | same sequence baseline is acked without duplicating prompt text | same sequence baseline is ignored without duplicating prompt text | PASS |
| output | duplicate chunked transfer is acked before assembly without replaying cache | duplicate truncated chunked transfer is ignored without assembly or replay | PASS |
| output | stale offset from completed restore is ignored | stale offset from completed restore is ignored | PASS |
| home | switching visible session cancels the previous baseline retry | switching visible session cancels the previous baseline retry | PASS |

## 4. 身份与复用边界

FFI 二进制 `target/debug/codux_protocol_ffi.dll` 与移动副本 DLL 两次核对均为：

`c7e1998e6ce8e3af2e88593b04b5e01f490e7297f3d3d4ebd305d30796adbbe6`

符合 r52；旧 apps/mobile DLL 为 `749ad6aad3d8eea8362df8e43d1544c73aa83fa1f842d4c7da7cc22b0ce6ea41` 未改未使用。FFI loader 从测试工作目录查找本地 DLL，测试 cwd 为隔离副本。旧探针、日志和 FFI 构建材料均与 r52 final-readback 中 SHA 匹配；未重建 Rust。189 个实际 repo lib/test/plugin/assets 文件与副本逐文件匹配（0 mismatch）；r52 inventory 只改变指定三个仓内测试。此次最终测试源码身份如下，完整生产/测试/旧材料/运行 argv、结果与映射见 `target/t36-proof-reconcile/fixture-migration-final-readback.json`。

| 仓内 apps/mobile 相对路径 | SHA-256 | 工作副本 |
|---|---|---|
| test/home_runtime_coordinator_test.dart | `2b05fae9dfff90ce91f031c86bdc8eb5dfc5aa2037107d9e26b94e9c9cfaa2ac` | 相同 |
| test/remote_terminal_binding_coordinator_test.dart | `1b27bdd1c54547287a665c9f9844ac3010a198f0b50956a5489b314e5b29073d` | 相同 |
| test/remote_terminal_output_controller_test.dart | `79586e7543b7b38600b7fafd1c7fe292d7c6b27e9e8030ee6edc3f0fb193330d` | 相同 |

- 本轮实跑：三个改动文件共 67。r52 可复用未变 capability 8 项以及其他六个直接影响文件 52 项的通过证据（生产/测试身份均未变化）。按原矩阵逐用例对账：必跑两文件原 20/20（新跑 binding 12 + r52 capability 8）；直接影响八文件原 84/84（新跑 output 原 30、home 2 + r52 52），另本轮新增 output 23。以上是跨轮证据合并，不是假称原两条 flutter test CLI 已全绿合跑。
- r52 新 FFI/Home widget 的 17 项探针通过及失败提示、loading/pending 清理、25 秒晚到事件有限观察继续有效（探针与生产代码不变）；本轮没有重新运行，不能外推为真实 host/设备互操作。旧 Rust 局部日志仍有部分缺运行时源码哈希、部分缺 exit，不能升级整条 Rust 链验收。
- 三个文件的原失败 31/31 已以迁移对应实际结果解除；无发现需生产修复的 RED。完整原 Flutter CLI 进程树在当前执行环境未成功启动，直接运行完成指定文件的本地验证，不代表该 CLI 环境问题已经消除。若要求同一 CLI 合跑，请在已有可用 Pi 执行通道复验，不需新 SDK、ACL、签署或合同确认。

## 5. 仍开放的实质缺口

| 剩余缺口 | 影响及推荐补救 | 实际用户材料/条件 |
|---|---|---|
| 正式 host 完整性生成及新新/新旧端设备实测 | 本地合成证明夹具与 FFI 消费不证明实际 host 产生合法证据；在原 Spec 隔离环境进行真实 host/agent/设备互操作和长会话有限拒绝/安全重试、PTY/live/selection/viewport 验证，保持有限恢复合同与留存上限 | 既有获准可用 host/移动设备及隔离互操作环境；无需重新选择合同 |
| Windows 真实主入口重启像素与实际 pane 几何 | 已有布局/身份/PTY 功能证据保留；Disc 会话不做像素推断，需活动图形会话复用原驱动 | 活动 Windows 图形会话（例如 RDP Active），非新签署门槛 |
| T0.6/G3–G6、T2.1/T3.5、跨平台与跨后端 | 平台构建路线、Debian 10、Windows 生产路线、macOS 两架构、真实 Ghostty 集成及跨引擎兼容/性能仍依 Spec；不得以三文件通过放行 | 既有台账中各独立材料/可信构建/双架构环境及后续发布用户确认 |
| 跨进程磁盘历史 marker 旧 RED 及旧同形/500 淘汰证据 | 保留历史证据；现合同不要求新增跨进程输出历史，不开启生产历史落盘 | 无新材料；依已批准有限恢复与重启合同 |

T3.6、G9、Phase 3 保持开放。未启动真实产品/PTy/图形会话、设备或网络，未提交、推送、发布。无新增生产输出或输入落盘。主控 r52 复核段、历史 UNKNOWN、所有门槛保留。未宣称独立 verifier 已接受。
