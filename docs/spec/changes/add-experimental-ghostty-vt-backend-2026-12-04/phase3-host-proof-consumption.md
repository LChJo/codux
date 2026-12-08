# T3.6：真实 host 历史证明到消费端及 live/resize 补证

**最新有限补验（2026-12-06，§7）：部分通过，移动 widget 成功恢复的 selection 保护实测失败。桌面实际 model/ack 同次提交与非零阅读锚点通过；不关闭 T3.6/G9/Phase 3，不放行 Ghostty 集成或发布。**

**前轮 r54（以下 §1–§6 为历史证据）：本地、分段 headless 纵向子范围通过；整体完成但保留缺口。不是独立审查签署。**

本轮新增证据不是手填成功 proof：一次全新 Windows ConPTY/受控 NoProfile shell 的实际输出，经生产 host 原子 baseline、完整性 gate、分块 serializer 和正式 send，被 CapturingTransport 捕获。相同响应分别进入现行 desktop controller/独立真实 model、mobile binding→真实协议 FFI/Dart。没有修改仓内生产代码或仓内测试，没有修复生产缺陷；所有观察代码和源码副本仅在 `target/`。

证据根：[`target/t36-host-proof-20261206/`](../../../../target/t36-host-proof-20261206/)。主要结构化回读：[verification.json](../../../../target/t36-host-proof-20261206/verification.json)，独立 `verify.py` 实跑 exit **0**。本报告只判定下列实际覆盖；前序 r53 的 67 PASS/0 FAIL、r52 的 17 探针、旧31 RED、r51 watchdog/UNKNOWN、磁盘 marker 0/预期1 均保留原身份和边界。

## 1. 前置、安全边界与实际链路

- 绑定 `I:/AI/codux`，HEAD `fe7606f8` 加全部既有 dirty 改动，不等于仅 HEAD 构建。开始/结束 Git 只读检查，478 个相关原输入前后 SHA-256 零变化（`source-before.json` / `verification.json`）。没有回滚、提交、推送、安装、下载、pub get、CI、签名公证或发布。
- 只读复用指定报告、旧隔离根的 `wrapper.cs` / `owned.py` 和既有离线 SDK/Pub/FFI；不运行旧驱动、不向旧 PID/HWND 发操作、不重放 UNKNOWN。新根开始没有本次观察二进制/PTY；工作记录没有另一个同目标活动 Work。未全机扫描进程命令行、窗口内容或文件句柄，不把此局部确认称作系统级 owner 审计。
- 启动前实际核查 `session.rs::spawn`、`environment.rs`、`codux-terminal-pty::build_interactive_login_shell_command`：TerminalManager 无 AI supervisor；shell 指定未知名根内 wrapper，command 空，因此无 PowerShell 自动 hook 参数；runtime root 为根内空路径。terminal environment 读合成 HOME 下候选 dotenv，正式 PTY `clear_env=true`。host 构造使用根内 support 和显式 AI DB 路径，不启动 main/远程监听/索引扫描。
- `setup_fixture.py` 创建完整替换环境（`environment.json`）：HOME/USERPROFILE/APPDATA/LOCALAPPDATA/TEMP/TMP、XDG、ProgramData/PUBLIC、Git 配置均根内，PATH 仅 System32，无真实 token/provider/用户配置继承。进程路径及祖先检查无 reparse；合成 project 是本地空目录，不执行 Git。wrapper 拒绝参数或不匹配 cwd，再清空环境，仅启动固定 System32 PowerShell `-NoLogo -NoProfile -NonInteractive -EncodedCommand <shell.ps1固定脚本>`。
- shell 输出 `T36-HOST-BASE-63d47`，等待根内 `go-live` 后输出 `T36-HOST-LIVE-8e293`，再等待 `go-exit` 后 exit 0；有65秒上限，无任意命令输入、AI CLI、WSL、凭据或真实账户。父测试的 PTY input capture 为 **bytes=0/history=[]**。根内合成 envelope/raw 证据不构成生产终端历史持久化。
- `run_host.py` CreateProcess suspended → 自有 Job kill-on-close/no-breakaway → resume，只查询该 Job 的 PID 和已知 PID 的 creation/exe/PPID。正式 CapturingTransport 只收内存 bytes，不开 socket，不使用产品 main/GPU/设备。未作全机网络/syscall trace；环境替换与 Job 不是 OS 沙箱。

实际生产段：

```text
真实 NoProfile shell → ConPTY → TerminalPtySession output_commit/worker
 → RemoteHostRuntime::send_terminal_buffer
 → baseline_snapshot → into_history_window → protect_terminal_history
 → terminal_buffer_payloads → send_terminal_data → CapturingTransport 完整 envelope
 ├─ ControllerInner::route → TerminalRecovery::accept → 实际 RuntimeTerminalBaseline candidate
 │    └─ 独立 desktop TerminalModel::apply_verified_hosted_baseline → 后续真实 live bytes
 └─ RemoteTerminalBindingCoordinator / RemoteTerminalOutputController
      → codux_output_router_accept 实际 DLL → core router / RemotePtySession
```

**接缝边界**：host 测试直接调用生产 `send_terminal_buffer`，请求 options 来自既有测试 helper，未验网络授权/dispatcher 的完整请求往返。mobile binding 发出的 V1/request 与捕获一致，但没有 transport 回送 host；成功 envelope 内容未改。desktop controller 的 ack 门先以观察器 `Ok(())` 释放 held，独立 model 再安装该 controller 实际输出 candidate；不是产品 `drain_pending_output` 和 model 同一次回调联动。只新增 cfg(test) 观察模块于副本，不向生产加入绕过逻辑。

## 2. 同次响应及 resize 的实际关联

| 项 | 实际值 / 原始证据 |
|---|---|
| 源 session | `t36-real-host-63d47`，合成 project；`source-readback.json`、shell/wrapper proof |
| request | `t36-request-initial`；mobile binding 记录相同 request、historyProofVersion=1 |
| instance | `3bf837c4-69ed-43f6-adff-0cc28b675760`，由真实 session 创建 |
| baseline | `c7e39a63-a61d-47e0-87c3-2d159158ccfd`，由 host 生成 |
| chunk snapshot | `6a7e5f25-07bd-4978-99aa-fa66c9bf8a64`；4块，offset 0/23/46/69 |
| 完整性 | origin=true，line/char truncated=false；四块 proof 相同；history ANSI 80 chars，非 raw 长度 |
| baseline 几何/水位 | 80×24，marginRows/marginRowsBelow=0，outputSeq=0，raw bufferEnd=54；`baseline-envelopes.json` |
| live | 正式 host flush，outputSeq=1，raw bufferEnd=75，data=`T36-HOST-LIVE-8e293\r\n`；`live-envelopes.json` |
| 初始 viewport | owner=desktop，generation=0，80×24；`viewport-before.json` |
| 实际 resize | 正式 claim/resize_viewport 后 owner=remote:device-1，generation=2，100×28；`viewport-resized.json`、session summary 同尺寸 |
| resize 后响应 | request=`t36-request-resized`，baseline=`55cbd43e-c1e3-4452-a1f0-b0140e8b809a`；同 instance，100×28，origin=false、baselineFailed=true、data空/无screenData；`resized-envelopes.json` |

resize/reflow 的保守 origin 失效是已批准有限恢复的合法拒绝，不是缺数据时强行恢复成功。V1 请求正式路径不使用 overscan viewport；这里的 rows 是实际 PTY/screen 行，不把滚动历史或 overscan 当物理尺寸。viewport generation **不在 proof 内，不宣称存在独立 layout epoch**。晚到旧 request、已取消 candidate gate 与旧几何分别在消费者定向拒绝。

## 3. 标准与运行证据逐项对应

| 标准/受影响需求 | 实际检查、结果 | 证据（均相对证据根） |
|---|---|---|
| 真实 host 生成，不手填成功 proof；implement-spec | **1 PASS**：真实 PTY完整短历史、4块正式 send、正式 live、旧/未知能力失败、实际 resize | `host-test.log`、`host-run.json`、`host-result.json`、5组 `*-envelopes.json`/`*-host-response.json` |
| desktop 正式 recovery/controller | **2 PASS**：乱序 chunk、held 在 ack 前不释放，释放后 live 恰一次、重复忽略；缺失/false/session/水位扰动无成功 ack；实际 host 旧/未知/resize 失败；过期 request 和 superseded candidate closure 不执行、late live不越过未确认事务 | `controller-run.json`、`t36_captured_host_controller*.log`、`controller-candidate.json` |
| desktop 实际 model 安装/保护；bounded-safe-history-recovery | **1 PASS**：安装上述 candidate，base/live marker 各一次；缺失/false/几何/实例/水位扰动拒绝，旧 snapshot/primary history/selection/text 不变；100×28 新模型不装80×24旧baseline；无输入应答 | `desktop-model-run.json`、`desktop-model-test.log`、`desktop-model-readback.json` |
| mobile 实际 FFI/Dart/binding | **20 PASS/0 FAIL**：原始成功四块逆序、held live、成功 mark一次/ack两次、offset75/seq1、marker各一次，duplicate无重放；新/旧pane拒绝、cache/screen/renderGeneration/bufferOffset/displayOffset不变、无成功mark/ack、恢复request结束；实际旧/未知/resize失败与late事务/旧几何 | `mobile-run.json`、`mobile-test.log`、`mobile-success-readback.json`、`mobile-negative-*.json` |
| mobile Home 失败反馈/有界退出 | **3 PASS/0 FAIL**：实际host旧/未知/resize失败响应，仅负例requestID改绑到widget当前事务；loading=false、pending=null、cache=null、可见失败；5轮late baseline/live/stale viewport、25秒测试时钟不增baseline请求，无ack | `mobile-home-run.json`、`mobile-home-test.log`、`home-*-readback.json` |
| 类型检查 | 实际 analysis server exit0，两个新测试入口 diagnostics=[] | `host-proof-analyze.json/log` |
| source/副本/产物及清理 | **回读 exit0**，478原输入不变，600源码/插件副本对账通过（3文件仅原文后追加测试模块）；四个自有PID原身份消失，Job active0/terminated0；capture→candidate逐值相同，FFI副本与当前DLL相同 | `source-before.json`、`verification.json`、`verify.py/log` |
| BODY_PRESENT / FILE_EXISTS | 本报告非空且实际存在；最终文档回读另存 | `document-readback.json` |

累计是 **4个 Rust 定向用例 + 20个 Dart/FFI用例 + 3个 Home widget用例**，不是重跑67项或完整平台矩阵。Home是fake transport/headless widget，FFI是真DLL，不是移动设备、像素或实际旧二进制互操作。

### 负例来源与观察器 RED

- host旧能力缺省及未知99请求真实进入生产gate生成失败，**不是运行旧client二进制**。resize origin=false也为host真实生成，无扰动。
- 其余负例由同批真实响应复制后删除proof，或修改 origin/session/watermark/instance/单块baselineId。mobile负例将 payload/proof requestId 一起改为 `negative-request` 以建立新事务；Home负例仅将二者改为widget实际生成request。原始成功 envelope 不覆盖；负例文件及源码完整保留。controller/model各自校验其负责的层，不宣称每种异常都能在每层单独识别。
- 首轮mobile **16 PASS/4 FAIL**（tester自身exit0）：观察器错误要求所有chunk进度loading都false；二轮改为必须存在loading=false又失败，因为立即失败只给 `historyRecoveryFailed`，Home才清loading。最终检查进度不得晚于失败、request终结、无mark/ack；并新增实际Home三项验证loading/retry。两轮RED保留为 `mobile-attempt1/2-*`，未放宽生产消费者。
- Home初次compile254（非const协议值误用const），修正target测试；再一次tester exit0却只有首条日志、未完成，**不计PASS**（`home-attempt2-*`）。补全测试运行环境 `FLUTTER_TEST=true` 后三个实际用例全部结束并通过；没有改SDK/ACL。
- desktop初次观察编译/执行虽exit0，却编译了原入口，精确过滤得到 **0 tests**；`desktop-attempt1-*`保留且不计通过。修正target编译器入口指向副本后，实际新用例 **1 passed**。这不是产品RED。
- runtime副本初编译失败：相对资源路径未保留、观察器误要求非Serialize类型序列化；通过保留目录形状/只读复制资源、观察字段投影修正。`observer-compile-attempt1.*`保留，未改生产逻辑。

## 4. 构建、精确命令与身份

全部Cargo调用均 `--locked --offline`。已有缓存/toolchain，不下载；只直接编译/执行指定observer，不运行未知测试集合。构建时沿用已有编译器环境，TEMP/TMP根内；**运行PTY时另用完整替换环境，不继承构建环境**。

| 命令（仓库根） | 实际exit / 解释 |
|---|---|
| `python -B target/t36-host-proof-20261206/prepare.py` | wrapper exit0，内层首Cargo101：`--lib --tests`多target冲突；保留attempt1。第二内层Cargo101：test profile已提供--test，显式重复。没有将两者计为成功构建 |
| `python -B …/prepare_desktop.py` | wrapper0，内层`cargo rustc --locked --offline -p codux --bin codux --profile test -vv -- --test -C debuginfo=0`101：同一重复--test。保留命令及完整Cargo输出 |
| `python -B …/setup_fixture.py` | 0；内层现有.NET csc离线wrapper编译0，完整argv见`wrapper-build.json` |
| `python -B …/build_observer.py` / `…/build_observer.py controller` | 最终rustc compile各0；从Cargo实际输出提取同一依赖图/原生link路径，去重复--test、redirect源码/输出/增量到新根；`observer-compile.json` / `controller-compile.json`记录完整argv及每个extern的SHA |
| `python -B …/run_host.py > …/host-drive.log 2>&1` | **0**；内层仅`host-observer.exe remote::host::tests::t36_host_probe::t36_real_host_proof_capture --exact --nocapture --test-threads=1`，exit0 |
| `python -B …/run_controller.py` | **0**；内层两个`remote::controller::t36_capture_tests::<name> --exact --nocapture --test-threads=1`各exit0；完整名称在JSON |
| `python -B …/build_desktop.py desktop` | 最终rustc compile0，完整argv/extern SHA在`desktop-compile.json` |
| `bin/desktop.exe terminal::tests::output_protocol::t36_capture_tests::t36_actual_controller_candidate_model_install_live_and_safety --exact --nocapture --test-threads=1` | **0，实际1 passed**，cwd=`…/project`，环境=`environment.json`；`desktop-model-run.json`记录绝对命令 |
| `python -B …/run_mobile.py` / `…/run_mobile.py home` | 最终两组compile/test各0；实际reporter为20/3 PASS，不只看tester exit0 |
| `python -B …/analyze.py` | 最终analysis server0，diagnostics=[]；初4个unused-import warning另存`analyze-attempt1-*` |
| `python -B …/verify.py > …/verify.log 2>&1` | **0**；只做原始证据/身份/结果回读，不启动PTY/产品/设备 |

`…`均为`target/t36-host-proof-20261206`。所有精确绝对argv、cwd、PID、exit在相应JSON；机器长命令不靠本表缩写复现。Flutter实际使用已有前端 `dartaotruntime frontend_server_aot.dart.snapshot --sdk-root …/flutter_patched_sdk/ --target=flutter --packages …/package_config.json --output-dill <root内> --no-link-platform <test>`，然后直接 `flutter_tester --disable-vm-service … --non-interactive … <dill>`。SDK/Pub从旧离线根只读引用，mobile源码/插件/资源与DLL复制新根；未改旧SDK/Pub或外部ACL。本轮未重试常规Flutter CLI，前序CLI失败仍保留，**不称CLI合跑成功**。

SHA-256（完整外部依赖、测试、capture日志身份另见JSON）：

| 源/产物 | SHA-256 |
|---|---|
| Cargo.lock | `288fddfebdc2f8227e9c1d75901634f7860a96428636d1ad3e644201833dd254` |
| host terminal_buffer.rs | `4a10a63ad1e0385781cfa3382548016851340af3f4da9053db406ef732ffc10b` |
| controller.rs | `f5e7a787afb2f9565727f16b6cb6fd68cd86ef7e0175e87f2e078b58d7725df1` |
| desktop model.rs | `57b14ca1b48234269855ffc9f8cf341c4b29212b80f539b29eb6547c9c6f87d7` |
| runtime-live session.rs | `400eeb2f330d7e6f5a93a7ade1fdfb079478f38f92c4c31210c836cfc983c8f1` |
| protocol lib.rs | `1c6f1c96ee849a44cb26724ed2c08599414c9033b5dfe79bf3dbbc527377540f` |
| host-observer.exe | `d45f65807273601940c292d5060cfb001fcaebf7fa45f8d0aa0c555b88c45b76` |
| controller.exe | `d1c01f7efb2332687faa88fce3096bfecba49f20897e8c3325decdb8c35d5701` |
| desktop.exe（测试harness，非产品main） | `599901a8d63c9009d5f5db73a4633de1d9796fd5839bab1168cfe086f3b5e1ec` |
| 实际 mobile协议FFI DLL（当前/新副本一致） | `c7e1998e6ce8e3af2e88593b04b5e01f490e7297f3d3d4ebd305d30796adbbe6` |

FFI精确复用r52/r53的当前DLL，不重建或使用apps/mobile旧DLL；相关原源码哈希未变。Alacritty实际source-readback为`[(Alacritty, None)]`，观察编译无smoke-loopback/Ghostty feature。默认Alacritty、Ghostty实验及feature门、设置、系统PTY、500/2000/200k留存均未改。

## 5. 自有清理与未观察边界

`host-run.json`记录本次PID/creation/exe/PPID：observer **116204** → bundled OpenConsole **102060**、wrapper **13976** → NoProfile shell **68704**。shell/wrapper各自写出exit0，测试再等待300ms后调用正式`TerminalManager::kill_if_present`收尾（该API名称含kill，不能据此声称没有任何kill调用）。Job关闭前 total4/active0/terminated0，驱动无`forced-cleanup`，测试harness自然exit0；四个原身份在驱动及最终独立回读均不存在。**自然shell/wrapper完成有单独退出记录；不把失败强杀当作自然成功，也不宣称做了syscall级无kill审计。** 后续controller/model/编译器/tester/analysis均记录exit；无待清理的本次PTY/窗口、无旧PID操作。

## 6. 尚未证明的范围与推荐补救

| 需求/缺口 | 当前证据与影响 | 推荐补救 / 真正用户条件 |
|---|---|---|
| implement-spec：完整桌面消费事件循环/ack应用 | controller真实candidate和独立model都通过，但不是同次产品回调；未跑`drain_pending_output`全联动、网络dispatcher/授权链 | 可继续本地headless将实际model接入同一候选ack回调；不需新签署/权限，不用本轮分段证据冒充完整main |
| bounded-safe-history-recovery：阅读位置、长会话、所有resize竞争 | 本轮短完整历史；mobile displayOffset保持为当前值（0），desktop selection/primary不变；不证明非零阅读anchor、多个并发resize、超留存成功 | 后继用新合成有滚动短会话补非零anchor/更多竞争；缺失数据仍允许拒绝，不改留存/不新增落盘；本地补验无新增用户决定 |
| 实际新新/新旧设备互操作 | CapturingTransport及widget不含真实设备/旧二进制；未知版本请求是协议模拟 | 按原Spec获准host/设备与隔离互操作环境；无需再次确认有限恢复合同 |
| restart-recovery-contract / 重启像素和实际双pane几何 | 复用前序结构/身份恢复及旧marker RED；本次无产品main/GPU/磁盘恢复 | 独立像素/几何补验需要活动可观测Windows图形会话；不新增输出/输入历史持久化 |
| 跨平台/跨引擎/WSL、G3–G6/T0.6/T2.1/T3.5/Phase2/4/5及发布 | 本轮只Windows本机Alacritty feature-off、系统PTY，无实际Ghostty | 保留原台账的Debian10、Windows生产路线、macOS双架构及其他材料/设备/路线决策；发布仍需Spec用户确认，本次不授权 |

**前轮未确证违反当前合同的生产缺陷，未做生产最小修复或顺带重构。** 前轮只补“真实host生成→现行消费者分段接受/拒绝与live/resize”的局部事实；其余独立缺口不阻断本次本地补证，也不因本次结果被关闭。

## 7. r54 后继：实际提交、held-live 与非零阅读位置（2026-12-06，部分通过／selection RED）

### 7.1 范围、身份与复用

新证据根 [`target/t36-commit-anchor-20261206/`](../../../../target/t36-commit-anchor-20261206/)，结构化核验 [`verification.json`](../../../../target/t36-commit-anchor-20261206/verification.json)。本次不是全面复验、独立审查或发布；未修改生产代码或仓内测试。前轮原始成功 envelope、r51 UNKNOWN、31 个旧 RED、磁盘 marker 0/预期1 保留原身份；没有运行旧驱动或操作旧 PID/HWND。

- HEAD `fe7606f8` 加既有 dirty 工作树。`preflight.json` 与最终核验确认 **478 个 r54 原输入哈希不变、111 个 r54 顶层证据/脚本哈希不变**，当前桌面直接 extern 逐项 SHA 不变。新副本 600 项核对：原文完全相同，或只在允许的 5 个文件末尾追加观察模块/导出。`model.rs`、controller 原逻辑、mobile controller/core 均未改写。
- 当前及新副本 FFI SHA-256 均为 `c7e1998e6ce8e3af2e88593b04b5e01f490e7297f3d3d4ebd305d30796adbbe6`；复用官方离线 Flutter 前端、tester、analysis server 和既有 Pub/包配置，不用 mobile 旧 DLL。
- 复用 r54 成功/失效 envelope 的逐字节副本，前缀 `r54-`；成功 proof 未改。现成 GPUI 直接支持 `gpui_platform::headless()`；未安装 test-support、下载依赖、改 ACL/全局配置、切换桌面或启动默认联网产品入口。
- 为同一进程同时使用真实 controller 和真实 model，在 target runtime 副本末尾追加只读/调用 facade `CommitProbe`：仅调用现有 `route/begin_terminal_recovery/poll_ack`、接收原 `RuntimeTerminalOutput`、读 gate 状态。不自行确认、不修改/构造成功 proof。desktop 副本仅追加测试模块；移动 widget 副本仅追加读取 selection 的顶层函数。

新构建身份（完整 SHA 及 extern/argv 见各 compile JSON）：

| 产物 | SHA-256 |
|---|---|
| host-observer.exe | `bb26f8414f1130d39feea887dd03dd8515d3abdb6056b19ece7b4a3493e60baa` |
| desktop.exe，headless 测试 harness，非产品 main | `fc05d34ef96ad59f779d6916e7e1b10061c28ed43ed514a8701e9e0f0ff28545` |
| 桌面依赖图的观察 runtime rlib | `d1e89f909068d4489e4964ea888aede9c14a136732f9850a91043f140a228ce9` |
| 固定 NoProfile wrapper | `3401d5fcdf98000f3457c26e1a88015ad49476db5c45e96a8c68e161f83d01b0` |

### 7.2 必要的新滚动短会话与清理

r54 仅 24 行不足以建立非零位置，因此只新增一次受控短 PTY。启动前核查当前 `session.rs::spawn → terminal_environment → spawn_local_pty(clear_env=true)` 和 Windows shell builder；显式未知名 wrapper、command=None 不触发用户 shell hook。当前 `.NET` wrapper 清空环境、固定 System32 PowerShell `-NoLogo -NoProfile -NonInteractive -EncodedCommand`，拒绝参数与非合成 cwd。`environment.json` 的 HOME/USERPROFILE/APPDATA/LOCALAPPDATA/TEMP/TMP、XDG、Git、ProgramData/PUBLIC 均为新根；PATH 仅 System32。项目为空，本次没有 AI CLI、WSL、真实账户/凭据、远程监听/索引、私网或任意命令输入。不是 OS 沙箱/网络 syscall 审计。

固定脚本输出 `T36-ROW-000`…`049` 与 SEED；生产 host 捕获 `seed-request`。根内 `go-extend` 后输出050…059及 BASE，再走正式原子 snapshot/gate/serializer/send，生成 **37 块**成功 baseline：instance=`3e9666cc-b0c4-44ab-9514-170360f18de8`、baseline=`eeb00ed7-889e-4828-8d08-7b1d6f0285e9`、80×24、origin=true、line/char truncated=false、length832、raw end850/seq0。`go-live` 后正式 live end871/seq1。seed→baseline 总行52→63；不接近/改变500/2000/200k预算。之后正式 resize 仍生成失败响应，没有手填 true proof。原输入捕获为空。

`run_host.py` 只启动新 harness，使用自有 Job：suspend→assign→resume；只查询此 Job 与已知 PID 的 creation/exe/PPID。此次 observer **116916** → OpenConsole **120004**、wrapper **100416** → shell **32376**，身份在 `host-run.json`。shell/wrapper各自退出记录 **0**；等待后正式 manager `kill_if_present` 收尾，Job关闭前total4/active0/terminated0，无强制清理。两次新 desktop headless Job均total1/active0/terminated0；最终核验全部本次已知原身份消失。Flutter/compiler/analysis 均等待自身子进程退出，无旧进程操作。仅保存合成证据，不新增生产输出/输入历史落盘。

### 7.3 交付标准与运行证据一一对应

| 标准 | 实际结果 | 新根证据 |
|---|---|---|
| 实际 model 安装与 controller 同次 ack | **通过：5个完成场景中的成功2个**。真实 frame进入`enqueue_output → drain_pending_output → recovery_ack.apply → apply_verified_hosted_baseline`；没有先`Ok(())`。r54原成功响应及新滚动响应均走此接缝 | `desktop_probe.rs`、`bridge.rs`、`desktop-readback.json`、`desktop-run.json` |
| 安装前 held/live 不释放、成功后释放一次、重复不重放 | **通过**。前状态ack=null/held1；enqueue后screen未变；drain实际安装成功后ack=Ok/held仍1；poll后held0/request=null，收到1个live。BASE/LIVE各一次，重复原baseline/live无frame | 同上，`controllerBefore/AfterInstall/Final`、`liveReleased`及完整text |
| 安装失败、host失效、取消事务不能成功确认或覆盖旧画面 | **通过：3个场景**。当前model实际resize100×28拒绝80×24 candidate，ack=Err/held1→0，live释放0；真实host resize失败无ack；取消后旧candidate不执行安装，后续live仅在新未证明事务held中 | `desktop-readback.json`，三项mode=`model-reject/host-resize-reject/cancelled` |
| 桌面非零阅读锚点、完整历史与非空selection | **通过**。成功offset **12→23→24**（baseline增加11行、live增加1），可见cells/wrap逐值相同，selection仍绝对line20/col0…11，文本`T36-ROW-020`。model拒绝offset **8→8**（前置真实resize已由12变8），host拒绝与取消 **12→12**；旧snapshot、完整primary history与selection不变；input writes0 | `desktop-readback.json`；5个完成场景的每项断言均在写结果前执行 |
| 移动 controller/真实 FFI 非零位置、cache、拒绝反馈 | **4 PASS/0 FAIL**。成功offset **12→24**，ANSI可见anchor逐字节相同；mark1/ack2、end871/seq1，BASE/LIVE各一次，重复不重放。missing proof（明确扰动负例）/真实resize失败/late旧事务各保持offset12、旧screen/cache/generation/end，无成功mark/ack | `mobile-test.log`、`mobile-success.json`、`mobile-missing/resized-envelopes/late.json` |
| 移动实际 widget 非零selection，成功恢复 | **失败，生产行为 RED**。正确80×24几何、真实long-press/drag选中ROW020后接受未改的真实host baseline；displayOffset12→23且阅读画面锚点正确，但selection端点lfb31未随新增11行移动：anchor/focus row **4→15**，所选文本 **`T36-ROW-020`→`T36-ROW-031`**；旧selection callback仍报告ROW020。成功mark/ack已产生，不能称selection合同通过 | `mobile-home-test.log`、`widget-success.json`、`mobile_home_probe.dart`、仅追加的`selection_observer.dart` |
| 移动实际 widget 拒绝恢复时保留selection/cache/位置 | **1 PASS**。真实host resize失败，offset12/row4/文本ROW020及cache均不变，只有`historyRecoveryFailed`，无成功mark/ack | `widget-refusal.json`、同一widget reporter **+1 -1** |
| 类型与证据身份回读 | analysis server exit0，两个新入口及附加观察函数所在widget **零诊断**；独立`verify.py` exit0，明确记录functionalAcceptance=PARTIAL/FAILED，不把证据审计成功当功能成功 | `host-proof-analyze.json/log`、`verification.json`、`verify.log` |
| BODY_PRESENT / FILE_EXISTS | 本报告与原G9文件实际存在、非空，补验段与selection RED条目实际回读 | `document-readback.json` |

**实际计数：host Rust 1 PASS；desktop GPUI 5个场景完成（非libtest汇总）；mobile controller/FFI 4 PASS；widget 1 PASS/1 FAIL。** Windows GPUI `app.quit()`在五项完整结果落盘后直接退出进程，libtest未输出结束汇总；没有将启动的“1 test”称作libtest通过。新driver仅在5项完整断言、非空selection及退出0同时成立时通过。

### 7.4 精确命令、失败尝试与解释

仓库根执行（`N=target/t36-commit-anchor-20261206`；JSON包含不缩写的全部argv/cwd/PID/exit与extern SHA）：

| 命令 | 退出与实际结果 |
|---|---|
| `python -B N/prepare.py` / `N/setup_observers.py` / `N/setup_fixture.py` | 各0；最后一个内部csc0，不启动PTY |
| `python -B N/build.py bridge` | 首轮1（缺相对runtime-assets）；复制原资源后0。该轮test依赖图的rlib不是最终desktop依赖 |
| `python -B N/build.py host` | 0，rustc test harness；复用r54已核身份的locked/offline Cargo依赖图 |
| `python -B N/run_host.py > N/host-drive.log 2>&1` | 0；内部仅精确host用例，**1 passed/0 failed**，不重放旧驱动 |
| `python -B N/build.py desktop` | 初次rustc1/外层异常（误判rlib输出文件名）；修正路径后1（test/desktop feature-unification图不同，51个类型错误）；保持生产代码不变，改用原desktop Cargo实际runtime命令编译观察库后最终0 |
| `python -B N/build_bridge.py` | 0；原desktop依赖图、观察runtime rlib；无新增依赖或Cargo.lock更改 |
| `python -B N/run_desktop.py > N/desktop-drive.log 2>&1` | 首轮外层1，内部0且五场景落盘，但driver错误要求libtest汇总、selection尚为空，不计完整selection通过；调用既有测试snapshot发布方法并要求非空selection后，第二轮外层/内部0，完整5场景回读成立 |
| `python -B N/prepare_mobile.py` / `N/run_mobile.py` | 0；前端compile0/tester0，reporter **+4 All tests passed** |
| `python -B N/run_mobile.py home` | 最终compile0/tester0，但reporter **+1 -1 Some tests failed**；不以tester0冒称功能绿 |
| `python -B N/analyze.py > N/analyze-drive.log 2>&1` | 0，server0，diagnostics=[] |
| `python -B N/verify.py > N/verify.log 2>&1` | 最终0；首轮1因错误对比r54空白安装前后画面（本来应变化），保留`verify-attempt1.log`；仅修正审计器的适用范围，不修改任何生产逻辑或RED断言 |

本次未重新跑Cargo/常规Flutter CLI或原67项/20项/3项矩阵；直接rustc使用前轮`--locked --offline`构建命令中的现成extern图、完整原生link环境，将source/output/temp指向新根。原始成功响应无扰动。编译和运行错误均留存，不将方法错误认作产品缺陷。

widget首轮 **0 PASS/2 FAIL** 是观察器布局误把800px映射为非80列、触发真实consumer resize，因而offset变4；保留`widget-attempt1-*`。改为按真实字体测量80.5cell宽及24.5cell高，维持proof几何80×24。二轮 **1 PASS/1 FAIL** 已证明row4→15，但初选只有共同前缀`T36-ROW`；三轮扩大真实拖选至含唯一行号，得到上述ROW020→ROW031 RED。没有跳过或放松selection断言，没有制造成功proof。最终widget结果为失败，不被analysis/证据审计0覆盖。

### 7.5 缺陷、推荐修复及未释放范围

**确证的本地缺陷**位于 `apps/mobile/lib/widgets/components/self_drawn_terminal_view.dart` 的 `_refresh → _captureSelectionCells` 与 `_rowToLfb/_lfbToRow`：底部相对lfb作为selection身份，但baseline成功增加历史行时未同步调整端点/已捕获selection行键；新snapshot覆盖相同lfb键后，选中的是另一个历史行。数据层历史/阅读锚点本次正确，缺陷在widget selection层，不能以controller/FFI4绿替代。

**本执行职责为验收回归、不直接改代码**，因此未作生产修复或仓内测试新增。建议交由实施职责作最小修复：在已证明同源连续的历史增长时维持selection绝对行身份/同步更新端点及缓存键，拒绝/取消不得迁移；保留本轮RED、用相同原始host响应复验成功与拒绝两项及直接受影响widget检查。**释放条件**是ROW020文本、视觉行4和cache/非零offset合同同时成立；不需要用户新增签署、SDK、ACL或批准协议，且不得改proof消费者或新增生产历史落盘。

本次只关闭桌面同次提交/held-live释放、所测桌面非零位置及移动数据层/拒绝selection子范围。移动成功selection缺口仍开放；网络dispatcher/授权完整往返、真实新新/新旧二进制/设备互操作、重启像素/实际双pane几何、跨平台/跨引擎/WSL及原G3–G6/T0.6/T2.1/T3.5/Phase2/4/5仍按原条件独立保留。设备层需原Spec获准host/设备与隔离环境，图形层需活动可观测图形会话，平台层需原构建材料/路线决策；不把本次headless逻辑证据称作像素证据。默认Alacritty、实验Ghostty、系统PTY、设置偏好与既有pane不热切换均不变。

**结论：有限补验部分通过，整体目标未完成；T3.6/G9/Phase3保持开放，不放行Ghostty集成或发布。**

### 7.6 后继实施：移动成功恢复 selection 修复（2026-12-06，子项 PASS）

本段更新 §7.3/7.5 的移动成功 selection 现状，前段 RED 仍是原始历史证据。新证据根 [`target/t36-selection-fix-20261206/`](../../../../target/t36-selection-fix-20261206/)。未启动新 PTY、产品入口、设备或图形会话；未改、覆盖或重跑 `target/t36-commit-anchor-20261206` 中的旧输入、RED 和桌面/host 证据。

**根因与最小实现边界**：widget 以底部相对行 lfb 保存端点和 `_selCells` 键，而恢复及正常 live 可增加总行数。旧 `_refresh` 先覆盖 snapshot、再按新 lfb 采集 cells，使同一 lfb 指向另一行。单独使用 `displayOffset` 或 `totalLines` 不能证明连续性：普通滚动改变 offset；清屏后再增长或达到历史上限时总行数也可能相同或增加。因此在直接依赖层补充本地快照身份，并未新增 wire 字段或改变历史证明校验。

- `crates/codux-terminal-core/src/headless_screen.rs`：在实际 VT parser/重置/切屏/resize/留存丢失路径更新本地行坐标 epoch；普通滚动不改 epoch。达到上限、无法确定留存行映射时安全失效，不猜测内容对齐。
- `remote_pty.rs`：仅在现有 `install_proven_history` 完整校验成功之后，将新 engine epoch 映射到原连续行坐标；记录 proven rebuild 序号。旧 primary 历史前缀有证明，旧 live viewport 不因此获得证明。拒绝、取消不修改身份。`remote_output_router.rs` 将 `selectionEpoch` / `selectionRebuild` 仅加入 FFI 本地 render JSON；render generation 不因同 ID session 删除重建而复用。普通屏幕 snapshot、wire、proof/gate 均不改。
- `apps/mobile/plugin/codux_protocol_ffi/lib/codux_protocol_ffi.dart` 读取上述字段；`self_drawn_terminal_view.dart::_refresh/_reconcileSelection` 在替换 snapshot 前核对连续身份/几何、按同一 `totalLines` 增量迁移端点及所有缓存行键，重新采集当前可见 cells（清理该行旧 cells），不将 offset 增量当作新增历史。非连续、缺少本地身份或不受历史前缀证明覆盖的 selection 安全清除；清除及选中文本变更同步通知 Home copy callback，会话切换取消选区自动滚动。
- 仓内 `apps/mobile/test/widgets/t36_history_selection_test.dart` 通过实际 long-press/drag、终端 painter 的实际高亮行以及选区结束回调（Home `_copyTerminalSelection` 的文本来源）验证，不在生产文件追加观察 API。`apps/mobile/test/fixtures/t36_selection/*-envelopes.json` 为原合成 host 的 seed/success/resize-refusal/live 响应逐字节副本，并非生产历史持久化。另迁移直接受影响 `self_drawn_terminal_view_test.dart` 三个旧无证明 baseline 夹具，复用现有 `provenHistory` helper 并断言 mark 成功，原 UI/选择断言不删不弱化。

**RED → GREEN 实际结果**（每次均记录 compiler/tester argv、cwd、退出码和复制身份；tester exit0 本身不作为通过依据）：

| 场景 | RED/原状态 | 本次最终 GREEN |
|---|---|---|
| 原始成功 host 响应 + 非零阅读位置 | 仓内 `red-test.log`：总行 52→63、offset12→23、row4→15，gesture 结束复制 ROW031（期望 ROW020）；1 FAIL | `verified-selection-test.log`：相同总行/offset，前后可见 ANSI 逐字相同，高亮首尾仍 row4，复制 callback `T36-ROW-020`；mark1/ack1 |
| 普通滚动、live、coalesced held-live 和屏外缓存 | 原 8 场景 `red-expanded-test.log` 2 PASS/6 FAIL；普通 scroll 后的 baseline/live row16，屏外 row -8 未同步迁移 | scroll row4→7→4，live 后 offset24/highlight row4/callback ROW020；coalesced baseline+live 时 offset0，屏外高亮 row -8→-20，gesture release 从已捕获缓存复制 ROW020 |
| 实际 resize 拒绝 / 取消旧响应 | RED 两个负例原已通过 | 两项 offset12/highlight row4/copy ROW020，原 ANSI/cache 不变，拒绝仅 `historyRecoveryFailed`、取消 effects=[]，无成功 mark/ack |
| 会话重置、不连续增长及不可证明的行 | `guard-red-baseline-test.log` 在原 FFI+原 widget/DTO 上运行同一最终 10 场景，实际 2 PASS/8 FAIL（含旧 live viewport 和 2000 行 cap） | 会话切换、同 ID 删除重建、live clear 后总行增长均清除 highlight 和 copy；旧 live viewport 不错误迁移；cap 时总行仍 2024，live 增长清除选区而非误指其他行；合计 **10 PASS/0 FAIL** |
| 既有直接相关 widget | `existing-widget-baseline-test.log`：实际旧源与基线 DLL 下 6 PASS/1 FAIL，long-press 断言 null（旧无 proof fixture 未安装）；`existing-widget-test.log` 保留同一旧 fixture 的失败 | V1 夹具迁移后 `final-widget2-test.log` **7 PASS/0 FAIL**；`final-pane2-test.log` **5 PASS/0 FAIL** |
| Rust 本地依赖 | 本次改变本地身份层，故只重跑直接受影响模块 | `core-router.log` 22 PASS；`core-history-integrity.log` 7 PASS；`ffi-proof.log` 2 PASS；均 exit0、0 failed/0 ignored |
| 类型检查 | `analyze-attempt1.json` 保留 4 INFO；另保留补测日志入口缺少 import 的 compile254（未进入 tester） | `final-analyze.json` 5 文件实际 analyzer exit0，diagnostics=[] |

**精确复现与身份**（命令以仓库根为 cwd，`D=target/t36-selection-fix-20261206`）：

- `python -B D/run_rust.py`：`cargo build --locked --offline -p codux-protocol-ffi --lib` exit0；`cargo test --locked --offline -p codux-terminal-core --lib remote_output_router::tests -- --test-threads=1`、同命令过滤 `history_integrity`，以及 `cargo test --locked --offline -p codux-protocol-ffi --lib history_proof_tests -- --test-threads=1` 均 exit0。逐条绝对 argv/exit 在 `ffi-final-build.json`、`core-router.json`、`core-history-integrity.json`、`ffi-proof.json`。
- `python -B D/run.py guard-red-baseline`（复用保存的原 DLL、从 HEAD 回读并以 RED 记录的 CRLF SHA 核对原 widget/DTO 后复制）、`python -B D/run.py verified-selection`、`python -B D/run.py final-widget2 widgets/self_drawn_terminal_view_test.dart`、`python -B D/run.py final-pane2 widgets/remote_terminal_pane_test.dart`。最终各 compiler/tester exit0，read reporter 分别 2/8 RED、10/0 GREEN、7/0、5/0。`*-run.json` 包含对应 `dartaotruntime frontend_server_aot.dart.snapshot --sdk-root …/flutter_patched_sdk/ --target=flutter --packages …/package_config.json --output-dill … --no-link-platform …` 与 `flutter_tester` 绝对 argv；`*-identity.json` 核对仓内 lib/test/plugin 内容和副本逐项 SHA。复用只读 offline SDK/Pub；没有 Flutter CLI 合跑或依赖下载。
- `python -B D/analyze.py` 直接使用原 analysis server aot，含生产 widget/DTO、新测试/原 widget/pane 测试，实际 diagnostics=[]。`python -B D/verify_source.py` 从当前 native 源逆向本次已知编辑、对比原 §7 preflight 的三文件 SHA，三项完全匹配；只写新根的原字节副本，核实先前 dirty 改动被保留。`Cargo.lock`、FFI proof adapter `output_router_exports.rs`、Dart controller `remote_terminal_output_controller.dart` 逐字节未变。

| 关键身份 | SHA-256 |
|---|---|
| RED/原基线 FFI（`D/baseline-ffi.dll` 保留） | `c7e1998e6ce8e3af2e88593b04b5e01f490e7297f3d3d4ebd305d30796adbbe6` |
| GREEN 本次有意重建 FFI（当前与测试副本一致） | `1dbed772968f3ae06240e0e118ac78aff276402ffe3d84dafdae90d8d7571289` |
| widget RED / GREEN | `af52027aa20aa1041f25dc3572180ad3516016eaaab4b3d0d3d1b9d524ddeef7` / `96ff62fc97d14854fda8a55a283700e0cb355e88906ee5e1decd11b288f6e032` |
| Dart FFI DTO GREEN | `2fee14fb67b931e3a551c5115bb9e5a8a243c643bbcb3a720c330bbf1182ab79` |
| 仓内新测试 | `d754fffcc7aac9a35ee555f98d4355f9a7265e66a6f3c7319864b1143c2154bb` |
| 原成功 baseline / seed / live / resized fixture | `31d116990fbdfd438fa1035b929de6a4d8d62053e1f91c170f0f7076c0d24e85` / `60fa0bc619c144011cf6654fcdee0ac4896661178cc602e9f8910e114b45f73a` / `c0f795519e8de70779ea34de54f4f12394c6a8632e3ba57dbeb06621f597a878` / `4fb47fe39fbba6f71c49abcbeded393e7e0457e28132edd1444bc240d8696364` |

`D/final-readback.json` 对原 §7 的 478 个源码输入逐项回读：仅本任务直接修改的 5 个已列文件发生变化（另有原清单未列出的 Dart FFI DTO 和新增测试/fixture）；原 4 份 envelope 副本 SHA 一致。该回读只是身份与报告结果对账，不替代实际功能断言。LikeC4 mobile/core 现有实体说明、相关证据同步更新，`model-validate.json` 返回 valid=true、8 项其他既有 dirty 文件证据警告不在本任务范围；没有将其作为功能验收门槛。

**局限与当前判定**：仅释放已证的移动成功恢复 selection 子缺口，所有最终运行的定向功能断言均通过。新旧端不支持历史证明仍明确拒绝；在本地行身份缺失、非连续重建/旧 live viewport 未证明或达到容量且无法确定行映射时，选区安全清除而非伪造稳定性；没有承诺任意长会话恢复。500/2000/200k 留存、系统 PTY、Alacritty 默认、Ghostty 实验可选及既有 pane 不热切换保持不变，不新增生产输入/输出历史落盘。本次仅合成 envelope → 真实移动 FFI/Flutter widget，未重复 §7 桌面/host、原 67 项迁移和平台矩阵；其原身份及原有结论用途不变，不称新 FFI 为整个平台重新验收。网络 dispatcher/授权和真实新新/新旧设备互操作仍需获准 host/设备、对应二进制及隔离环境；重启像素/实际双 pane 几何仍需活动可观测 Windows 图形会话，旧 marker 0/预期1 保留；Debian10、Windows 生产路线、macOS 双架构及跨引擎/WSL 的原环境/材料/决策要求不变。T3.6/G9/Phase3 仍开放，G3–G6/T0.6/T2.1/T3.5/Phase2/4/5 及发布用户确认均未放行。


## 7.7 后继严格本机 Iroh 历史证明补证（2026-12-06，部分 PASS）
见 [新专项](phase3-history-proof-loopback.md)。当前源/合成根的 agent serve 正式 pairing、凭据激活、实际 host.info V1、未配对请求已存在真实 PTY 得明确拒绝且 handler 未进入；配对后同会话 requestId 关联正式 dispatcher 原子 V1 成功，通过真实 Iroh 回到生产 Rust headless history 安装，实际 mark/ack 效果及受控重复 live 去重通过。缺版本/99 由真实 host 安全拒绝，缺失/false/不匹配 proof 受控扰动 validator 拒绝。三次独立 exact libtest 各1/0、自然结束，socket/双向路径均127.0.0.1；独立回读 [verification](../../../../target/t36-history-proof-loopback-20261206/verification.json) exit0。当前 FFI 1dbed772… 保持，未重跑移动矩阵。此前 §7 的实际 model/ack/held-live 及 §7.6 选择区修复仍是分段证据：当前 desktop controller 同次网络构建未完成（现有 native 依赖离线重编译180s超时），尚缺实际 controller 发起、安装确认与 held-live 的完整同次网络联动及完整消费者负例。仅释放实证子范围；不关闭 T3.6/G9/Phase 3、真实端互操作、像素几何、平台与后续门槛。


## 7.8 后继实际 desktop controller 网络提交和拒绝（2026-12-06，本机子范围 PASS）
当前 controller 同次严格本机网络补证见 [历史证明专项 §5](phase3-history-proof-loopback.md#5-后继当前-desktop-controller-同次严格本机网络安装及安全拒绝2026-12-06本子范围-pass) 与 [verification.json](../../../../target/t36-controller-loopback-20261206/verification.json)。当前 runtime smoke-loopback offline locked exit0（100.13s，构建 Job 另有收尾）；最终同次真实短 PTY、V1 按实际 controller 关联请求经正式授权 dispatcher、wire live 先到未交付、生产 headless 实际安装于 recovery_ack.apply 内、controller poll 成功再唯一释放；两 marker 各一次，mark/ack 效果各1。5类受控响应差异×旧/新 headless=10场均明确拒绝，前后画面相同、无成功 ack/mark、各2次有界失败；非真实旧端、非 GPUI loading/显示验收。最终 libtest 1 PASS/0 FAIL/exit0，observer exit0；42个自有 socket 样本及实际双向127.0.0.1路径，shell/wrapper/terminal.closed 0、Job total6 active0 terminated0、6身份消失。首轮 functional 1 PASS 但 conhost active1、observer RED 及二轮 preflight RED 原样保留。无生产代码/依赖/FFI/留存变化、不重跑旧矩阵；只释放本机 controller/headless 子项，真实设备、像素几何、平台与阶段门槛独立保留，T3.6/G9/Phase3 不关闭。
