# Codux 局域网远控

控制端 A 使用 Codux 内嵌的系统 WebView 查看或操作被控端 B 当前登录的桌面。两端均需升级到支持对应被控平台的 Codux 版本。原有配对和已保存的远控密码可以继续使用。

| 被控端 B | 准备工作 | 画面与输入 |
| --- | --- | --- |
| macOS 14 及以上 | Codux 内置采集功能，在本机授权屏幕录制和辅助功能 | 主屏，H.264，独立的加密 QUIC 局域网直连 |
| Windows x64 | 将下文构建的 `tailremote` 文件夹放在 Codux 程序目录 | TailRemote 和 WebRTC |

## 从 Windows 查看 Mac

1. 在 Mac 的 Codux「设置 → 远程 → 局域网桌面控制」点击「屏幕录制」旁的「去授权」。在 macOS「系统设置 → 隐私与安全性」允许 Codux 录制屏幕。要操作键鼠，还需在「辅助功能」中允许 Codux。只授权录屏可以观看。
2. 按系统提示退出并重新打开 Codux。如果 macOS 询问是否允许访问本地网络，请允许。按下方步骤开启主机和设备两项授权。
3. 在 Windows 上切换到这台 Mac，点击「远控」，核对局域网地址后打开。已有配对可直接使用。如果旧版仍显示「当前版本或平台不支持内嵌桌面」，检查两端版本并重新连接工作区。

Mac 无需安装独立版 TailRemote。采集和编码参考 [TailRemote 的 MediaCapture.swift](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/macos/Sources/TailRemote/Media/MediaCapture.swift) 和 [TailRTCBackend+Video.swift](https://github.com/LewisOrton/tailremote/blob/f35f2523b973c085f096e1505306072e11428e99/macos/Sources/TailRemote/Media/TailRTCBackend%2BVideo.swift)。ScreenCaptureKit 按查看器首次打开时的尺寸等比采集 NV12，VideoToolbox 编码为低延迟 H.264。当前仅支持主屏画面和键鼠，不含声音、文件传输或切换显示器。

每次打开时，双方通过已配对的控制连接交换临时公钥。画面和键鼠在独立的加密连接上传输，使用动态 UDP 端口，不经过中继或工作区消息队列。请检查两台电脑能否在局域网内直接互访。连接关闭、主机撤权、改密或工作区断开时，该会话随之失效。

## 首次连接

1. 让 A 和 B 接入同一可信局域网。按上表准备被控端。
2. 在两台电脑的「设置 → 远程」中启用远程主机。在 B 的「设备列表」点击「+ → 分享此设备 → 复制链接并关闭」。在 A 点击「+ → 连接到设备」，粘贴链接并完成配对。已配对的电脑跳过这一步。
3. 在 B 的「局域网桌面控制」中打开「允许桌面控制」，再打开 A 所在设备行的「远控」开关。配对本身不会授予桌面权限。
4. 如需额外验证，在 B 的「局域网桌面控制」中输入远控密码，点击「设置密码」。留空不设置时，已配对且获授权的设备可以直接请求远控。此密码独立于系统登录密码。
5. 在 A 的计算机选择器中切换到 B，点击「远控」。如果 B 设置了密码，输入密码，可选「在本机记住密码」。首次连接或地址变化时，核对显示的地址确实属于 B，再打开查看器。工具栏会显示「控制中」或「仅观看」。

## 密码管理

- 仅凭 IP 和密码无法连接。两端需要支持远控密码的版本，原来已配对的电脑不必重新配对。密码由 B 统一设置，每台控制设备的授权仍然独立。
- A 通过已配对的控制连接提交密码。B 保存加盐的密码校验值。勾选记住密码后，A 在验证成功时将密码保存到系统凭据库，按主机和配对记录区分。换 IP 不影响已保存的密码。
- 在 A 的「设置 → 远程 → 设备列表」中，点击 B 旁的「忘记远控密码」即可清除本机保存的密码，保留配对。移除已保存的主机也会清除该密码。
- 在 B 输入新密码并点击「设置密码」可改密，点击「移除密码」可取消密码要求。设置、修改或移除密码都会断开当前远控会话。改密后，A 再次连接时若旧密码失效，会提示重新输入。

## 重连、断开和撤权

- A 自动保存配对凭据。下次选择已保存的 B 即可重连，不需要再次交换配对链接。请勿分享配对链接、设备凭据、一次性启动票据或会话 Cookie。
- A 点击「释放控制」后可继续观看。确认释放后才能重新接管。断开桌面或退出查看器只关闭当前会话。
- B 可在设备行断开该设备的会话，或关闭它的远控权限以阻止再次打开。要同时撤销工作区访问，请在 B 移除配对。断开后 Mac 停止该会话的采集，Windows 在最后一个会话关闭后退出辅助进程。

## 网络和排查

- 配对链接自生成起 10 分钟内有效，只能成功使用一次。关闭二维码窗口后，可点击设备列表中的「配对链接有效至…」重新查看或撤销链接。旧版主机只有「取消」按钮，点击会立即撤销链接，请保留二维码窗口直到配对成功。如果主机拒绝配对，请在主机上重新分享，使用新链接。

### Windows 被控端

- B 按需启动组件，自动选择 IPv4 地址，并通过 `http://<B 的局域网 IP>:17583` 提供查看器。仅凭 IP 或直接访问根地址无法建立会话。请勿把该端口映射到公网。当前 HTTP 请求中的启动票据、Cookie 和文件传输没有 TLS 保护，仅在可信网络使用。
- 若连接失败，请检查两端的 Codux 配对状态、B 的两项授权、TCP 17583 端口占用和防火墙。多网卡环境请核对选中的地址是否可从 A 访问。`127.0.0.1` 只指向访问者本机，不能用于跨机连接。网页可打开但没有视频时，检查双向 UDP、WebRTC ICE 和解码能力。
- 被控端仅支持普通登录桌面，不支持锁屏、提权提示、安全桌面、安装虚拟屏驱动或远程解锁。macOS 控制端需单独验证 WKWebView。

## 在隔离目录构建 Windows 组件

准备 Git、Python 3.11 或以上、Node.js 22.7 或以上、CMake、Visual Studio 2022 的 C++ 桌面工具和 Windows SDK。从 Codux 仓库根目录运行以下命令。输出目录应为新目录，已有工作树和安装目录都不会被覆盖。

```powershell
python tools/tailremote/build.py --out target/desktop-provider
python tools/tailremote/build.py --verify target/desktop-provider/tailremote
```

- 脚本从 [TailRemote](https://github.com/LewisOrton/tailremote/tree/f35f2523b973c085f096e1505306072e11428e99) 检出固定提交，验证补丁，复制本目录中的新增文件，运行网页和原生测试，再生成 `CoduxTailRemote-windows-x64.zip`。可用 `--source <本地 Git 仓库>` 和 `--mbedtls <mbedtls-3.6.4.tar.bz2>` 实现离线构建。只验证网页和补丁用 `--prepare-only`。
- 压缩包内的 `tailremote` 文件夹是最小分发单元。解压到 **B 上可信的 Codux 应用程序目录**，得到 `codux.exe` 旁的 `tailremote/CoduxTailRemote.exe`、`Web/`、`manifest.json` 和许可证。需要在发布前独立验证来源并签名。文件清单用于检查损坏和版本错配，不能替代发行者身份校验。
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

### 在 Mac 上验证编码器

GitHub CI 的 macOS 任务使用两帧合成 NV12 图像检查原生编码器输出，无需授权屏幕录制或辅助功能。也可以在装有 Xcode 的 Mac 上从仓库根目录运行。

```sh
xcrun clang -fobjc-arc -fblocks tools/tailremote/test-mac-encoder.m \
  -framework Foundation -framework ApplicationServices -framework ScreenCaptureKit \
  -framework CoreGraphics -framework CoreMedia -framework CoreVideo -framework VideoToolbox \
  -o target/codux-test-mac-encoder
target/codux-test-mac-encoder
```

## Windows 组件回退与来源

在 B 断开会话、关闭「允许桌面控制」，再退出 Codux。移走程序旁的 `tailremote` 目录即可卸载组件，工作区、配对和本机项目保留。

本适配层以 AGPL-3.0-only 提供。保留上游的 `LICENSE` 与 `THIRD_PARTY_LICENSES.md`，补丁见 `upstream.patch`。受管查看器工具栏的“AGPL-3.0 ↓”提供本次构建的对应源码，包含已应用补丁的 TailRemote 源码、构建脚本、适配层和经过摘要校验的 Mbed TLS 归档。使用归档复现时，可在拥有固定提交的 Git 镜像旁执行其中 `CoduxAdapter/build.py`，或在解压后的 `TailRemote` 下按脚本中的 CMake 命令直接编译。对外发布前还需复核最终安装包的签名和许可范围。
