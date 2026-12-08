# T3.6 — Windows 真实主入口普通本地 PTY 生命周期实测

**2026-12-06：有限子范围 PASS（最终严格驱动 exit 0）；T3.6 / G9 / Phase 3 仍开放。** 本次两次实际启动无参数产品并触发真实普通本地 PTY；首次辅助驱动 RED、第二次通过。并非空入口或 test-only seam。marker 为合成数据，raw capture 不等于 VT 像素渲染。关联 implement-spec、continue-nonblocking、backend-default、backend-setting；restart-recovery-contract 不变。

## 1. 前置、身份与门控

- 工作区保持 `I:\AI\codux`；首次 `target/t36-product-pty-1a249465ab8/`、最终 `target/t36-product-pty-1a2494a95b6/`。无生产代码、feature、lock、wire/identity、留存策略、生产输出/输入历史落盘变更；未提交、推送、发布、下载/安装。
- 复用 [§14.1 原 offline locked 构建](phase3-lifecycle-regression.md#141-构建与启动前语义门控)（`cargo build --locked --offline -p codux --bin codux --message-format=json` exit 0），[Cargo artifact](../../../../target/t36-full-entry-c7d3ac82-419d-4b14-bc6b-82e88d8a2be3/build.jsonl) 的 codux/codux_terminal_core features 均空。原构建 HEAD `fe7606f8fdab7b5a305e01438d516b763337339b`（未提交工作树构建，不等于仅 HEAD）。当前 183746560 bytes `target/debug/codux.exe` SHA-256 `ADDCEF16F8CD3D1FF54A1BAC76AE156F2E25044CC09CFCD049CFD7898664BEBF` 完全一致，故不重建。原 [linkage](../../../../target/t36-sentinel-3530630d-8a4f-4efd-820f-6a65c5d38afb/linkage.log) 链 `codux-10c317b0c659bbd5 → codux-runtime-7eaebab85c052b7e → codux-git-05e92b1b16464939 → git2-ce62d74e55e61ffb → libgit2-sys-f5c208d41d128f37`，三份 rlib 实测 hash 精确匹配原记录（git2 0.21.0/libgit2 1.9.3）。Alacritty 默认、Ghostty feature-off、系统 PTY。
- [§14.5 旧 RED](phase3-lifecycle-regression.md#145-选中合成项目普通本地-pty安全预检实际阻塞)、[§14.6 六原生探针](phase3-lifecycle-regression.md#146-malformed-git-哨兵原生对照与初始化边界) 原样保留；复用固定 malformed .git 字节，不创建有效子仓库、不运行旧探针。前后均 size43、attributes33（ReadOnly+Archive，普通非 reparse）、SHA-256 `69965cef7c00446cf183e6d1617998760734230978b9ced217d000bfac783bd6`，资产保留：[首次前](../../../../target/t36-product-pty-1a249465ab8/sentinel-before.json)/[后](../../../../target/t36-product-pty-1a249465ab8/sentinel-after.json)；[最终前](../../../../target/t36-product-pty-1a2494a95b6/sentinel-before.json)/[后](../../../../target/t36-product-pty-1a2494a95b6/sentinel-after.json)。
- [§14.7](phase3-lifecycle-regression.md#147-windows-git-安装元数据与本地路径边界)（action_dc09ddfa-94d9-4ee6-a35d-02bbda804cf8）许可固定初始化元数据只读观察。本次每个新根 [首轮](../../../../target/t36-product-pty-1a249465ab8/metadata.json)/[最终](../../../../target/t36-product-pty-1a2494a95b6/metadata.json) 重新核四项 InstallLocation：64-bit KEY_READ，HKCU 两项及 HKLM 显式 Wow6432Node 缺失(2)，HKLM 原生 Git_is1 REG_SZ `C:\Program Files\Git\`；源码推断第3项短路，并非 syscall trace。最小 System32 PATH 的 git.exe、git.exe.exe、git.exe.cmd、git.cmd、git.cmd.exe、git.cmd.cmd 六候选缺失；C/I 直接本地固定卷，逐级现存祖先无 reparse/offline；必要 etc/templates、合成 HOME/XDG/ProgramData 等均通过。[额外候选属性](../../../../target/t36-product-pty-1a2494a95b6/fixture-paths.json) 含产品、编译器、PowerShell、parser、capture、bundled ConPTY 对。只查询固定路径属性/注册表值及已有历史证据，不执行系统 Git、不主动打开真实 Git config、凭据或有效 repository。
- [完整替换环境](../../../../target/t36-product-pty-1a2494a95b6/environment.json)（[首轮](../../../../target/t36-product-pty-1a249465ab8/environment.json)）：HOME/USERPROFILE/HOMEDRIVE/HOMEPATH、APPDATA/LOCALAPPDATA、ProgramData/ALLUSERSPROFILE/PUBLIC、TEMP/TMP/XDG 重定向，空 Git 配置、System32 PATH、死代理、CODUX_AI_RUNTIME_DETECT=0，无实际账户 token/provider/配置路径继承。死代理/Job 非 OS 文件/网络隔离；仅本 Job PID 的 inet 采样未触发非 loopback remote 断言，不是网络 trace。
- 复用 §14 独立实际 Rust settings parser（[源码](../../../../target/t36-product-pty-1a2494a95b6/settings-check.rs)），与原精确 runtime rlib 链接，SHA-256 `FC88DED50A3CC631066F98DEB85F741F7E25D74107B9FE5DC820E953DC768EC5`。前后实际 typed/summary/UpdateService gate 均 exit 0：Alacritty，update/remote/WSL/pet/ai.memory 两自动项 false，provider/device 0、remote host/token 空、sleep off、support/temp 根内，文件读取字节不变；settings 显式 terminalShell 为 wrapper 绝对路径，state 仅一个 local 合成项目及 selected ID。
- `crates/codux-terminal-pty/src/lib.rs:847+` Windows InteractiveLogin 只对识别的 PowerShell/pwsh 加 hook 参数；未知名无 initial command 则无参数。platform.rs:307+ 接受非空 shell；environment.rs:284 PowerShell hook 仅按名称。未知名 [wrapper.cs](../../../../target/t36-product-pty-1a2494a95b6/wrapper.cs) 拒绝参数或非合成 cwd，只启动固定 `C:\WINDOWS\System32\WindowsPowerShell\v1.0\powershell.exe -NoLogo -NoProfile -NonInteractive -EncodedCommand <固定合成脚本>`，再次清空环境、写 PID/cwd 证明，输出 marker 后 sleep 120s。不用真实 hook/profile、cmd AutoRun、trigger、真实 AI CLI/WSL/remote。最终 wrapper SHA-256 `0881D15E8C65DE14FC6CF1758DEDEC67EF32C2394095EFCFFD907FDF0211BDA8`，固定 PS SHA-256 `0FF6F2C94BC7E2833A5F7E16DE1622E5DBA70396F31C7D5F56381870317E8C46`，[身份](../../../../target/t36-product-pty-1a2494a95b6/identity.json)、[编译 argv](../../../../target/t36-product-pty-1a2494a95b6/wrapper-build-command.json)、[编译 exit 0](../../../../target/t36-product-pty-1a2494a95b6/wrapper-build-exit.txt)。
- bundled ConPTY 对 `target/debug/OpenConsole.exe` / `conpty.dll` 分别与 `apps/desktop/resources/conpty/x64/` 精确 hash 匹配：`47828C3FE080212F69DFDB39AB3673170FCC7445924C76FE003CEFD18247DD5D` / `C46DCD04F52B97F6A8CF53E8F547C85A821660BED18DE2B3344AFCD4A8389AD6`；build.rs:19–71 明确部署到产品旁，portable-pty 优先该 dll，仍为系统 PTY。第二轮只修正已知镜像判据。

## 2. 实际操作及命令

NoProfile PowerShell 主控（EncodedCommand 保留引号和 Unicode），从仓库根以每轮新根绝对路径为 $r，核心命令：

| 命令 | 退出与证据 |
|---|---|
| `Get-FileHash target/debug/codux.exe`、三份 rlib、parser、ConPTY 对 | 与上列精确身份一致，[prepare.py](../../../../target/t36-product-pty-1a2494a95b6/prepare.py) 内硬断言 |
| `C:\Python313\python.exe -B "$r/prepare.py"` | [首轮0](../../../../target/t36-product-pty-1a249465ab8/prepare-exit.txt)、[最终0](../../../../target/t36-product-pty-1a2494a95b6/prepare-exit.txt)，内部 `python -I -S -B observe.py` 固定元数据观察、现存 csc.exe 离线编译 wrapper（TEMP/TMP 根内 build-tmp） |
| `C:\Python313\python.exe -B "$r/drive.py"` | [首次1](../../../../target/t36-product-pty-1a249465ab8/drive-exit.txt) / [JSONL](../../../../target/t36-product-pty-1a249465ab8/drive.jsonl) / [stderr](../../../../target/t36-product-pty-1a249465ab8/drive.stderr.log)；[最终0](../../../../target/t36-product-pty-1a2494a95b6/drive-exit.txt) / [JSONL](../../../../target/t36-product-pty-1a2494a95b6/drive.jsonl) / [stderr](../../../../target/t36-product-pty-1a2494a95b6/drive.stderr.log) |
| `C:\Python313\python.exe -B "$r/verify.py"` | [0](../../../../target/t36-product-pty-1a2494a95b6/verify-exit.txt)、[结构化回读](../../../../target/t36-product-pty-1a2494a95b6/verification.json)、[日志](../../../../target/t36-product-pty-1a2494a95b6/verify.log) |

[驱动](../../../../target/t36-product-pty-1a2494a95b6/drive.py) / [OwnedJob](../../../../target/t36-product-pty-1a2494a95b6/owned.py) 先 CreateProcess suspended（无参数、DETACHED_PROCESS、UNICODE_ENVIRONMENT、替换字典）→赋予自有 Job flags8192/no-breakaway→resume。仅 QueryInformationJobObject PID 列表及所知 PID creation/exe/ppid/inet；只核验已知产品线程 EnumThreadWindows，先 GetWindowThreadProcessId 再读标题。没有全局键鼠、全机命令行枚举、用户窗口内容扫描或系统设置更改。唯一激活为产品 HWND 定向 PostMessageW(WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_LBUTTONUP) client(844,460)：1280×820、DPI96，默认 Terminal workspace，左栏 200+208、toolbar52、pane header34、居中 start button 源码几何推导（app_lifecycle.rs/app_render.rs/workspace_views/terminal_layout.rs）。首轮 PrintWindow 两次返回 true 但黑底，Pillow 指定本次 HWND grab 报 screen grab failed；不抓取桌面、不宣称视觉定位。首轮实际 PTY capture 证实坐标命中，第二轮同几何限定。启动就绪限40s、marker限35s、WM_CLOSE 20s + 8s Job 清理；异常只关闭本次 HWND/Job，不重放历史 PID。正式日志记录普通 pending attach。

## 3. 首轮辅助驱动 RED（保留）

product PID 32180 / HWND 121381056，selected project `82586df7-94d9-432e-a425-9d68359a9ab6`；02:56:54 UTC runtime-ready，02:58:30 定向点击，33 bytes [raw capture](../../../../target/t36-product-pty-1a249465ab8/capture/terminal-gpui-term-82586df7-94d9-432e-a425-9d68359a9ab6-f2a8c985-7c5a-4c8d-a0cf-c9b44e45af97.ans)（仅初始 CSI 查询/模式字节，无 marker）。下一采样发现 PID 121652（parent 32180），`I:\AI\codux\target\debug\OpenConsole.exe` 不在驱动原名单（原名单仅考虑 System32），严格失败 exit 1，不能当 marker/完整身份链通过。此为实际 PTY 已启动后的夹具失败，而非产品启动/attach RED。仅对本次主 HWND WM_CLOSE，产品同秒自然 exit 0，Job total4/active0/terminated0，关 Job 前后均 0、无强杀；[已知 PID 再回读](../../../../target/t36-product-pty-1a249465ab8/known-pid-extra-readback.json) 32180、121652、101396 均不存在，另两个短暂成员未采集身份，不虚构 PID。parser-after 0、哨兵不变。[runtime 日志](../../../../target/t36-product-pty-1a249465ab8/appdata/Codux%20Dev/runtime-rust.log)；[首截图](../../../../target/t36-product-pty-1a249465ab8/before-click.png)/[第二截图](../../../../target/t36-product-pty-1a249465ab8/before-click-second.png) 仅黑底。核定 bundled 镜像/资源 hash、旧 Job/PID 完全清理后新根重试，只修复辅助夹具，不改产品。

## 4. 最终实际验收

本地时间 UTC+8（驱动为 UTC），项目 `04c8ebba-347a-4342-9988-4314b1c65269`，pane/session `gpui-term-04c8ebba-347a-4342-9988-4314b1c65269-ece8f619-c652-4c36-a705-687571667023`；[正式 runtime 日志](../../../../target/t36-product-pty-1a2494a95b6/appdata/Codux%20Dev/runtime-rust.log) / [驱动 JSONL](../../../../target/t36-product-pty-1a2494a95b6/drive.jsonl)。

| 验收点 | 结果 / 实际断言 |
|---|---|
| 无参数 main、选中项目 | PASS：10:59:23 suspended→Job→resume，PID 123292 / HWND 89726330、visible Codux Dev；10:59:25.991 `app_runtime_ready start projects=1 selected=<该ID>`，25.993 finish elapsed_ms=2 同 ID；10:59:26.075 后台 start /26.230 finish |
| Git 发现/刷新 | 所测 PASS：实际 worktree exclude/refresh 的 malformed .git 错误，`repo=false remote_refresh=skipped` 路径均为合成项目；哨兵不变；非任意项目/系统调用 trace |
| dormant→普通 pane attach | PASS：点击前 Job total1/active1、capture 空；10:59:28.572 `pending_view restored_bytes=0 restored_tail_bytes=0`、terminal-focus；28.832 `pty_attach elapsed_ms=129`；28.835 `attach_pending elapsed_ms=261 ok=1 total=1 error=none`；28.837 `first_output bytes=4 attach_total_ms=262`，均同 pane ID。另有 `initial_layout_timeout wait_ms=128`，保留，不冒称像素布局时限通过 |
| 合成 marker | PASS（raw）：[.ans](../../../../target/t36-product-pty-1a2494a95b6/capture/terminal-gpui-term-04c8ebba-347a-4342-9988-4314b1c65269-ece8f619-c652-4c36-a705-687571667023.ans) 共70 bytes，SHA-256 `985a315b70d834efdc1ff6edcf00981e5cba06e3cce65e711a378ce39ec01ba1`；[.idx](../../../../target/t36-product-pty-1a2494a95b6/capture/terminal-gpui-term-04c8ebba-347a-4342-9988-4314b1c65269-ece8f619-c652-4c36-a705-687571667023.idx) read boundary；`T36-PTY-1c5f879ed88b4c24 PID=112268\r\n` exact 恰一次，前缀33 bytes ConPTY CSI。非像素渲染、非跨进程恢复 |
| wrapper/shell 身份 | PASS：同 Job 内四个 PID，creation/exe/PPID 核对；[wrapper proof](../../../../target/t36-product-pty-1a2494a95b6/wrapper-proof.txt) / [shell proof](../../../../target/t36-product-pty-1a2494a95b6/shell-proof.txt) 独立证明同 cwd、同 shell PID，见下表 |
| WM_CLOSE 自然退出 | PASS：10:59:32 重新验明主 HWND，PostMessageW(WM_CLOSE) 后同秒 Wait exit **0**，外 Job 关闭前 total4 active0 terminated0，无 forced-cleanup |
| 自有进程清理 | PASS：[creation identity 回读](../../../../target/t36-product-pty-1a2494a95b6/pid-readback.json) 四原身份均消失；[最终复核](../../../../target/t36-product-pty-1a2494a95b6/verification.json) 四个产品/子 PID 及两个 parser PID 均不存在；两 parser Job 各 total1 active0 exit0 |
| 前后 settings/state 隔离门控 | PASS：[parser-before](../../../../target/t36-product-pty-1a2494a95b6/parser-before.log)/[parser-after](../../../../target/t36-product-pty-1a2494a95b6/parser-after.log) 均0；[settings-before](../../../../target/t36-product-pty-1a2494a95b6/settings-before.json)/[after](../../../../target/t36-product-pty-1a2494a95b6/settings-after.json) 及 [state-before](../../../../target/t36-product-pty-1a2494a95b6/state-before.json)/[after](../../../../target/t36-product-pty-1a2494a95b6/state-after.json) JSON 语义完全相同，唯一 local 合成项目、selected 保留，Alacritty 和精确 wrapper；哨兵 size43/attrs33/hash 不变 |
| VT 像素渲染 / 初始布局时限 | **未验证**：[before](../../../../target/t36-product-pty-1a2494a95b6/before-click.png)/[after](../../../../target/t36-product-pty-1a2494a95b6/after-marker.png) PrintWindow 返回成功但仅黑底无有效文字，两次 RGB 统计相同。capture、first_output、terminal-focus 不是像素证明；initial_layout_timeout 实际出现但后续 attach ok，不据此判断真实渲染产品 RED |

### 进程身份（creation UNIX epoch 秒）

| PID | creation | PPID | 镜像 |
|---:|---:|---:|---|
|123292|1796525963.0133643|118636（驱动）|`I:\AI\codux\target\debug\codux.exe`|
|89148|1796525968.7318463|123292|`I:\AI\codux\target\debug\OpenConsole.exe`|
|102960|1796525968.7726266|123292|`I:\AI\codux\target\t36-product-pty-1a2494a95b6\t36-local-fixture.exe`|
|112268|1796525968.9143891|102960|`C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe`|

[known-pids.json](../../../../target/t36-product-pty-1a2494a95b6/known-pids.json)；两个 proof cwd 均 `I:\AI\codux\target\t36-product-pty-1a2494a95b6\project`；wrapper 写 102960|112268|<project>，shell 用实际 $PID 写 112268|<project>，marker 后缀同 112268。关闭前仍观测四者 active。verify.py BOM-aware 核对两轮原始 RED/exit、项目、attach、marker 次数、前后 settings/state、哨兵、PID 消失，独立 exit0；[原始汇总](../../../../target/t36-product-pty-1a2494a95b6/verification.json) 列所有新根资产。

## 5. 结论、剩余缺口与条件

**本层通过**：真实 Windows main / selected / projects1 / 普通 pane attach / raw marker / 产品→wrapper→NoProfile shell / WM_CLOSE 自然 exit0 / 自有 Job/PID 清理 / 退出后门控。内部隔离方法阻塞已解决，无需新的 VM、签署或测试授权。实际观察无有效仓库或非 loopback 连接异常；不是 OS 级文件/网络 trace。未主动读真实项目配置或凭据，未启动真实 AI CLI/WSL/remote，未做全机进程/窗口扫查。capture 只限本次合成测试证据，不新增生产输出/输入历史持久化；回读 state/settings 相同，不宣称扫描所有数据库证明绝无敏感数据。

| 剩余要求 | 证据/影响 | 推荐补救与确需用户提供 |
|---|---|---|
| T3.6/G9 实际 VT 像素/初始布局时限及其他完整产品场景 | 黑底 PrintWindow、initial_layout_timeout；本轮 attach/log/raw marker 与退出已绿，不证明像素/所有 tick、其他用户流程 | 可可靠观测本次 HWND 局部图像的环境下验证 marker/布局，查 initial layout 时限；无需用户签署，若确需具体可视环境按实际缺失说明 |
| D5/D8 低于留存上限正式 history proof/旧 peer | [超留存 §14](phase3-retention-boundary.md#14-2026-12-06-core-内部历史起点与导出完整性跟踪) core 准备层已绿；wire/消费者未接入 | 接入与 session/代次绑定的原子 proof、未知时安全退化兼容旧 peer；只有合同改变才需具体取舍确认 |
| 真实超留存/500/2000/200k/绝对行身份/reflow/缺失数据/alt raw | 既有饱和窗口安全拒绝不是恢复成功，未改限制 | 按原 Spec 明确恢复/可见拒绝边界及数据来源；合同选择才需用户确认 |
| restart-recovery-contract | §13 修订合同 Windows 定向通过，旧 marker 0/预期1 RED 保留；本轮 raw 非磁盘 replay | 不重开已确认合同，不新增生产历史落盘，已有 tail 仍须安全 replay 无输入应答。无需用户再次确认 |
| G3–G6/T0.6、T2.1/T3.5、跨设备/WSL/移动端/其他平台/跨引擎、Phase2/4/5及发布 | 仅 Windows feature-off Alacritty 本机；Debian10、Windows 生产路线、macOS 双架构、真 Ghostty 及性能功能矩阵仍开放，T3.5←T2.1 | 按原 Spec 的相应环境、设备/WSL 授权、真实 Ghostty 和发布用户确认逐项补齐；本轮无发布授权 |

**T3.6/G9/Phase 3 不关闭；** 不重开 Phase1 Windows-only 或无落盘重启合同，不重放历史 UNKNOWN，不阻断其他非阻断授权工作。


## 6. 2026-12-06 显示/初始布局补证（独立 AFK）

**结论：当前观测通道 RED，产品显示与初始实际布局仍未验证（非产品 RED）。** 此次只启动三次自有原生观察探针，没有重新启动 Codux、PTY、parser 或历史探针；§1–5 原实际产品生命周期子范围仍 PASS，旧 RED 原样保留。关联 `implement-spec` / `continue-nonblocking` / `backend-default` / `backend-setting`，不重开 `restart-recovery-contract`。

### 6.1 既有证据与当前构建

- 只读复核最终根的 verification/driver/prepare/owned、完整环境、identity/known-pids、runtime log、两 PNG。四个已有产品/子进程原 creation/exe 身份及两个 parser PID 当前均不存在（123292/89148/102960/112268/48716/115612）；没有访问旧 HWND 或向旧 PID 重发操作。旧驱动/verify 0、实际 raw 70 bytes 唯一 marker、同 pane attach ok、自然 exit0 与 Job active0 继续作为对应子范围证据。
- 当前 `target/debug/codux.exe` hash 仍为 `ADDCEF16F8CD3D1FF54A1BAC76AE156F2E25044CC09CFCD049CFD7898664BEBF`，HEAD 仍为 `fe7606f8fdab7b5a305e01438d516b763337339b`。原 cargo JSONL 的 codux/codux_terminal_core features 均 []，不是 Ghostty 构建。注意源码已漂移：同根独立 runtime 完整性准备层的 `session.rs` 最后修改 11:19:42（hash `86DC4AA2BDC18C00E275C2FDAB8998B6660E83EFF6226161055A32D6FA893C7E`），exe 是 09:00:54，已通过的是新源码 cargo check 而非重新链接的产品。因此旧 exe 只能用于解释历史运行；新真实运行前需 offline locked rebuild 并重新固定 artifact/parser/linkage 身份。因本轮观测预检失败，没有无意义重建或重跑既有矩阵。
- 两旧 PNG 实际 1280×820，文件 SHA-256 均 `5d7511a387efeb763f2b6cf88223b36e6d9b5a953b8b128004e57cba92728285`，Pillow RGB 差分 bbox=None；实际查看 after PNG 仅暗色图及顶缘，不可辨文字。相同 PNG 不等于画面没变；raw 及 first_output 也不等于像素。独立只读核对见[脚本](../../../../target/t36-display-observe-20261206/readback.py)/[结构化结果](../../../../target/t36-display-observe-20261206/verification.json)/[退出0](../../../../target/t36-display-observe-20261206/readback-exit.txt)。

### 6.2 初始布局链与 timeout 的确切含义（源码核查）

1. `apps/desktop/src/app/workspace_views/terminal_layout.rs:557+` 的 dormant “Click to start terminal” 经 deferred app update；`terminal_worktree_actions/terminal_mount.rs:83–138` 构造 pending pane/view、写入 slot 和 registry，再调用 `spawn_attach_pending_terminals`。`terminal_layout.rs:181–249` 在 GPUI cx.spawn 内 await runtime spawn_blocking，具体每 pane 又用 thread::spawn；wait 发生在该后台线程，不是 GPUI UI 线程同步等待。故不能把 128ms 当 UI 卡死或主线程被阻塞 128ms。
2. `terminal/pane.rs:141–187, 577–590` 建立一次性 mpsc 初始布局通道；`terminal/render.rs:1+` measure_cell、构建 TerminalElement；`terminal/element.rs:50–140` 在 prepaint 按实际 bounds 减 padding 计算 grid（最少 20 cols/1 row）、更新 layout metrics、`session.record_layout(cols, rows)`。pane.rs:951–969 写 last_resize 并 take/send tx，resize(864–886) 也能发送一次；现有 layout_urls.rs 单测验证首发一次而非实际画面。prepaint 之后模型 resize/sync、prepare_paint；element.rs:142+ paint_prepared 才绘制可见 cells/text/cursor，GPUI 后续提交 scene/GPU present。布局记录或模型 trace 早于最终呈现，均不能作像素证据。
3. `pane.rs:383–388` recv_timeout(...).ok()；`config.rs:116` 常量是 **120ms**，实际日志 wait_ms=128（调度/计时的实测值，不是配置值或新增用户硬阈值）。None 说明该等待未得到尺寸（包括 channel disconnect），不是断言 PTY 尺寸/最终布局错误。旧日志 pending 10:59:28.572 → attach 28.832（129ms）→ timeout 28.833 → attach_pending 28.835（261ms ok=1）→ first_output 28.837；timeout log 在创建/绑定之后打印，不能据日志时间推断它当时才开始等待。
4. 普通本地 `attach_pending_session`（pane.rs:192–254）用 terminal_config 默认 cols/rows 创建或 attach，不像 hosted 分支直接覆盖初始尺寸；`TerminalSessionBinding::attach`（pane.rs:606–625）在锁内取 last_resize，若已有真实尺寸则 resize_viewport。若首 layout 晚于 attach，prepaint 首次 claim_local_viewport（pane.rs:890–909，已有 local ownership 时对不同尺寸 resize），模型尺寸变化走 view.rs:260–295 debounce/flush 或 fallback session.resize。初始等待超时后仍有明确的尺寸收敛路径，但没有该次真实 viewport 收敛/呈现的观测；未证实一个具体产品缺陷，更不宜用加长 timeout 当修复。若后继在可取图环境发现实际异常，先查 slot 挂载/notify→prepaint 是否执行、last_resize/owner→PTY geometry 是否在首帧/后续帧收敛、render/present 是否真正完成；最小候选范围分别是 terminal_mount/element、pane binding 与 view resize、renderer/GPUI，而非预先改生产代码。

### 6.3 GPU 局部捕获通道实测（先于产品）

历史 `drive.py:snapshot` 使用 GetDC/compatible bitmap + PrintWindow(flags=3, CLIENTONLY|RENDERFULLCONTENT) 后 GetDIBits；true 只表明 API 调用成功，未证明 GPU surface 复制。原 Pillow 指定 HWND grab 失败。原 Cargo.lock 锁定的本机 Zed checkout `b328711/crates/gpui_windows/src`：platform.rs:167 读取 GPUI_DISABLE_DIRECT_COMPOSITION（旧完整环境未设置）；window.rs:469–470 正常路径 WS_EX_NOREDIRECTIONBITMAP；directx_renderer.rs:154–164、1202 composition swap chain，225 Present；events.rs:60、1192–1217 WM_PAINT/请求 frame 不是 GDI 位图画出文本。这解释为何不能依赖 PrintWindow 的返回值。未关闭产品 DirectComposition、未更改任何系统/显示设置。

采用本机已安装 VS 2022 MSVC 14.39.33519、Windows SDK 10.0.22621.0，针对三个当次观察进程各自创建 HWND（GetWindowThreadProcessId==GetCurrentProcessId），不枚举/抓取其他窗口或桌面、不进行全局键鼠。C++ WinRT Windows.Graphics.Capture 的 CreateForWindow 是按 HWND 的 GPU 捕获通道，不调用 picker/monitor capture。硬件 D3D11 + DirectComposition + 红→蓝两色 oracle；必须帧实际读回中心区 RGB 且红、蓝分别全匹配才算通道可用；黑底/陈旧帧/仅 API 初始化不能通过。

在 `target/t36-display-observe-20261206/` 编译和运行（INCLUDE/LIB 指向上述现存 SDK/MSVC，TEMP/TMP 限于新根）：

| 命令（从新根运行） | 实际 exit / 结果 |
|---|---|
| `cl.exe /nologo /EHsc /std:c++17 /utf-8 preflight.cpp /link d3d11.lib windowsapp.lib user32.lib`；`preflight.exe` | 编译0、运行0；[源码](../../../../target/t36-display-observe-20261206/preflight.cpp)、[log](../../../../target/t36-display-observe-20261206/preflight.log)：PID82964，session1，当前线程桌面 `CodexSandboxDesktop-ad9cbefb8b6db3f54ea2b14894768ca4`；IsSupported=1、硬件 D3D11CreateDevice=0、仅自有 HWND CreateForWindow=0；不是帧通过。 |
| `cl.exe /nologo /EHsc /std:c++17 /utf-8 gpu-frame.cpp /link d3d11.lib dxgi.lib dcomp.lib windowsapp.lib user32.lib` | 首次编译2（Windows 与 winrt::Windows namespace 歧义，[RED](../../../../target/t36-display-observe-20261206/gpu-compile-red.log)），修限定名后编译0，[源码](../../../../target/t36-display-observe-20261206/gpu-frame.cpp)。 |
| `gpu-frame.exe` | **5**；PID94428/HWND0x08E01FA8；GPU red Present HRESULT=0x087a0001（本机 SDK winerror.h 定义 DXGI_STATUS_OCCLUDED），捕获 item size=0×0，frame pool 失败 HRESULT=0x80070057；[日志](../../../../target/t36-display-observe-20261206/gpu-frame.log)/[exit](../../../../target/t36-display-observe-20261206/gpu-frame-exit.txt)。红蓝帧 oracle 未通过。 |
| `cl.exe /nologo /EHsc /std:c++17 /utf-8 gpu-normal.cpp /link d3d11.lib dxgi.lib dcomp.lib windowsapp.lib user32.lib`；`gpu-normal.exe` | 编译0、运行 **7**，普通 WS_OVERLAPPEDWINDOW（移除 NOREDIRECTIONBITMAP），non-activated 自有窗口 PID66260/HWND0x02E017B4；pump 约1s 后 client384×221、visible=1、minimized=0，却仍 Present OCCLUDED 与 WGC item 0×0；明确阻止 frame pool。 [源码](../../../../target/t36-display-observe-20261206/gpu-normal.cpp)/[日志](../../../../target/t36-display-observe-20261206/gpu-normal.log)/[exit](../../../../target/t36-display-observe-20261206/gpu-normal-exit.txt)。 |
| `C:\Python313\python.exe -B target/t36-display-observe-20261206/readback.py`（仓库根） | 0，仅核验预检/失败码、旧证据、hash/features、PNG 相同及九个已知 PID 均不存在；不是显示 PASS。[JSON](../../../../target/t36-display-observe-20261206/verification.json)。 |

测试窗口均退出，三探针 PID 均不存在，没有需要清理的自有窗口/进程；未操作旧 HWND、不切换桌面、不抓取其他用户窗口/屏幕、不安装/下载组件。不称此次探针失败清理为产品正常退出，产品/Job/WM_CLOSE 本轮未执行。WGC 0×0 及 GPU Present OCCLUDED 在独立合成窗口亦出现，从而证明此观测环境缺少实际可捕获合成帧（并非 Codux 专属失败）。对当前 sandbox desktop 的结论受限于所测通道；不声称已穷尽所有 GPU/OS 捕获方法、也不把该关联当作历史 128ms 的唯一因果解释。

### 6.4 具体剩余条件

- **显示/实际布局尚未验收**。真正缺失的是同一授权执行环境中的可呈现 Windows DWM 桌面，能让 strictly own HWND 的 WGC/等效局部读回获得非零尺寸实际 GPU 帧，并通过两个已知不同颜色的 oracle（不是仅可见 HWND、Present success 或 CreateForWindow success）。若现有 runner 无此条件，只需提供可局部取图的已授权 Windows 图形会话/runner；不要求 VM、签署、全局屏幕访问、改变隐私/显示设置或扩大凭据/网络权限。可视环境允许后先完成通道正例，再 offline locked 重建并复核当前源码/feature-off 与 Rust parser/linkage；若有新 root，重新执行 §1–2 所有隔离门控（固定四项 Git 安装元数据/本地路径、43-byte 只读 malformed .git、完整 env 替换、关闭门控、固定 NoProfile wrapper、bundled ConPTY hash；无真实 repo/config/凭据/trigger/AI CLI/WSL），只运行一次最小真实无参数 main + 普通 attach。验证初始 pane 非裁切、实际可辨唯一 marker、可见 cells 与合理 viewport/后续尺寸收敛，区分首帧迟到与持久错位；记录观察时间和实际产品原日志，不新增 128ms 阈值。按自有 Job/PID creation/exe、WM_CLOSE 自然退出0、active0/无强杀及前后 parser/哨兵门控收尾。若充分取图后发现具体缺陷，以实际因果数据与直接受影响验证提出最小修复，不预先改生产代码。
- 本轮不加生产 seam、不改 wire/identity、消费者、500/2000/200k、生产历史落盘、Ghostty/FFI/native、依赖/lock/系统 PTY，不提交/推送/发布。独立 runtime §15 的增量保持原样。T3.6/G9/Phase3 仍开放，Phase1 Windows-only 及 §13 重启合同不重开；旧 marker0/预期1 RED、正式 history proof/旧 peer、超留存和全部原平台、阶段及发布门槛保持，非阻断工作可继续。

## 7. 2026-12-06 Pi/RDP 显示通道正例与最小真实入口显示/布局补验

**结论：本 Work 的显示观测条件在 Pi 的 RDP 会话中成立；一次最小真实无参数产品运行已取得可见 marker 像素、初始 pane/grid 布局及 viewport 收敛证据，未发现产品显示缺陷。T3.6/G9/Phase 3 仍因其他独立门槛保持开放；§6 的 CodexSandboxDesktop RED 原样保留。**

### 7.1 实际执行上下文与通道正例

| 项目 | 实际观察 |
|---|---|
| 执行上下文 | 本进程 PID 106936，Session 1，WindowStation `WinSta0`，ThreadDesktop `Default`，InputDesktop `Default`；RDP `rdp-tcp#0` Active；屏幕 1680×1050；DWM 组合 enabled=1 |
| 与前序差异 | 前序 §6 preflight 为 `Session 1 / CodexSandboxDesktop-ad9...`；本轮为真实 `WinSta0\Default`，不是同一桌面 |
| 通道探针 | [probe.cpp](../../../../target/t36-pi-gpu-probe-20261206/probe.cpp) / [probe.log](../../../../target/t36-pi-gpu-probe-20261206/probe.log) / [probe-verification.json](../../../../target/t36-pi-gpu-probe-20261206/probe-verification.json) |
| GDI 自有 HWND | WGC 466×263，红/蓝中心区均 30756/30756（100%） |
| DirectComposition 自有 HWND | WGC 466×263，Present 红/蓝均 `0x00000000`，红/蓝均 30756/30756（100%） |
| DComp + `WS_EX_NOREDIRECTIONBITMAP`（GPUI 同款） | WGC 480×270，Present 均 `0x00000000`，红/蓝均 32400/32400（100%） |
| 结论 | `CHANNEL POSITIVE`；仅覆盖本次自有 HWND，未做全桌面捕获，未改系统/显示/隐私设置；不把它泛化到所有环境 |

### 7.2 当前构建与隔离门控

- 当前 worktree（HEAD `fe7606f8...`，含既有未提交改动）`cargo build --locked --offline -p codux --bin codux --message-format=json` exit 0，1m16s；[build.jsonl](../../../../target/t36-pi-display-20261206/build.jsonl) / [build-exit](../../../../target/t36-pi-display-20261206/build-exit.txt) / [build-identity](../../../../target/t36-pi-display-20261206/build-identity.json)。
- 新 exe `target/debug/codux.exe` 183746560 bytes，SHA-256 `B20838C3EC928CAB154CB0D46EF820DCC8A3C09743B88DC8392FE1358F24C378`；Cargo artifact features `[]`（feature-off），HEAD 与源码 hash 记录在 build-identity；不是旧 `ADDCEF16...` exe。
- 独立 Rust parser 重新链接当前 `libcodux_runtime-7eaebab85c052b7e.rlib`（内容 SHA-256 `0B6D954C...`），parser SHA-256 `C1E232AFE866375BEEDC6F84958C953E348A1F37040DA7DB0EB6F6D3EC996A66`；[parser-build.log](../../../../target/t36-pi-display-20261206/parser-build.log)。
- 新根 `target/t36-pi-display-20261206/`：prepare exit 0；固定 Git 安装元数据四项、C/I 本地路径、43-byte malformed `.git`（attrs 33，SHA-256 `69965CEF...`）前后不变；完整替换环境、空 provider/device、更新/remote/WSL/pet/ai.memory 关闭；bundled ConPTY 两 hash 与既有记录一致；NoProfile wrapper；parser-before 0。

### 7.3 唯一一次真实入口运行与显示证据

- 产品 PID **100828** / HWND **39720796**，`Codux Dev`，client **1280×820** @96 DPI；suspended→Job→resume；runtime-ready `projects=1 selected=d93b0dc1-...`；点击 client (844,460) 后 `pty_attach` 153ms、`initial_layout_ready cols=107 rows=32 wait_ms=34`、`attach_pending ... ok=1 total=1 error=none`、`first_output bytes=4`。本轮 **未出现** 旧 §14.8 的 `initial_layout_timeout`；不据此声称历史 timeout 已被修复，只记录本次实际成功路径。
- raw capture 139 bytes，唯一 marker `T36-PTY-889c0f6539c14e81 PID=31824` 恰一次，并含 `\x1b[48;2;255;0;255m` 背景序列；[capture .ans](../../../../target/t36-pi-display-20261206/capture/terminal-gpui-term-d93b0dc1-b266-488c-942e-5cbe5bfef4f1-d13ae42f-8686-49ed-a3bc-f892c3b44e19.ans) 与 [runtime log](../../../../target/t36-pi-display-20261206/appdata/Codux%20Dev/runtime-rust.log)。
- WGC 产品帧（`capture_hwnd.exe` 先核 HWND owner PID/creation/exe；只用 `GraphicsCaptureItem`/`Direct3D11CaptureFramePool` 取窗口合成帧，未读取产品 swap-chain/backing texture）：
  - marker 帧 1282×821，洋红像素 12420，bbox **430,107,1068,127**；
  - settled1 12428、settled2 12428，bbox 完全相同；settled1/settled2 raw SHA-256 均为 `41AE6647...`（字节完全相同）；
  - marker 行文字 ink bbox **430,112,691,127**（999 个非洋红像素），背景延伸到 x=1068；[marker crop](../../../../target/t36-pi-display-20261206/wgc/marker-marker-crop.png) 可辨 `T36-PTY-889c0f6539c14e81 PID=31824`。
- 同帧测得 pane 边框：左 409–418、右 1271–1279、上 52–61、下 782–791；终端内容区 419..1270 × 62..781。marker 行 82 cells × 639 px → cell ≈ **7.7927 × 21 px**；按 `cols=107 rows=32` 计算 grid ≈ **833.8×672 px**，grid 右/下边界 1263.8/779，完全落在内容区内；marker 起点 430,107 与 10 px padding + 边框/标签栏相符。即 runtime `cols=107 rows=32` 与可见 grid 几何一致，不是仅日志推断。
- ready 帧显示 “Terminal is not running / Click to start terminal”；点击后 marker 出现。PrintWindow 本轮也不再是黑底（before/after mean≈225），但主证据仍是 WGC，不把 PrintWindow 当 GPU 像素证明。
- WM_CLOSE 自然 exit **0**；关闭 Job 前 total **4** / active **0** / terminated **0**，无 forced-cleanup；四自有 PID 均消失；parser-after 0；sentinel/settings/state 语义前后相同。

### 7.4 范围边界与剩余条件

- 本 Work 关闭的是：本次 Pi/RDP 会话中“自有 HWND 局部 GPU 取图通道”与“本次真实入口 marker 可见像素/初始 pane-grid 布局/viewport 收敛”子范围。未发现可归因的产品显示缺陷；未改生产代码、未加 seam、未改 timeout、未改 wire/identity/留存/Ghostty/FFI/system PTY。
- 不关闭 T3.6/G9/Phase 3：其他完整产品场景、跨设备/WSL/其他平台、真实 Ghostty、正式 history proof/旧 peer、500/2000/200k/超留存、G3–G6/T0.6/T2.1/T3.5、Phase2/4/5 与发布确认仍按原 Spec 开放。通道正例仅限本次 Pi RDP 会话，不外推到未测 runner。
- 无新增用户材料/签署/VM 条件；后续其他缺口仍按其原始条件处理。
