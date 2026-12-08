# Ghostty VT 实验后端

## 当前状态

2026 年 12 月 8 日，实验项目按 Windows 当前版本完成测试，状态为 `completed-with-gaps`。Ghostty 仍是可选实验后端，Alacritty 为默认后端。尚未正式发布，T5.1 未勾选。

代码已随提交 `bfd2ef54` 推送到 `main`。[常规 CI #21](https://github.com/LChJo/codux/actions/runs/48004712337) 四项均通过，耗时 19 分 23 秒。这次 CI 覆盖 Windows、macOS 的桌面与运行时检查，以及 Ubuntu、Windows 的发布脚本测试。它没有执行 Ghostty feature-on 专项矩阵，不能替代 T4.4 的专项验收。

## 阅读顺序

| 需要了解的内容 | 文档 |
| --- | --- |
| 需求、范围与产品行为 | [提案](proposal.md)、[规格](specs/terminal-vt-backend/spec.md) |
| 引擎、PTY、设置、跨端协议和恢复设计 | [设计](design.md)、[绑定路线及版本决策](phase0-route-decision.md) |
| 任务完成状态和剩余限制 | [任务台账](tasks.md)、[缺口台账](implementation-gaps.md) |
| 最终 Windows 测试结论与撤销范围 | [Windows 测试汇总](windows-test-summary-v32-final.md) |
| 发布状态及授权边界 | [发布确认记录](phase4-t51-release-confirmation.md) |

阶段报告 `phase0-*.md` 至 `phase4-*.md` 保留历史测量、合同修订、缺口判定和用户决策。它们是台账和架构证据的引用来源，并非新的待办；如有历史状态冲突，以最终 Windows 测试汇总及对应决策记录为准。

## 实现和测试结论

- 保留系统 PTY（伪终端），在 VT 状态引擎层引入固定版本 libghostty-vt 1.0.2。设置 `terminalVtBackend` 仅影响新建实例，已有会话不热切换。
- Windows x64 发布构建支持实验后端，默认仍使用 Alacritty。Windows 实装冒烟 7/7 通过，安装、退出、卸载和恢复安装的退出码均为 0。
- Windows 等历史容量的 RSS（常驻内存）对照中，1、10、100 个终端分别降低 19.1%、53.3% 和 66.1%。单屏快照 p50 增加约 25%～38%，不代表整机性能等价。
- 保留 v19 八项文档化例外、v20 六条严格几何差分，以及 origin 未证时的安全拒绝。要求精确几何或完整恢复时，使用默认 Alacritty。
- Linux、macOS 原生 Ghostty 专项、真实跨端设备互操作等未完成事项已按 v32 撤销范围处理。未测项不改判为通过。

详细数据与限制见 [最终测试汇总](windows-test-summary-v32-final.md)。常规 CI 通过不改变正式发布状态，也不构成发布授权。

## 实验材料与归档

| 材料 | 处理方式 |
| --- | --- |
| 产品规格、阶段报告、任务与缺口台账 | 保留在 Git 中。 |
| PoC 源码、测试脚本和必要的结构化测量 | 保留在本目录，可用于后续复核。 |
| 下载的 Rust、Zig、第三方源码及生成的 native 库、二进制 | 移出文档目录；如需重跑，按各阶段报告及固定版本脚本重新准备。 |
| PoC 原始日志、退出码、验证 JSON 和抓取记录 | 压缩归档到本地 `target/ghostty-vt-archive/poc-evidence-20261208.zip`，不提交到 Git。 |

本地 ZIP 共 181 个文件，已逐文件核对 SHA-256。历史报告中的原始日志路径记录的是实验发生时的位置。需要回读时，将 ZIP 解压到同结构的临时目录即可。该 ZIP 位于忽略目录，不随 Git 克隆分发。

生产发布所需的 Windows Ghostty DLL、import library 和许可证仍处于 `apps/desktop/resources/ghostty/`，不属于本次清理范围。
