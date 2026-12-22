# Codux 整机切换与 TailRemote 远程桌面开发定稿

**决策日期 2026-12-22　｜　方案 A · 项目栏　｜　Windows 试用版已实现，真实双机验收待执行**

[实现与验证记录](implementation.md) · [交互原型](prototype.html) · [界面预览](prototype-preview.jpg) · [审查结论](review.md) · [开发清单与验收矩阵](tasks.md) · [产品范围](proposal.md)

本文保留方案定稿时的调查基线、接口建议和开发顺序。已落地的类型、平台范围与实测结果见[实现记录](implementation.md)，传输字段以[现行协议](../../../protocol.md#paired-machine-workspaces)为准。

## 1. 最终决策与首个开发目标

把“当前计算机”放在主窗口上。**选择计算机决定工作区属于谁，点击“桌面”才启动屏幕共享和键鼠控制。** 这样即使桌面网络不通，用户仍能访问远端终端和项目。远端没有项目时，也能直接打开桌面。

方案 A 固定使用项目栏内的计算机选择器和画面上方的控制栏。用户随时看得到当前目标，远端窗口、菜单和任务栏不会被浮动控制区遮挡。桌面仅占右侧工作区。退出桌面与返回本机是两个独立动作。

本文的 A 指控制端，B 指被控机，C 指另一台被控机。“独立模式”与“受管模式”描述服务的授权方式，均沿用方案 A 的工作区布局。HTML 默认停在下图所示的演示状态。产品启动时默认本机，可在原型地址末尾加 `?start=local` 复现。

![方案 A 在 Studio-PC 打开系统桌面，画面外显示控制栏](prototype-preview.jpg)

**首个开发目标**是在两台已配对的 Windows 电脑上，把 B 的 `project.list` 接到 A 的项目栏，再用 `gpui-wry` 加载 B 提供的 TailRemote 页面。先验证三个结果。

1. 选择 B 后，A 显示 B 的项目。A 和 B 有同路径项目时，在 A 编辑文件只会改变 B。
2. 在 A 的“桌面”里操作 B 新建一个文件，返回“文件”后能看到同一份内容。反方向也能验证。
3. 按住修饰键切回 A，B 不再收到输入。A 的编辑草稿和终端仍在。

这是双机技术验证的完成条件。正式交付还需完成第 5 节的数据路由、第 6 节的分域协议和第 8 节的主机撤权。[验收清单](tasks.md)第 15 至 21 项逐一对应本次审查的 7 个问题。

| 调查基线 | 版本和证据 |
| --- | --- |
| Codux | `4994cc41ce46b9a1284f169e89251f1ed1503658`，桌面版 `2.1.16`。[桌面依赖](../../../../apps/desktop/Cargo.toml)和[远程协议 v3.2](../../../protocol.md) |
| TailRemote | 2026-12-22 读取的 [main 提交 f35f2523](https://github.com/LewisOrton/tailremote/tree/f35f2523b973c085f096e1505306072e11428e99)。下文链接固定到这次提交。发布包需另记版本、校验和及实测平台 |
| 实测范围 | Windows 上运行两个仓库的既有测试，结果见第 10 节。未安装远控服务，未建立跨机桌面会话 |

## 2. 两条连接各自负责什么

```mermaid
flowchart LR
  subgraph A["A · 控制端 Codux"]
    P["计算机选择器"] --> W["当前工作区"]
    W --> C["RemoteControllerManager"]
    W --> V["桌面页 WebView"]
  end
  subgraph B["B · 被控端"]
    H["RemoteHostRuntime"] --> S["项目、终端、Git、黑板"]
    H --> D["统计和触发器服务"]
    H -. "正式版授权与撤销" .-> T["TailRemote Host"]
    T --> OS["显示器、键鼠、音频"]
  end
  C <-->|"Iroh · Codux v3.2"| H
  V <-->|"HTTPS · 网页、信令、文件"| T
  V <-->|"WebRTC · 音视频和输入"| T
```

Codux 已经能在桌面端当控制器。`RemoteControllerManager` 按配对设备维护连接和重连。`RemoteController` 有项目、终端、文件、Git、工作树和 AI 接口。现有 UI 主要按项目选目标，尚缺窗口级主机选择。见[连接管理器](../../../../apps/desktop/runtime/src/remote/controller_manager.rs)、[控制器](../../../../apps/desktop/runtime/src/remote/controller.rs)和[项目运行目标](../../../../crates/codux-runtime-core/src/runtime_target.rs)。

TailRemote 的原生 Host 和网页查看器已经实现桌面协议。Windows 的 [HostSessionRoutes.cpp](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/windows/host/HostSessionRoutes.cpp) 创建会话，[DesktopCapture.cpp](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/windows/host/media/DesktopCapture.cpp) 负责采集，[EncoderSelection.cpp](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/windows/host/media/EncoderSelection.cpp) 选编码器，[Input.cpp](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/windows/host/rtc/Input.cpp) 处理输入。网页负责协商、解码、坐标转换和会话恢复。首版直接加载 Host 提供的根页面，保持查看器和服务端版本一致。

**Codux 显示“已连接”并不能证明桌面可用。** [现有网页隧道](../../../../crates/codux-remote-transport/src/web_tunnel.rs) 转发 TCP。[查看器](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/web/session.js#L313-L318) 创建 `RTCPeerConnection({ iceServers: [] })`，使用回答中的主机候选地址。即使代理能加载网页，媒体仍需可达的 UDP 路径。Windows [HostAuth.cpp](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/windows/host/HostAuth.cpp#L248-L281) 还检查代理身份、Host 和 Origin。不能把 `open_host_browser_url` 指向一个本地转发端口就认定远控可用。

| 路径 | 开发量和能力 | 选择 |
| --- | --- | --- |
| 内嵌上游页面，B 独立安装 TailRemote | 可最快验证画面、输入、多屏、音频和传输。需要两端网络互通，授权分别管理 | 双机技术验证 |
| 保留查看器，给 B 的 Host 增加受管模式 | 复用采集和媒体协议，补设备授权、会话关闭和状态反馈。需维护上游补丁 | 正式交付路径 |
| 自写接收端或把媒体改走 Iroh | 涉及解码渲染、音画同步、输入协议、流控和网络适配。现有 TCP 隧道不能直接解决 | 只有明确要求脱离现有可达网络时再单独评估 |

<a id="layout-a"></a>

## 3. 方案 A 的界面与状态

```text
Codux                  终端   文件   审查   黑板   触发器   统计   桌面
设计机 B  ▾            设计机 B · 远程             断开桌面   返回本机
─────────────────      ────────────────────────────────────────────
  codux                工作区使用 B 的数据
  server               “桌面”占满右侧内容区，保留左侧切机入口
```

- 启动时默认本机。用 [remote_host_name()](../../../../apps/desktop/runtime/src/remote/crypto.rs#L7-L15) 显示名称。菜单列出本机、已配对主机、连接状态和“连接新计算机”。重名时附平台和主机 ID 短标识。折叠栏保留可点击的计算机图标和完整名称提示。
- 复用“设置 → 远程”中的配对入口。B 开启现有远程主机开关，A 用 B 的配对票据连接。A 只列出主动配对的主机。离线记录可点“重试”，只有通过连接和身份确认后才切换。B 可允许工作区但未启用桌面，此时菜单明确显示“仅工作区”。
- 远程时持续显示主机名、远程标记和“返回本机”。切机只恢复上次非桌面页，首次进入有项目时显示终端，无项目时显示空工作区。切机和重连都不自动采集或接管。
- “桌面”固定在“触发器、统计”之后。本机显示选择远端的提示和本机被控设置。远端为空、未安装、未授权或网络异常时分别提供对应操作。关闭桌面只结束画面和控制，仍留在 B 的 Codux 工作区。
- 断线时保留 B 的标题和只读快照，标明“连接已断开”。禁止把原来发往 B 的操作自动改发给 A。重连重新确认身份，或由用户明确返回本机。

### 布局和焦点

- Windows 和 Linux 沿用 [200 px 展开项目栏和 208 px 任务列](../../../../apps/desktop/src/app.rs#L181-L182)及 [52 px 项目栏标题](../../../../apps/desktop/src/app/project_column.rs#L223-L268)。在 Codux 标题下一行放置计算机名、状态图标和展开按钮，固定到项目滚动区外。桌面页收起任务列和助手栏，退出时还原用户原布局。
- **macOS（R4）** 现有标题会隐藏 Codux 字样。展开后保留窗口控制按钮的系统安全区，在其下方显示 Codux 和单独一行计算机名。拖动区不覆盖按钮和选择器。折叠时保留有完整名称和当前状态的按钮，键盘可以展开。系统全屏进出时重新计算安全区，恢复原折叠状态。
- 受管模式的控制栏位于视频上方，按“会话状态、显示器、画质与缩放、释放或接管、音频、剪贴板与文件、全屏、断开桌面”组织。窄窗将次要命令放入“更多”，主机标识、释放和退出始终可达。全屏保留退出与释放入口。避免把控制栏画进远端画面坐标。独立模式复用原网页工具，不重复堆叠同类控件。
- 断开桌面后保留 B 的桌面页，显示重连入口。返回本机才切换工作区。控制通道失联、桌面媒体失败和授权撤销分别提示。仅桌面失败时，文件和终端仍可操作。

<a id="typed-tabs"></a>

### 单一标签定义（S2）

用 `WorkspaceTab { view: WorkspaceView, key, label_key, icon, availability }` 定义有序表。顺序为 `Terminal → Files → Review → Blackboard → Triggers → Stats → Desktop`。显示、选中、紧凑图标、可访问名称、快捷键和点击都读取同一条记录。排序下标只用于布局，按钮传递枚举。反序列化遇到未知键时保持当前页并报告不支持。渲染与事件分发都穷尽枚举，删除默认跳到审查页的分支。统计沿用 [show_stats_workspace_view](../../../../apps/desktop/src/app/window_actions/view_toggles.rs#L145-L155) 的二次点击回终端逻辑，桌面按主机状态渲染，缺项目不影响入口。

### 代码改动位置

以下路径相对 [apps/desktop/src/app/](../../../../apps/desktop/src/app/)。

| 入口 | 现状和改法 |
| --- | --- |
| [project_column.rs](../../../../apps/desktop/src/app/project_column.rs#L159) | 在 `project_column_header(collapsed)` 后、`project-list-scroll` 前插入选择器。让点击区独立于 `titlebar_drag_area`。给 `ProjectListState` 加主机摘要和修订号，防止同名项目导致视图未刷新 |
| [project_column_actions.rs](../../../../apps/desktop/src/app/project_column_actions.rs#L61) 和 `app_lifecycle.rs` | 扩展 `refresh_remote_link_states` 和首次加载，缓存脱敏主机摘要。当前只缓存 ID 和连接状态。改名也要刷新。渲染时不读磁盘 |
| [workspace_toolbar.rs](../../../../apps/desktop/src/app/workspace_toolbar.rs#L466-L546)、`types.rs` | 增加 `WorkspaceView::Desktop`，移除索引到视图的双向映射。用上述描述表生成标签、选中状态和带目标的点击事件 |
| [workspace_views/column_views.rs](../../../../apps/desktop/src/app/workspace_views/column_views.rs#L80-L108)、`workspace.rs` | 在 `WorkspaceBodyView::render` 的空项目分支之前处理桌面。同步更新备用渲染分支、`workspace_view_key`、工具栏指纹和助手栏可见性。指纹包含主机、连接和桌面状态 |
| `app_render.rs`、`window_actions/view_toggles.rs`、`window_actions/keyboard.rs` | 桌面隐藏任务列和助手栏，紧凑宽度计算与实际布局一致。进入时停用终端渲染与快捷键，离开时交还焦点。关闭当前项只退出桌面。检查“项目根目录丢失”分支，避免误关项目 |
| [settings/panes/remote/pane.rs](../../../../apps/desktop/src/app/settings/panes/remote/pane.rs)、`ssh_remote_actions.rs` | 沿用现有主机启停、配对和忘记设备。增设“允许控制系统桌面”、安装检测、连接诊断和当前控制设备。更新 `runtime-assets/i18n/locales` 的 `remote.json`、`settings.json`、`titlebar.json` 等现有语言文件 |

## 4. 如何同时切换窗口中的数据和操作

### 身份与状态归属

[SavedRemoteHost](../../../../apps/desktop/runtime/src/remote/controller_store.rs#L28-L42) 在 `remote-controllers.json` 保存出站目标。`device_id` 是配对时给控制设备分配的标识，也是连接池的键。`host_id` 标识被控主机。`host.info.runtimeInstanceId` 标识这次主机运行实例。B 的入站 `RemoteDeviceSummary` 不能拿来当 A 的主机列表。UI 只接收展示字段，`device_token` 和传输凭据留在运行时。

新增 `app/machine.rs` 和 `runtime/src/runtime_state/service_machine.rs`。以下结构描述拟实现的归属关系。

```rust
enum MachineKey {
    Local,
    Remote { device_id: String, host_id: String },
}

struct Scope {
    machine: MachineKey,
    runtime_instance_id: Option<String>,
    epoch: u64,
}

struct ProjectRef {
    scope: Scope,
    project_id: String,
    worktree_id: Option<String>,
    project_path: String,
}
```

- 每个主窗口保存 `active`、`pending`、递增的切换序号和按 `MachineKey` 索引的工作区。工作区包含项目列表、选中项、编辑草稿、滚动位置、布局和缓存。切换时保留本机已有的混合项目视图，原来的单项目远程功能继续可用。
- `RuntimeState` 目前把 `support_dir`、项目、设置、历史、通知和主机服务状态放在一起。先从[现有状态](../../../../apps/desktop/runtime/src/runtime_state/types.rs#L1-L44) 抽出当前工作区的只读视图和带目标的命令入口。保留原本机服务、入站主机和连接池。切换时替换视图引用，避免把远端快照覆盖到本机存储。
- 项目、工作树、终端和编辑器用“主机键 + 远端原始 ID”寻址。异步结果再匹配实例、切换序号和请求 ID。发送时用远端原始 ID。不能仅按路径、标签名或 `sessionId` 查找。远端路径按目标平台解释。

<a id="switch-transaction"></a>

### 切换、取消和失败（R3）

每个窗口只提交当前有效的切换请求。`active` 指向已生效的工作区，`pending` 携带候选目标和新的序号。取消使候选序号作废，原工作区的有效事件仍可更新原工作区。

1. 重选健康的当前主机只关闭菜单，保留输入和画面。选择其他主机时，保存原主机的项目、草稿、布局和 `lastNonDesktop`。若正处于桌面，先停止接收输入、释放按键并发起会话关闭，再移除子视图。同步回到原主机的上次非桌面页。页面已无效时选择终端，无项目时显示空态。远端关闭确认独立跟踪，不阻塞切机。
2. 创建新的 `pending`。进度提示写“正在连接 B”，主机名仍显示原目标。后台取 `remote_controller_for_device_blocking`，调用 `host_info()` 核对 `hostId`、平台、运行实例和能力。连接、订阅或身份检查失败时清理候选订阅，清除进度，显示重试或重新配对入口。GPUI 渲染线程不等待网络。
3. 订阅 B 的项目，获取首份完整快照。按上一次有效选择、`selectedProjectId`、首个项目的顺序恢复。无项目是成功状态。先读列表，按需加载当前工作树、终端和侧栏。注意 [project.select](../../../../apps/desktop/runtime/src/remote/host/projects.rs#L112-L154) 会调用 `ensure_remote_project_terminal`。预览主机或只开桌面时不发此请求。
4. 回到 UI 线程，再次比对窗口、候选序号、目标和连接实例。在一次更新中提交主机名、项目、任务、上次非桌面页和状态栏。只移除原窗口自己的视图令牌，保留共享连接、后台任务和远端伪终端。切换不调用 `close_terminal`、`forget` 或 `RemoteHostRuntime::shutdown`。
5. 点击“取消”、按 Esc、改选其他主机或关闭窗口时，立即作废旧候选序号并释放该请求的资源。失败和取消都保留原主机名与草稿，原主机若也掉线则停留在其只读快照。禁止旧回调提交、重新打开桌面或补发输入。待确认的旧桌面关闭结果仅更新原启动记录。
6. A → B → C 时，B 的迟到结果只能更新仍有效的 B 缓存。子窗口和确认框保留打开时的目标，过期操作取消。已发送写入只向原目标核对，详见第 6 节。重连后重新认证、订阅和读取基线。运行实例改变时丢弃旧版本及会话句柄，任何重连均重新申请桌面授权。切回 A 时从本机服务刷新，再恢复原选择和草稿。

## 5. 怎样让整个 Codux 都属于 B

### 项目和事件接入

B 在 [remote_project_list_payload](../../../../apps/desktop/runtime/src/remote/host/projects.rs#L166-L221) 只导出 `runtime_target.is_local()` 的项目。响应包含 `projects`、`worktrees`、`selectedProjectId` 和 `selectedWorktreeId`。现有实现把最后一项传成空值，还会把工作树 `exists` 写成真。目录存在性和活动工作树需由 B 的实际查询补全。A 端可将每个项目映射成 `ProjectInfo`，设置 `ProjectRuntimeTarget::Remote { device_id }`。不要在 A 的 `ProjectStore` 为它建立副本。

快速接入可用 `controller.project_list()`。正式实现直接调用以下现有请求并消费首个回答，无需先拉再订阅。

```rust
let first = controller.request(
    REMOTE_PROJECT_LIST,
    REMOTE_RESOURCE_SUBSCRIBE,
    json!({ "resource": "projects" }),
)?;
```

[主机订阅处理](../../../../apps/desktop/runtime/src/remote/host/terminal_dispatch.rs#L51-L141) 要求项目订阅使用全局作用域。工作树、Git 状态、AI 统计要带项目 ID。终端列表和单会话输出分别订阅。以 `host.info.capabilities.resourceSubscriptions` 为准。旧主机不支持订阅时，进入、重连和写后用列表接口刷新。

[发送端](../../../../apps/desktop/runtime/src/remote/host/send.rs#L17-L74) 已按设备推送项目列表。A 端还有以下缺口。

- [drain_hosted_workspace_updates](../../../../apps/desktop/runtime/src/remote/controller.rs#L886-L901) 目前只取 `worktree.updated` 和 `terminal.list`。给项目推送、新增业务事件和桌面撤销增加专用分发。连接池只消费一次，按设备和窗口分发。不要用 `drain_events()` 抢走配对、AI 或其他视图的消息。
- [现有请求匹配](../../../../apps/desktop/runtime/src/remote/controller.rs#L578-L590) 对没有 `requestId` 的消息会退回按类型匹配。新订阅需区分主动推送和带 ID 的首个回答。按“运行实例、资源、项目、会话”保存 `payload.version`，丢弃旧快照。设备选择和首个应答可能与上一次列表同版本，单独处理选择。掉线或发现缺失时重取快照。
- [service_hosted_runtime.rs](../../../../apps/desktop/runtime/src/runtime_state/service_hosted_runtime.rs#L96-L227) 从本机存储核对项目归属并写布局。新模式需先查窗口所属的远端项目索引，再更新该主机的内存布局。保留原来单项目模式的存储行为。多个窗口或项目共用设备时，按订阅使用者管理取消操作。
- [service_remote_controller.rs](../../../../apps/desktop/runtime/src/runtime_state/service_remote_controller.rs#L237-L269) 按路径或 ID 查本机项目。把整机模式的文件、Git、记忆等调用改为显式传 `ProjectRef`。按目标选控制器，查不到就返回对应主机的错误。远程分支不能落入本地文件系统、进程启动或凭据读取。
- [sync_project_list_state](../../../../apps/desktop/src/app/project_column_actions.rs#L31-L49) 会调用 `broadcast_remote_project_list`。把视图更新和本机项目变更广播分开。只让真实的本机数据变更触发后者。A 同时被手机控制时，手机继续看到 A。

<a id="terminal-stream"></a>

### 共享终端的恢复与视图解绑（R2）

现有 [输出注册](../../../../apps/desktop/runtime/src/remote/controller.rs#L1315-L1333) 用同一 `sessionId` 覆盖接收者，[解绑](../../../../apps/desktop/runtime/src/remote/controller.rs#L1396-L1402) 会同时删除恢复记录。原单项目窗口和整机窗口必须一起迁移到共享输出管理器，否则任一旧入口仍可能覆盖新窗口。

1. 按 `(MachineKey, runtimeInstanceId, controllerConnectionEpoch, sessionId)` 建立有序输出流和共享终端模型。每个视图以独立令牌注册，令牌包含窗口、分屏、视图代次和唯一订阅标识。控制器的连接代次随实际重连更新，独立于窗口切机序号。
2. 首个使用者注册底层接收器。管理器沿用[现有历史证明校验与有序恢复](../../../../apps/desktop/runtime/src/remote/controller.rs#L269-L361)，将完整基线应用到共享模型后只确认一次 `recovery_ack`，再按序应用基线之后的实时数据。恢复失败走现有重取流程。视图不各自确认、不重复请求历史。
3. 后加入的视图在同一次有序处理内取得模型快照和输出水位，接收水位之后的变化。恢复尚未结束时等待同一份基线。每个视图独立维护滚动、选择和焦点。仅有当前输入焦点的视图申请远端视口，失焦或离开时只交接自己持有的视口，避免另一窗口被重置。
4. 切机、关分屏或销毁窗口只释放匹配的令牌。最后一个令牌释放时才撤销该代输出注册、恢复任务和剩余视口，保留 B 的 PTY。重连时重新绑定仍在使用的视图。旧令牌迟到释放及旧流事件不能影响新流。验收分别覆盖两种打开顺序与两种关闭顺序。

<a id="coverage"></a>

### 功能覆盖表

“整机”按 B 自己拥有的工作区和操作定义。远端的窗口像素、其他应用和系统交互由“桌面”呈现。Codux 原生页保留 A 的窗口大小、语言和输入习惯。功能未接入时给出明确的远端状态和桌面入口，仍算待开发项。

| 功能 | 已有基础 | 完整实现还要做什么 |
| --- | --- | --- |
| 项目、任务和工作树 | `project.*`、`worktree.*` 和任务映射 | 新建、编辑、关闭、排序、任务备注及项目元数据都写 B。现有 [project.edit](../../../../apps/desktop/runtime/src/remote/host/projects.rs#L46-L81) 构造默认环境和徽标，先加保留未提交字段的补丁接口，再接编辑器。环境变量留在 B |
| 终端、分屏和 AI 会话 | `terminal.list`、`open_terminal`、稳定 `terminalId`、历史基线和实时输出 | 从 B 恢复布局和会话，区分休眠与运行。按视图令牌解绑并交接视口，保留进程。在 B 合并项目环境。避免从 A 传入同路径项目的启动参数 |
| 文件、审查、Git、克隆 | `file.*`、`git.status/read/invoke` | 路径选择、读写、差异、提交、克隆、拖放和“在外部打开”按目标执行。跨机上传和下载明确标出方向。不能用 A 的文件选择结果充当 B 的路径 |
| 黑板、记忆、历史 | [blackboard_request](../../../../apps/desktop/runtime/src/runtime_state/service_blackboard.rs)、`memory.read/extract`、`ai.state/session` | 复用传目标的分发，检查附件、自动清理、轮询版本、历史详情和所有写操作。黑板网页观察器永不读取桌面内容 |
| 触发器 | [TriggerStore、tick_triggers](../../../../apps/desktop/src/app/triggers/mod.rs) 和 [runtime_actions.rs](../../../../apps/desktop/src/app/runtime_actions.rs#L163) | B 持有定义、调度、Git 探测和执行状态。控制器只展示、编辑和发意图。复用 B 的触发器终端和投递逻辑 |
| 统计 | [stats_workspace_snapshot](../../../../apps/desktop/src/app/workspace_stats/mod.rs#L119-L139) 读本机全局历史和本地工作区。[ai.stats](../../../../apps/desktop/runtime/src/remote/host/ai_stats.rs#L4-L78) 需要项目 ID | B 计算整机项目表、日历热图、趋势、工具与模型分布。按 B 的时区和缓存计入方式聚合，A 只做展示。远程空列表不能显示 A 的统计 |
| 主机信息、SSH、数据库 | `host.metrics` 和 [ssh.list/upsert/remove](../../../../apps/desktop/runtime/src/remote/host/ssh.rs) | 按当前机器取指标，空项目也可读取。SSH 使用 B 的配置摘要和执行端。为数据库、连接测试和查询增加 B 端接口，只返脱敏摘要与结果 |
| 通知、常用命令、任务备注、状态栏、宠物和等级 | [RuntimeState](../../../../apps/desktop/runtime/src/runtime_state/types.rs) 混合本机状态和工作区状态 | 业务计数、记录、命令、项目活动和等级来自 B。补快照和变更事件。区分 A 的系统通知权限、窗口装饰与 B 的业务数据 |
| 设置及附属窗口 | 当前设置、更新与配对由本机服务管理 | “本机设置”保留界面、应用更新、设备配对与授权。单列“B 的工作区设置”，只通过显式字段读写 B。远端系统设置由桌面操作。禁止复制完整配置、密钥或连接票据 |

**B 上的 WSL 和第三台机器。** 现有列表会过滤二者。需要 B 上的 WSL 项目时，给 B 增加工作区清单和按 B 原始目标执行的适配器，复用 B 的 WSL 客户端。A 仍只连接 B。B 保存的 C 项目属于另一条授权关系，可显示来源和独立配对入口，不能借 B 隐式转控 C。用户需要逐像素查看 B 当前窗口时，在“桌面”中操作即可。

### 触发器和统计的落地方式

B 的 `RemoteHostRuntime` 不持有 GPUI 实体。新增主机命令队列，把触发器读写请求送到 B 的应用事件循环。按现有 `apply_runtime_activity_tick` 消费，调用同一份 `TriggerStore` 和 `fire_trigger`、`toggle_trigger` 等动作，返回修改结果和修订号。若调度器不可用，返回“主机调度器未运行”。A 不启动第二个调度器。A 本机原有任务仍用 A 的项目索引运行，不能依赖当前窗口投影。

统计可先抽出 `StatsWorkspaceSnapshot::from_history` 需要的纯数据。B 使用与本机统计页相同的工作区筛选和历史索引，按 B 的日界线计算分桶，返回可序列化的聚合数据。A 保留图表和表格组件。将主机键、历史修订号、时间范围和缓存口径加入统计缓存键。B 正在索引时返回加载态，完成后推送变更或重新查询。

## 6. 协议改动

沿用 [v3.2 信封](../../../protocol.md) 和 [host.info](../../../../crates/codux-runtime-core/src/host.rs)。传输层认证后以 [prepare_transport_message](../../../../apps/desktop/runtime/src/remote/host/transport.rs#L470-L477) 设置的设备身份为准。继续使用 `requestId` 关联回答，`seq` 处理传输顺序。能力只表示实现支持，权限由 B 逐次核对。

以下为**拟新增**的能力示例。仅对实际提供服务的主机声明，在 [send_host_info](../../../../apps/desktop/runtime/src/remote/host/mod.rs#L637-L658) 构造。独立安装模式把 `mode` 改为 `external`。旧主机、移动端和无头 Agent 可缺省这些字段。

```json
{
  "capabilities": {
    "machineWorkspace": {
      "version": 1,
      "domains": ["triggers", "globalStats", "taskMemo", "workspaceSettings", "dbQuery", "dbExecute"]
    },
    "desktopControl": {
      "version": 1,
      "provider": "tailremote",
      "mode": "managed"
    }
  }
}
```

| 拟新增请求 → 回答或事件 | 主要字段和行为 |
| --- | --- |
| `workspace.stats.get` → `workspace.stats.snapshot` | `range`、`includeCached` → `revision`、`timezone`、`range`、聚合值、项目行与分桶。刷新事件仅携带新修订号 |
| `trigger.list`、`trigger.apply` → `trigger.snapshot`、`trigger.result` | `projectId`、`triggerId`、`op`、`expectedRevision`、`operationId`。操作包括编辑、删除、启停、触发、重启和退出。B 按操作 ID 去重，冲突时返回最新版本。`trigger.changed` 通知刷新 |
| `task.memo.get`、`task.memo.update` → `task.memo.snapshot`、`task.memo.result` | 指定 `projectId` 和 `taskId`。读取返回 `text` 和 `revision`。更新只写 `text`，携带 `expectedRevision` 和 `operationId`。B 校验任务归属及项目读写权限 |
| `workspace.settings.get`、`workspace.settings.patch` → `workspace.settings.snapshot`、`workspace.settings.result` | 读取 B 已实现的工作区偏好及修订号。补丁带 `expectedRevision`、`operationId` 和类型化变更。只接受已声明的业务字段，按 B 的设置权限校验。设备授权、更新、连接秘密和整份配置均不经此接口 |
| `db.query` → `db.query.result` | `projectId`、`profileId`、`statement`、`params` → 列描述和结果行。由 B 解析配置并校验访问权。只读语义由驱动的只读事务或只读账号保证，无法保证时返回不支持该只读能力。禁止依靠 SQL 文本前缀判断 |
| `db.execute` → `db.execute.result` | 显式写意图、`operationId` 和查询的目标及参数。由 B 校验写权限并执行，返回提交状态及影响行数。不得从查询失败自动改走写入 |
| `operation.status` → `operation.state` | 用原操作类型和 `operationId` 在 B 查询已授权的操作结果。按设备、目标资源与操作归属校验。记录不可得时返回 `unknown` |
| `desktop.status` → `desktop.state` | 只返回本设备可见的 `mode`、`state`、平台和诊断码。区分未配置、未授权、Host 未运行、缺系统权限和就绪 |
| `desktop.open` → `desktop.opened` | B 从当前认证连接取身份，复核设备和开关，返回 `hostId`、`runtimeInstanceId`、`mode`、`origin`、`launchId`。仅受管模式返回一次性启动凭据。连接标识由 B 内部持有。终端会话、启动记录和 WebRTC 会话分别寻址 |
| `desktop.close` → `desktop.closed`，`desktop.revoked` 事件 | 按当前连接及 `launchId` 精确关闭。重复关闭幂等。事件带原启动 ID 和原因。独立模式只确认本窗口已退出，不能报告强制撤权 |
| 受管查看器的 `control.release`、`control.acquire` → `control.state` | 由受管 Host 在可靠控制通道处理。携带 `launchId`、会话、输入代次及请求 ID。确认后切换“仅观看”与“控制中”。这些消息属于查看器扩展，与 Codux 工作区信封分开 |

<a id="domain-writes"></a>

### 按业务确定写入结果（S1）

- `requestId` 关联一次请求与回答，`operationId` 代表一次业务意图。B 按主机、已认证设备、操作类型、目标和操作 ID 登记意图，保存请求内容摘要及结果。相同意图重复到达只返回执行中或已有结果。相同 ID 携带不同内容时返回冲突。权限检查在返回历史结果前同样执行。
- 以任务备注为首个实现。A 读到 B 上 `projectId=p1`、`taskId=t1` 的 `revision=7`，提交新的文字与 `expectedRevision=7`。B 在同一事务内比较版本、写入备注和登记结果，成功返回 `applied` 与新版本。另一窗口抢先保存时返回 `conflict` 与当前版本，A 保留草稿供用户核对。没有权限返回 `forbidden`，未实现返回 `unsupported`。
- 设置补丁沿用版本核对。数据库执行以 B 的提交结果为准，操作记录和外部数据库无法原子提交时不承诺跨系统恰好一次。结果丢失、B 重启或外部事务状态不明时，A 显示“结果待核对”。只向原 B 查询 `operation.status` 或读取对应业务状态。查不到结果保留 `unknown`，不自动重试、不转发至新主机。触发器同样按意图登记，调度器去重后执行。
- 后续业务域分别声明能力、请求类型、权限和结果。沿用现有配对与业务访问语义，由 B 解析配置和凭据。日志只记录脱敏目标、操作 ID、错误类型和耗时。

协议常量、类型和兼容测试放入 `crates/codux-protocol`。无 UI 的快照转换放入 `codux-runtime-core`。B 在 `remote/host/mod.rs` 分发，新增 `host/desktop.rs` 和各业务处理器。A 在 `remote/controller.rs` 增加类型化方法，运行时把结果转换为窗口事件。实现时同步更新 `docs/protocol.md`。缺能力时仍支持原有远程项目，展示对应功能的升级提示，不试发未知写操作。

## 7. 用现成查看器验证桌面控制

### 双机准备

1. A、B 在 Codux 完成现有配对。B 独立安装官方 TailRemote Host。Windows 用交互式登录会话验证普通桌面。锁屏和提权窗口另测官方安装版的可选服务。A 无需安装第二套 Host。
2. 优先让两端进入同一 Tailscale 私有网络，启用 HTTPS 证书。B 运行 `tailremote status` 检查状态，用 `tailremote url` 取得根地址。Windows 和 macOS 的命令实现见 [Cli.cpp](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/windows/host/cli/Cli.cpp#L86-L116) 和 [CLI.swift](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/macos/Sources/TailRemote/CLI.swift)。不要从计算机显示名拼域名。
3. B 的配置只保存启用状态、模式和经过确认的本机服务来源。优先由 B 调用已配置的本机程序读 URL，不把远端参数拼入 shell。双机验证时可在 A 端将 B 的 `hostId` 与 B 面板显示的 HTTPS 根地址绑定，首次核对后记住。地址变化时重新确认。正式版用 `desktop.open` 返回绑定结果。
4. 用 [上游网络要求](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/README.md#L75-L79) 核对默认 TCP 7443 和两端之间的动态 UDP 路径。若页面可开但停在 ICE 连接检查，先看 UDP 和候选地址。不要因此重置 Codux 配对，也不要直接向公网放开端口。
5. 若采用 LAN / VPN Direct 模式，上游文档说明网页认证和信令使用明文 HTTP。仅在可信私网或加密 VPN 中使用。由用户在上游认证页输入访问码，查看器调用 `POST /api/auth`。不用含口令的 URL，不把口令写入 Codux。另测非安全上下文下的剪贴板限制。见 [SECURITY.md](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/SECURITY.md) 和 [overlay.js](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/web/overlay.js#L650)。

### 页面内发生的事

| 顺序 | 上游行为 | Codux 要做什么 |
| --- | --- | --- |
| 1 | [api.js](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/web/api.js) 使用初始状态或 `GET /api/status`。Windows [HostRoutes.cpp](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/windows/host/HostRoutes.cpp#L281-L302) 报告权限、屏幕和编码能力 | 加载 B 的顶层页面，保留原始来源。区分页面已加载、已授权、首帧已显示和输入已就绪 |
| 2 | [session.js](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/web/session.js#L584-L634) 生成 SDP，向 `POST /api/offer` 发送 `displayID`、`fps`、`audio`、`clientId` 等。响应含 `sessionID` 和 `sdp` | 让上游处理协商。先测 H.264，再测自动选择 HEVC、硬件解码和可选 HDR。不要用网页加载成功代替视频解码成功 |
| 3 | `input` 通道可靠有序，`mouse` 通道不保序、不重传。[input.js](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/web/input.js#L661-L714) 在失焦等情况下释放按键 | 网页持有输入焦点时，停用 Codux 终端和应用级快捷键转发。保留明确的“释放控制”和退出全屏入口。验证组合键、输入法与多屏缩放 |
| 4 | [app.js](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/web/app.js) 使用 `/api/sessions/{id}/display`、`/stream`、`/audio`。剪贴板和文件走 [transfer-clipboard.js](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/web/transfer-clipboard.js) 与 [transfer-queue.js](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/web/transfer-queue.js) 的 HTTP 接口 | 独立模式保留网页工具，受管模式把同一组操作接到画面上方的控制栏。让 WebView 正确处理用户发起的粘贴、文件选择、拖放和保存。切换主机时取消旧传输并清除旧剪贴板待办 |
| 5 | [pagehide](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/web/app.js#L673-L676) 触发清理。[retire](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/web/session.js#L231-L244) 释放输入、关闭连接并尝试 `DELETE /api/sessions/{id}` | 移除原生子视图并释放实体。页面销毁不保证 DELETE 抵达，受管模式还需 B 确认会话已关闭 |

Windows Host [在新 offer 成功时](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/windows/host/HostSessionRoutes.cpp#L265-L282) 可能替换不同 `clientId` 的会话并发送 `session-replaced`。`clientId` 来自页面存储，不能当作授权身份。测试独立浏览器、第二窗口和重连的相互影响。收到替换通知后展示原因，避免自动抢回。独立模式沿用上游替换行为。受管模式采用第 8 节的归属校验，禁止旧 offer 按网页 ID 替换新会话。Codux 不另加并发、频率或配额限制。

### GPUI 和原生子窗口

沿用[黑板的构建方式](../../../../apps/desktop/src/app/blackboard/web.rs#L276-L321)。在 `app/remote_desktop/` 单独持有 `DesktopView`、连接状态、`Scope`、`launchId` 和 WebView 实体。按主机、运行实例和启动 ID 建立视图，普通重绘复用。Windows 使用 WebView2，macOS 使用 WKWebView。现有 Cargo 目标只在这两个系统引入 `gpui-wry` 和 `lb-wry 0.53.3`。

- 用 `WebViewBuilder::build_as_child` 和 `gpui_wry::WebView::new`。仿照 `sync_blackboard_web_visibility` 处理弹层遮挡、窗口缩放和失焦。原生子窗口可能盖住 GPUI 菜单。菜单打开前暂停转发、释放当前按键并隐藏子窗口。菜单关闭后校验仍为同一会话，恢复画面。短暂失焦不会改变用户选择的“仅观看”状态。
- 使用独立浏览数据上下文。核对 `with_incognito` 或平台独立数据目录的真实隔离效果。按解析后的协议、规范化域名和有效端口检查主导航及新窗口。校验首个地址，拒绝意外跨源跳转。保留平台证书校验，避免把授权头转发给重定向目标。
- 不复制黑板的网页正文提取脚本、`web.observe` 或通用原生消息接口。独立模式由上游页面展示连接状态，外层只报告自己能证明的状态。受管查看器可增加受限事件，如首帧、失焦、会话结束。只接受当前来源和启动 ID 的消息。
- 进入桌面后验证系统剪贴板授权、音频播放、下载保存、系统保留快捷键和全屏退出。网页收不到的系统组合键使用上游提供的控制按钮。中文输入逐项测试组合输入和文本粘贴。缺失的平台能力需补原生适配或明确提示。
- 离开页面、切机、忘记设备、退出应用或收到撤权时，先停接输入和自动重连，再退出页面并丢弃视图。受管查看器显式调用自己的 `stopSession`。独立版不可假设这个模块内部函数暴露在 `window` 上。仅隐藏控件不能证明已经断开。

<a id="release-control"></a>

### 释放控制与退出桌面（R5）

| 操作 | 画面与工作区 | 控制结果 |
| --- | --- | --- |
| 释放控制 | 保留 B 的视频、显示选择和工作区，音频沿用用户选择 | 先显示“正在释放”，收到受管 Host 确认后显示“仅观看”。再次点击“接管控制”才能恢复 |
| 断开桌面或离开标签 | 结束媒体和传输，仍在 B 工作区 | 关闭当前启动记录。确认前显示“正在确认关闭”。独立模式只报告查看器退出 |
| 返回本机或改选主机 | 结束原桌面，按第 4 节切换 | 保留旧关闭记录归属。新目标不继承旧输入、传输或桌面授权 |
| B 撤销桌面权限 | B 主动停掉对应受管会话，保留工作区 | 显示“授权已撤销”。重新授权后仍需手动进入 |

1. A 在用户点击时先切断键盘、鼠标、触控、文本输入、剪贴板与文件发送入口，释放指针捕获，清空待发送事件和输入法组合，取消待办、文件选择回调与在途传输。发出释放按键和鼠标的请求，再经可靠通道发送带当前输入代次的释放操作。工具栏保持可操作。
2. B 在启动记录上串行处理释放、接管与撤权。重复请求返回原确认，迟到的接管请求不得覆盖较新的释放决定。B 将该启动记录置为只读，废止原输入代次，在实际注入前再次核对代次，释放该会话持有的按键和鼠标。丢弃迟到的可靠输入及无序鼠标包。HTTP 剪贴板、传输分块和最终文件提交也须检查当前代次。取消未完成任务，清理暂存，保留已提交的文件。只在这些动作完成后确认释放。
3. A 仅接受与当前启动记录和请求相符的确认。重新聚焦、换屏或媒体恢复不能自动接管。显式接管时 B 再核对授权并签发新输入代次，双方均不重放旧事件。释放失败或通道失联时 A 关闭查看器并提示“控制状态未确认”，B 按第 8 节处理断开。
4. 独立模式需逐平台验证 WebView 与上游查看器能否保留视频并停止控制。无法证明时仅提供“退出查看器”，明确提示独立服务仍在运行。不得把失焦或按钮变色当作已安全释放的证据。

## 8. 谁能接入，谁能断开

**独立模式有两套授权。** Codux 校验配对，TailRemote 的 Tailscale 模式依赖私网访问策略，Direct 模式依赖访问码和 Cookie。B 关闭 Codux 时，独立安装的 TailRemote 可能继续对其他已授权客户端开放。独立模式退出时显示“仅断开本窗口，独立服务仍在运行”。不要调用全局 `tailremote stop` 代替单设备撤权。依据见[上游安全模型](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/SECURITY.md#security-model)。

**正式方案由 B 主动撤销。** 以下受管接口需要开发，上游现有 `/api/offer` 未提供 Codux 设备授权。保留采集、编解码与查看器，在独立受管实例中改造认证及会话归属。若机器已运行独立实例，需要先明确哪一个端点由 Codux 管理。不得把独立实例标成受管实例。

<a id="connection-owner"></a>

### 启动记录按认证连接归属（R1）

[传输层已有 PeerSenders.id](../../../../crates/codux-remote-transport/src/iroh_link.rs#L75-L80)，但[鉴权后的消息分发](../../../../crates/codux-remote-transport/src/iroh_link.rs#L523-L560)以设备 ID 为主，连接状态可重复上报。[关闭处理](../../../../crates/codux-remote-transport/src/iroh_link.rs#L620-L630)按别名清理，[主机回调](../../../../apps/desktop/runtime/src/remote/host/transport.rs#L260-L277)中的传输代次属于整个运行时传输。单用设备 ID 或该代次都无法区分同一设备的两次连接。

- 在具体连接首次通过认证后，由 B 构造 `ConnectionKey = (runtimeInstanceId, transportGeneration, peerId, deviceId)`。重复的已连接状态不创建新代次。认证消息、定向答复和关闭回调全程携带原键。即使设备别名已改指新连接，也要为旧键投递关闭事件。旧键已失效时丢弃答复，禁止按当前别名转发启动凭据。
- 每个受管启动记录保存 `(hostId, ConnectionKey, launchId, grantRevision)`，关联一次性凭据、会话 Cookie、媒体会话和输入代次。只有 B 的认证层能填充连接身份。控制连接被明确替换时先作废被替换的键，其他仍合法的并行连接独立保留。A 只接受窗口、请求、连接代次与启动记录均匹配的回包。

1. B 的远程主机总开关控制 Codux 入站连接。新增“允许控制系统桌面”和已配对设备的桌面授权。新权限默认不继承旧配对。B 展示当前设备和“断开”操作。关闭桌面权限保留工作区，关闭总开关同时撤销两者。
2. B 从已认证的传输连接取得设备标识，复核现有配对授权和桌面授权。通过仅本机可访问、有用户权限校验的命名管道或 Unix socket，将启动记录和授权版本登记到受管 Host。授权记录只在内存中保存。
3. B 经 Codux 已认证连接交付一次性凭据。A 用 `with_url_and_headers` 向已核对的 HTTPS 来源发起专用启动请求。服务端消费凭据，换取仅受管查看器使用的 `Secure`、`HttpOnly`、`SameSite` 会话 Cookie，返回同源页面。使用独立来源及浏览上下文。先在两个系统验证首请求头、Cookie、刷新及跳转行为。不得把凭据写入地址、脚本、日志、黑板或诊断包。
4. 受管 Host 在每个状态、offer、显示器、剪贴板和文件请求上核对记录。消费启动凭据与登记 Cookie 原子完成。耗时协商在锁外进行，提交新会话、恢复或替换时，在与撤销共用的临界区内再次核对连接、授权版本、启动记录和协商代次，再登记 `sessionID`。过期结果只清理自身资源。改造 [Windows 会话替换路径](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/windows/host/HostSessionRoutes.cpp#L265-L298)，只允许替换同一有效启动记录内的旧协商，禁止按 `clientId` 清除其他启动记录。
5. B 先在受管 Host 的会话登记临界区作废相关记录和凭据，停止新请求、媒体恢复、输入和传输提交，再按归属清理既有 WebRTC 会话、释放键鼠、停止对应采集与传输。B 对清理完成的记录发出确认或 `desktop.revoked`。A 离线也由 B 执行。迟到或重复关闭均幂等，普通 Tailscale 页面和 Direct 登录不能绕过受管实例的判定。
6. 设置页分别显示“工作区已断开”“桌面会话已关闭”或“正在确认关闭”。重连要重新取授权。撤销范围如下。

| 事件 | 失效范围 | 保留内容 |
| --- | --- | --- |
| `desktop.close`、关闭当前查看器 | 原连接名下指定的 `launchId` | 同连接其他启动记录和工作区 |
| 连接断开、被替换或旧关闭通知迟到 | 对应 `ConnectionKey` 名下的全部启动记录 | 同设备的新连接和其他有效连接 |
| 撤销该设备桌面授权 | 增加该设备授权版本，作废该设备所有受管桌面启动记录 | 该设备的工作区、其他设备 |
| 移除设备配对 | 该设备所有连接及其工作区、桌面授权 | 其他配对设备 |
| 关闭桌面开关 | 全部受管桌面记录，更新相关授权版本 | 已授权的工作区连接 |
| 关闭远程主机总开关 | 全部 Codux 入站连接和受管桌面 | 本地工作区与独立服务 |
| B 进程退出或受管 Host 的本地控制通道丢失 | 受管 Host 自行清除受该通道管理的全部记录与会话，恢复后重新登记 | 独立服务与未由该通道管理的资源 |

**控制连接与窗口的关系。** 同一设备的多个窗口可共用一条 Codux 连接。窗口切机只关闭自己的启动记录。所有者连接失效时，即使媒体网络仍然畅通，B 也要主动清理其名下的启动记录。关闭消息丢失时，A 只能标为待确认。在该连接仍有效时可按原启动 ID 再次关闭，B 对重复关闭返回相同结果。

**撤权的实际边界**

“仅工作区”仍可能包含以 B 的用户身份操作终端、修改文件和执行命令的能力。桌面开关只管理这项集成提供的桌面入口和会话。不能用它隔离不受信任的终端用户。若要撤销一台设备对整台机器的访问，应同时移除 Codux 配对，并核对独立远控服务和网络策略。

受管模式先验证一个关键条件。在 B 保持登录的情况下，只断开 A 的 Codux 控制连接，保持两端的 WebRTC 网络可达。B 应能主动停止会话。再关闭 B 的 Codux 进程，验证受管服务能感知本地控制通道消失。两次都从 B 的活动会话和输入结果取证。

## 9. 平台、分发和回退

| 平台 | 被控端条件 | 控制端要验证的内容 |
| --- | --- | --- |
| [Windows](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/windows/README.md) | 先验证登录后的普通桌面。锁屏、用户账户控制和特殊安全序列另需官方受保护安装与服务条件。虚拟屏涉及可选驱动 | WebView2、硬件解码、不同缩放比例、多屏负坐标、键盘捕获、文件对话框 |
| [macOS](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/README.md#quick-start) | 上游提供 Apple Silicon 安装包。检查屏幕录制和辅助功能权限。远程解锁另需其系统组件 | WKWebView 的 WebRTC、全屏、Command 键、剪贴板和音频。先实测再声明支持 |
| [Linux](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/linux/README.md) | 上游针对 Wayland，检查桌面环境、Portal、PipeWire 和输入能力。X11 不在该实现支持范围 | Codux 当前未给 Linux 配置同款内嵌组件。增加 WebKitGTK 等适配并通过同一套测试后才算内嵌完成。外部查看器仅作诊断 |

上游的锁屏、虚拟屏、远程解锁能力依赖平台和安装方式。常规安装不应自动安装驱动或特权服务。无头 Agent 可以提供 Codux 工作区，只有确实提供图形桌面服务时才声明桌面能力。

Codux 根目录为 [GPLv3](../../../../LICENSE)，TailRemote 为 [AGPLv3](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/LICENSE)，另有[第三方许可清单](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/THIRD_PARTY_LICENSES.md)。双机验证使用独立官方安装包，不把上游网页或二进制复制进 Codux。准备分发受管版本时记录上游提交、补丁、构建脚本、签名和许可证。按双方第 13 条核对组合分发与修改版网络交互的源码提供义务，保留对应源码获取入口。具体发布形式需单独复核。[GNU 的 GPLv3 说明](https://www.gnu.org/licences/gpl3-final-rationale.pdf#page=18) 可作参考。

回退时先关闭受管会话，撤销未消费的启动凭据，再切回本机并停发新能力。保留原配对、原有单项目远程记录和本机布局。独立安装的 TailRemote 由用户管理。独立和受管版本分别记录兼容的 Host 与系统 WebView 版本，升级后重跑双机用例。

<a id="verification"></a>

## 10. 本次验证和后续验收

**离线交互验证**　定稿后在 Edge 核对了方案 A 的切机、草稿隔离、释放与接管、断线提示和窄窗布局。复查步骤与测试范围见[审查记录](review.md)。

**既有代码基线**

在上述两个提交分别执行下列命令。Codux 选定的 **100 项通过**，另有 335 项未选。覆盖主机身份、项目作用域、连接管理、远端任务、终端恢复和传输。TailRemote 使用 Node.js 24.22.3，**37 项通过**，涉及客户端标识、编解码协商、输入发送、统计和国际化。均为现有测试，未覆盖新增界面或受管授权。

```powershell
# Codux 仓库根目录
cargo test --locked -p codux-runtime --lib -- remote::host::tests runtime_state::hosted_runtime_payload_tests remote::controller::tests remote::controller_manager::tests

# TailRemote 仓库根目录
node --test tests/*.test.mjs
```

实施时优先扩展 [vt_hosted_loopback.rs](../../../../apps/desktop/src/app/vt_hosted_loopback.rs) 和[隔离驱动](../../../../tools/t36-hosted-loopback-observe.py)。驱动使用专用临时目录、正式运行时和独立的配对记录。原用例要求隔离观察器传入环境，不能当成普通桌面单测直接运行。增加同路径双主机、乱序回包和断连场景。WebRTC 必须另用双机运行真实 Host 和内嵌 WebView，记录首帧、解码帧、输入结果和 Host 会话退出。不要用回环结果代替跨机验证。

完整验收矩阵和开发顺序见 [tasks.md](tasks.md)。[整机行为规范](specs/machine-workspace/spec.md)和[桌面会话规范](specs/remote-desktop/spec.md)列出用户可观察的结果。
