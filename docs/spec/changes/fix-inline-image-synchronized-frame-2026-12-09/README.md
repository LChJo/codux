# 修复内联图片在同步帧里锚点错位

## 目标

修复终端内联图片「先显示、过一会消失，刷新终端宽度后又出现，滚出可视区后再也回不来」的问题。

## 现象

- pi 里粘贴一张图片，图片先出现在错误的位置（通常是上一帧光标所在处）。
- 几秒后图片消失：后续重绘把它放到了屏幕底部，或者因为 `cursor_col >= cols` 被整条丢弃。
- 改变终端宽度后 pi 会整屏重绘，图片重新出现。
- 图片滚进回滚区后，再滚回来也不显示。

## 根因

pi-tui 把每次渲染都包在同步输出帧里：`ESC [ ? 2026 h` … `ESC [ ? 2026 l`。

vte 0.15 的 `ansi::Processor` 在同步帧内只把字节放进 `sync_state.buffer`，收到 ESU 才应用到网格。Codux 的拦截层在遇到 Kitty APC、OSC 1337 图片和 OSC 133;A 提示符标记时，会读取网格光标来锚定位置——此时读到的是**上一帧结束时的光标**，不是程序在帧内已经移动到的光标。

于是图片被锚到旧位置；旧位置在屏幕底行且处于自动换行待定状态时，`cursor_col >= cols`，位置命令被丢弃，图片彻底消失。

复现回路（修复前为红）：用假终端驱动 pi-tui 的 `TuiMainScreen` / `TuiAltScreen`，逐帧记录真实字节流，再喂给 `HeadlessTerminalScreen`。主屏模式在 `shrink` / `resize` / `resize-back` 三个阶段图片丢失；全屏模式在 `resize` 阶段图片丢失。喂入分块大小 1、3、7、64、1000、4096、65536、1000000 字节，结果一致，与分块无关。

## 修复

- `VtEngine` 新增 `flush_synchronized_update`（默认空实现）。Alacritty 引擎在缓冲区非空时调用 `Processor::stop_sync` 应用挂起的字节，再补发一次 BSU，让帧内剩余字节继续缓冲，直到程序自己的 ESU。Ghostty 引擎在 `advance` 时即时应用，无需处理。
- 拦截层在采样光标之前调用它：Kitty 命令开始捕获时、OSC 133;A 记录提示符行时、OSC 1337 图片捕获结束时。
- Kitty 删除语义按协议修正：`a=d,d=a` 只删所有位置，图片数据保留，后续 `a=p` 仍可重新放置；`a=d,d=A` 删除所有图片及其位置。此前 `d=a` 会连图片一起清空，`d=A` 什么都不做——全屏模式的重绘正好走 `d=a` + `a=p`，图片因此丢失。

## 验证

| 范围 | 命令 | 结果 |
| --- | --- | --- |
| core（默认） | `cargo test -p codux-terminal-core --lib` | 165 通过 |
| core（pi 真实序列） | `cargo test -p codux-terminal-core --test kitty_graphics_inline_images` | 7 通过（新增 4 项，修复前 3 项为红） |

新增用例：

- `pi_inline_image_inside_a_synchronized_frame_anchors_at_the_live_cursor`
- `pi_redraw_inside_a_synchronized_frame_keeps_the_image_on_its_line`
- `prompt_mark_inside_a_synchronized_frame_records_the_live_line`
- `deleting_all_placements_keeps_the_image_for_a_later_put`

pi-tui 真实字节流回放（主屏 9 个阶段、全屏 5 个阶段，分块 1 / 64 / 4096 / 1000000 字节）修复后全部为绿：图片锚在帧内光标处，整屏重绘后仍在同一行，滚出可视区后仍保存在缓冲区里。

## 已知限制

- 帧内出现图片命令时，采样光标必须先应用挂起的字节；从图片命令到 ESU 之间取快照，会看到「图片已就位、帧内后续文字未绘制」的中间状态。
- 图片锚点使用绝对缓冲行。回滚区被裁剪（超出 scrollback 上限）时，旧位置命令仍按「滚出保留缓冲区即消失」处理。
