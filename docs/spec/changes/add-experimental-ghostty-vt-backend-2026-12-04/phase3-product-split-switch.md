# T3.6：真实 Windows 主入口拆分、双项目切回与会话复用实测

> 日期：2026-12-06。范围：Windows 真实无参数 `codux.exe` 主入口、合成项目 A/B、正式拆分视图、A→B→A 返回、既有 pane/PTY 复用、返回后 live 输入、自然关闭与清理。**本报告只释放所列子范围；T3.6、G9、Phase 3 及 Ghostty/跨平台/发布门槛均未关闭。** 未修改生产代码、wire/DTO/capability、session identity、留存策略、默认 Alacritty、系统 PTY、Ghostty native/FFI/feature，未提交、推送或发布。

## 1. 结论

**本子范围 PASS。** 在真实 feature-off 产品主入口中实际完成：

1. 合成项目 A 启动普通本地 PTY（A1），WGC 真实帧显示唯一洋红 marker。
2. 通过窗格标题栏真实“+”控件执行一次 Right/Inner 拆分，新增 A2 独立 PTY；A1 的 shell PID/creation 与 capture 前缀未被销毁或重启，A1 仍接受 live 输入。
3. 通过真实项目行点击 A→B，B 实际激活、A 输出不出现在 B 视口；B 启动独立 shell（cwd=project-b）。
4. 通过真实项目行点击 B→A，A 的 split tree 与两个 pane 恢复；A1/A2 的 shell PID、creation、nonce 与 capture 前缀连续，返回后 A2 live 输入得到新 ACK。
5. `WM_CLOSE` 自然退出码 0；关闭 Job 前 `total=10 active=0 terminated=0`，无条件强杀；10 个自有 PID 全部消失；哨兵、设置语义、parser 前后门控保持。

**不是** Ghostty 引擎验收，**不是**完整 D5 矩阵，**不是**跨平台/跨设备/WSL/移动端验收，**不是**发布批准。真实 main/runtime event loop 与旧 `vt_lifecycle_native.rs` 的 cfg(test) 原生夹具已明确区分。

## 2. 构建身份与环境

| 项目 | 实际值 |
|---|---|
| HEAD | `fe7606f8fdab7b5a305e01438d516b763337339b`，工作树 dirty（既有未提交改动保留） |
| 构建命令 | `cargo build --locked --offline -p codux --bin codux --message-format=json`，exit 0，1m00s，`features=[]` |
| 产品 | `target/debug/codux.exe`，SHA-256 `248124179c2e6534cf7313895540d94ef33bf2d3999fb7a269d5564290b4a150`，183815680 bytes |
| runtime rlib | `libcodux_runtime-84be7bb33171780f.rlib`，SHA-256 `39e5561bf1f72af780375579471ed8a418dd8b51fb3a242f4fbbb466fe70d212` |
| runtime-live rlib | `libcodux_runtime_live-81f3e8972d4ef98b.rlib`，SHA-256 `135594fadeef1a8caae0d1f59b7a857ef744c2d20c68534fcdb481647784f97a` |
| Parser | `07422ce8676ed5db02190da206efb8dabb9c8ae1ccd244124d041bb9c785c31f`（当前 runtime rlib 重新链接） |
| Wrapper | `d2c0c7425ef4dc9695d5dcc61ea7dbc85c2d35b6f6632305cb968120b1818351`（固定 `C:\WINDOWS\System32\WindowsPowerShell\v1.0\powershell.exe`，`-NoLogo -NoProfile -NoExit -EncodedCommand`） |
| Capture helper | `29c2931f186908e75a3d0fb425996e212e7503c82c9b3863befc3b1c1c921392`（复用已通过的 WGC helper） |
| 执行上下文 | Session 1 / `WinSta0\Default` / `Default` input desktop / `remote_session=true`（`metadata.json`）；实际 Pi/RDP Active 与 DWM enabled 复用已通过的通道证据（`action_925b5e47...`），本轮未重跑红蓝探针 |
| 场景根 | `target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/`（全新 UUID） |

构建 JSONL 与身份：[build-identity.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/build-identity.json)、[build-command.txt](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/build-command.txt)、[build-exit.txt](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/build-exit.txt)。

## 3. 隔离预检（产品启动前）

全新根完整替换 `HOME/USERPROFILE/HOMEDRIVE/HOMEPATH`、`APPDATA/LOCALAPPDATA`、`ProgramData/PUBLIC`、`TEMP/TMP`、XDG、`GIT_CONFIG_SYSTEM/GLOBAL`（空配置）、最小 System32 PATH、死代理、`CODUX_AI_RUNTIME_DETECT=0`；未读取日常账户、CLI hook、SSH/token、真实项目或已安装 Codux。

| 门控 | 实际结果 |
|---|---|
| 固定 Git 安装元数据 | 只读 observer：`C:\Program Files\Git` 为唯一推断安装根；`registry_selection_uncertain=false`、`path_selection_uncertain=false`、`PATH` 根为 `None`；未打开有效 repo/config/credential |
| 项目 A `.git` 哨兵 | 43 bytes，attrs 33，SHA-256 `69965cef7c00446cf183e6d1617998760734230978b9ced217d000bfac783bd6` |
| 项目 B `.git` 哨兵 | 同上；两项目均无 `.git` 目录、非 reparse/offline 祖先 |
| 直接 libgit2 发现探针 | A/B 各 `discover` 与 `open` 共 4 次，均 exit 0，错误均为 `the '.git' file ... is malformed`；无 `UNEXPECTED_REPO` |
| 实际 Rust 设置语义 | parser exit 0；Alacritty、update/remote/WSL/pet/两项 ai.memory 全 false，providers/devices 0，sleep off |
| 产品启动前 | parser 前后 0；settings/state 未变；两哨兵未变 |

证据：[metadata.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/metadata.json)、[git-probe-results.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/git-probe-results.json)、[sentinel-before.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/sentinel-before.json)、[parser-before.log](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/parser-before.log)、[prepare.log](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/prepare.log)。

## 4. 真实主入口生命周期

### 4.1 启动与 A1

产品 PID **117056** / HWND **33563202**，`Codux Dev`，client **1280×820 @96 DPI**；runtime-ready `projects=2 selected=<A>`。真实点击 A 的“Click to start terminal”后：

| 项 | 实际值 |
|---|---|
| A1 shell | PID **80996**，creation **1796532006.0962164**，cwd `project-a`，nonce `5e1a035e` |
| A1 wrapper | PID **85000**，creation **1796532005.9900787**，parent=product |
| OpenConsole | PID 104380 |
| PTY attach | `attach_pending ok=1 total=1 error=none`；`initial_layout_ready cols=107 rows=32` |
| 可见 marker | WGC `a1` 洋红 6789 px，bbox `430,107,822,127`；文本含 `T36-SPLIT-21dd8faa-5e1a035e PID=80996 CWD=project-a` |
| 输入预检 | 向自有 HWND 发送 `Write-Output ('T36-'+'PRECHECK-'+'b2fe16fbea46')` + Enter；capture 出现 `T36-PRECHECK-b2fe16fbea46` |

### 4.2 正式拆分（真实“+”控件）

点击 T01 标题栏真实“+”控件（client `1186,79`，Right/Inner），不调用任何 app/test seam：

| 项 | 实际值 |
|---|---|
| A2 shell | PID **121660**，creation **1796532015.9167354**，cwd `project-a`，nonce `8e1d71c2` |
| A2 wrapper | PID **122620**，creation **1796532015.8516247**，parent=product |
| OpenConsole | PID 119096 |
| 新 pane 布局 | `initial_layout_ready cols=51 rows=32`；`attach_pending ok=1`；`first_output` |
| A1 连续性 | PID 80996 / creation 不变；A1 capture 前缀仍是 split 前前缀；A1 仍接受 `T36-LEFT-e98b56667382` |
| 双窗格可见帧 | WGC `split1`/`split2` 均 13671 px（左 6797 / 右 6874），bbox `430,107,1256,147`；两帧 raw SHA-256 相同 |
| 布局观察 | 左 T01、右 T02 两个 pane；左窗格在 resize 后默认视口在底部，滚轮回看后原 marker 可见（终端 scrollback 行为，不是输出丢失） |

证据图：[split1.png](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/wgc/split1.png)、[a1.png](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/wgc/a1.png)、[wgc-frames.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/wgc-frames.json)。

### 4.3 A→B：B 隔离与独立 shell

点击真实项目行 B（client `100,144`）。runtime log 出现 `select start from=<A> to=<B>`；B 激活后 WGC `b-selected` 洋红 **0**（A 输出未泄漏），A1/A2 shell 仍存活且 capture 前缀不变。随后点击 B 的启动按钮：

| 项 | 实际值 |
|---|---|
| B1 shell | PID **84636**，creation **1796532035.8627791**，cwd `project-b`，nonce `9e1dbe19` |
| B1 wrapper | PID **107160**，creation **1796532035.8105564**，parent=product |
| 可见 marker | WGC `b1` 洋红 6789 px，bbox `430,107,822,127`；文本含 `T36-SPLIT-21dd8faa-9e1dbe19 PID=84636 CWD=project-b` |
| 隔离 | 单 pane；A 的 marker 与非 loopback 均未进入 B 视口；B capture 独立 |

证据图：[b1.png](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/wgc/b1.png)。

### 4.4 B→A：split tree、pane 与 live 复用

点击真实项目行 A（client `100,88`）。runtime log 出现 `select start from=<B> to=<A>`；恢复后：

| 项 | 实际值 |
|---|---|
| A1/A2 进程 | PID 80996/121660 及各自 creation 完全不变；无新增 A shell proof |
| capture | A1/A2 前缀保留；A1 仍含原 marker/precheck/LEFT，A2 仍含原 marker |
| 双窗格帧 | WGC `return1`/`return2` 均 13671 px（左 6797 / 右 6874），bbox 与 split 相同；两帧 raw SHA-256 相同；滚轮回看后两个 marker 均可见 |
| 返回后 live | 点击右 pane，发送 `Write-Output ('T36-'+'ACK-'+'6c26f39e1b61')` + Enter；A2 capture 出现 `T36-ACK-6c26f39e1b61`；A2 PID 不变 |
| 可见变化 | WGC `return-live` 右 pane 与 `return2` 差异 **2914 px**，bbox `853,130,1267,781`；右 marker 仍为 6874 px |

返回帧：[return2.png](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/wgc/return2.png)；返回后 live：[return-live.png](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/wgc/return-live.png)。

### 4.5 自然关闭与清理

| 项 | 实际值 |
|---|---|
| `WM_CLOSE` | 发往本次自有 HWND 33563202；自然 exit **0** |
| Job 关闭前 | `total=10 active=0 terminated=0`；无 `forced-cleanup` |
| 自有 PID 回读 | 10/10 `original_alive=false`；场景根 exe 进程扫描为空 |
| Parser | before/drive/after 均 exit 0，`PASS semantic gates, read-only` |
| 哨兵 | A/B 仍为 43 bytes / attrs 33 / 同 SHA-256 |
| 设置/状态 | 设置门控全保持；`state.json` `selectedProjectId=<A>`，projects 仍为 A/B |

## 5. 证据索引

| 证据 | 路径 |
|---|---|
| 驱动 JSONL / 退出码 | [drive.log](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/drive.log)、[drive-exit.txt](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/drive-exit.txt) |
| 独立回读 | [verification.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/verification.json)、[verify.log](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/verify.log)、[verify-exit.txt](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/verify-exit.txt) |
| shell/wrapper 身份与 creation | [shells.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/shells.json)、[known-pids.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/known-pids.json)、[pid-readback.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/pid-readback.json) |
| WGC 帧与坐标 | [wgc-frames.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/wgc-frames.json)、[coordinates.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/coordinates.json) |
| 运行日志 | [runtime-lines.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/runtime-lines.json)、[runtime-rust.log](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/appdata/Codux%20Dev/runtime-rust.log) |
| 前后门控 | [settings-after.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/settings-after.json)、[state-after.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/state-after.json)、[sentinel-after.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/sentinel-after.json)、[parser-after.log](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/parser-after.log) |
| 预检 | [metadata.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/metadata.json)、[git-probe-results.json](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/git-probe-results.json)、[prepare.log](../../../../target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/prepare.log) |

PTY 原始输出 capture 位于 `target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/capture/`，共 3 个 session 文件；`shells.json` 记录每个 session 的路径与 nonce。原始 capture 是调试输出，不是生产恢复数据或持久化合同。

## 6. 解释边界

- **真实 main，不是旧夹具**：本次通过无参数 `codux.exe` 的完整 runtime event loop、真实项目行点击、真实窗格“+”控件、真实 PTY attach；未调用 `vt_lifecycle_native.rs` 或新生产 seam。
- **运行 PASS 与清理 PASS 分开**：运行证据是 A1/A2/B1 shell、capture、WGC 帧、A→B→A 与返回后 live；清理证据是 WM_CLOSE exit 0、Job `active=0`、10 个 PID 消失、无 forced-cleanup。
- **WGC 不是 backing texture**：WGC 读取窗口合成帧，能证明本次可见像素/布局；不能证明终端内部 screen/engine 值。marker 文本由 PTY capture 与洋红/ink 像素关联，未使用 OCR。
- **左窗格 marker 在 scrollback**：拆分/返回后终端默认视口在底部，原 marker 需滚轮回看；这是终端滚动位置，不是输出丢失。`split1`/`return2` 帧在滚轮回看后均显示两个 pane 的 marker 与历史输出。
- **driver RED 保留**：本次 Work 的早期尝试分别出现启动按钮坐标、日志键冲突、ACK 检测被 PSReadLine 重绘干扰、WGC 文件名解析、B 单窗格断言、返回后 scrollback 断言等驱动侧失败；均保留在早期 UUID 根，修正后最终根通过。它们不是产品缺陷，也没有改变生产生命周期合同。
- **未观测内部值**：`state-after.json` 只读回 `selectedProjectId` 与项目列表；split tree 的恢复由 WGC/运行日志/pane 身份证明，没有伪造内部 layout 或 engine 值。

## 7. 未覆盖项与剩余门槛

| 未覆盖项 | 状态 / 影响 |
|---|---|
| 完整 D5 矩阵（跨设备、WSL、移动端、远端 pane、断线重连、更多 split/关闭组合） | 未执行；本报告只覆盖本机 Windows 两个合成项目、两个 pane、单次 in-session 切换 |
| 真实 Ghostty 引擎 | 未接入；本运行 feature-off，实际引擎为 Alacritty |
| 应用重启后的 split tree/身份恢复 | 本轮只做同 main 的 A→B→A；跨进程重启合同由既有 §13 定向验证。2026-12-06 后续已在真实 main 补验布局/两个 terminal ID/split tree/创建偏好/新 PTY live（[重启报告](phase3-product-restart.md)）；可见像素/实际几何因断开会话未验证 |
| 更多 pane / split cap / close split / 拖拽比例 | 未执行 |
| 其他平台、跨引擎、性能、打包、签名/公证 | 未执行；按原 Spec 门槛 |
| T0.6 / G3–G6 / T2.1 / T3.5 / Phase 2/4/5 / 发布 | 仍按原依赖与用户确认；本轮不释放 |
| 生产输出/输入历史落盘 | 未新增；capture 仅调试，不是恢复数据 |

**本子范围无需新增用户材料、VM、签署或授权。** 其他缺口所需的平台/技术路线/发布确认按原 Spec；不因本报告新增门槛。

## 8. 实际命令与退出码

| 命令 | 退出码 |
|---|---:|
| `cargo build --locked --offline -p codux --bin codux --message-format=json` | 0（1m00s，features=[]） |
| `python -B target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/prepare.py` | 0（PREFLIGHT PASS） |
| `python -B target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/drive.py` | 0（complete-pass） |
| `python -B target/t36-product-split-76218c3a-6e11-405f-82b9-1b96f1ef5b2f/verify.py` | 0（VERIFY PASS） |
| `git diff --check`（文档增量后） | 0 |

**阶段状态：T3.6 / G9 / Phase 3 仍开放。** 本次只释放上述 Windows 真实 main 的拆分/双项目切回/会话复用子范围；Ghostty 集成、完整 D5、其他平台/设备/引擎与发布门槛不变。
