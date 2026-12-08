> **归档日期**：2026-12-07
> **来源 resultId**：`work_result:partner_run:action_d6c44e8e-3a15-41e7-843c-e2bf28239616:COMPLETED`

# T4.5 安全姿态审查记录（只读 · Windows 范围）

**审查日期**：2026-12-07  
**审查对象**：Codux Ghostty 实验 VT 后端的 D11 effects 白名单、OSC 52 剪贴板授权链路、U12 native snapshot 持久化/wire 路径  
**审查方式**：只读代码审查（`read`/`grep`/`find`/`ls`/`git_read`），未执行构建或测试；测试结论引用已归档的 T2.3 报告与测试源码  
**工作树状态**：相关文件均为未提交工作树（`git status` 显示 `crates/codux-terminal-core/src/ghostty_ffi.rs`、`ghostty_ffi/`、`headless_screen/` 为未跟踪/已修改）。审查期间对安全相关片段做了两次读取，内容一致；并行修复 Work 仍在修改 `ghostty_engine.rs` 的留存/resize 区域，本记录仅覆盖 effects/授权/snapshot 路径，最终以修复 Work 落盘后的版本为准。  
**结论**：**未发现阻断项**。三项审查均通过；附 2 项非阻断观察（OSC 52 “授权”语义、XT_CHECKSUM 测试缺口）和 1 项范围外健壮性提示。**本审查不构成发布授权。**

---

## 0. 审查前提：版本 pin 与默认值来源

D11 的“默认关闭”结论依赖固定版本的 native 行为。当前实现具备双重校验：

- 编译期：`crates/codux-terminal-core/build.rs:20-38` 校验头文件宏 `GHOSTTY_VT_VERSION_MAJOR/MINOR/PATCH/VERSION` 必须为 `1/0/2/"1.0.2"`，并生成 `CODUX_GHOSTTY_VT_VERSION=1.0.2`。
- 运行期：`ghostty_ffi.rs:14-15` 固定 `PIN_VERSION`/`PIN_COMPONENTS`；`ghostty_ffi.rs:126-145` 的 `validate_version` 同时校验 `ghostty_version()` 与 `ghostty_build_info(6..8)`，任一不符返回 `VersionMismatch`，由 `headless_screen.rs:620-623` 回退 Alacritty。
- 固定头文件（`poc-windows/reproduction-20261206/install/include/ghostty/vt/terminal.h`）明确：`TITLE_REPORT`（key 33）默认 disabled（约 2413-2422 行）、`XT_CHECKSUM_REPORT`（key 45）默认 disabled（约 2588-2600 行）、`KITTY_IMAGE_MEDIUM_FILE/TEMP_FILE/SHARED_MEM`（key 17/18/19）默认 disabled（约 2190-2222 行）、`CLIPBOARD_READ`（key 39）默认 NULL（约 2539-2548 行）。

因此，只要版本校验通过，下述“未显式设置 = 保持默认关闭”的推理成立。

---

## 1. D11 effects 白名单默认关闭

### 1.1 实际注册的 native 选项（完整清单）

对 `crates/codux-terminal-core/src/ghostty_ffi.rs`、`ghostty_ffi/core.rs`、`headless_screen/ghostty_engine.rs` 全量检索 `.set(`、`OPT_*` 与裸数字 key，实际设置项只有：

| Key | 常量/含义 | 设置位置 | 用途 | D11 归类 |
|---:|---|---|---|---|
| 1 | `OPT_USERDATA` | `ghostty_ffi.rs:186` | 回调 userdata | 基础设施 |
| 2 | `OPT_WRITE_PTY` | `ghostty_ffi.rs:188-192` | 查询应答回调 | 白名单 |
| 3 | `OPT_BELL` | `ghostty_ffi.rs:313` | BEL 回调 | 白名单 |
| 27 | `OPT_CLIPBOARD_WRITE` | `ghostty_ffi.rs:315` | OSC 52 写事件回调 | 白名单（不授予） |
| 28 | `SCROLLBACK_MAX_BYTES` | `ghostty_ffi/core.rs:217` | 滚动历史字节上限配置 | 非效果 |
| 29 | `SCROLLBACK_MAX_LINES` | `ghostty_ffi/core.rs:214` | 滚动历史行上限配置 | 非效果 |
| 41 | `RESIZE_PULL_SCROLLBACK=false` | `ghostty_ffi/core.rs:171`（仅 Windows） | ConPTY 合同 | 非效果 |

`enable_effects` 只注册 `OPT_BELL` 与 `OPT_CLIPBOARD_WRITE` 两个回调（`ghostty_ffi.rs:310-323`）；`OPT_WRITE_PTY` 在 `terminal()` 中注册（`ghostty_ffi.rs:186-193`）。**没有其他 `ghostty_terminal_set` 调用点**（`grep '\.set('` 仅命中 `core.rs:171/214/217` 与 `ghostty_ffi.rs:186/188/313/315`）。

### 1.2 TITLE_REPORT（key 33）

- **代码**：未设置 key 33；`compatible_reply` 仅处理 DA/DECRQM/CPR 等已知回复，不会合成标题报告（`ghostty_engine.rs:390-455`）。
- **行为测试**：`ghostty_responder_exact_query_matrix` 含 `"clipboard read / title report"` 用例，输入 `ESC ] 2 ; demo BEL` + `ESC [ 21 t`，要求 Ghostty 与 Alacritty 的 responder 字节完全相等（`headless_screen.rs:4796`、`4800-4809`）。Alacritty 不实现标题报告，因此该用例等价于断言 Ghostty 静默。
- **裁定**：**PASS**。默认关闭，未被意外开启；有运行时差分测试覆盖。

### 1.3 XT_CHECKSUM_REPORT（key 45）

- **代码**：未设置 key 45；`compatible_reply` 不匹配 DECRQCRA 的 `CSI ... * y` 回复格式，不会合成 checksum 报告。
- **验证方式**：T2.3 报告明确写的是“checksum 与 APC 默认状态为固定头文件和注册位置的静态核对”（`phase2-responder-events.md:14`），**没有运行时测试**。
- **裁定**：**PASS（代码层）**，但存在测试缺口（见 §4 F-2）。

### 1.4 file / temp-file / shm 图片加载（key 17/18/19）

- **代码**：未设置 key 17/18/19；未设置 `KITTY_IMAGE_STORAGE_LIMIT`（key 16）。
- **运行时验证**：`ghostty_interception_native_image_media_disabled` 通过 native data getter 断言 `(file, temp_file, shared_mem) == (false, false, false)`（`headless_screen.rs:4601-4607`；`ghostty_ffi/core.rs:340-346` 使用固定头文件的 `DATA_KITTY_IMAGE_MEDIUM_*` 27/28/29）。
- **共享拦截**：Codux 自己的 OSC 1337;File 内联图片在 `advance_with_intercepts` 中被截获，payload 不进入 VT parser（`headless_screen.rs:1702-1761`），并有 32 MiB 编码上限（`headless_screen.rs:1764-1766`）。这是引擎无关层，与 Ghostty native 图片媒介无关。
- **裁定**：**PASS**。三种外部图片媒介均默认关闭且有实测断言。

### 1.5 APC 字节上限

- **代码**：未设置 `OPT_APC_MAX_BYTES`（20）/`OPT_APC_MAX_BYTES_KITTY`（21），保持 native 默认。
- **裁定**：**PASS**（符合 D11“APC 字节上限保持默认”）。

### 1.6 其他未启用的 effects

以下选项均未注册，符合“只开必要 effects”：

| Key | 含义 | 状态 |
|---:|---|---|
| 8 | `COLOR_SCHEME` 回调 | 未设置；颜色查询由 `QueryPolicy` 按配置色应答 |
| 9 | `DEVICE_ATTRIBUTES` 回调 | 未设置；使用 native 默认并经 `compatible_reply` 归一 |
| 25 | `GLYPH_PROTOCOL` | 默认关闭，未设置 |
| 26 | `PWD_CHANGED` | 未设置 |
| 30/31 | `DESKTOP_NOTIFICATION`/`PROGRESS_REPORT` | 未设置；由引擎外侧原始字节扫描负责 |
| 36/37 | `UNKNOWN_SEQUENCE`/`UNKNOWN_MAX_BYTES` | 默认关闭，未设置 |
| 39 | `CLIPBOARD_READ` | 未设置（OSC 52 读取拒绝的关键） |
| 42/44/47/48 | `RENDER_HOLD`/`RESET`/`PROGRAM_STATUS`/`RESIZE_WINDOW` | 未设置 |
| 43 | `SEMANTIC_PROMPT` | 未设置；D9 决定保留共享 OSC 133 拦截（`design.md:208-212`） |

### 1.7 feature-off 路径

- `crates/codux-terminal-core/src/lib.rs:2-3`：`#[cfg(feature = "ghostty-vt")] mod ghostty_ffi;`，feature 关闭时整个 native 绑定模块不编译。
- `headless_screen.rs:18-19`：`ghostty_engine` 模块同样被 feature 门控。
- `headless_screen.rs:626-630`：feature 关闭时请求 Ghostty 直接回退 Alacritty并记录 `"backend-unavailable"`。
- `crates/codux-terminal-core/Cargo.toml:7-9`：`default = []`，`ghostty-vt` 默认关闭。
- **裁定**：**PASS**。feature-off 不存在任何 native effects 注册路径。

### 1.8 第 1 项总结

**D11 默认关闭项全部未被意外开启**：`TITLE_REPORT`、`XT_CHECKSUM_REPORT`、file/temp-file/shm 图片加载均未注册；APC 上限未调整；实际启用的 effects 仅为 `WRITE_PTY`、`BEL`、`CLIPBOARD_WRITE`（且 clipboard write 不授予 native 权限）。

---

## 2. OSC 52 剪贴板授权

### 2.1 native 回调：不授予、不直接写、不重入

`ghostty_ffi.rs:275-301` 的 `clipboard_write_callback`：

- 注释明确：“Do not grant clipboard permission or access the system clipboard here.”
- 不修改 `request.granted`，不调用 `request.reply(...)`。按固定头文件 `terminal.h:860-864`，**返回而不 reply 即视为拒绝该写请求**；对 OSC 52（无 ack 协议）reply 会被丢弃，因此无功能影响，同时保证 native 侧不会“成功授予”剪贴板权限。
- `can_remember == true` 时直接返回 `None`（不产生事件），避免记录 session grant。
- 只接受 `contents_len == 0`（清空）或恰好 1 个 `text/plain` 内容；其他 MIME/数量一律丢弃。
- 文本通过 `std::str::from_utf8(...).to_owned()` 复制为 Rust 所有的 `String`，回调返回后不再借用 native 内存。
- 回调内不调用 responder、event sink、系统剪贴板或 `vt_write`；`queue_effect` 只在 `catch_unwind` 内向 `Vec` push（`ghostty_ffi.rs:253-269`）。

### 2.2 引擎侧 allowlist：fail-closed

`ghostty_engine.rs:86-110`：

- 每个解析边界后 `std::mem::take(&mut self.query_policy.clipboard)` 取出**同一批字节**经 Alacritty VTE 解析得到的 OSC 52 文本集合。
- native `ClipboardStore(text)` 只有在该集合中找到相等文本时才保留；否则 `continue` 丢弃。
- 因此：
  - OSC 1337 Copy、OSC 5522 等**其他协议**的 native clipboard write 不会作为 OSC 52 事件交付（集合中没有对应 OSC 52 条目）。
  - 若 native 对某段字节的解释比 Alacritty 更宽松（例如接受未填充 base64），policy 不会入集合，native 效果被丢弃——**fail-closed**。
  - 若 policy 接受而 native 不产生效果，则无事件——同样安全。

`QueryPolicy::osc_dispatch` 只对 `4/10/11/12/52/104/110/111/112` 重新解析（`ghostty_engine.rs:229-246`）；`clipboard_store` 只接受 selector `c/p/s`、标准 base64、合法 UTF-8（`ghostty_engine.rs:296-306`）。读取请求 `?` 的 base64 解码失败，不会进入集合。

### 2.3 读请求拒绝

- 未注册 `OPT_CLIPBOARD_READ`（key 39）；按头文件默认 NULL，OSC 52 `?` 与 OSC 5522 读被忽略/拒绝。
- `QueryPolicy` 未实现 `clipboard_load`；Alacritty `Handler` 默认无操作。
- 行为测试：`ghostty_responder_replay_and_split_events` 输入 `ESC ] 52 ; c ; ? BEL`，断言事件恰为 `[ClipboardStore("hello"), Bell]`，没有读事件（`headless_screen.rs:4931-4957`）；`ghostty_responder_clipboard_policy_preserves_text_events` 对 c/p/s、空文本、读请求做两引擎对照（`headless_screen.rs:4867-4884`）。
- **裁定**：**PASS**。读请求拒绝，与 T2.3 归档实测一致。

### 2.4 事件只对 live 输出，replay 不产生

- worker 的 `Process` 调用 `feed(&bytes, true)`，`ProcessReplay` 调用 `feed(&bytes, false)`（`headless_screen.rs:1942-1943`）。
- `feed` 先 `advance_with_intercepts`，再 `engine.finish_feed(answer_queries)`（`headless_screen.rs:1697-1700`）。
- `GhosttyEngine::finish_feed` 在 `!answer_queries` 时直接返回，丢弃已取出的 effects（`ghostty_engine.rs:499-503`）；因此 replay、`replace_visible_with_keyframe`、`rebuild_from_baseline`、`clear/restore` 内部 feed 都不会把历史中的 OSC 52 事件发给 sink。
- `ghostty_responder_internal_clear_does_not_defer_events_to_live` 进一步覆盖“replay 未完成 OSC + 内部 clear + 后续 live”不泄漏事件（`headless_screen.rs:4918-4929`）。
- **裁定**：**PASS**。

### 2.5 上层“现有授权链路”

- 桌面 pane 在 `apps/desktop/src/terminal/model.rs:103-110` 设置 event sink，事件经 flume 跳到 UI 线程；`handle_engine_event` 对 `ClipboardStore(text)` 执行 `cx.write_to_clipboard(ClipboardItem::new_string(text))`（`model.rs:686-697`）。
- 宿主会话 screen（`crates/codux-runtime-live/src/terminal_pty/session.rs`）未设置 `TerminalScreenEvent` sink（全仓 `set_event_sink` 仅命中桌面 model、core 测试与文档），因此宿主侧不会写剪贴板。
- 引擎侧完全满足审查项括号中的定义：**发授权事件、不直接写**。Ghostty 与 Alacritty 在该链路上行为一致（Alacritty 路径见 `headless_screen.rs:1204-1209`）。

### 2.6 第 2 项观察（非阻断）

**O-1：现有“授权路径”是事件路由，不是用户同意门。**  
`model.rs:692-694` 无条件写系统剪贴板；设置中没有 OSC 52 开关（对 `apps/desktop/src` 与 `apps/desktop/runtime/src/settings` 检索 `clipboard`/`osc`/`allow` 未发现相关项）。因此 T2.3 报告 §1 的表述“由上层现有授权路径决定是否写入系统剪贴板”并不精确：上层并不“决定”，而是收到事件即写入。  
- 若 D11 的“不默认放行”指 **native 不授予、由嵌入方控制**，则当前实现已满足（native 侧 deny、Codux 侧事件化）。
- 若指 **用户确认/设置开关**，则 Alacritty 与 Ghostty 当前都未实现，属于两后端共同的产品缺口，不是 Ghostty 回归；应在 Spec 中澄清，或作为后续共同改动。
- **建议**：在 T4.5 归档记录与 Spec 中明确“现有授权路径”的语义，避免把事件 sink 表述为用户授权。

---

## 3. U12 无 native snapshot 持久化/wire

### 3.1 未绑定任何 native snapshot API

- `ghostty_ffi/core.rs:100-122` 的 `core_api!` 符号清单只包含 `get/resize/scroll/grid/track/cell/row/style/graphemes/link/cell_get/row_get/render_*`，**没有 `ghostty_snapshot_*`、`snapshot_encode/decode` 等符号**。
- 对 `crates/` 全量检索 `ghostty_snapshot|snapshot_(encode|decode|write|read|size)|GhosttySnapshot|SNAPSHOT` 无命中（`SNAPSHOT` 仅出现在无关的 `TerminalInputSnapshot`/`TerminalOutputSnapshot` 等命名中）。
- `ghostty_ffi.rs` 与 `ghostty_engine.rs` 内检索 `snapshot|serde|serialize` 仅命中 Codex DTO 的 `snapshot()` 方法与 `encoded_row`/`snapshot_cell` 等重新编码函数，没有 native snapshot 字节。
- **结论**：native snapshot 编解码路径在绑定层不存在，无法被调用。

### 3.2 引擎只产出 Codex 格式

- `GhosttyEngine::snapshot` 返回 `TerminalScreenSnapshot`（Codex DTO），`data` 由 `terminal_snapshot_data` 从 cells 重新编码（`ghostty_engine.rs:752-817`；`headless_screen.rs:2490` 起）。
- `parsed_history_export` 通过 `encoded_row` 逐 cell 生成 SGR/OSC 8/文本的紧凑 ANSI（`ghostty_engine.rs:704-749`、`133-178`），不是 native snapshot。
- `primary_history` 同样返回 `(encoded_row, wrapped)` 的 Codex 文本（`ghostty_engine.rs:679-701`）。
- `restore_visible_wrapped_rows` 也是用 ANSI 重绘（`ghostty_engine.rs:580-606`），不写入 native snapshot。
- **结论**：Ghostty 引擎对外只暴露 Codex DTO/keyframe/紧凑 ANSI。

### 3.3 DTO 序列化边界

- `TerminalScreenSnapshot` 仅派生 `Serialize`，**没有 `Deserialize`**（`headless_screen.rs:52-99`）；因此该 DTO 不能从磁盘或 wire 反序列化回 native 状态。
- `images` 字段标注 `#[serde(skip)]`（`headless_screen.rs:93-95`），内联图片数据不进入 JSON/wire。
- `TerminalScreenCellSnapshot`/`TerminalScreenCursorSnapshot` 同样仅 `Serialize`（`headless_screen.rs:101-130`）。
- **结论**：即使 DTO 被序列化，也不包含 native snapshot 字节，且不可反向解码为引擎状态。

### 3.4 持久化路径

- 全仓终端相关持久化只有 `CODUX_TERMINAL_CAPTURE` 调试捕获：`crates/codux-runtime-live/src/terminal_pty/capture.rs:49-79` 将**原始 PTY 字节**追加写入 `terminal-<session>.ans/.idx`。这是引擎无关的原始流，不是 native snapshot，也不是屏幕状态序列化。
- `ghostty_ffi.rs`、`ghostty_ffi/core.rs`、`ghostty_engine.rs` 内检索 `fs::|File|OpenOptions|std::io` 无文件写入（仅 `Terminal::write` 的 VT 写入命名命中）。
- **结论**：没有 native snapshot 写盘路径。

### 3.5 wire 路径

- 远端协议的 `screenData` 来自 `snapshot.data`（`crates/codux-runtime-live/src/remote_terminal_dispatch.rs:341-346`），即 Codex keyframe；`TerminalBaselineSnapshot::into_history_window` 使用 `self.screen.data` 与 `self.screen.wrapped_rows`（`session.rs:72-85`）。
- 历史窗口的 `data` 是 raw history 或 Codex 紧凑 ANSI；`screen_data` 是 Codex keyframe。
- `TerminalPtyConfig::vt_backend` 标注 `#[serde(skip)]`，后端偏好不上 runtime wire（`crates/codux-runtime-live/src/terminal_pty/config.rs:9-11`，测试 `config.rs:43-64`）。
- **结论**：wire 上只有 Codex 格式，没有 native snapshot 字节。

### 3.6 恢复路径

- `process_replay`、`replace_visible_with_keyframe`、`rebuild_from_baseline` 均以 Codex 字节调用（`headless_screen.rs:376-421`）；`GhosttyEngine` 的 `reset_visible_grid`/`restore_visible_wrapped_rows` 也是 ANSI 重绘（`ghostty_engine.rs:580-606`）。
- **结论**：恢复不使用 native snapshot。

### 3.7 第 3 项总结

**U12 PASS**：未绑定 native snapshot API；引擎只产出 Codex DTO/keyframe/紧凑 ANSI；DTO 仅 `Serialize` 且 `images` 跳过；唯一持久化是引擎无关的 raw PTY 捕获；wire 只传 Codex 格式。未发现 native snapshot 持久化或传输路径。

---

## 4. 残余风险与建议

### F-1（非阻断，Spec 措辞/产品语义）OSC 52 “授权”缺少用户同意门

- **证据**：`apps/desktop/src/terminal/model.rs:692-694` 无条件 `write_to_clipboard`；设置中无 OSC 52 开关。
- **影响**：引擎侧“发授权事件、不直接写”已满足；但若 D11 的“不默认放行”被理解为用户确认，则两后端均未实现。T2.3 报告“由上层现有授权路径决定是否写入”表述不准确。
- **建议**：在 Spec/T4.5 记录中明确“现有授权路径”= 事件 sink + 现有产品策略；若需要用户同意，作为两后端共同改动单列，不归责于 Ghostty 集成。

### F-2（非阻断，测试缺口）XT_CHECKSUM_REPORT 缺少运行时差分测试

- **证据**：`ghostty_responder_exact_query_matrix` 覆盖 `CSI 21 t`（标题报告）但没有 DECRQCRA（`CSI ... * y`）用例；T2.3 报告明确 checksum 仅做静态核对。
- **影响**：当前代码未设置 key 45，默认关闭成立；但未来若误开启，没有运行时测试会失败。
- **建议**：在查询矩阵中加入 DECRQCRA 用例（例如 `ESC [ 1 ; 1 ; 1 ; 1 ; 1 * y` 及带 `# y` 的变体），断言 Ghostty 与 Alacritty 均静默；可复用标题报告用例的 `response()` 比较。

### F-3（范围外，健壮性）native 运行时错误会终止 worker

- **证据**：`ghostty_engine.rs:415-417` 的 `native()` 对任何 `FfiError` 调用 `expect("Ghostty VT operation failed")`；`ghostty_ffi/core.rs:195-199` 在每次 `vt_write` 后读取 `DATA_VT_PROCESSING_ERROR`（key 33），一旦置位即返回 `OperationFailed`。
- **影响**：这符合“不热切换、不把字节重放到第二引擎”的意图，但与 Spec“运行中故障必须按现有错误路径报告”存在张力：worker 线程 panic 后没有结构化错误回调，UI 可能只得到默认/空白快照。
- **建议**：在 T4.1/T4.2 或后续工作中评估是否需要结构化错误上报；不影响 T4.5 的 effects/授权/snapshot 结论。

### F-4（信息，文档精度）

- T2.3 报告对 checksum/APC 的“静态核对”表述是准确的；T4.5 归档记录应避免把它写成“运行时实测”。标题报告是运行时差分测试，checksum 不是。

### F-5（信息，测试环境）

- feature-on 测试需要 pinned DLL（`CODUX_T21_TEST_DLL` 或测试 exe 同目录）。缺 DLL 时 `CoreTerminal::new` 返回 `LibraryUnavailable`，相关测试会失败。T4.4 的 CI 需保证该前提；这不是 T4.5 的代码缺陷。

---

## 5. 阻断判定与 T4.5 建议

| 审查项 | 裁定 | 说明 |
|---|---|---|
| D11 effects 白名单默认关闭 | **PASS** | 仅注册 `WRITE_PTY`/`BEL`/`CLIPBOARD_WRITE`；`TITLE_REPORT`、`XT_CHECKSUM_REPORT`、file/temp-file/shm 图片加载均未注册；APC 上限未调整；feature-off 无 native 代码 |
| OSC 52 剪贴板授权 | **PASS（引擎侧）** | 发 `ClipboardStore` 事件、不直接写、不授予 native 权限、读请求拒绝、replay 不产生事件；上层为现有事件 sink（见 O-1） |
| U12 无 native snapshot 持久化/wire | **PASS** | 未绑定 snapshot API；仅 Codex DTO/keyframe/紧凑 ANSI；DTO 仅 `Serialize` 且 `images` 跳过；持久化仅 raw PTY 捕获；wire 仅 Codex 格式 |

**阻断项**：无。  
**T4.5 验收建议**：代码审查确认“默认关闭项未被意外开启”成立；建议主控将本记录归档，并把 O-1（OSC 52 授权语义）与 F-2（checksum 测试缺口）作为后续改进项跟踪。T4.5 的通过不等于 G8/Phase 2/Phase 4 关闭，也不构成含 Ghostty 的发布授权；Phase 5 实际发布仍须用户独立确认。

---

## 6. 证据索引（file:line）

**D11 / effects**
- `crates/codux-terminal-core/src/lib.rs:2-3` — `ghostty_ffi` feature 门控
- `crates/codux-terminal-core/src/headless_screen.rs:18-19` — `ghostty_engine` feature 门控
- `crates/codux-terminal-core/src/headless_screen.rs:626-630` — feature-off 回退 Alacritty
- `crates/codux-terminal-core/src/ghostty_ffi.rs:33-36` — `OPT_USERDATA=1`、`OPT_WRITE_PTY=2`、`OPT_BELL=3`、`OPT_CLIPBOARD_WRITE=27`
- `crates/codux-terminal-core/src/ghostty_ffi.rs:186-193` — 注册 userdata 与 `WRITE_PTY`
- `crates/codux-terminal-core/src/ghostty_ffi.rs:310-323` — `enable_effects` 仅注册 `BEL`/`CLIPBOARD_WRITE`
- `crates/codux-terminal-core/src/ghostty_ffi/core.rs:160-172` — 构造顺序：`enable_effects` → `set_scrollback` → Windows `set(41,false)` → `resize`
- `crates/codux-terminal-core/src/ghostty_ffi/core.rs:213-218` — `set_scrollback` 设置 key 29/28
- `crates/codux-terminal-core/src/headless_screen.rs:4601-4607` — 三种图片媒介关闭断言
- `crates/codux-terminal-core/src/ghostty_ffi/core.rs:340-346` — `external_image_media` data getter
- `crates/codux-terminal-core/src/headless_screen.rs:4796` — 标题报告 `CSI 21 t` 差分用例
- `docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206/install/include/ghostty/vt/terminal.h` — key 17/18/19/33/39/45 默认值（约 2190-2222、2413-2422、2539-2548、2588-2600 行）

**OSC 52**
- `crates/codux-terminal-core/src/ghostty_ffi.rs:275-301` — clipboard write 回调（不授予、不直接写、不 reply）
- `crates/codux-terminal-core/src/headless_screen/ghostty_engine.rs:86-110` — OSC 52 文本 allowlist（fail-closed）
- `crates/codux-terminal-core/src/headless_screen/ghostty_engine.rs:229-246` — `QueryPolicy::osc_dispatch`
- `crates/codux-terminal-core/src/headless_screen/ghostty_engine.rs:296-306` — `clipboard_store` 仅 c/p/s + base64 + UTF-8
- `crates/codux-terminal-core/src/headless_screen/ghostty_engine.rs:499-520` — `finish_feed` 仅 live 发事件
- `crates/codux-terminal-core/src/headless_screen.rs:1697-1700`、`1942-1943` — `feed(answer_queries)` 与 `ProcessReplay(false)`
- `crates/codux-terminal-core/src/headless_screen.rs:1204-1209` — Alacritty OSC 52 写入事件、读取忽略
- `crates/codux-terminal-core/src/headless_screen.rs:4867-4884`、`4918-4929`、`4931-4957` — clipboard 事件/读拒绝/replay 测试
- `apps/desktop/src/terminal/model.rs:103-110` — 桌面 event sink
- `apps/desktop/src/terminal/model.rs:686-697` — `ClipboardStore` → `write_to_clipboard`（现有路径）

**U12**
- `crates/codux-terminal-core/src/ghostty_ffi/core.rs:100-122` — native 符号清单（无 snapshot API）
- `crates/codux-terminal-core/src/headless_screen/ghostty_engine.rs:752-817` — snapshot 返回 Codex DTO
- `crates/codux-terminal-core/src/headless_screen/ghostty_engine.rs:704-749` — `parsed_history_export` 紧凑 ANSI
- `crates/codux-terminal-core/src/headless_screen/ghostty_engine.rs:133-178` — `encoded_row` 逐 cell 重编码
- `crates/codux-terminal-core/src/headless_screen.rs:52-99` — DTO 仅 `Serialize`，`images` `#[serde(skip)]`
- `crates/codux-terminal-core/src/headless_screen.rs:2490` 起 — `terminal_snapshot_data` Codex 重编码
- `crates/codux-runtime-live/src/terminal_pty/capture.rs:49-79` — 仅 raw PTY 捕获
- `crates/codux-runtime-live/src/remote_terminal_dispatch.rs:341-346` — `screenData = snapshot.data`
- `crates/codux-runtime-live/src/terminal_pty/session.rs:72-85` — baseline 窗口使用 `screen.data`
- `crates/codux-runtime-live/src/terminal_pty/config.rs:9-11` — `vt_backend` `#[serde(skip)]`
- `crates/codux-terminal-core/src/headless_screen.rs:376-421` — replay/keyframe 恢复路径

**版本 pin**
- `crates/codux-terminal-core/build.rs:20-38` — 编译期头文件版本校验
- `crates/codux-terminal-core/src/ghostty_ffi.rs:14-15`、`126-145` — 运行期版本校验

---

**最终结论**：T4.5 三项审查均未发现阻断性缺陷；D11 默认关闭项未被意外开启，OSC 52 引擎侧授权链路成立，U12 无 native snapshot 持久化/wire 路径。建议归档本记录，并跟踪 O-1、F-2 两项非阻断改进；本审查不构成发布授权。

---

## 7. 归档增量（2026-12-07）：后续改进登记

修复链已完成。本归档保留原审查的工作树时点限定，不把只读审查改记为修复后的运行复验。以下事项均不阻断 T4.5；不代表相应改进已实施或已通过测试。

| 编号 | 后续改进 | 归属 |
|---|---|---|
| O-1 / F-1 | 澄清 OSC 52 的现有授权路径是事件路由与产品策略，不等于用户同意门。若要求用户同意，另列两后端共同改动。 | Spec 措辞与产品语义 |
| F-2 | 补充 XT_CHECKSUM_REPORT 默认关闭的运行时差分测试；当前证据为静态核对。 | 后续查询矩阵测试 |
| F-3 | 评估 native 运行时错误的结构化上报，保留禁止热切换和二次重放的约束。 | T4.1/T4.2 或后续工作（原审查范围外） |
| F-4 | 文档区分静态核对（checksum/APC）与运行时差分（标题报告）。 | 后续文档维护 |
| F-5 | 保证 feature-on CI 有固定版本 DLL，避免将缺库失败误计为功能通过。 | T4.4 |

T4.5 仅按原审查范围勾选；T4.1–T4.4、G8、G9、G10、Phase 2 和 Phase 4 仍开放。本归档不构成发布授权，实际发布仍须按 T5.1 独立确认。
