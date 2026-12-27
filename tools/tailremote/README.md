# Codux 局域网远控

控制端 A 使用 Codux 内嵌的系统 WebView 查看或操作被控端 B 当前登录的桌面。两端均需升级到支持对应被控平台的 Codux 版本。原有配对和已保存的远控密码可以继续使用。

| 被控端 B | 准备工作 | 画面与输入 |
| --- | --- | --- |
| macOS 14 及以上 | 安装本版 Codux，按下文授权 | 内置 TailRemote、WebRTC、键鼠和显示器选择 |
| Windows x64 | 安装本版 Codux，保持桌面已登录且显示输出可用 | 内置 TailRemote 和 WebRTC |

## 在 Mac mini 上使用内置远控

1. 两端安装新版 Codux。在被控 Mac 的「设置 → 远程 → 局域网桌面控制」中确认可见 TailRemote 和「重新检查权限」。
2. 点击「屏幕录制」旁的「去授权」，在系统提示中允许对应的应用。要操作键鼠，还需允许「辅助功能」。返回 Codux 会自动检查，也可手动点「重新检查权限」。如系统要求重新打开应用，请完全退出 Codux 再打开。
3. 按下方步骤开启主机和设备权限。在控制端打开「远控」并核对 IP。若系统提示访问本地网络，请允许。查看器可选择显示器，在没有可用显示器时可尝试添加临时虚拟显示器。

Codux 安装包和更新包都在 `Contents/Helpers/CoduxTailRemote.app` 中附带运行时。无需安装独立应用、配置 Direct Network、启动 Tailscale 或输入第二个访问码。已配对设备通过授权和密码检查后，Codux 为本次会话启动一个进程。断开、撤权、改密、退出或控制通道断开时进程退出。只查看权限会运行一次短暂的检查，不会启动网络服务。独立安装的 TailRemote 仍由其用户管理，已有独立服务需自行退出。

Mac 每次会话选择一块本地网卡，监听动态 TCP 端口。查看器在首次请求里使用一次性票据，随后使用仅限该会话的 Cookie。网页、信令和文件传输使用 HTTP，媒体使用 WebRTC。仅在可信局域网使用，勿转发到公网。防火墙需要允许此次 TCP 连接和双向 UDP。没有内置组件的开发版以及旧客户端仍可协商原有的加密 QUIC 主屏模式。

macOS 构建采用 [TailRemote v2.5.1](https://github.com/LewisOrton/tailremote/releases/tag/v2.5.1) 源码，保留其 [系统授权流程](https://github.com/LewisOrton/tailremote/blob/v2.5.1/macos/Sources/TailRemote/Platform/PlatformPermissions.swift)、采集、编码、输入和网页。独立应用入口、登录项、更新器和特权服务不参与编译。签名由 Codux 打包流程统一完成。构建说明及离线复现步骤见 [macOS 组件说明](macos/README.md)。

## 首次连接

1. 让 A 和 B 接入同一可信局域网。按上表准备被控端。
2. 在两台电脑的「设置 → 远程」中启用远程主机。在 B 的「设备列表」点击「+ → 分享此设备 → 复制链接并关闭」。在 A 点击「+ → 连接到设备」，粘贴链接并完成配对。已配对的电脑跳过这一步。
3. 在 B 的「局域网桌面控制」中打开「允许桌面控制」，再打开 A 所在设备行的「远控」开关。配对本身不会授予桌面权限。
4. 如需额外验证，在 B 的「局域网桌面控制」中输入远控密码，点击「设置密码」。留空不设置时，已配对且获授权的设备可以直接请求远控。此密码独立于系统登录密码。
5. 在 A 的计算机选择器中切换到 B，点击「远控」。如果 B 设置了密码，输入密码，可选「在本机记住密码」。按提示核对地址后打开查看器。Mac 的内置 TailRemote 查看器自带控制栏。

## 密码管理

- 仅凭 IP 和密码无法连接。两端需要支持远控密码的版本，原来已配对的电脑不必重新配对。密码由 B 统一设置，每台控制设备的授权仍然独立。
- A 通过已配对的控制连接提交密码。B 保存加盐的密码校验值。勾选记住密码后，A 在验证成功时将密码保存到系统凭据库，按主机和配对记录区分。换 IP 不影响已保存的密码。
- 在 A 的「设置 → 远程 → 设备列表」中，点击 B 旁的「忘记远控密码」即可清除本机保存的密码，保留配对。移除已保存的主机也会清除该密码。
- 在 B 输入新密码并点击「设置密码」可改密，点击「移除密码」可取消密码要求。设置、修改或移除密码都会断开当前远控会话。改密后，A 再次连接时若旧密码失效，会提示重新输入。

## 重连、断开和撤权

- A 自动保存配对凭据。下次选择已保存的 B 即可重连，不需要再次交换配对链接。请勿分享配对链接、设备凭据、一次性启动票据或会话 Cookie。
- 在支持「释放控制」的查看器中，A 可释放键鼠并继续观看。确认释放后才能重新接管。断开桌面或退出查看器只关闭当前会话。
- B 可在设备行断开该设备的会话，或关闭它的远控权限以阻止再次打开。要同时撤销工作区访问，请在 B 移除配对。断开后 Mac 停止该会话的采集，Windows 在最后一个会话关闭后退出辅助进程。

## 网络和排查

- **Mac 上系统开关已开，Codux 仍显示「去授权」**。被控端日志中的 `macOS bundled TailRemote start result=desktop.screenPermission` 表示实际采集进程未通过授权检查。请从「应用程序」打开当前安装的 Codux，重新点击「去授权」，核对系统提示的应用身份，再点「重新检查权限」。如果安装过多个临时签名版本，旧副本的授权可能不适用于当前版本。
- **组件校验失败**。请在被控端完整重装 Codux。单独更换程序、网页或组件会造成签名或清单不一致。被控端日志中的 `start result=ready` 表示已监听，实际视频仍需完成 WebRTC 连接和解码。
- **Windows 终端显示 Alternate-screen raw history is not proved**。更新查看端 Codux 并重新打开远程工作区。若主机只发送了全屏程序的可见画面，查看端会继续显示后续输出，不能恢复连接前未发送的主屏历史。终端不使用 TailRemote。

- 配对链接自生成起 10 分钟内有效，只能成功使用一次。关闭二维码窗口后，可点击设备列表中的「配对链接有效至…」重新查看或撤销链接。旧版主机只有「取消」按钮，点击会立即撤销链接，请保留二维码窗口直到配对成功。如果主机拒绝配对，请在主机上重新分享，使用新链接。

### Windows 被控端

- 若 WebRTC 已连接但 `rxBytes=0`、`decFrames=0`，先在 Windows 本机解锁，确认登录桌面有活动显示器，再断开并重新打开查看器。仅关闭显示器不一定会让系统失去显示输出。若仍未收到数据，需继续检查被控端采集、编码及 UDP 传输。Codux 内置组件随会话启动，独立版 TailRemote 的状态命令无法代表这个组件的运行状态。
- B 按需启动组件，自动选择 IPv4 地址，并通过 `http://<B 的局域网 IP>:17583` 提供查看器。仅凭 IP 或直接访问根地址无法建立会话。请勿把该端口映射到公网。当前 HTTP 请求中的启动票据、Cookie 和文件传输没有 TLS 保护，仅在可信网络使用。
- 若连接失败，请检查两端的 Codux 配对状态、B 的两项授权、TCP 17583 端口占用和防火墙。多网卡环境请核对选中的地址是否可从 A 访问。`127.0.0.1` 只指向访问者本机，不能用于跨机连接。网页可打开但没有视频时，检查双向 UDP、WebRTC ICE 和解码能力。
- 被控端仅支持普通登录桌面，不支持锁屏、提权提示、安全桌面、安装虚拟屏驱动或远程解锁。

## 构建 Windows x64 组件

正式 Windows x64 打包会调用现有构建脚本，安装器包含受管组件、运行时清单、许可证和对应源码。下列命令用于独立验证该构建步骤。

准备 Git、Python 3.11 或以上、Node.js 22.7 或以上、Visual Studio 的 C++ 桌面开发工具、Windows SDK 和支持该 Visual Studio 版本的 CMake。脚本通过 `vswhere` 选择本机已安装且 CMake 支持的最新 Visual Studio，也可用环境变量 `CMAKE_GENERATOR` 指定 Visual Studio 生成器。

从 Codux 仓库根目录运行以下命令。输出目录应为新目录，已有工作树和安装目录都不会被覆盖。

```powershell
python tools/tailremote/build.py --out target/desktop-provider
python tools/tailremote/build.py --verify target/desktop-provider/tailremote
```

- 脚本从 [TailRemote](https://github.com/LewisOrton/tailremote/tree/f35f2523b973c085f096e1505306072e11428e99) 检出固定提交，验证补丁，复制本目录中的新增文件，运行网页和原生测试，再生成 `CoduxTailRemote-windows-x64.zip`。可用 `--source <本地 Git 仓库>` 和 `--mbedtls <mbedtls-3.6.4.tar.bz2>` 实现离线构建。只验证网页和补丁用 `--prepare-only`。
- 安装器会校验并复制 `tailremote` 目录到 Codux 程序目录，包含 `CoduxTailRemote.exe`、`Web/`、`manifest.json` 和许可证。校验通过后更新安装包的 SBOM 和第三方声明。安装和升级均无需手动解压组件。
- 构建命令不会安装远控软件、修改 Tailscale、添加监听规则、安装驱动或启动服务。测试程序不随安装包分发。源码包内的测试源文件用于复现。
- 复现受管控制链路的测试只需要上一步的原生测试程序。使用专用测试目录和 iroh 回环，不使用系统桌面。

```powershell
$env:CODUX_TEST_DESKTOP_HOST = (Resolve-Path 'target/desktop-provider/build/Release/codux-managed-host-test.exe').Path
cargo test --locked -p codux-runtime --features smoke-loopback --lib -- managed_desktop_pipe_auth_and_same_device_reconnect desktop_password_requires_permission_and_revokes_on_rotation --ignored --test-threads=1
```

### 验证内嵌画面和接管

控制端需要 Windows、WebView2 和带 `libx264` 的 FFmpeg。驱动在隔离配置中启动原生 GPUI 窗口和测试主机。它通过回环连接传输 H.264 测试图，使用模拟输入接收器，验证 WebView2 解码、可靠控制通道和会话关闭。测试不会采集真实桌面或向系统注入输入。局域网选址、防火墙、跨机 ICE、真实输入和音频仍需在两台授权测试机上验证。

```powershell
$artifacts = cargo test --locked -p codux --bin codux --features smoke-loopback --no-run --message-format=json
if ($LASTEXITCODE -ne 0) { throw "Codux test build failed" }
$testExe = ($artifacts | ForEach-Object { $_ | ConvertFrom-Json } |
    Where-Object { $_.reason -eq 'compiler-artifact' -and $_.target.name -eq 'codux' -and $_.executable -and $_.profile.test } |
    Select-Object -Last 1).executable
python tools/machine-workspace-smoke.py $testExe desktop target/desktop-provider/build/Release/codux-managed-host-test.exe target/desktop-provider/tailremote/Web
python tools/machine-workspace-smoke.py $testExe desktop-password target/desktop-provider/build/Release/codux-managed-host-test.exe target/desktop-provider/tailremote/Web
python tools/machine-workspace-smoke.py $testExe desktop-mac
```

`desktop` 验证无密码连接。`desktop-password` 使用随机测试设备和密码，验证系统凭据库的保存、重试、重开和删除。`desktop-mac` 使用独立 QUIC 回环连接、H.264 测试图和模拟输入接收器，覆盖 Windows 查看器和 Mac 会话协议，不需要 Windows 辅助进程。真实采集、录屏与辅助功能授权、键鼠和跨机局域网访问仍需在 Mac 上验证。省略最后三个参数可验证整机切换，使用 `streams` 作为第二个参数可验证单项目窗口与整机窗口共享真实终端。

### 在 Mac 上验证原生 QUIC 兼容模式的编码器

GitHub CI 的 macOS 任务使用两帧合成 NV12 图像检查原生编码器输出，另模拟连续丢帧，验证静止画面重试、断开取消和重试上限。测试无需授权屏幕录制或辅助功能。也可以在装有 Xcode 的 Mac 上从仓库根目录运行。

```sh
xcrun clang -fobjc-arc -fblocks tools/tailremote/test-mac-encoder.m \
  -framework Foundation -framework ApplicationServices -framework ScreenCaptureKit \
  -framework CoreGraphics -framework CoreMedia -framework CoreVideo -framework VideoToolbox \
  -o target/codux-test-mac-encoder
target/codux-test-mac-encoder
```

原生 QUIC 兼容模式以最高 30 帧/秒采集画面，按采集分辨率在 4 至 16 Mbps 之间设置目标码率。VideoToolbox 明确报告丢帧时，请求会等待下一次编码，连续丢帧达到 60 次时结束本次请求。可在被控 Mac 的「控制台」中搜索 `[mac-desktop]` 查看丢帧和编码错误。

控制端的运行日志中，`[remote-desktop]` 会记录失败阶段。`MacCapture` 表示被控端没能提供有效画面，`MacDecode` 表示本机解码或绘制失败，`MacNetwork` 表示连接或传输失败。排查时请同时记录两端的时间。

## Windows 组件来源

在 B 关闭「允许桌面控制」即可停用远控。卸载 Codux 时安装器一并移除受管组件。

本适配层以 AGPL-3.0-only 提供。保留上游的 `LICENSE` 与 `THIRD_PARTY_LICENSES.md`，补丁见 `upstream.patch`。受管查看器工具栏的“AGPL-3.0 ↓”提供本次构建的对应源码，包含已应用补丁的 TailRemote 源码、构建脚本、适配层和经过摘要校验的 Mbed TLS 归档。使用归档复现时，可在拥有固定提交的 Git 镜像旁执行其中 `CoduxAdapter/build.py`，或在解压后的 `TailRemote` 下按脚本中的 CMake 命令直接编译。对外发布前还需复核最终安装包的签名和许可范围。
