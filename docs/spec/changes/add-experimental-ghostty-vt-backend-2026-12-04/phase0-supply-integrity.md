# Phase 0 G14：本地固定版本与供应链完整性独立核验

- 状态：完成（本地只读核验；未下载、未安装、未运行任何未知脚本/二进制、未重放构建）
- 核验日期：2026-12-04
- 核验对象：`poc-linux/vendor/` 现存 6 份材料、`SHA256SUMS`、`SHA256SUMS.minisig`、源包内版本记录与依赖映射、以及它们到 `vt-1.0.2` 的版本关联
- 候选路线：**路线 A（官方 `libghostty-vt 1.0.2` C ABI + Rust 薄 FFI）**；路线 B 材料未下载，不在本次核验范围
- 结论：**路线 A 的「签名 → 清单 → 文件 → 版本」四段链已在本地独立闭合**；G14 对路线 A 可记为**完整**，对路线 B 仍为**未核验**。T0.6 不再因 G14 阻塞路线 A 的 pin 决策，但须在决策记录中列明本报告 §8 的残余限制。
- 边界：仅做防御性完整性与版本核验；未分析漏洞利用、未构造攻击输入、未使用凭据、未执行远程写操作。`evidence/minisign-sha256sums.log` 仅作为**历史日志记载**引用，**不作为**本轮验签证据。

## 1. 结论摘要

| 核验项 | 结论 | 关键证据 | 置信度 |
|---|---|---|---|
| `SHA256SUMS` 的 minisign 签名 | **独立验签通过**（文件签名 + trusted-comment 签名） | 本轮用 OpenSSL 3.2.4 直接验 Ed25519；6 项负向对照全部按预期失败 | 高（密码学原语单一实现，见 §8） |
| 签名公钥来源 | 与官方 Installing 页**实时**公布值逐字一致；同一公钥也出现在**已签名源包**的 `PACKAGING-LIBGHOSTTY.md` 内 | `RWQlAjJC23149WL2sEpT/l0QKy7hMIFhYdQOFy0Z7z7PbneUgvlsnYcV`；key ID `25023242db7d78f5` | 高（单通道网页锚，见 §8） |
| 6 份本地材料哈希 | **全部闭合**：2 份对签名清单、1 份对 Zig 官方索引、3 份对 Rust 官方 channel manifest | §4 表；`sha256sum -c` 返回 0 | 高 |
| 源包版本 | **1.0.2**：`LIB_VERSION`、`GHOSTTY_VT_VERSION`、release 目录、签名清单文件名四者一致 | §7 | 高 |
| tag ↔ 源包字节等价 | **未验证**（且官方明确 release tarball 与 GitHub tag archive 不同，字节比对不适用） | §7、§8 | — |
| deps 逐包 URL ↔ Zig 哈希映射 | **本地闭合**：5 个目录名 = `deps/packages.json` 键 = `deps/libghostty-vt.txt` 的 5 个 URL；版本/commit/许可证见 `libghostty-vt-third-party.json` | §6 | 高 |
| GitHub release 资产清单 | **仍有缺口**（本地 HTML 不完整、API 403）；但官方签名清单 + 官方 Installing 页已给出完整 8 项资产 | §8 | 中 |
| 路线 B（crate/预编译归档） | **未核验**（材料未下载，按边界不下载） | §8 | — |
| G14 状态 | **路线 A：完整；路线 B：未开始** | §9 | — |

**一句话**：G14 原先最大的缺口——「minisign 验签只是日志声称」——已由本轮独立密码学复核补齐；剩余缺口均不阻塞路线 A 的 T0.6 pin 决策。

## 2. 验证对象清单（本地现存材料）

所有路径相对 `docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux/`。

| # | 文件 | 大小（B） | 修改时间 | 用途 |
|---|---|---|---|---|
| 1 | `vendor/libghostty-vt-1.0.2.tar.gz` | 4,549,025 | 2026-12-04 13:25 | 官方 release 源包 |
| 2 | `vendor/libghostty-vt-1.0.2-deps.tar.gz` | 5,865,305 | 2026-12-04 13:25 | 离线 Zig 依赖包 |
| 3 | `vendor/SHA256SUMS` | 780 | 2026-12-04 13:25 | 官方 8 项资产清单 |
| 4 | `vendor/SHA256SUMS.minisig` | 305 | 2026-12-04 13:25 | 清单的 minisign 签名 |
| 5 | `vendor/zig-x86_64-linux-0.17.1.tar.xz` | 57,411,036 | 2026-12-04 13:26 | Zig 工具链 |
| 6 | `vendor/rustc-1.97.0-x86_64-unknown-linux-gnu.tar.xz` | 81,045,896 | 2026-12-04 13:28 | Rust 编译器 |
| 7 | `vendor/rust-std-1.97.0-x86_64-unknown-linux-gnu.tar.xz` | 30,076,456 | 2026-12-04 13:28 | Rust 标准库 |
| 8 | `vendor/cargo-1.97.0-x86_64-unknown-linux-gnu.tar.xz` | 11,147,356 | 2026-12-04 13:28 | Cargo |

辅助元数据（只读对照，不参与签名链）：

- `evidence/zig-index.json`（90,290 B，2026-12-04 13:23）：ziglang.org 官方下载索引快照。
- `evidence/channel-rust-1.97.0.toml`（845,916 B，2026-12-04 13:23）：Rust 1.97.0 官方 channel manifest 快照。
- `evidence/fetch-artifacts.log`（1,913 B，2026-12-04 13:30）：下载与首次校验日志（**仅作旁证**）。
- `evidence/minisign-sha256sums.log`（172 B，2026-12-04 13:25）：旧脚本的验签输出（**仅作历史记载，不作本轮证据**）。

清单/签名文件自身的 SHA-256（用于后续复现比对）：

| 文件 | SHA-256 |
|---|---|
| `SHA256SUMS` | `1d898a3addba3e69014768eddbb3450eed242c87c563e2f43eaf573acc449f62` |
| `SHA256SUMS.minisig` | `f61c37a02188af078ee59091b138c4c13b62b810625912500ff2cfb1a1296e5d` |

## 3. 可信锚

| 材料 | 信任锚 | 锚类型 | 强度与限制 |
|---|---|---|---|
| Ghostty 8 项 release 资产 | 官方 minisign 公钥 → `SHA256SUMS` → 文件 SHA-256 | 密码学签名链 | **强**；公钥锚为单通道网页（见下） |
| 公钥本身 | `https://lib.ghostty.org/vt/installing.html` 实时页面（2026-12-04 读取）；同一字符串亦见于**已签名源包**内 `PACKAGING-LIBGHOSTTY.md` | 官方站点 HTTPS + 签名材料内一致性 | **中高**；无带外指纹（如签名 release note 或第二官方渠道） |
| Zig 0.17.1 | `ziglang.org/download/index.json` 的 `shasum` 字段 | HTTPS 官方索引 | **中**；索引本身无签名 |
| Rust 1.97.0 三组件 | `static.rust-lang.org/dist/channel-rust-1.97.0.toml` 的 `xz_hash` | HTTPS 官方 manifest | **中**；未验证 manifest 的 `.sha256`/`.asc` 签名 |
| 源包内版本与依赖映射 | 被 `SHA256SUMS` 覆盖，随源包一起进入签名链 | 密码学签名链 | **强** |

**公钥一致性（4 处逐字相同）**：

1. 官方 Installing 页（本轮实时读取）：`RWQlAjJC23149WL2sEpT/l0QKy7hMIFhYdQOFy0Z7z7PbneUgvlsnYcV`
2. 已签名源包 `libghostty-vt-1.0.2/PACKAGING-LIBGHOSTTY.md`（第 68/74 行）
3. `poc-linux/fetch-artifacts.sh` 的 `PUBKEY` 固定值
4. `phase0-version-safety.md` §6.2 引用值

> 说明：第 2 项位于**被签名源包内部**，能证明「官方发布材料之间自洽」，但不能替代带外信任锚——因为该文档本身由同一把密钥签名的清单所覆盖。真正的锚仍是第 1 项。

## 4. 哈希链闭合（6 份材料）

本轮在宿主 Git Bash 环境用 `sha256sum` **重新计算**，并与三份官方元数据对照：

| # | 文件 | 实测 SHA-256 | 期望值来源 | 结果 |
|---|---|---|---|---|
| 1 | `libghostty-vt-1.0.2.tar.gz` | `1dcafa8a3357f3a6bbf4f2696e61de611400c5469518716793dfffd35f008b3e` | 签名 `SHA256SUMS` 第 1 行 | ✅ |
| 2 | `libghostty-vt-1.0.2-deps.tar.gz` | `c56156dbea82fdf71f13bf0d704cdf4393b6a04208d7f9691e0d7f60c7f9ca4d` | 签名 `SHA256SUMS` 第 2 行 | ✅ |
| 3 | `zig-x86_64-linux-0.17.1.tar.xz` | `3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a` | `zig-index.json` → `0.17.1.x86_64-linux.shasum` | ✅ |
| 4 | `rustc-1.97.0-...tar.xz` | `0a8787303c88b018af61b5c53a0c7024d516d175e623eeab35a35eab11dbcad0` | channel manifest `xz_hash` | ✅ |
| 5 | `rust-std-1.97.0-...tar.xz` | `0c43618128a7a6b96b0b04c04cf7b28dd52fb0991a74c9615fbd1a684ff88712` | channel manifest `xz_hash` | ✅ |
| 6 | `cargo-1.97.0-...tar.xz` | `5c5bc94af02797b699bb7d4e85b356192eab9fb50376053a1e6edf509fcf7129` | channel manifest `xz_hash` | ✅ |

附加一致性：

- `sha256sum --ignore-missing -c SHA256SUMS` 对本地存在的 2 项返回 `OK`，退出码 0。
- Zig 索引中 `0.17.1/x86_64-linux` 的 `size=57411036` 与本地文件大小一致。
- Rust manifest 日期 `2026-07-09`，三个 `xz_url` 均指向 `https://static.rust-lang.org/dist/2026-07-09/...`，与 `fetch-artifacts.sh` 中的固定 URL 一致。
- 下载日志中 6 条 `OK` 行表明当时校验通过；其中 Ghostty 2 项的哈希在日志中逐字可见且与本表一致，其余 4 项日志仅打印 `OK`、未回显哈希。日志在 `cp` 合并 rust-std 时中断（T0.2 已记录的 G1 问题），**从未打印** `=== ALL ARTIFACTS VERIFIED ===`。因此日志不能单独作为「全部完成」的证明；本表的重算结果才是独立证据。

## 5. 独立密码学验签（minisign）

### 5.1 为什么需要重做

旧 `verify_minisign.py` 是仓库内自定义脚本，其输出 `evidence/minisign-sha256sums.log` 只能算**日志声称**。本轮**未执行该脚本**，改为独立解析 minisign 格式并直接调用 OpenSSL 验签，形成与旧脚本不同的代码路径。

### 5.2 格式解析（本轮实测）

| 字段 | 值 |
|---|---|
| 公钥（base64 解码 42 B） | `Ed` ∥ key ID `25023242db7d78f5` ∥ Ed25519 pk `62f6b04a53fe5d102b2ee130816161d40e172d19ef3ecf6e779482f96c9d8715` |
| 签名行（base64 解码 74 B） | `ED` ∥ key ID `25023242db7d78f5` ∥ 64 B 签名 |
| key ID 匹配 | 公钥内 key ID == 签名内 key ID ✅ |
| 算法 | `ED` = 预哈希模式（trusted comment 亦标注 `hashed`） |
| 文件签名消息 | `BLAKE2b-512(SHA256SUMS)` = `d00bd032f6805e22a7bde7c966e4bd366bd331def3621e5b181c56c563782a462f26aa5eb2e9e005d80f96c8ccf5fe088b252bd9cab49186d439667f39c7b4d7` |
| trusted comment | `timestamp:1795545329\tfile:SHA256SUMS\thashed` |
| 时间戳 | `1795545329` = **2026-11-24T18:35:29Z**（与 T0.5 记录的 `vt-1.0.2` 发布日 2026-11-24 一致） |
| global signature 消息 | `sig(64) ∥ trusted_comment` |

### 5.3 验签命令与结果

使用的标准工具：`openssl pkeyutl`（OpenSSL 3.2.4）、`python` 3.13.7（仅 base64/BLAKE2b 解析与文件编排）、`sha256sum`。

```text
openssl pkeyutl -verify -pubin -keyform DER -inkey pub.der -rawin -in msg -sigfile sig
# pub.der = 302a300506032b6570032100 || pk（Ed25519 SubjectPublicKeyInfo）
```

| 检查 | 输入 | 结果 |
|---|---|---|
| 文件签名（预哈希） | `BLAKE2b-512(SHA256SUMS)` + 64 B 签名 | **Signature Verified Successfully**（rc=0） |
| trusted-comment 签名 | `sig ∥ trusted_comment` + global signature | **Signature Verified Successfully**（rc=0） |
| 负向：按 legacy `Ed` 直接对原始文件验签 | 原始 `SHA256SUMS` 字节 | **Verification Failure**（rc=1，符合预期：证明算法确为预哈希） |
| 负向：global 签名按 `comment ∥ sig` 顺序 | 错误顺序 | **Verification Failure**（rc=1） |
| 负向：篡改清单首字节后验文件签名 | 篡改后的 BLAKE2b 摘要 | **Verification Failure**（rc=1） |
| 负向：篡改 trusted comment 后验 global 签名 | 追加 1 字节 | **Verification Failure**（rc=1） |
| 负向：篡改签名首字节后验 global 签名 | 翻转 1 bit | **Verification Failure**（rc=1） |
| 负向：换用全零公钥 | 错误公钥 | **Verification Failure**（rc=1） |

**判定**：`SHA256SUMS` 确由上述公钥对应私钥签署，且清单内容与 trusted comment 未被篡改。旧日志的「验签成功」记载由此获得独立复核，但**结论以本节为准，不以日志为准**。

## 6. 依赖材料逐包映射（G14 原「deps 逐包映射未核验」项）

源包内自带三份生成文件，构成本地可核验的映射权威（均随源包进入签名链）：

- `deps/libghostty-vt.txt`：**仅列出 libghostty-vt 构建所需**的 5 个包 URL。
- `deps/packages.json`：`<Zig 包哈希目录名> → { name, url, hash: "sha256-<base64>" }`。
- `deps/libghostty-vt-third-party.json`：名称、版本、commit、许可证、是否链接进库。

`PACKAGING-LIBGHOSTTY.md` 明确写明：

> “The dependency tarball contains exactly the packages that `deps/libghostty-vt.txt` lists. Each package is already unpacked into its own directory, named by its Zig package hash.”

本轮实测 `libghostty-vt-1.0.2-deps.tar.gz` 恰有 5 个目录，与上述 5 个 URL **一一对应**：

| deps 目录（Zig 包哈希） | 包 | 版本 | commit | 许可证 | 用途 |
|---|---|---|---|---|---|
| `aro-0.0.0-JSD1QtuBNwCASyBtNF3pqTl_W3oAJQGEVyFAtrBSE_Pa` | aro | 0.0.0 | `d0c8c4d9c55daa7ef6e40cf0f630a5b5e900989b` | MIT AND Unicode-3.0 | build |
| `N-V-__8AAGmZhABbsPJLfbqrh6JTHsXhY6qCaLAQyx25e0XE` | highway | 1.2.0 | `66486a10623fa0d72fe91260f96c892e41aceb06` | Apache-2.0 OR BSD-3-Clause | linked |
| `translate_c-2.0.0-Q_BUWltOBwBYABF84EUL208pIFeUIwbBs29FmVBaafN5` | translate_c | 2.0.0 | `02ff0c523fb92a38939b04d0145c4a9602a74d56` | MIT | linked |
| `uucode-0.2.0-ZZjBPm6FVgBcY-79AHV8ckQj86z0JwOyVyj89VeZrEiv` | uucode | 0.2.0 | `1fb73433bba5d93366c57f23ff2e9d7939746500` | MIT AND Unicode-3.0 | linked |
| `N-V-__8AAP5JWgCGP_AD0teWpa4krRvE9VPZzvviGdbmN4jI` | wuffs | 0.4.0-alpha.10 | `7411f488fe2e2c205c3d3b3d28638b7356522930` | Apache-2.0 OR MIT | linked |

补充：`simdutf 9.0.0`（Apache-2.0 OR MIT）为 **vendored**，位于源包 `pkg/simdutf/vendor`，不来自 deps tarball。

**已闭合**：目录名 ↔ `packages.json` 键 ↔ URL ↔ 版本/commit/许可证。
**残余**：`packages.json` 中每个包的 `sha256-<base64>` 是**上游归档**的哈希；本地只有解包后的目录，没有原始 `.tar.gz`，因此未重算该值；也未用 Zig 重算目录的内容哈希（需运行 zig，按边界不执行）。整包完整性由签名清单覆盖（`c56156db…`），不受此残余影响。

## 7. 版本关联

| 证据 | 值 | 说明 |
|---|---|---|
| release 目录 | `https://release.files.ghostty.org/libghostty-vt/1.0.2/` | 官方 Installing 页规定 `VERSION` 无前缀 |
| `SHA256SUMS` 文件名条目 | `libghostty-vt-1.0.2.tar.gz`、`libghostty-vt-1.0.2-deps.tar.gz` | 由签名覆盖 |
| 源包 `LIB_VERSION` | `1.0.2` | 无换行，逐字节读取 |
| 源包 `include/ghostty/vt/version.h` | `GHOSTTY_VT_VERSION "1.0.2"`（major 1 / minor 0 / patch 2） | 头文件版本 |
| 源包 `build.zig.zon` `.version` | **`1.4.1-dev`** | ⚠️ 这是 **Ghostty 应用**版本，**不是**库版本；不能用 `.version` 做库 pin |
| `SHA256SUMS.minisig` 时间戳 | 2026-11-24T18:35:29Z | 与 T0.5 的 `vt-1.0.2` 发布日 2026-11-24 一致 |
| tag → commit | `vt-1.0.2` → annotated `4e09d42384dfb538e2700ac31d9ba8568dfc7bc5` → peeled `573c4a21e02311ae87844af26b6a7a179f82858e` | **引用 T0.5（PASSED）结论，本轮未重验** |

**版本判定**：本地源包是 `libghostty-vt 1.0.2` 官方 release 源包，依据为「签名清单中的文件名 + 包内 `LIB_VERSION`/`version.h` + release 目录名」三者一致。

**关于 tag 字节等价**：官方 Installing 页明确写道 “Use the release tarball, not the archive GitHub generates for a tag. The GitHub archive is missing the file that tells the build to make the library”。因此 **release tarball 与 GitHub tag archive 本来就不应逐字节相同**，不能用 tag archive 做字节比对。本地也没有 tag archive 可比。该关联只能由「签名清单 + 包内版本标记」建立，属于已知且可接受的限制。

## 8. 已验证 / 未验证项

### 8.1 已验证

1. `SHA256SUMS` 的 minisign 文件签名与 trusted-comment 签名（OpenSSL Ed25519，含 6 项负向对照）。
2. 公钥 key ID 与签名 key ID 一致；公钥字符串与官方 Installing 页、已签名源包内文档、仓库脚本、T0.5 报告四处一致。
3. 6 份本地材料 SHA-256 全部匹配各自官方期望值。
4. 源包版本 1.0.2（`LIB_VERSION` + `version.h`）。
5. deps tarball 恰含 `libghostty-vt.txt` 列出的 5 个包，目录名/URL/版本/commit/许可证映射闭合。
6. `SHA256SUMS` 共 8 项，与官方 Installing 页列出的 8 个资产文件一一对应。
7. 签名时间戳与 `vt-1.0.2` 发布日一致。

### 8.2 未验证 / 残余限制

| # | 项 | 状态 | 影响 | 补齐所需 |
|---|---|---|---|---|
| R1 | **第二个密码学实现** | 未做。本机无 `minisign`、无 PyNaCl/`cryptography`；OpenSSL 3.2.4 是唯一 Ed25519 实现，旧脚本用的也是 OpenSSL（guest 3.0.13） | 本轮验签独立于旧脚本代码，但**不是**跨密码学库交叉验证 | 在可信环境提供 minisign 参考二进制或第二个 Ed25519 实现（需安装授权） |
| R2 | **公钥带外锚** | 未做。仅实时读取官方 Installing 页（HTTPS） | 单通道网页锚；若站点/工具链被攻破则锚失效 | 用户提供独立取得的公钥指纹（如签名 release note、第二官方渠道） |
| R3 | **逐文件 `.minisig`** | 未收集。仅有清单签名 | 清单签名 + 哈希在密码学上等价，不影响完整性结论 | T0.3/T0.4 下载资产时可一并取 `.minisig` 并验 |
| R4 | **8 项资产中的 6 项** | 未下载（xcframework、wasm×2、windows-gnu×2、docs） | 不影响路线 A Linux PoC；T0.3/T0.4 需要时其期望哈希已由签名清单 pin | 下载授权（届时按同一 `SHA256SUMS` 校验） |
| R5 | **tag ↔ tarball 字节等价** | 未验证，且官方声明两者本就不同 | 不构成缺陷；版本关联由清单+包内标记建立 | 无需补齐（除非上游改变发布方式） |
| R6 | **Zig/Rust 工具链签名链** | 未验证。仅对照 HTTPS 索引/manifest 的哈希值；Rust manifest 的 `.sha256`/`.asc` 未验 | 工具链完整性依赖 HTTPS 与官方站点 | 如需强锚：验证 Rust manifest GPG 签名、Zig 索引进制链（需密钥/授权） |
| R7 | **GitHub release 资产清单** | 本地 HTML 不完整、API 403 | 仅影响元数据完备性；官方签名清单已是权威 | 可选：T0.6 记录中引用签名清单即可 |
| R8 | **路线 B（ghostty-vt-rs-sys 0.3.1）** | 未下载、未核验 | 若 T0.6 选路线 B，则其供应链完全未闭合 | C4 决策 + 下载授权 |
| R9 | **旧日志的完成性** | `fetch-artifacts.log` 以 `cp` 错误中断，未打印最终成功标记 | 日志不能单独证明「全部完成」；已由本轮重算补齐 | 无需补齐（本轮重算为准） |

## 9. G14 状态判定

| 范围 | 状态 | 依据 |
|---|---|---|
| **路线 A 材料链** | **完整** | 签名（§5）→ 清单（§4）→ 文件（§4）→ 版本（§7）四段闭合；deps 映射（§6）闭合 |
| **路线 B 材料链** | **未开始** | 材料未下载（R8） |
| **G14 台账整体** | **部分完成（路线 A 完整、路线 B 未核验）** | 上述两行 |

**对 G14 放行条件的判定**：原放行条件为「T0.6 决策记录含完整校验链（签名→清单→文件→版本 pin）」。就**路线 A** 而言，该条件**已满足**；就路线 B 而言，**未满足**。由于当前候选路线为 A（T0.2 结论），建议主控将 G14 记为「路线 A 完整；路线 B 待 C4 决策后再定」，而不是整体关闭。

## 10. 对 T0.6 的影响

1. **G14 不再阻塞路线 A 的 pin 决策**：`vt-1.0.2` / `1.0.2` 的签名链、文件哈希、版本标记、依赖映射均可在决策记录中逐项引用。
2. **T0.6 决策记录应固定以下值**（建议直接抄录）：
   - 公钥：`RWQlAjJC23149WL2sEpT/l0QKy7hMIFhYdQOFy0Z7z7PbneUgvlsnYcV`（key ID `25023242db7d78f5`）
   - 源包：`1dcafa8a3357f3a6bbf4f2696e61de611400c5469518716793dfffd35f008b3e`
   - deps：`c56156dbea82fdf71f13bf0d704cdf4393b6a04208d7f9691e0d7f60c7f9ca4d`
   - Zig 0.17.1：`3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a`
   - Rust 1.97.0：rustc `0a878730…`、rust-std `0c436181…`、cargo `5c5bc94a…`
   - 签名时间戳：2026-11-24T18:35:29Z
3. **T0.3/T0.4 可直接复用同一签名清单**：windows-gnu 两个 zip 与 xcframework 的期望哈希已在 `SHA256SUMS` 中（`f16ec4c1…`、`463f092c…`、`15477209…`），下载后无需另找信任锚。
4. **T0.6 仍受其他门槛约束**：T0.3/T0.4 未验收、U5（Debian 10）未定案、路线 B 未实测；本报告只解除 G14 这一项。
5. **若 T0.6 改选路线 B**：G14 立即回到「未闭合」，必须先完成 R8（crate 与预编译归档的下载与 pin 核验），不得沿用本报告的路线 A 结论。

## 11. 所需用户补充 / 授权

| # | 事项 | 是否阻塞 | 说明 |
|---|---|---|---|
| U1 | 是否接受「单通道网页公钥锚」作为 G14 的最终锚 | 否（可带限制放行） | 若要求带外锚，请提供独立取得的公钥指纹 |
| U2 | 是否授权在可信环境安装/使用 minisign 参考二进制做交叉验签 | 否 | 用于补 R1；当前 OpenSSL 验签已足够支撑路线 A 决策 |
| U3 | 是否授权下载其余 6 项 release 资产 | 否（T0.3/T0.4 时需要） | 期望哈希已 pin；届时按同一清单校验 |
| U4 | C4：路线 B 供应链策略 | 仅当选路线 B 时阻塞 | 不选则路线 B 保持「未核验」记录即可 |
| U5 | 是否要求验证 Rust manifest 的 GPG 签名 | 否 | 属 R6 强锚增强项 |

## 12. 复现命令（只读）

```bash
cd docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux/vendor

# 1) 六份材料哈希
sha256sum libghostty-vt-1.0.2.tar.gz libghostty-vt-1.0.2-deps.tar.gz \
  zig-x86_64-linux-0.17.1.tar.xz \
  rustc-1.97.0-x86_64-unknown-linux-gnu.tar.xz \
  rust-std-1.97.0-x86_64-unknown-linux-gnu.tar.xz \
  cargo-1.97.0-x86_64-unknown-linux-gnu.tar.xz

# 2) 对签名清单校验（本地存在项）
sha256sum --ignore-missing -c SHA256SUMS

# 3) minisign 验签（openssl；pub.der 为 Ed25519 SPKI，msg 为 BLAKE2b-512 摘要）
openssl pkeyutl -verify -pubin -keyform DER -inkey pub.der -rawin \
  -in msg -sigfile sig
```

解析与负向对照的完整逻辑见 §5.2–§5.3；本轮未创建任何新脚本文件，验证以内联命令完成。

## 13. 变更与边界声明

- **仅新增本文件**：`docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/phase0-supply-integrity.md`。
- **未修改**：生产代码、Cargo 依赖、构建脚本、CI、Spec 文档、`phase0-linux-poc.md`、`phase0-version-safety.md`、`implementation-gaps.md` 及 `poc-linux/` 下任何现存材料。
- **未执行**：下载、安装、运行未知脚本/二进制、远程写操作、凭据使用、旧构建重放、`verify_minisign.py` 执行。
- **git 状态**：`git status --porcelain` 仅显示该 Spec 目录为既有未跟踪状态；本轮前后已跟踪文件零改动。
- **证据等级**：本报告 §4–§6 为本轮独立执行所得；§7 的 tag→commit 映射引用 T0.5（PASSED），未重验。
