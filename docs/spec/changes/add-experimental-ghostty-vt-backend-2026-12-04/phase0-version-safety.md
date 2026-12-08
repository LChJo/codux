# Phase 0 T0.5：libghostty-vt 安全公告核验（GHSA-jqr7-69mm-v35h）

- 状态：完成（只读公开资料核验）
- 核验日期：2026-12-04
- 核验对象：`GHSA-jqr7-69mm-v35h` 与候选 pin `libghostty-vt 1.0.2`
- 结论：**U6 放行，不阻塞版本 pin 定案**。就本公告而言，`vt-1.0.2` 已包含修复 commit `0af5c9e55`；置信度：**高**。
- 边界：仅核验本公告；未构建、未运行、未下载执行任何库或 PoC，未分析漏洞触发原理，未获取/复现利用代码，未构造测试输入。

## 1. 结论摘要

| 问题 | 结论 | 依据 | 置信度 |
|---|---|---|---|
| 公告 affected 范围 | `main` 的 `d7bb4b863`（含）至 `0af5c9e55`（不含） | 官方公告 “Affected versions” 字段 | 高 |
| 公告 patched 版本 | `main at 0af5c9e55`（PR #14856） | 官方公告 “Patched versions” 字段 | 高 |
| 是否有 tagged release 受影响 | 公告原文称 snapshot decoder 尚未进入任何 tagged release；Ghostty 应用不受实际影响 | 官方公告 “Patches” / “Impact” 段 | 高 |
| 候选 pin `1.0.2` 是否已修复 | **是**。修复 commit 是 `vt-1.0.2` 的祖先 | GitHub compare `0af5c9e55...vt-1.0.2`：`status=ahead`、`merge_base=0af5c9e55`、`behind_by=0` | 高 |
| U6 判定 | **放行**，不阻塞 pin；`1.0.2` 可作为安全版本候选 | 上述证据链 | 高 |
| 残余风险 | 仅代表本公告已修复，不代表对其他公告免疫；未做二进制级验证 | 见 §5 | — |

**关键限定**：公告的 “Patched versions” 写的是 commit `0af5c9e55`，不是发布号 `1.0.2`。本报告的“1.0.2 已修复”结论不是凭版本号大小推断，而是由 tag 与修复 commit 的 git 祖先关系证明（§4）。

## 2. 公告事实（官方原文口径）

| 字段 | 内容 |
|---|---|
| 公告 ID | `GHSA-jqr7-69mm-v35h` |
| 标题 | Crash when narrowing a very wide page in libghostty-vt |
| 发布者 | `mitchellh`（Ghostty 项目作者） |
| 发布时间 | 2026-10-27 |
| 严重度 | Moderate；CVSS 3.1 base 5.5（`AV:L/AC:L/PR:N/UI:R/S:U/C:N/I:N/A:H`） |
| Software | `libghostty-vt` |
| Affected versions | `main from d7bb4b863 up to but not including 0af5c9e55` |
| Patched versions | `main at 0af5c9e55` |
| 修复 PR | [#14856](https://github.com/ghostty-org/ghostty/pull/14856) |
| CVE 编号 | 公告页面未显示 CVE 编号；本报告不假设存在 CVE |
| 影响摘要 | 官方描述：解码特制 snapshot 后，将极宽页面缩窄可导致进程崩溃；Ghostty 应用因终端尺寸来自窗口大小，实际上不受影响。 |
| 官方 workaround | 不解码不可信来源的 snapshot；对来自不可信输入的终端尺寸限制列数。 |

公告明确写道：

> “The snapshot decoder has not been in a tagged release, so only builds from `main` that include the snapshot API and are older than this commit are affected.”

这句话是“发布版本是否受影响”的关键官方口径：公告发布时（2026-10-27），snapshot decoder 尚未进入任何 tagged release；受影响面仅为包含 snapshot API 且早于修复 commit 的 `main` 构建。

## 3. 版本命名与对应关系（应用版本 vs 库版本）

libghostty-vt **独立于 Ghostty 应用发布**，有自己的版本号和 `vt-X.Y.Z` tag。官方 Installing 页原文：

> “libghostty-vt is released separately from Ghostty, with its own version numbers and its own vt-X.Y.Z tags.”

| 对象 | tag 示例 | 说明 |
|---|---|---|
| Ghostty 应用 | `v1.3.1`、`v1.4.0` 等 | 终端应用版本；**不是** Codux 的 pin 目标 |
| libghostty-vt 库 | `vt-1.0.0`、`vt-1.0.1`、`vt-1.0.2` | Codux D7 候选 pin 使用的是这一组 |

本次核验到的库 tag 与 peeled commit：

| 库版本 | 发布日期（官方 release notes） | annotated tag 对象 | peeled commit |
|---|---|---|---|
| `vt-1.0.0` | 2026-11-06 | `6b38d55f04e66ebecc472d8be19946edcc6d2e9d` | `0fa3d577a5614150ff8e2c152de5fb9d5c6d2dec` |
| `vt-1.0.1` | 2026-11-11 | `e9dc690b08bde7e2ec9c7aff8a18a85c9cade46d` | `108cacb17ed8990840cd14abfce43d8ed8503ca1` |
| `vt-1.0.2` | 2026-11-24 | `4e09d42384dfb538e2700ac31d9ba8568dfc7bc5` | `573c4a21e02311ae87844af26b6a7a179f82858e` |

因此，Codux 应 pin 的是 **库 tag `vt-1.0.2`**（对应 release 目录 `1.0.2`），不是 Ghostty 应用 tag。公告的 “Software: libghostty-vt” 也指向库，而不是应用。

## 4. 为什么确认 1.0.2 已修复：证据链

### E1. 公告的 affected/patched 均为 main commit（官方）

- affected：`d7bb4b863` 至 `0af5c9e55`（不含）
- patched：`0af5c9e55`
- 公告明确：只有包含 snapshot API 且早于修复 commit 的 `main` 构建受影响；snapshot decoder 未进入 tagged release。

### E2. 修复 commit 的合并时间早于 1.0.0 发布

- 修复 commit：`0af5c9e55c5b790de15aa7c7fcd90472b41c53cd`
- 提交/合并时间：2026-10-26T16:10:22Z（PR #14856 merged_at 2026-10-26T16:10:23Z）
- 1.0.0 发布：2026-11-06；1.0.2 发布：2026-11-24

修复先于 `vt-1.0.0` 约 11 天合入 main，时间线上已具备进入首个稳定 tag 的条件。

### E3. 修复 commit 是 `vt-1.0.2` 的祖先（决定性证据）

GitHub compare API 对 `0af5c9e55...vt-1.0.2` 的返回：

- `status = ahead`
- `ahead_by = 490`
- `behind_by = 0`
- `merge_base_commit.sha = 0af5c9e55c5b790de15aa7c7fcd90472b41c53cd`

含义：`vt-1.0.2` 在修复 commit 之后，修复 commit 是 `vt-1.0.2` 的祖先；`vt-1.0.2` 必然包含该修复。这不是“版本号更大所以更安全”的推断，而是可复现的 git 祖先关系。

可复现 URL：<https://github.com/ghostty-org/ghostty/compare/0af5c9e55...vt-1.0.2>

### E4. 官方发布通道与 tag 的对应关系

- 官方 Installing 页说明：每个版本发布到 `https://release.files.ghostty.org/libghostty-vt/VERSION/`；Nix 示例直接使用 `github:ghostty-org/ghostty/vt-1.0.2#libghostty-vt`。
- `1.0.2` 目录的 `SHA256SUMS` 与 `SHA256SUMS.minisig` 均可访问（HTTP 200），说明该 release 目录已发布。
- `SHA256SUMS` 中包含 `libghostty-vt-1.0.2.tar.gz` 的 SHA256：`1dcafa8a3357f3a6bbf4f2696e61de611400c5469518716793dfffd35f008b3e`。

### E5. 反例检索情况

本核验主动查找了可能推翻结论的反例：

| 反例假设 | 检索结果 | 是否推翻结论 |
|---|---|---|
| 1.0.2 release notes 未提该安全修复，是否说明未修？ | 1.0.2 release notes 确实未列该公告；但修复 commit 早于 1.0.0，release notes 只列相对上一版的变化，且 1.0.0 是首个稳定版。未提及不构成“未修复”证据。 | 否 |
| 公告是否把某个 release（含 1.0.2）列为 affected？ | 公告 affected/patched 字段均为 `main` commit 范围，没有 release 版本列表；未发现官方来源称 1.0.2 受影响。 | 否 |
| 修复是否只在 main，`vt-1.0.2` tag 可能从修复前分支切出？ | compare 显示修复 commit 是 `vt-1.0.2` 的祖先（`behind_by=0`），排除该假设。 | 否 |
| 是否应把 Ghostty 应用版本 `v1.3.x`/`v1.4.0` 当作受影响版本？ | 公告明确 Ghostty 应用“not realistically affected”；Codux pin 的是库 `vt-1.0.2`，不是应用 tag。 | 否 |
| 是否存在“1.0.2 仍含漏洞”的官方声明？ | 未检索到。 | 否 |

**未发现反例。** 若未来出现以下任一情况，应重开 U6：官方公告更新并把 `vt-1.0.2` 或 `1.0.2` 列入 affected；`vt-1.0.2` tag 被移动到非修复祖先的 commit；官方发布目录的 `1.0.2` 产物与 tag 对应关系被更正。

## 5. 未确认项与边界

1. **未做二进制级验证**：本次只核对官方公告、release notes、tag/commit 元数据与发布目录，未构建或运行 1.0.2，未验证 release tarball 与 tag 的字节级一致性。
2. **未做密码学校验**：确认了 `SHA256SUMS` 与 `.minisig` 存在，但未在本次执行 minisign 验签或逐文件 checksum 校验；该工作应在 T0.6/打包阶段完成。
3. **公告未显示 CVE 编号**：不要对外表述为“有 CVE 的漏洞”；如需 CVE 状态，应另行查询 MITRE/NVD，本次未做。
4. **仅覆盖本公告**：未核验 Ghostty/libghostty-vt 的其他安全公告；本报告的“已修复”仅针对 `GHSA-jqr7-69mm-v35h`。
5. **公告的 patched 字段是 commit 而非 release**：因此“1.0.2 已修复”依赖 tag 祖先关系；该关系已由 compare 证明，但若上游重写 tag 则需复核。
6. **“Ghostty 应用不受实际影响”不等于“库的调用方不受影响”**：Codux 作为库的嵌入方，仍应以修复版为准；公告的 workaround 只作为纵深防御，不作为替代修复。

## 6. U6 判定与后续安全升级建议

### 6.1 U6 判定

- **U6：放行（PASS）**。就 `GHSA-jqr7-69mm-v35h` 而言，候选 pin `vt-1.0.2` 已包含修复 commit `0af5c9e55`，不构成版本 pin 定案的阻塞。
- **T0.6 仍须继续**：本结论只解决安全公告维度；pin 定案还需 T0.1 历史调查与 T0.2–T0.4 平台 PoC（Linux/Windows/macOS）结果。任一主发布平台不通过，实验后端不进入 Phase 2 之后的发布路径；Alacritty 默认后端不受影响。

### 6.2 pin 与获取方式建议

1. **pin `vt-1.0.2`**（peeled commit `573c4a21e02311ae87844af26b6a7a179f82858e`），使用官方 release 目录：
   `https://release.files.ghostty.org/libghostty-vt/1.0.2/`
2. **使用 release tarball，不要使用 GitHub 自动生成的 tag archive**。官方 Installing 页明确：GitHub archive 缺少构建库所需的文件，会转而构建 Ghostty 应用。
3. **按官方方式验签**：
   - 用官方公钥验证 `SHA256SUMS` 的 minisign 签名：
     `RWQlAjJC23149WL2sEpT/l0QKy7hMIFhYdQOFy0Z7z7PbneUgvlsnYcV`
   - 再用 `SHA256SUMS` 校验实际下载文件。
   - 将 tarball checksum 与验签结果记录进 T0.6 决策。
4. **不跟 main / tip**：官方 `version.h` 可能已写下一个未发布版本号；升级走独立验证，不随 main 漂移。

### 6.3 后续升级与监控建议

1. 每次升级 libghostty-vt 前，重跑本核验：读取官方公告 affected/patched 字段，并核对目标 tag 是否包含修复 commit；不得仅凭版本号更大判定安全。
2. 若未来公告把某个 release 版本列为 affected，立即阻塞该版本 pin；等待已修复稳定发布，或保持 `ghostty-vt` feature 默认关闭。
3. 保持 D8 的既有设计：不持久化、不上 wire libghostty native snapshot；这能降低 snapshot 解码攻击面，但不能替代修复版。
4. 若未来必须解码不可信来源的 snapshot，按公告 workaround 增加“限制列数/拒绝不可信 snapshot”的防御性检查，并记录为独立安全需求。
5. 关注 libghostty-vt 的 release notes 与 GitHub Security Advisories；本报告不构成对其他公告的安全背书。

## 7. 来源（访问日期均为 2026-12-04）

| 来源 | URL | 用途 |
|---|---|---|
| GitHub Security Advisory | <https://github.com/ghostty-org/ghostty/security/advisories/GHSA-jqr7-69mm-v35h> | affected/patched、发布时间、严重度、官方影响与 workaround |
| libghostty-vt 官方入口 | <https://lib.ghostty.org/vt/> | 最新版本 1.0.2；库定位 |
| libghostty-vt Release Notes | <https://lib.ghostty.org/vt/release-notes.html> | 1.0.0（2026-11-06）、1.0.1（2026-11-11）、1.0.2（2026-11-24）发布日期与变更 |
| libghostty-vt Installing | <https://lib.ghostty.org/vt/installing.html> | 独立版本号/`vt-X.Y.Z` tag、release 目录、SHA256SUMS/minisign 公钥、release tarball 要求 |
| 修复 commit | <https://github.com/ghostty-org/ghostty/commit/0af5c9e55c5b790de15aa7c7fcd90472b41c53cd> | 修复内容与提交时间 2026-10-26 |
| 修复 PR | <https://github.com/ghostty-org/ghostty/pull/14856> | merged_at 2026-10-26T16:10:23Z |
| tag/commit 对比 | <https://github.com/ghostty-org/ghostty/compare/0af5c9e55...vt-1.0.2> | 证明修复 commit 是 `vt-1.0.2` 的祖先 |
| 1.0.2 发布目录 | <https://release.files.ghostty.org/libghostty-vt/1.0.2/SHA256SUMS> | 发布产物 checksum 清单（HTTP 200） |
| 1.0.2 签名文件 | <https://release.files.ghostty.org/libghostty-vt/1.0.2/SHA256SUMS.minisig> | minisign 签名存在（HTTP 200） |

## 8. 核验方法声明

- 只读公开资料；未修改生产代码、依赖、构建配置或现有 Spec 文件。
- 未安装、未编译、未运行 libghostty-vt；未下载执行程序；未获取或复现利用代码；未构造测试输入。
- 版本结论基于官方公告原文 + 官方 release notes + GitHub tag/commit 元数据 + 发布目录元数据；其中“1.0.2 已修复”由 compare 的祖先关系直接证明，不依赖版本号大小推断。
- 本文件是 T0.5 的书面核验记录，作为 T0.6 版本 pin 决策的输入之一。
