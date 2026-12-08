# T4.1 Windows 收口记录（v23 选项 a）

日期：2026-12-07。

状态：**completed-with-gaps（Windows 范围）**。T4.1 已勾选，T4.2/T4.3 解锁。G10 整体仍开放。本次仅同步 Markdown 台账和披露引用，不改变已复审的合同判据。

## 1. 收口依据

用户 v23 选择 a（`t41-origin-option-a`），单独批准将固定 Ghostty 1.0.2 实验宿主 origin 未证的恢复问题文档化为可接受限制。安全拒绝及原状态保留是合格保护行为。缺口继续开放，不计为历史恢复通过。

| 证据 | 结论 |
|---|---|
| 合同修订 Work（`work_4e8eb4aa-02bf-4607-b85d-08940e8f67c0`） | COMPLETED，verification PASSED；[合同修订及 Windows 离线回归](phase4-origin-contract-revision.md)记录四项对照和全部回归 |
| 独立只读复审 Work（`work_6e57105c-e7a1-448e-af84-9a980baa585d`） | COMPLETED，verification PASSED；ACCEPTED_WITH_LIMITS，无 blocking finding |

两项依据的结果编号：

- `work_result:partner_run:action_d959dd66-d7ac-451c-9d0a-f36ec2bab2b7:COMPLETED`
- `work_result:partner_run:action_59502857-2597-40fa-a3c6-db1a5883fde4:COMPLETED`

独立复审核对了 T4.1 内容、验收和回滚、Spec 跨引擎互通澄清及 V1 安全拒绝原文。限定范围内的合同修订与记录一致，未扩大 v19 八项例外。复审未代行 T4.1 收口，也未认定恢复缺口关闭。本次按其限定范围另行勾选。

## 2. Windows 验收范围与结果

沿用[四组合矩阵](phase4-combination-matrix.md)和[合同修订回归记录](phase4-origin-contract-revision.md)的 Windows x64 分层实测。四组桌面 native 模型均为实际请求引擎，无回退。

| 宿主 → 桌面渲染 | baseline/keyframe、重连与 gap 后恢复 | live / viewport handoff |
|---|---|---|
| Alacritty → Alacritty | 分层通过，原判据不变 | 分层通过 |
| Alacritty → Ghostty | 分层通过，原判据不变 | 分层通过 |
| Ghostty → Alacritty | origin=false，安全拒绝，画面不变；恢复开放，不计通过 | 独立 live、分层 viewport 通过 |
| Ghostty → Ghostty | origin=false，安全拒绝，画面不变；恢复开放，不计通过 | 独立 live、分层 viewport 通过 |

既有六套件离线回归结果如下（本次引用，不重跑）。

| 套件 | passed | failed | ignored | exit |
|---|---:|---:|---:|---:|
| Windows iroh controller（有界串行） | 4 | 0 | 0 | 0 |
| Controller gap | 1 | 0 | 0 | 0 |
| 四组合 native 桌面矩阵 | 4 | 0 | 0 | 0 |
| Windows 宿主及 feature-on gap | 2 | 0 | 0 | 0 |
| recovery 回归 | 9 | 0 | 0 | 0 |
| Core origin | 2 | 0 | 0 | 0 |

Windows 回归使用有界过滤 `cargo test -p codux-runtime -- --ignored remote::controller::e2e`，加 `--test-threads=1` 串行执行。离线、锁定依赖的完整复现命令见[合同修订回归记录](phase4-origin-contract-revision.md) §3。原 `--ignored controller` 过滤选中 WSL 用例的 exit 101 记录保留为历史，不算通过。

复审确认固定 DLL 前后 SHA-256 一致，临时 DLL 已清理：

```text
AC07AA2BB9185B9E0C00E5EE02ABFA37A9B50EEB2A74002D764C157B1B6664A6
```

绿色保护性断言不代表 Ghostty 宿主正式 hosted 历史恢复成功。独立 live 与 viewport 结果也不计为正式 hosted 恢复成功。分层矩阵不替代真实设备完整会话验证。

## 3. 保留的开放缺口

- Ghostty 宿主 origin 未证：保留 adapter 的保守 false 与 V1 安全拒绝。缺失、false、未知或不匹配时仍须拒绝，有界重试。已有 pane 保留原状态，新 pane 不装载未知历史。完整恢复仍需可信 V1 证明，不伪造 proof、不跳 gate、不改写 TUI 字节。
- v20 六条严格几何 RED：A3.2、A3.4、A3.5、A3.6、A3.8、A3.11，全部选 c。开放、不计通过，不新增合同例外或扩大 v19 八项例外。Ghostty 不计几何等价；要求精确几何时使用默认 Alacritty，不虚构 cell。
- 移动端两组（两种宿主 → Alacritty 移动渲染）保持待测试。Linux/Debian 10 基线与完整 agent 链接、macOS 双架构原生运行及可信 XCFramework、真实新新/新旧设备互操作、适用平台及 WSL 仍待测试。未实测项不计通过。
- T3.6/G9/Phase 3 不关闭；T2.6/G8/Phase 2 保持 completed-with-gaps。T4.2/T4.3/T4.4 尚未验收，G10 整体不关闭。

## 4. 不变的门槛

默认 Alacritty（含精确留存及 origin 证明）、Ghostty 实验后端且 feature 默认关闭、系统 PTY、固定 1.0.2 源码路线、500/2000/200k 留存策略、无新增输出或输入历史落盘均不变。可信候选正确解码与一致性、V1 安全拒绝以及其他回滚判据不变。

T4.2/T4.3 可按各自验收推进。U10 性能接受待 T4.3 实测后由用户另行决策；其他合同违反仍按原回滚处理。其他环境由用户安排后恢复实测，未测试不计通过。

Windows 测试完毕后按 v16 条件性批准，实际发布仍经 T5.1 独立确认。本次收口不构成发布授权或本人签署。

## 5. 台账同步与验证

- [tasks.md](tasks.md)：29 个任务框中仅 T4.1 从未勾选变为已勾选，其余 28 框原文、状态、顺序不变；更新当前横幅及执行批注，保留早期批注。
- [implementation-gaps.md](implementation-gaps.md)：同步 G10/T4.1 状态、释放条件、用户决定及表行；明确历史评估结论，保留 G10 未关闭状态。
- [Spec 披露场景](specs/terminal-vt-backend/spec.md#scenario-例外范围与回滚)：仅增加 v23 恢复限制的交叉引用，原判据不变。

本次只改上述三份 Markdown，并新增本记录。未改生产代码、测试断言、native 或固定 DLL，未新增 ignore/skip，未运行构建或测试，未执行 commit、push 或发布。
