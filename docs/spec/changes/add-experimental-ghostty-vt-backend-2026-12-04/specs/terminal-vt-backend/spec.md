## ADDED Requirements

### Requirement: VT 后端抽象与引擎隔离

系统必须在 `codux-terminal-core` 内提供统一的 VT 后端抽象：`HeadlessTerminalScreen` 的现有公开 API、`TerminalScreenSnapshot` DTO、查询应答 responder 合同与 keyframe/baseline 字节格式保持不变；引擎实现（Alacritty 与 Ghostty）必须封装在该抽象内部，具体引擎类型不得泄漏到业务层、GPUI 渲染层、远端协议 DTO 或 FFI 签名。后端选择必须通过 `VtBackendKind { Alacritty, Ghostty }` 枚举在构造时传入，实例必须提供只读的实际后端与回退原因诊断访问器。

#### Scenario: 现有调用方零改动

- **GIVEN** 一个未显式选择后端的现有调用方（如 `RemotePtySession` 或测试夹具）
- **WHEN** 它通过现有 `HeadlessTerminalScreen::new` / `new_with_responder` 构造屏幕
- **THEN** 系统必须使用 Alacritty 引擎
- **AND** 快照 DTO、responder 行为与 keyframe 字节输出必须与引入抽象之前完全一致

#### Scenario: 引擎类型不泄漏

- **WHEN** 审查会话管理、GPUI 渲染、远端协议与 FFI 的公开接口
- **THEN** 这些接口不得出现 alacritty 或 ghostty 的具体引擎类型
- **AND** 后端信息仅以 `VtBackendKind` 枚举和只读诊断访问器形式存在

### Requirement: 默认后端与编译期能力门

Alacritty 必须是默认且稳定的 VT 后端。Ghostty 必须作为实验后端，仅在启用 `codux-terminal-core` 的 `ghostty-vt` cargo feature（默认关闭）且 native 能力探测通过的构建中可选。未启用该 feature 的构建必须不编译 Ghostty 模块、不链接其 native 库，且产物行为与引入本变更前一致；现有发布矩阵在 feature 关闭下必须保持可构建、可测试、可发布。

#### Scenario: 稳定构建不含 Ghostty

- **GIVEN** 一个未启用 `ghostty-vt` feature 的构建
- **WHEN** 用户创建任意终端实例
- **THEN** 所有 VT 实例必须使用 Alacritty
- **AND** 产物不得依赖 Ghostty native 库

#### Scenario: 实验构建可选 Ghostty

- **GIVEN** 一个启用 `ghostty-vt` feature 且 native 能力探测通过的构建
- **WHEN** 用户将后端偏好设为 Ghostty 并新建终端
- **THEN** 新实例必须使用 Ghostty 引擎
- **AND** 默认偏好未改变时新建实例仍必须使用 Alacritty

### Requirement: 运行时后端设置与持久化

桌面设置必须在 `settings.json` 中持久化键 `terminalVtBackend`，取值为 `"alacritty"`（默认）或 `"ghostty"`。缺失该键的旧配置必须读取为 `"alacritty"` 且不触发迁移写回；未知或非法值必须在读取归一（sanitize）时回退为 `"alacritty"`。该设置必须经由现有 `SettingsService` → `SettingsSummary` → `TerminalConfig` 链路消费。保存值是用户偏好，系统不得因后端不可用或初始化回退而改写它；实例实际后端必须与保存偏好分开报告。

#### Scenario: 旧配置兼容

- **GIVEN** 一份不含 `terminalVtBackend` 键的既有 `settings.json`
- **WHEN** 应用加载设置
- **THEN** `SettingsSummary.terminal_vt_backend` 必须为 `"alacritty"`
- **AND** 加载过程不得向该文件写入新键

#### Scenario: 未知值归一

- **WHEN** 设置读取遇到 `terminalVtBackend` 为未知字符串、空白或非字符串值
- **THEN** 归一结果必须为 `"alacritty"`
- **AND** 后续新建终端必须使用 Alacritty

#### Scenario: 偏好与实例实际后端分离

- **GIVEN** 用户保存偏好为 `"ghostty"` 且当前构建 Ghostty 不可用
- **WHEN** 用户新建终端
- **THEN** 实例实际后端必须为 Alacritty 并附带回退原因
- **AND** `settings.json` 中的 `terminalVtBackend` 必须保持 `"ghostty"` 不变

### Requirement: 设置界面与实验状态展示

桌面设置必须在 General 设置页的终端区域（「Terminal Text」卡片）提供「VT 后端」选择项，选项为 Alacritty（标注默认/稳定）与 Ghostty（标注实验）。Ghostty 能力不可用时，该选项必须禁用并展示原因；保存偏好为 Ghostty 但新实例实际回退 Alacritty 时，界面必须同时展示保存偏好与实际后端及原因。界面文案必须说明该设置仅应用于新打开的终端。

#### Scenario: 不可用时禁用并说明原因

- **GIVEN** 当前构建未启用 `ghostty-vt` feature 或 native 探测失败
- **WHEN** 用户打开设置页的 VT 后端选择项
- **THEN** Ghostty 选项必须处于禁用态
- **AND** 界面必须展示不可用原因（未包含实验后端或初始化失败）

#### Scenario: 回退状态可见

- **GIVEN** 保存偏好为 Ghostty 且新建终端实际回退为 Alacritty
- **WHEN** 用户查看设置页或创建反馈
- **THEN** 界面必须展示「偏好 Ghostty / 实际 Alacritty」及回退原因
- **AND** 不得静默把选择器显示值改为 Alacritty

#### Scenario: 切换保存成功

- **WHEN** 用户在能力可用的构建中选择 Ghostty
- **THEN** 系统必须持久化 `terminalVtBackend = "ghostty"` 并给出保存反馈
- **AND** 帮助文案必须说明仅应用于新打开的终端

### Requirement: 设置作用范围与会话生命周期

后端设置的改变必须只作用于后续创建的 VT 实例。系统不得因设置切换销毁、重启或重建任何既有终端会话、PTY 进程或渲染屏幕，不得对运行中引擎做 live hot-swap 或静默重放历史字节。后端字段不得参与会话复用判定（`RequestedTerminalIdentity`）。拆分视图的新 pane、项目切换/应用重启后重建的渲染屏幕必须按创建时的设置选择引擎；断线重连与 reattach 必须保持宿主会话及其引擎不变。

#### Scenario: 切换设置不影响已运行终端

- **GIVEN** 一个使用 Alacritty 的已运行终端会话
- **WHEN** 用户把后端偏好切换为 Ghostty
- **THEN** 该会话的引擎、PTY 进程与屏幕内容必须保持不变
- **AND** 此后新建的终端实例必须使用 Ghostty（能力可用时）

#### Scenario: 拆分视图按创建时设置

- **GIVEN** 后端偏好刚从 Alacritty 切换为 Ghostty
- **WHEN** 用户在既有终端旁拆分出新 pane
- **THEN** 新 pane 的 VT 实例必须使用 Ghostty
- **AND** 既有 pane 必须继续使用 Alacritty

#### Scenario: 应用重启恢复布局与重建屏幕

- **GIVEN** 已保存终端布局、身份和 split tree，应用正常退出后重新启动
- **WHEN** 恢复布局并重建终端屏幕
- **THEN** 布局、终端身份和 split tree 必须恢复，重建屏幕按创建时设置选择引擎，必要的安全回退先于任何恢复字节且不改写保存偏好
- **AND** 已结束的本地 PTY 可重新创建；磁盘不要求恢复跨进程输出历史，不新增生产输出或输入历史持久化
- **AND** 若恢复来源已提供非空 `output_tail`，必须安全 replay 一次，不产生 PTY 输入应答

#### Scenario: 重连不改变宿主引擎

- **GIVEN** 一个远端宿主会话使用 Alacritty 引擎
- **WHEN** 客户端断线后重连并 reattach 该会话
- **THEN** 宿主会话必须继续使用原引擎
- **AND** 客户端必须通过现有 baseline/keyframe 恢复流程重建渲染状态，不要求两端引擎一致

#### Scenario: 复用判定不受后端影响

- **GIVEN** 一个可复用的既有会话（cwd/project_id/session_key 匹配）
- **WHEN** 后端偏好已改变且再次请求同一会话
- **THEN** 系统必须复用该会话而不是替换它
- **AND** 复用会话的引擎必须保持创建时的后端

### Requirement: 宿主权威与远端作用范围

宿主会话的 VT 后端必须由宿主进程自主决定。`TerminalPtyConfig` 的后端字段不得序列化进入远端协议或 runtime-stdio 帧，远端控制器不得通过 `terminal.create` 载荷指定或覆盖宿主后端。本轮范围内：agent 宿主与 WSL sidecar 的宿主会话固定 Alacritty；移动端控制器的历史屏幕（`RemotePtySession`）固定 Alacritty；桌面远端 pane 的客户端渲染屏幕按本地桌面设置选择引擎。跨引擎的宿主/客户端组合必须通过 Codex 自有 keyframe/baseline 格式互通。

依据 v23 选项 a（`t41-origin-option-a`，见[修订记录](../../phase4-origin-contract-revision.md)），仅限实际固定 Ghostty 1.0.2 实验宿主的 V1 primary origin 无法证明时，不承诺正式 hosted 历史恢复或缺失区间恢复成功。格式互通与可信候选的正确解码及一致性要求仍然成立。该同源限制在移动端的实际表现待实测，不视为已验证；移动端渲染仍固定 Alacritty。

#### Scenario: 客户端无法指定宿主后端

- **WHEN** 远端控制器发送 `terminal.create` 请求
- **THEN** 请求载荷不得包含 VT 后端字段
- **AND** 宿主必须按自身配置（本轮为 Alacritty 默认）创建会话引擎

#### Scenario: 移动端本轮固定 Alacritty

- **GIVEN** 宿主会话使用 Ghostty 引擎
- **WHEN** 移动端控制器订阅并渲染该会话
- **THEN** 移动端历史屏幕必须使用 Alacritty
- **AND** 渲染内容必须经现有 baseline/keyframe 协议正确恢复

仅当源为实验 Ghostty 1.0.2 时，适用下文已知源字符缺失及跨引擎有限恢复例外；移动端仍固定 Alacritty，不接受未经证明的历史。

#### Scenario: 跨引擎基线互通

- **GIVEN** 宿主会话使用 Ghostty、桌面客户端渲染屏幕使用 Alacritty（或反向组合）
- **WHEN** 客户端请求基线并接收 live 输出
- **THEN** keyframe 与紧凑 ANSI 基线必须被对端引擎正确解码
- **AND** 恢复后的可见网格、滚动历史与输入模式必须与宿主状态一致

仅当组合包含实际启用的实验 Ghostty 1.0.2 时，适用下文 A1、A3.3、A3.10、A3.12 的有限恢复例外。跨引擎正确解码不等于完整恢复成功；历史候选仍须通过安全优先有限恢复的全部校验，否则拒绝安装。Alacritty→Alacritty 的合同不变。

v23 选项 a 单独批准的实验宿主限制：实际固定 Ghostty 1.0.2 宿主无法证明 V1 primary origin 时，初次、重连及 seq gap 后重新 baseline 均须安全拒绝，保留已有 pane 原状态，新 pane 不装载未知历史，并明确报告失败。恢复缺口保持开放。不得仅推送可渲染 keyframe 冒充历史恢复。独立 live 与 viewport 通过不代表正式 hosted 恢复成功。两种接收引擎的可信候选仍须遵守上述正确解码和一致性要求；Alacritty 宿主的恢复判据不变。

### Requirement: 初始化失败的安全回退

Ghostty 引擎初始化失败（feature 关闭、native 库缺失、ABI 校验失败或构造错误）时，系统必须在屏幕构造边界、首字节处理之前回退到 Alacritty 引擎。回退不得触碰已 spawn 的 PTY 状态，不得产生重复查询应答或重复事件；对渲染屏幕，回退判定必须先于恢复 replay。系统必须记录并报告实例实际后端与回退原因，且不得改写用户保存偏好。运行中引擎发生故障时不得静默热切换到另一引擎。

#### Scenario: 构造期回退无副作用

- **GIVEN** 保存偏好为 Ghostty 且 native 初始化将失败
- **WHEN** 宿主会话创建屏幕
- **THEN** 屏幕必须在任何字节被处理之前以 Alacritty 构造完成
- **AND** PTY 进程、reader 线程与 responder 不得观察到任何来自失败引擎的字节或应答
- **AND** 日志必须记录实际后端与失败原因

#### Scenario: 恢复 replay 只进入一个引擎

- **GIVEN** 桌面 pane 以 Ghostty 偏好重建且初始化失败
- **WHEN** 恢复流程准备执行 `process_replay` 引导
- **THEN** 回退必须已完成，replay 字节必须只进入 Alacritty 引擎
- **AND** 不得出现两个引擎先后处理同一恢复字节的情况

#### Scenario: 运行中故障不热切换

- **GIVEN** 一个正在运行的 Ghostty 引擎实例发生错误
- **WHEN** 系统处理该错误
- **THEN** 系统不得在同一实例上静默切换为 Alacritty 并重放历史
- **AND** 必须按现有错误路径报告，回滚由用户切回设置并新建终端完成

### Requirement: 跨后端终端语义合同

两个后端必须遵守同一终端语义合同：快照 DTO 全字段（含 SGR 4:x 下划线样式、SGR 58 下划线色、OSC 8 链接、宽字符、光标形状/可见、input_mode 含 kitty flags、wrapped_rows、prompt_marks、overscan）；查询应答全集（DSR/CPR、DECRQM、DA、kitty、XTVERSION、OSC 10/11/4）且 replay 绝不应答；keyframe 编解码往返与 `replace_visible_with_keyframe` 不污染滚动历史；Unicode/CJK/emoji、alt-screen、scrollback 上限、resize 语义与突发收敛；OSC 52 写入事件（读取拒绝）与 BEL 事件。Windows ConPTY 下 Ghostty 必须设置 `RESIZE_PULL_SCROLLBACK=false`。网格 resize 与 OS PTY resize 必须保持分离，后者仍由现有 PTY 层承担。

实验 Ghostty 1.0.2 的 A1/V2/A3.3/A3.10/A3.12 以新增 Requirement 的逐项限定为唯一例外；默认 Alacritty 及其他语义均不变。

#### Scenario: 查询应答对齐

- **WHEN** 同一查询序列（DSR/CPR、DECRQM、DA、kitty、OSC 10/11）分别输入两个后端
- **THEN** 两者经 responder 写回的应答字节必须满足既有测试断言
- **AND** 以 `process_replay` 输入同样字节时两者都不得产生任何应答

#### Scenario: ConPTY resize 一致性

- **GIVEN** Windows ConPTY 会话使用 Ghostty 后端
- **WHEN** 用户反复调整窗口尺寸（vim/tmux/PowerShell 场景）
- **THEN** Ghostty 必须以 `RESIZE_PULL_SCROLLBACK=false` 配置执行网格 resize
- **AND** 屏幕内容必须与 ConPTY 状态一致，无错位或历史丢失
- **AND** OS PTY resize 仍由 `LocalPtyProcessHandle::resize` 执行

仅实验 Ghostty 1.0.2 的已裁剪软换行前缀扩宽重现（V2）和 A1 整页留存不足是下文限定的例外；no-pull、OS PTY resize、其余内容与几何合同不变。

#### Scenario: 快照差分无合同违反

- **WHEN** 用同一录制语料（`CODUX_TERMINAL_CAPTURE` 的 `.ans/.idx`）分别驱动两个后端并对比快照
- **THEN** cells、cursor、input_mode、wrapped_rows、prompt_marks 的合同字段不得出现未解释差异
- **AND** 可接受的语义差异必须被记录并经评审，不得静默忽略

仅实验 Ghostty 1.0.2 可按下文 A1/V2/A3.3/A3.10/A3.12 的明确判据分类。除此之外，原语义合同和差分验收要求不变。

### Requirement: 实验后端文档化可接受差异与限制

用户 v19 选择选项 a（`contract-revision-option-a`）。以下例外只适用于实际启用的固定 Ghostty 1.0.2 实验引擎，或包含该引擎的恢复组合。它们不适用于默认 Alacritty 路径，不改变其精确留存、字符完整性及恢复合同。不扩大到其他字符、几何差异或任意历史损失。详细原文、证据、判据及发布说明见 [选项 a 修订报告](../../phase2-contract-revision-option-a.md)。

#### Scenario: A1 整页裁剪与有限历史

- **GIVEN** 实验 Ghostty 按原 500/2000 行策略设置 native 上限，不限 native 字节（key 34 = NO_VALUE）
- **WHEN** 80×4 网格处理 600 条编号硬换行，500 档发生整页驱逐
- **THEN** 允许已实测的 573 行整页驱逐、实留 24 行；不承诺 500 档达到精确行数。页跨度随几何变化，573 和 24 不是通用常数
- **AND** offset 钳制于真实留存，共同尾部、活动区、共同视口/overscan 和零 cap 严格一致；2,000 档在超过一页的样本中仍满足实际页粒度下限（1,451 ≥ 1,428），不得以任意少量历史作为通过判据
- **AND** 不扩大物理预算，不补造已缺失行；重连候选容量或完整性不匹配必须安全拒绝

#### Scenario: V2 已裁剪软换行的扩宽限制

- **GIVEN** 实验 Ghostty 的一条软换行逻辑行跨越裁剪边界
- **WHEN** 缩减并恢复 cap 后扩宽网格
- **THEN** 允许已实测的旧前缀重现：8→16 列时 OLD22222 重现于历史，8→80 列时三个 OLD 段重现于活动区；500→200→500 档 8→16 列时 OLD00000 重现一次，204 个 KEEP 段仍完整
- **AND** 不承诺裁剪等同于删除敏感内容；普通硬换行 V1、clear、零 cap、备用屏和未裁剪内容合同不变
- **AND** 不猜测/隐藏合法 cell 或禁止正常 resize；reflow 后证明失效的历史恢复须按现有合同拒绝

#### Scenario: A3.3 keycap 的 native 字符限制

- **WHEN** 实验 Ghostty 1.0.2 处理 `1\u{fe0f}\u{20e3}`，公开 C ABI 返回 `[0x31, 0x20e3]`
- **THEN** 允许该 keycap 的 VS16 缺失；adapter、cells、data、编辑、replay 和恢复仅传递实际可读码点，不补造选择符
- **AND** 心形 VS16、其他码点与合法 cell/光标判据不变；从已有 Ghostty 源恢复到 Alacritty 无法补回源中缺失的 VS16，不改变全 Alacritty 路径

#### Scenario: A3.10 独立 keyframe 的软换行限制

- **WHEN** 实验 Ghostty 同引擎通过现有仅 bytes 的 keyframe 恢复 8×4 自动换行样本
- **THEN** 允许已实测的 wrappedRows 从 [true,false,false,false] 变为 [false,false,false,false]；其余 DTO 和文字仍严格相等
- **AND** 独立 keyframe 字节不能区分相同 CUP 表达的硬/软换行，不能保证逻辑行复制及恢复后 reflow；不变更 bytes envelope、DTO 或远端协议，不据此放宽 baseline 已携带的 wrappedRows 判据
- **AND** 若远端恢复不能证明换行和完整性，拒绝历史候选，不猜测换行或加装未经批准的远端扩展

#### Scenario: A3.12 跨引擎 compact baseline 的源分界限制

- **WHEN** 包含实验 Ghostty 的 8×4 紧边界 compact replay 因原生列宽不同产生不同的物理历史/活动区分界
- **THEN** 记录 Core 重建的已知失败特征：Alacritty→Ghostty 为 8→9 行、重复 H3 并丢 🇸Q；Ghostty→Alacritty 为 9→8 行、缺 H3；这不是 A1 cap 不足，也不是完整恢复成功
- **AND** 不保证此类跨引擎完整历史可恢复；同引擎的 baseline 往返和其余可证恢复仍严格一致
- **AND** 不以目标物理行边界代替源边界，不猜测重复文本对齐，不改变 compact 格式或引入远端源分界扩展。正式恢复仍须满足完整性证明、候选及事务校验；未知或不匹配时明确拒绝，已有 pane 保留原画面/历史/锚点，新 pane 不装载未知历史。不得将上述 Core 结果作为可安装候选的豁免

#### Scenario: 例外范围与回滚

- **WHEN** 用户选择实验 Ghostty 或评估实验发布
- **THEN** 必须披露上述已知限制；需精确留存、字符完整性或可靠历史恢复时，可在设置中切回 Alacritty 后新建终端，不在运行中静默热切换
- **AND** A3.2/A3.4/A3.5/A3.6/A3.8/A3.11 的几何差异仍开放；其他平台、真实设备、WSL 待测试，U10/T4.3 和 T5.1 的门槛不变。feature 默认关闭，系统 PTY、固定版本路线、500/2000/200k、无新增输出或输入历史落盘均不变

披露交叉引用：v23 选项 a 另行文档化了固定 Ghostty 1.0.2 实验宿主 origin 未证的恢复限制，详见[合同修订记录](../../phase4-origin-contract-revision.md)及 [T4.1 Windows 收口记录](../../phase4-t41-settlement.md)。安全拒绝符合保护判据，恢复缺口仍开放，不计恢复通过；需可靠历史恢复时使用默认 Alacritty 新建会话。此处仅补充披露引用，不改判据、不扩大 v19 八项例外、不新增合同例外。

### Requirement: 回滚路径

系统必须提供用户级与构建级回滚：用户把设置切回 Alacritty 后，后续新建实例必须全部使用 Alacritty，已运行的 Ghostty 实例继续运行至自然关闭，不被强制切换；关闭 `ghostty-vt` feature 的构建必须使所有实例使用 Alacritty，同时保留用户保存偏好并在界面展示禁用原因。回滚不得要求用户删除配置或重装应用。

#### Scenario: 用户切回 Alacritty

- **GIVEN** 存在使用 Ghostty 的已运行终端
- **WHEN** 用户把后端偏好切回 Alacritty
- **THEN** 此后新建实例必须使用 Alacritty
- **AND** 已运行的 Ghostty 终端必须继续正常工作直至用户关闭

#### Scenario: 构建级回滚保留偏好

- **GIVEN** 用户保存偏好为 Ghostty
- **WHEN** 用户安装了一个关闭 `ghostty-vt` feature 的构建
- **THEN** 所有新建实例必须使用 Alacritty
- **AND** 保存偏好必须保留为 Ghostty，设置页必须展示禁用原因

### Requirement: Ghostty native 集成与版本 pin

Ghostty 集成必须 pin 官方发布版本（基线 1.0.2，或经安全公告核验的修复版），使用 release tarball/预编译产物并校验其完整性；bindings 与 native 库必须同版本 pin，并在编译期与运行期做 ABI 版本校验，校验失败必须归一为能力不可用并触发安全回退。引擎 handle 必须固定在屏幕 worker 线程内创建、使用与销毁；回调借用数据必须复制后使用，不得在回调内重入 `vt_write`。系统不得持久化或在协议中传输 libghostty 原生 snapshot 字节；跨进程/跨设备状态必须使用 Codex 自有 keyframe/baseline 格式。effects 必须按白名单启用，`TITLE_REPORT`、`XT_CHECKSUM_REPORT` 与 file/shm 图片加载保持关闭，OSC 52 必须接入现有剪贴板授权路径。分发必须附 MIT 许可证声明。

#### Scenario: 版本不匹配安全降级

- **GIVEN** 构建期望的 native 版本与实际加载的库版本不一致
- **WHEN** 能力探测执行 ABI 校验
- **THEN** 校验必须失败并将 Ghostty 标记为不可用
- **AND** 新建实例必须安全回退 Alacritty 并报告原因，不得崩溃

#### Scenario: 原生 snapshot 不泄漏

- **WHEN** 审查持久化与远端协议路径
- **THEN** 不得存在 libghostty 原生 snapshot 字节的持久化或传输
- **AND** 基线与恢复必须仅使用 Codex keyframe/紧凑 ANSI 格式

#### Scenario: 线程边界

- **WHEN** Ghostty 引擎处理输出并触发 WRITE_PTY 回调
- **THEN** 回调必须在引擎 worker 线程同步执行，字节必须被复制后交给 responder
- **AND** 引擎 handle 不得跨线程传递，回调内不得再次调用 `vt_write`

### Requirement: 历史重连的安全优先有限恢复

依据已批准的 `bounded-safe-history-recovery`，正式历史重连必须双向协商版本化完整性证明，同次 baseline 绑定实际 PTY 生命周期、session、请求代次、geometry、compact 导出及原始水位。primary 起点完整、独立行/字符未截断只是必要条件，仍须前缀/容量/live/代次校验。缺失、false、未知、绑定不一致或 alt/raw 未证时安全拒绝。已有 pane 保留画面、历史和 anchor/selection/scroll，新 pane 不接受未知历史；明确失败且重试有界，不猜测文本对齐或退回旧路径。500/2000/200k 和无新增历史落盘不变。

#### Scenario: 有限正常窗口可恢复

- **GIVEN** 新 host/client 协商 V1 且 normal compact 同次证明完整
- **WHEN** 所有 chunk 及旧前缀/容量/geometry/实例/live 水位校验通过
- **THEN** 安装一次候选，保持阅读锚点并按 raw 水位衔接 live
- **AND** replay 不产生输入应答

#### Scenario: 不可信与旧 peer

- **GIVEN** proof 缺失、false、未知、绑定不符或一端不支持 V1
- **WHEN** 正式历史恢复
- **THEN** 新端拒绝未经证明历史，已有 pane 原状态保留，明确失败；新 pane 不装载
- **AND** 新 host 在发送历史前拒绝旧端，旧旧行为与残留风险不变；不封禁非历史正常操作

#### Scenario: 分块及超留存边界

- **WHEN** 分块混入其他请求/基线、真实淘汰后扩大容量、clear/reflow 证明失效或 alt/raw 未证
- **THEN** 不安装历史、不错误确认成功
- **AND** 不改变资源策略、不制造缺失数据、不新增持久化；完整恢复和发布门槛仍依原 Spec

实验 Ghostty 的 A1/V2/A3.3/A3.10/A3.12 只限定可恢复范围，不改变本 Requirement 的证明、拒绝和原状态保留义务。
