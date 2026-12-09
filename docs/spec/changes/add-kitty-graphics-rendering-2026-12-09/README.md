# Kitty 图片渲染与远端图片兼容

## 目标

让 Codux 终端能显示 Kitty graphics 协议图片，并让远端（移动端）在协议和显示层上兼容图片；远端不适合直接显示时，降级为占位而不报错。

## 现状与结论

- **Kitty graphics 在共享拦截层实现**（`crates/codux-terminal-core/src/headless_screen/kitty_graphics.rs`），与引擎无关：Alacritty（默认后端）和 Ghostty 都能显示。
- **子进程环境声明 `KITTY_WINDOW_ID`**（`terminal_pty/environment.rs`）。多数工具（含 pi）只看环境变量决定是否输出图片；`TERM_PROGRAM` 仍如实声明实际引擎（`alacritty` / `ghostty`），图片能力通过 Codux 真正实现的协议来声明。
- **桌面**按 kitty 语义绘制：overlay、不预留行、不移动光标，按 `z` 分层（负值在文字下）。
- **远端**协议不变：图片只出现在 Dart FFI 的本地渲染快照里，不进入任何 wire keyframe 或历史证明。位置信息每次快照都带，字节每张图只发一次。
- 原有的 iTerm2 `OSC 1337;File` 内联图片路径保持不变。

## 支持的协议子集

| 项 | 支持 | 说明 |
| --- | --- | --- |
| 传输媒介 | 仅 direct（base64） | `t=f` / `t=t` / `t=s` 一律忽略，绝不打开文件或共享内存 |
| 动作 | `a=t` `a=T` `a=p` `a=d` | 查询、动画帧、合成一律静默丢弃 |
| 格式 | `f=24` `f=32` `f=100` | 原始像素要求长度与 `s`/`v` 严格相等 |
| 分块 | `m=1` | 控制数据取首块，后续块只认 `m`（和 `q`） |
| 位置键 | `i` `I` `p` `z` `x` `y` `w` `h` `X` `Y` `c` `r` | `x`/`y`/`w`/`h` 是像素源矩形（裁剪），`X`/`Y` 是锚点单元格内像素偏移，`c`/`r` 是显示框的列/行；虚拟 `U`、相对 `P`/`Q`/`H`/`V` 不支持，丢弃该命令 |

其他约定：

- 只给 `c` 或 `r` 之一时，另一维按源矩形的宽高比推算，与 kitty 一致；两个都不给时按原生像素尺寸映射（`fit=pixel`），任一给出则缩放填满显示框（`fit=scale`）。
- 源矩形为空或越界（`x`/`y` 超出图片、`w`/`h` 为 0）时丢弃该命令，不猜测。
- 协议**从不应答**，探测型程序不会看到未实现能力的承诺。
- 同一 `i`/`I` 再次传输会替换旧图并清掉它的位置。
- 删除：`d=a` 只删所有位置，图片数据保留，后续 `a=p` 仍可放置；`d=A` 删除所有图片及其位置；`d=i` / `d=I` 按 id / 编号删图；`d=p` 按位置 id 删；`d=z` 按 z-index 删。范围删除（`d=r` / `d=R` / `d=n` / `d=N`）未实现，静默丢弃。
- 位置命令在同步输出帧（`ESC [ ? 2026 h` … `ESC [ ? 2026 l`）内到达时，拦截层先应用解析器挂起的字节再采样光标，图片锚在帧内光标处；详见 `fix-inline-image-synchronized-frame-2026-12-09`。
- 预算：最多 32 张图、64 MiB 解码数据、128 个位置；单条命令 32 MiB 编码上限，单次传输累计 32 MiB。超限丢最旧的图及其位置。
- Kitty 图片 id 空间从 `1 << 32` 起，与 OSC 1337 的 id 不重叠（渲染缓存按 id）。

## 远端

- `screen_snapshot_json` 增加两个字段：`images`（位置几何）和 `imageBlobs`（尚未交付的字节，base64）。
- 字节按「会话 + 图片 id + 内容指纹」去重，只发一次；`request_images`（FFI `codux_output_router_request_images`）让丢失缓存的观看端重新索取。
- 远端预算：单图超过 4 MiB 不发字节，单次快照最多 8 MiB 编码字节。超出时只发位置，显示层画占位。
- 移动端 `TerminalImageStore` 异步解码；字节缺失、过大或解码失败都画占位框，不抛错。缺失时每个 id 只请求一次，避免循环。

## 已知限制

- 不支持虚拟位置、相对位置、unicode placeholder、动画。
- 不支持光标跟随：位置命令不会移动光标，`a=T` 默认的「绘制后移动光标」也不做（pi 等发送 `C=1` 的程序自行补空行，不受影响）。
- 图片不进入 keyframe/baseline：远端重放历史时由字节流重建，不从快照恢复。
- 远端图片预算小于本地，超大图在手机上显示为占位。

## 验证

| 范围 | 命令 | 结果 |
| --- | --- | --- |
| core（默认） | `cargo test -p codux-terminal-core --offline --lib` | 165 通过 |
| core（pi 真实序列） | `cargo test -p codux-terminal-core --offline --test kitty_graphics_inline_images` | 3 通过 |
| core（Ghostty feature，真实 DLL） | `cargo test -p codux-terminal-core --offline --lib --features ghostty-vt`（`CODUX_T21_TEST_DLL` 指向固定 DLL） | Kitty 相关 13 项通过；2 项失败为环境导致（这两项断言 native 库不可用时回退，而本机已部署 DLL） |
| runtime 环境 | `cargo test -p codux-runtime-live --offline --lib terminal_pty::tests::environment` | 15 通过 |
| 桌面 | `cargo test -p codux --offline --bin codux` | 351 通过，0 失败 |
| 移动端 | `flutter test test/terminal_image_store_test.dart test/terminal_image_placement_test.dart`、`dart analyze lib plugin test` | 6 通过，analyze 无问题 |

本次修复前的判定回路（现已转绿）：把 pi-tui 发出的 `a=T,f=100,q=2,C=1,c=4,r=2,i=…` 喂进拦截层，修复前得到 0 张图，原因是 `c`/`r` 落在「不支持则丢弃」的键集合里；修复后得到 1 张 `fit=scale` 的图。另一个阻断点是能力声明：`TERM_PROGRAM=alacritty` 会让 pi 判定 `images: null`，因此补充了 `KITTY_WINDOW_ID`。

桌面全量并行运行时 `app::settings_actions::tests::terminal_vt_backend_action_headless` 出现过一次 headless 子进程异常退出（`0xc0000409`）；该测试单独运行通过，重跑全量 351 项全部通过，且与图片路径无关。
