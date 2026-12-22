# 方案 A 实现和双机验收记录

2026-12-22　·　Windows x64 开发试用版　·　[设计定稿](design.md)　·　[验收矩阵](tasks.md#acceptance)　·　[协议](../../../protocol.md#paired-machine-workspaces)

**进度**　主窗口切机、主机侧业务路由和内嵌桌面已经接入生产代码。Windows 上已用原生窗口、真实协议和合成视频完成回环测试。还需独立的 A、B 两台授权电脑验证真实网络、屏幕和系统输入。发布和归档留到这些验收完成后。

## 先试用

A 是控制端，B 是被控端。工作区连接复用 Codux 的设备配对。桌面另走 TailRemote 的 HTTPS 和 WebRTC。仅选择 B 不会开始桌面采集。

1. 两端使用本次构建的同一版 Codux。完整复制试用目录内的 `Codux` 文件夹，保留 `runtime-root` 与 `tailremote`。开发构建没有签名，先核验来源和文件。目录与正式安装分开，直接启动仍会访问当前 Windows 用户的 Codux 数据。做隔离验证时请使用专用测试账户和项目，避免同时打开同一份档案。
2. 在 B 打开「本机设置 → 远程」，开启远程主机，按现有流程配对 A。A 在左上角 Codux 下方点击计算机名，选择 B。首次连接先核对身份和项目列表。选择器可按 Tab 聚焦，用 Enter 或空格打开，Esc 取消。已配对和在线分别显示。
3. B 拥有的任务、文件、Git、终端、触发器和统计由 B 处理。返回本机可恢复 A 的工作进度。A 的语言、主题、更新、配对仍在本机设置中。B 的统计页可修改 B 的缓存统计口径。
4. 如需操作 B 的屏幕，在 B 的远程设置中选择下面的一种模式，填入 B 的 HTTPS **根地址**，开启桌面访问并为 A 单独授权。已有配对默认不授予桌面控制。切换提供方后重新核对地址和授权。
5. 在 A 点击「统计」右侧的「桌面」。即使 B 没有项目也能进入。首次使用或地址改变时对照 B 的实际地址，确认后打开。受管模式可释放控制继续观看，确认后再手动接管。离开桌面或切机结束本次查看。主动重试首屏加载会先请求关闭旧记录。未确认释放时退出并提示状态。
6. 在 B 的设备行可查看并断开该设备的受管会话。关闭设备桌面权限会阻止再次接入，项目与终端仍可使用。若需一并撤销工作区权限，移除配对。

| 模式 | B 上的准备 | 断开范围 |
| --- | --- | --- |
| 受管 | Windows x64，已登录的交互式会话。按[受管组件说明](../../../../tools/tailremote/README.md)检查私有 Tailscale Serve。B 的 `https://<B 的 DNS 名>:8443` 根路径转到 `http://127.0.0.1:17583`，关闭该端点的 Funnel。Codux 检查已有映射，不代改网络 | B 校验具体连接、设备、授权代次和启动记录。关闭一条记录只结束该会话。设备撤权关闭该设备的全部受管记录。控制管道关闭时 Host 清理剩余记录 |
| 独立 | B 自行安装兼容的 TailRemote，提供可从 A 访问的 HTTPS 根地址，保留上游授权流程。与受管实例分开使用 | 退出仅影响本窗口。关闭 Codux 的授权不能停止独立服务或其他查看器，独立服务需由其管理员管理 |

受管 Host 以当前交互式用户运行。试用版不安装驱动、特权服务或虚拟屏，不承诺操作锁屏、UAC 安全桌面或特殊安全序列。Windows 控制端需要 WebView2。macOS 控制端已有分支，未进行编译或实机验收。Linux 未提供内嵌查看器，桌面页会说明平台不支持。工作区和桌面可以分别失败。

## 从仓库复现

基线为 Codux `4994cc41ce46b9a1284f169e89251f1ed1503658` 上的当前工作区变更，应用版本 `2.1.16`。受管组件使用 [TailRemote f35f2523](https://github.com/LewisOrton/tailremote/tree/f35f2523b973c085f096e1505306072e11428e99) 与[补丁](../../../../tools/tailremote/upstream.patch)。本次环境为 Windows 10.0.26200 x64、WebView2 Runtime 159.0.4402.72、Rust 1.97.0、Node 24.22.3、Python 3.13.7。按[构建前提](../../../../tools/tailremote/README.md)准备 CMake 和 MSVC，在仓库根目录使用 PowerShell。

```powershell
cargo build --locked -p codux -p codux-wrapper-helper --release --target x86_64-pc-windows-msvc --features codux/ghostty-vt --target-dir target/codux-machine-preview
python tools/tailremote/build.py --out target/codux-machine-provider
python tools/tailremote/build.py --verify target/codux-machine-provider/tailremote
node tools/tailremote/stage-preview.mjs --provider target/codux-machine-provider/tailremote --out target/codux-machine-preview/windows-x64
```

`build.py --out` 和 `stage-preview.mjs --out` 均使用新目录。复跑时换一个空闲名称，后续路径同步调整。本次使用同一固定提交的本地 Git 副本与已核验的 Mbed TLS 3.6.4 缓存，等价选项见构建说明。试用目录复用正式打包器的资源、ConPTY、Ghostty DLL、许可证和依赖清单校验。脚本只生成未签名的本地测试文件，不生成安装程序，不改版本或发布配置。正式安装包仍按仓库版本流程构建，未默认捆绑受管组件。

- 给两台测试机复制的本地试用包为 `target/codux-machine-preview/Codux-windows-x64-trial.zip`，另附 `.zip.sha256`。本次归档 SHA-256 为 `34fc9aaa152488a1ed16b88fd52f3783262e587fba5869f9f00d9c766036697d`。已逐个比对压缩包内 586 个程序和资源文件。复现构建时以当次清单为准。
- 测试目录为 `target/codux-machine-preview/windows-x64/`，含 `Codux/Codux.exe`、配套资源和 `SHA256SUMS`。逐文件比对摘要时在该目录下按相对路径读取文件。摘要检查损坏，发行者认证和签名另行完成。
- 受管组件独立包为 `target/codux-machine-provider/CoduxTailRemote-windows-x64.zip`，本次 SHA-256 为 `2a61b18e5b54837e43f65a0fa8b96f5148994e18d627baff02c64a21aa26874e`。主机校验版本、固定补丁、完整文件集合和各文件摘要。
- `tailremote/Web/source.zip` 包含修改后的上游源码、依赖源码、补丁与构建脚本。随包提供上游许可和第三方许可，授权查看器可访问对应源码。正式分发前还需核对签名、许可和源码提供方式。

## 代码入口和不变量

| 责任 | 入口 | 实现要点 |
| --- | --- | --- |
| 主窗口与标签 | [窗口状态](../../../../apps/desktop/src/app/machine.rs)、[项目栏](../../../../apps/desktop/src/app/project_column.rs)、[视图表](../../../../apps/desktop/src/app/workspace_toolbar.rs) | 本机窗口持有各计算机的 GPUI 实体。设备 ID 和主机 ID 共同标识目标，显示名可变化。只有最新候选能提交。离开桌面先释放原会话，重选健康主机保留会话 |
| 工作区归属 | [运行时投影](../../../../apps/desktop/runtime/src/runtime_state/machine.rs)、[控制器](../../../../apps/desktop/runtime/src/remote/controller.rs)、[主机业务](../../../../apps/desktop/runtime/src/remote/host/workspace.rs) | 用 `MachineKey`、`MachineIdentity`、固定控制器和绑定项目的 `RuntimeService` 落实设计中的目标作用域。身份、实例、请求编号及订阅分别校验。不同主机同名项目、同路径、同终端 ID 仍然隔离。B 拥有的 WSL 由 B 转给其 Agent，B 另行配对的 C 不透传 |
| 项目、工作树和文件 | [项目写入](../../../../apps/desktop/runtime/src/runtime_state/machine/projects.rs)、[文件服务](../../../../apps/desktop/runtime/src/runtime_state/service_git_files/files.rs)、[WSL 转发](../../../../apps/desktop/runtime/src/remote/host/workspace_wsl.rs) | 项目清单更新不改变 B 的本地选择。保留 B 的环境与徽标。文件、Git、布局、黑板、历史和记忆按原目标分发。外部文件拖入会上传选中的本机文件。跨机目录拖放及真实附件往返仍需单独验收 |
| 共享终端 | [视图池](../../../../apps/desktop/src/terminal/shared.rs)、[主机 PTY](../../../../crates/codux-runtime-live/src/terminal_pty/session.rs)、[终端模型](../../../../apps/desktop/src/terminal/model.rs) | 同连接的单项目与整机视图共享输出恢复。视图独立持有选择、滚动和视口令牌。迟到解绑不能释放新所有者。最后视图离开不结束 B 的 PTY。新保留网格能力显式协商，无法核对历史的旧基线不会覆盖已有屏幕 |
| 统计、触发器和工作区设置 | [主事件循环](../../../../apps/desktop/src/app/machine_services.rs)、[调度](../../../../apps/desktop/src/app/triggers/remote.rs)、[统计](../../../../apps/desktop/src/app/workspace_stats/mod.rs) | 由 B 的同一个调度器执行手动和定时意图。B 按自己时区和口径计算各时间范围聚合。A 只展示当前主机当前范围的快照。设置只传 `statisticsMode`，本机配置不参与整机切换 |
| 写入与凭据 | [业务类型](../../../../crates/codux-protocol/src/workspace.rs)、[结果日志](../../../../apps/desktop/runtime/src/remote/operations.rs)、[数据库](../../../../apps/desktop/runtime/src/db/workspace.rs)、[配置投影](../../../../apps/desktop/runtime/src/remote/host/profiles.rs) | 任务备注和口径按修订号比较。写入重试使用同一意图 ID，丢包只向原主机查询结果。无法核实时保留未知。SSH 和数据库管理走主机端，配置摘要不回传已保存的凭据。原生 SQL 查询与显式执行目前支持 SQLite，其他引擎沿用 B 的工具链 |
| 设备和连接 | [传输登记](../../../../crates/codux-remote-transport/src/iroh_link/peers.rs)、[主机路由](../../../../apps/desktop/runtime/src/remote/host/transport.rs)、[授权](../../../../apps/desktop/runtime/src/remote/host/desktop.rs) | 具体认证连接由传输层提供，协议负载不能指定。精确回复和关闭使用连接标识。按设备广播与单连接回复分开。启动和撤权校验主机、实例、连接、设备授权版本和启动 ID |
| 桌面与原生 Host | [查看器](../../../../apps/desktop/src/app/remote_desktop.rs)、[控制状态](../../../../apps/desktop/src/app/remote_desktop/control.rs)、[进程管理](../../../../apps/desktop/runtime/src/remote/host/managed.rs)、[Host 适配](../../../../tools/tailremote/windows/CoduxMain.cpp)、[网页适配](../../../../tools/tailremote/web/codux.js) | 专用 WebView 限制导航来源，独立模式无 Codux 消息接口。受管启动凭据只随第一次请求头发送，Host 一次消费并限制会话 Cookie 路径。释放时立即停止发送，B 释放输入并清理暂存。确认后切为仅观看，旧代次不可重新写入 |

## 已执行的验证

| 范围 | 本次结果 |
| --- | --- |
| 全工作区与优化构建 | `cargo check --locked --workspace` 和 Windows x64 `release` 构建通过。有编译器告警，未将本轮修改扩展到无关告警清理 |
| 协议与传输 | `codux-protocol` 19 项、`codux-remote-transport` 20 项、`codux-runtime-core` 41 项，另有 `codux-protocol-ffi` 14 项通过 |
| 运行时 | 89 项整机、权限、控制器与业务测试，加测旧版接口、终端缓冲、传输及记忆共 42 项通过。3 项需要外部测试程序的用例单独执行并通过，分别验证包清单、受管管道和 stdio Agent |
| 原生界面与终端 | 90 项界面与终端相关测试、17 项 VT 专项测试、3 项 Agent 用例通过。原生双窗口按两种顺序打开，连续 96 行输出、视口交接、最后解绑及旧令牌校验通过。T36 默认、重复行、Unicode、全屏备用缓冲四组观察通过 |
| Agent、WSL 与移动端兼容 | 无头 Agent `pty`、`transport`、`serve` 通过。Windows 原生 `runtime-stdio` 子进程完成文件、工作树、会话和 PTY 交接。覆盖移动协议与 FFI，未运行实体手机及真实 WSL 发行版 |
| 受管组件 | 46 项网页用例和两个原生测试程序通过。覆盖授权消费、Cookie、并行启动、撤销、迟到提交和上传暂存清理。组件 40 个清单文件验证通过，正式打包脚本的测试模式通过 |
| 原生灰盒链路 | `CoduxApp::new` → GPUI 主窗口 → iroh 回环 → B 端事件循环。WebView2 经测试专用 HTTPS 协议适配连接本机原生测试 Host，解码真实 WebRTC H.264 合成图。B 的输入接收器只记录事件种类，不操作系统键鼠。运行空项目桌面、首次 502 重试、菜单失焦、释放、接管、断开、重开、按键中撤权与重试被拒。随后工作区继续读写 |

**时间样本**　脚本先返回一次 502，再从用户重试开始计时，到合成 H.264 首帧与可靠输入同时就绪。最终构建完成后串行三轮为 2.896、2.227、2.284 秒。并行编译优化版期间另一次为 15.919 秒，功能同样通过。这些数字只反映本机测试环境。未记录真实网络解码帧计数或跨机延迟。

<a id="evidence"></a>

## 对照 21 个验收场景

编号对应[原始验收矩阵](tasks.md#acceptance)。表中“已核对”限定在本次测试边界内，右列保留实机验收缺口。

| 编号 | 已核对 | 待核对 |
| --- | --- | --- |
| 1 | 展开与折叠键盘入口、取消、离线重试、身份错误、重名和改名后刷新 | 鼠标拖动与真实系统改名 |
| 2 | 设备与项目绑定、同路径隔离、B 端文件写入和 A 端草稿保护 | 从 B 的真实桌面改回文件并对照 A |
| 3 | B → C → B 同 ID、过期连接写入拒绝、切机保存草稿、列表与统计按代次接收 | 跨网同时延迟保存回包和统计事件 |
| 4 | B 项目推送、工作树选择保持、既有移动协议与终端布局测试 | 手机连接 A 的真实并发观察 |
| 5 | 无项目打开桌面，弹出菜单隐藏原生子窗口，Esc 恢复，退出无新 PTY | 双机不同 DPI 下窗口调整 |
| 6 | Windows WebView2 与原生 tailrtc 协商、H.264 测试画面解码 | 实屏捕获、自动编码、负坐标、多屏、缩放、音频、HEVC 与 HDR |
| 7 | 合成修饰键和鼠标按下，菜单、释放、关闭、撤权时 B 的测试接收器收到释放 | 真实拖动、中文输入、系统快捷键、全屏与声音 |
| 8 | 网页与原生暂存、提交、撤销、迟到请求隔离 | 系统剪贴板的文本和图片、真实文件选择与双向校验 |
| 9 | 未安装、清单损坏、地址错误、服务异常退出、模拟 502 后重新授权 | Tailscale、HTTPS 证书、UDP、解码器及权限故障注入 |
| 10 | B 调度器执行、重复意图只生效一次、版本冲突。A 不再复制一套调度 | 两个独立控制器和断线后持续调度 |
| 11 | 远端七天快照与 B 本机聚合指纹一致，统计口径读写和版本校验 | 跨时区、跨日边界和所有范围的真实历史 |
| 12 | 播放中 B 撤销设备权限、会话归零、按住的键鼠释放、重进被拒、工作区仍可读写。另测管道异常 | 真机控制网络中断、B 进程退出、系统桌面上的撤权 |
| 13 | 多记录隔离、Host 未安装、旧能力、无头 Agent 与兼容接口 | 上游独立模式替换、锁屏和多查看器 |
| 14 | 默认无桌面授权、旧配对读取、关闭会话、主机恢复 | 在备份的测试档案上安装并回退已发布版本 |
| 15 · S1 | 备注及设置冲突、SQLite 只读与显式写入、去重、未知结果查询 | 两个真实编辑窗口的断网冲突与手动核对 |
| 16 · S2 | 视图顺序、统计二次点击、未知键、空项目。新增 69 个键在 10 种语言中无遗漏，参数一致 | 多语言窄窗口目测和辅助技术读屏 |
| 17 · R1 | 同设备同进程重连、旧连接包与迟到关闭、重放、撤权和原生并行授权 | 多机真实 ICE 协商期间替换控制连接 |
| 18 · R2 | 同一会话双窗口，两种打开顺序、连续输出和视口旧令牌验证。断线基线另测 | 双窗口持续输出时物理断网与恢复 |
| 19 · R3 | 候选取消、身份不符、失败保留草稿、重选不重启、B 失联与同 ID 新实例 | 实际桌面拖动中叠加候选离线与当前主机失联 |
| 20 · R4 | Windows 原生展开与折叠焦点、键盘菜单和 macOS 安全区分支代码审查 | macOS 系统按钮、全屏往返和 VoiceOver |
| 21 · R5 | 释放、迟到代次拒绝、仅观看、显式接管、未确认退出、菜单期间松键及上传清理 | 独立查看器退出、系统剪贴板、换屏与真实文件传输组合 |

## 回归入口

以下程序仅用专门创建的临时数据和测试配对。`--ignored` 只选指定用例，不要直接运行全部忽略测试。使用本机构建的可执行文件。桌面模式还需要带 `libx264` 的 FFmpeg。

```powershell
cargo check --locked --workspace
cargo test --locked -p codux-protocol -p codux-runtime-core -p codux-remote-transport --features codux-remote-transport/smoke-loopback --lib
cargo test --locked -p codux-protocol-ffi --lib
cargo test --locked -p codux-runtime --features smoke-loopback --lib -- runtime_state::machine:: remote::desktop:: remote::host::managed:: remote::controller::tests:: --test-threads=1
cargo test --locked -p codux --bin codux --features smoke-loopback -- app::machine:: app::remote_desktop:: app::workspace_toolbar:: app::workspace_stats:: terminal::tests::output_protocol::

$provider = (Resolve-Path 'target/codux-machine-provider').Path
$env:CODUX_TEST_DESKTOP_HOST = Join-Path $provider 'build/Release/codux-managed-host-test.exe'
$env:CODUX_TEST_DESKTOP_PACKAGE = Join-Path $provider 'tailremote'
cargo test --locked -p codux-runtime --features smoke-loopback --lib -- managed_desktop_pipe_auth_and_same_device_reconnect provider_accepts_clean_packaged_host_without_starting_it --ignored --test-threads=1

$ui = cargo test --locked -p codux --bin codux --features smoke-loopback --no-run --message-format=json |
  ForEach-Object { $_ | ConvertFrom-Json } |
  Where-Object { $_.profile.test -and $_.target.name -eq 'codux' -and $_.executable } |
  Select-Object -Last 1 -ExpandProperty executable
python tools/machine-workspace-smoke.py $ui
python tools/machine-workspace-smoke.py $ui streams
python tools/machine-workspace-smoke.py $ui desktop $env:CODUX_TEST_DESKTOP_HOST (Join-Path $provider 'tailremote/Web')
python tools/t36-hosted-loopback-observe.py $ui
foreach ($case in @('line','unicode','alt')) { python tools/t36-hosted-loopback-observe.py $ui $case }

cargo build --locked -p codux-agent --bin codux-agent
$runtime = cargo test --locked -p codux-runtime --features smoke-loopback --lib --no-run --message-format=json |
  ForEach-Object { $_ | ConvertFrom-Json } |
  Where-Object { $_.profile.test -and $_.target.name -eq 'codux_runtime' -and $_.executable } |
  Select-Object -Last 1 -ExpandProperty executable
python tools/machine-workspace-smoke.py $runtime stdio target/debug/codux-agent.exe
cargo build --locked -p codux-agent --bin codux-agent --features smoke-loopback
python tools/machine-workspace-smoke.py target/debug/codux-agent.exe agent
```

## 双机验证和回退

1. 使用授权的隔离账户、专门配对和同路径但内容不同的测试项目。记录两端版本、主机模式、系统、WebView、网络路径、编码及缩放。先核验工作区读写和本地草稿，再尝试屏幕和输入。
2. 连接失败按工作区身份、B 设备权限、组件完整性、HTTPS/Serve、ICE、入站帧、解码帧和输入通道逐层定位。画面未建立时不要据此判断工作区失联。只保留耗时、事件类型、计数与匿名结果，排除令牌、地址参数、Cookie、SDP、文件内容和实际画面。
3. 在 B 上观察每次释放、接管和撤权，检查按键状态、活动记录、文件与终端。受管和独立模式分别记录，不使用同一端口覆盖已有服务。
4. 回退前先退出桌面，在 B 关闭设备授权、确认受管活动数为零并关闭总开关。A 返回本机，保留配对、项目档案和终端布局。退出测试版，切回原程序。为本次试验单独创建的网络映射由管理员按原配置恢复。独立 TailRemote 由其所有者单独管理。正式版本回退仍待在测试账户演练。
