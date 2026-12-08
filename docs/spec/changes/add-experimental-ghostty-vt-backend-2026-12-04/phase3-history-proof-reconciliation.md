# T3.6：中断产物对账与移动历史证明直接回归

**2026-12-06，结论：完成对账及有限功能补验，仍有缺口；仓内直接回归未通过。** 当前 Pi 通道的离线 SDK、分析器、Flutter tester 均实际可用，不能继续将上一通道的权限失败作为本轮阻断。新增的 17 项验收探针通过，修改模块实际 analyze 无问题；原有必跑/直接影响测试分别为 **19 passed / 1 failed**、**54 passed / 30 failed**。不得把探针通过替代原测试的 31 个 RED。

旧 r51 的外层 COMPLETED/PASSED 与正文 watchdog timeout、`sideEffectState=UNKNOWN` 并存。已回读原结果正文；64 个 artifact、报告或文件存在均不证明正式恢复整体通过。本轮不修改其 Work/recovery ordinal，不原样重放大范围实现。

## 1. 范围、身份与中断状态

- BOUND 工作区 `I:/AI/codux`，HEAD `fe7606f8`，原有大量 dirty 改动全部保留。开始及结束使用 Git 只读检查；未提交、推送、发布。
- 原始证据根：`target/t36-proof-reconcile/`。`inventory-before.json` 保存相关 Dart、Rust、旧日志、锁文件的 SHA-256、字节数及 UTC mtime；`old-log-summary.json` 保存 34 项旧日志/exit 文件的身份与解码后结果，`old-t36-history-proof-*.txt` 为 UTF-16 日志的只读解码副本，未覆盖原日志。
- `process-before.json` / `process-after.json`：CIM 查询镜像、命令行、PID/PPID、创建时间。开始未发现 dart/dartaotruntime/flutter_tester/cargo/rustc；现有 Codux 主进程 PID70852 与 wrapper 属于早已存在的用户会话，未触碰。旧日志没有足够的旧测试 PID 身份，因此没有按旧 PID 或名字杀进程；不存在可识别仍写本交付的旧测试 owner。无存活旧工具进程，故无相应活动文件句柄可追查；不是全机句柄审计。
- 第一次只读 CIM 命令因 shell 对 `$_` 展开而失败/超时；随后正确单引号命令 exit 0，未据失败输出采取进程操作。本轮测试/分析/编译均在 2–32 秒内退出，无超时，无清理/强杀工具子进程。
- `source-readback.json`：对账快照内原文件内容 **0 项变化**，测试工作副本与原 `apps/mobile/{lib,test,plugin,assets}` 的 **189 个文件哈希匹配，0 不匹配**。最终验证另见 `final-readback.json`。仓内旧 DLL 未覆盖。

## 2. 代码、旧命令与日志对应性

以下时间均为 **2026-12-06 UTC**，不是测试运行时抓取的原始源哈希。完整 SHA 与各文件时间以 inventory 为准。旧日志只有完成时间、编译/测试结果和部分命令回显，不能建立密码学意义的“当时源内容”证明；本轮将其作为局部历史运行证据复用，不宣称当前整个 Rust 链已最终验收。

| 当前文件/范围 | 当前最终修改时间、SHA 前缀 | 对应旧日志及结果 | 复用边界 |
|---|---|---|---|
| `crates/codux-protocol/src/lib.rs` | 06:09:35，`1c6f1c96ee849a44` | protocol-final 06:11:11；17 passed；exits 中 exit 0 | V1 schema/serializer/gate 局部历史证据 |
| core `remote_output_router.rs` / `remote_pty.rs` | 06:03:44 / 06:08:04，`7211d93926ab6fd6` / `9532a90bba28c6e1` | core-final 06:11:17；152 passed；exit 0 | 原有 core 行为；不代替 Dart 消费 |
| FFI `output_router_exports.rs` | 06:10:40，`2d35fc8fd57a50a2` | mobile-final 06:10:51；12 passed | 内容明确成功，但旧 exits 文件**没有 mobile-final 项**，不补造原退出码；本轮重建真实 DLL 并直接经 Dart 调用 |
| runtime `session.rs` / `tests/baseline_integrity.rs` | 06:16:44，`400eeb2f330d7e6f` / `1b6f5ed2d49b4a8c` | runtime-epoch 06:16:59；10 passed；exit 0 | 不用较早 runtime-final 的 9 项代替最终实例证明变更 |
| desktop `remote/controller.rs` | 06:23:28，`f5e7a787afb2f956` | **held-green 06:23:59：9 passed**；feature-off-held 06:24:24 编译完成 | controller-final 06:12 的 8 项早于最终改动，不用于最终 held-batch；这两个 held 日志未列入旧 exits 摘要，只记录日志内容成功 |
| desktop model / `tests/output_protocol.rs` | 06:08:04 / 06:13:23，`57b14ca1b4823426` / `4c409495c60c060d` | model-final 06:13:41，21 passed；selection-final 06:17:45，1 passed；exit 均 0 | 局部模型/selection；非设备像素或真实互操作 |
| host `terminal_buffer.rs` / agent `terminals.rs` | 06:09:35，`4a10a63ad1e03857` / `aec252b54113701f` | host-final 06:15:50，1 passed；host-capability 06:18:18，1 passed；agent-epoch 06:18:44 完成 | host-final 未列旧 exits；capability/agent-epoch exit 0。真实 host 缺失会话、能力与编译，不是 PTY 重连 |

Rust 本轮**只构建直接所需 `codux-protocol-ffi --lib`**，没有重跑已知局部成功 Rust 测试或产品/PTY 矩阵。具体依赖编译身份见 `build-ffi2.log`：protocol/core/remote-transport fresh=true，FFI fresh=false，features=[]。更晚且无源身份的检查不能外推为所有历史场景的再验收。

移动最终代码与旧 Dart 证据：

| 文件（均在 `apps/mobile/`） | UTC mtime | SHA-256 前缀 |
|---|---|---|
| `lib/services/remote_capabilities.dart` | 06:07:02 | `23d51600fd8a62d0` |
| `lib/services/remote_protocol.dart` | 06:07:02 | `bc8436ef4c6af22a` |
| `lib/services/remote_terminal_binding_coordinator.dart` | 06:13:23 | `b61610608a2a97cb` |
| `lib/services/remote_terminal_output_controller.dart` | 06:07:02 | `245cc6fd8aae5fe3` |
| `lib/screens/home/home_controller.dart` | 06:14:09 | `ec553a12cbdba1b5` |
| `lib/screens/home/state/terminal.dart` | 06:13:23 | `d891b7e50b18a3e6` |
| `lib/screens/home/state/protocol.dart` | 06:13:23 | `ec3a1f139d6db2cd` |
| `lib/screens/home/state/transport.dart` | 06:13:23 | `a0e42573b2ca5c89` |
| `test/remote_capabilities_test.dart` | 06:05:34 | `c92a9a4b625fac8d` |
| `test/remote_terminal_binding_coordinator_test.dart` | 06:13:23 | `24428e719536f516` |

旧 dart-red 06:05:42 为 0 bytes，不是零失败；旧 analyze 06:14:00 在 home_controller 最终修改前且明确子进程拒绝访问；旧 parse 06:14:09 只是语法/format。旧 Flutter lockfile 失败也不构成类型检查或测试。本轮不复用它们作为移动 GREEN。

## 3. 当前 SDK、离线材料与写入边界

- 只读来源 `C:/Users/Bry/scoop/apps/flutter/current`：Flutter **3.41.9**、Dart **3.11.5**；现成 tester、analysis AOT snapshot、全部 115 个锁定 package 引用及 package graph 存在。
- SDK 所需 `bin/`、`packages/` 的实体文件副本位于证据根 `flutter/`，未复制 mingit/downloads/web SDK，不使用 junction/symlink。所引用 Pub 包实体副本位于 `pub-cache/`；沿用锁定版本，不运行 pub get、不联网补齐、不改 pubspec/lock。
- 为将 Flutter 生成文件全部留在 target，使用 **`target/t36-proof-reconcile/mobile/` 的逐文件哈希相同工作副本**，而非在原 `apps/mobile` 创建 build/cache。仅工作副本 package_config 的绝对 SDK/Pub 地址改指本地副本，项目和插件相对路径不变；已有 package_graph 原样复制。不是在原移动目录直接执行，等价性限于上述代码/测试输入，非真实设备构建。
- 所有 Flutter/Dart 进程的 `FLUTTER_ROOT`、`PUB_CACHE`、HOME/USERPROFILE、APPDATA/LOCALAPPDATA、TEMP/TMP 指向本轮 target 子目录，analytics 被禁用。`run.py` 保存每次完整 argv/cwd/start/PID/elapsed/exit，等待上限 120 秒；FFI 构建上限 180 秒。外部 SDK/Pub 只读，无下载、更新、ACL/系统/凭据修改。
- Rust 使用既有 `C:/Users/Bry/.cargo` / `.rustup` 工具链与离线缓存，输出在仓内 `target/debug`，TEMP 仍在本轮 target；未修改工具链默认设置。未声称进行全机文件写入 trace。
- 本轮离线 `cargo build --locked --offline -p codux-protocol-ffi --lib --message-format=json-render-diagnostics` exit 0。新 DLL 和测试工作目录副本 SHA-256 均为 **`c7e1998e6ce8e3af2e88593b04b5e01f490e7297f3d3d4ebd305d30796adbbe6`**，旧 `apps/mobile/codux_protocol_ffi.dll` 为 `749ad6aad3d8eea8…`。未使用旧 DLL 冒充新链路。见 `ffi-identity.json`。
- 源码、仓内测试、协议、依赖/lock、CI 未改。新增写入为 target 内离线副本/缓存/探针/日志、所需 FFI 构建输出，以及本报告和两个指定文档增量。只有合成 `ready`/`late` 数据；没有新增生产输出/输入历史持久化。

## 4. 实际命令、RED 与最终结果

下表日志及 JSON 均相对证据根。Flutter 命令统一前缀为本轮副本的 `dart.exe flutter_tools.snapshot --no-version-check test --no-pub --reporter expanded`，不是旧 SDK wrapper。完整参数以同名 JSON 为准，退出码为**实际子命令**，不是 Python 驱动自身退出码。

| 命令/范围 | exit | 实际结果、证据 |
|---|---:|---|
| 初次 capability test | 1 | `initial.log/json`：工作副本缺 package_graph，补复制现存 graph 后释放；不是产品 RED |
| 初次 FFI build | 1 | `build-ffi.log/json`：隔离 USERPROFILE 后 rustup 找不到默认配置；显式指向已有 RUSTUP_HOME/CARGO_HOME 后释放，未下载/改设置 |
| FFI build（上述 locked/offline 命令） | 0 | `build-ffi2.log/json`，16.69s 编译完成，features=[] |
| capability 单文件 | 0 | `capabilities.log/json`，8 passed |
| capability + binding 必跑两文件 | **1** | `required.log/json`，**19 passed / 1 failed** |
| output controller、protocol service、subscription、retry、viewport、home runtime、connection sync、transport 八文件 | **1** | `affected.log/json`，**54 passed / 30 failed**；均为本地测试/fake transport，无真实网络 |
| `dart analyze` 修改模块及原直接测试（12 个入口，含 home_page part library） | 0 | `analyze.log/json`，No issues found |
| 初次补充探针 | 1 | `proof-probes.log/json`：探针 Object? payload 未转 Map，测试加载失败，保留 |
| 第二次补充探针 | 1 | `proof-probes2.log/json`：8 passed / 5 failed，探针误将 bind 创建的空白 screen 当成历史安装、旧端错误提示预期字符串不符；修正观测边界/预期而非生产代码 |
| 补充第一组 | 0 | `proof-final.log/json`，13 passed |
| 补充实际已有 pane UI 组 | 0 | `existing-ui.log/json`，4 passed |
| 扩展 analyze（包含新探针）初次 | 2 | `analyze-final.log/json`，8 个 copied helper 可选参数未使用警告、2 个多余 import；只清理 target 探针，无 suppress/ignore |
| 同范围最终 analyze（14 入口） | **0** | `analyze-final2.log/json`，No issues found |
| 两个补充探针最终合跑 | **0** | `proof-combined-final.log/json`，**17 passed / 0 failed**，8 秒内退出 |

原测试失败索引 `red-test-index.json`：

1. binding 1 项：`gap-free cached bind keeps live session subscription without baseline`，line169 预期 false、实际 true；其 `_cache` 发送无 proof、无 request 的旧形 baseline，未建立 cache。
2. output controller 29 项：大量 `_terminalBuffer` 成功夹具缺少 V1/事务/keyframe；部分旧断言要求接受截断或未证明历史、为 held/stale 发 ack，与有限拒绝合同不符。**不能批量补 true proof 或回退旧消费者使其变绿**；仅完整窗口的正例应迁移到合法 V1，其余需保留并改为明确拒绝断言。
3. home runtime 1 项：line114 预期 pending null、实际 term-b；所用旧 baseline 未被接受，不能据此直接认定真实成功恢复后仍无限 loading。

按本轮上位“验收/回归，不直接改代码”职责，**未修改仓内三个测试文件或生产代码**。用户任务中“修复旧成功 mock/最小 Dart 接线”部分未执行，记录为交付缺口，不伪称修复完成。已提供隔离 V1 夹具验证方向，下一实施 Work 可据此迁移；无需新增用户授权、环境或合同选择。

## 5. 标准与逐项运行证据

补充探针源位于工作副本 `test/proof_acceptance_test.dart`、`test/proof_existing_ui_test.dart`，经实际 Flutter tester 和本轮新 FFI DLL；没有给生产代码加测试 seam。

| 验收点 | 结论与对应证据 |
|---|---|
| V1 正常窗口可恢复，非一律拒绝 | PASS（夹具层）：第一组第1项，生产 binding 发送 V1+request → Dart facade → 新 FFI 安装 `ready`，mark/ack、cache/screen 成功、request 完结，再 bind 走 cached live。第二组4项均先从实际 Home 发出的 baseline 请求取得 request，再匹配实际 grid 返回合法 V1，cache 成功且真实发送 ack |
| missing/false/不匹配/显式不支持，旧 pane 不清空 | PASS（facade + Home widget 层）：第一组8个新/旧 pane 组合拒绝无 mark/ack；第二组4项在成功后的 actual viewport-owner-refresh 请求中拒绝，前后 screen ANSI/data 和 cache 相同，loading false、pending null、失败文字可见 |
| 新 pane 不安装未知历史 | PASS（facade + Home widget 层）：第一组新 pane 四负例与4个 Home widget，cache 仍 null；空白 grid 分配不是历史安装。没有为旧端凭文本推测对齐 |
| 不产生成功 mark/ack | PASS（本地 effects/wire 观察）：四负例 effect 不含 mark/ack；新 pane outbound ack=0；旧 pane failure 前后 outbound ack 计数不增，成功阶段则确实大于0 |
| loading/retry 终结，明确失败 | PASS（实际 Home 的 protocol→output effects→retry/UI）：8个 widget 均 loading false、pendingSessionId null、失败 Text 存在；不是仅测试自造 effects handler |
| 晚到旧 request/viewport/gap 不无限自动重试 | PASS（有限观察窗口）：每个 widget 5轮注入旧请求、晚到live/gap、stale viewport，累计25秒 Flutter 测试时钟；baseline订阅计数不增、ack不增、cache保持。不是无限时长或真实网络证明 |
| 旧 peer 不支持 | PASS（模拟）：旧 host 无 proof 拒绝 + baselineFailed 显式拒绝；通用错误为 `Host rejected terminal history recovery`。不是部署旧二进制/设备互操作 |
| 实际 analyze/typecheck | PASS：`analyze-final2` exit0，涵盖8个修改生产Dart、home part入口、原直接测试及两探针；无忽略/跳过 |
| 原必跑及直接回归全绿、旧成功mock迁移 | **未通过/未完成**：`required` exit1、`affected` exit1，31 RED保留；没有用17个补充成功覆盖失败 |
| 中断证据与写入边界核定 | 有限完成：inventory、old-log-summary、process前后、source/final-readback；旧日志缺运行时源hash/部分exit，明确不升级为整体正式恢复通过 |
| `FILE_EXISTS` 指定报告 / `BODY_PRESENT` | 本报告创建并回读；最终 `final-readback.json` 记录存在、非空与文档SHA，最终答复提供结果 |

Widget 测试使用原测试的 fake transport 方法，不启动真实产品、PTY、图形捕获、远程/私网/跨设备网络。观测的是实际 Dart Home consumer、widget 属性与文字、FFI屏幕数据，不是设备像素、原生 Android/iOS 或真实 host 重连。proof fixture 声明完整性的内容为本地合成窗口，不证明所有 host 能产生正确证明。

## 6. 未关闭、最小补救与门槛

- **当前直接缺口不是 SDK/权限/依赖缺失**：该 Pi 通道已离线跑通；完整材料均已具备，不再要求用户提供新的 SDK、ACL 或签署。
- 下一有限实施：迁移上列3个仓内测试的旧成功fixture/旧语义断言，保留负例；复用本轮真实新DLL/离线SDK，重跑受改动测试与 analyze。若进一步发现生产缺陷，再精确修复/补测，不能放宽证明消费者。本轮未证实需要扩张Rust/协议修复。
- 原Rust日志无运行时源哈希且部分缺原exit的证据完整性限制仍保留；本轮不为补“全绿”启动无关矩阵。真实新新/新旧设备、PTY历史重连、长会话/选择/独立resize等仍需原Spec指定隔离环境；本轮widget不能替代。
- 已通过的真实 Windows 入口、split/双项目、跨进程布局/身份子范围原样保留，不重跑；重启像素/实际几何仍未验。旧同形窗口、500淘汰、磁盘marker0/预期1的RED均保留。
- `bounded-safe-history-recovery` 已批准，不是待签署。500/2000/200k、无新增历史落盘、系统PTY/ConPTY、Alacritty默认、保存偏好/会话复用不变。未接Ghostty native/feature、未改依赖/lock/CI/平台构建。
- **T3.6/G9/Phase3仍开放**；T0.6/G3–G6/T2.1/T3.5、其他平台/跨引擎/真实互操作及发布用户确认门槛不变。本轮不构成Ghostty集成/发布放行，也不声称独立verifier已接受。


## 7. 后继实施（2026-12-06）

已完成 [三文件 V1 夹具迁移与安全拒绝回归](phase3-history-proof-fixture-migration.md)：实际仓内测试修改、原 31 RED 对应全部 PASS、最终直接 Flutter 运行 67 PASS/0 FAIL、实际 Dart 分析零诊断，未改变生产代码。旧原始 RED 及本报告历史结论保留；常规 CLI 子进程启动限制与直接运行方式分别记录，其他已通过证据按身份复用，T3.6/G9/Phase 3 和真实 host/设备、图形及平台/发布门槛仍开放。
