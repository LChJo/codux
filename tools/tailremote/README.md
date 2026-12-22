# Codux 受管版 TailRemote

本目录只提供构建材料。独立版直接使用上游应用和它自己的授权。受管版运行在被控端 B 的当前 Windows x64 登录会话，使用独立的来源和只由 Codux 持有的本地控制管道。两种模式的登录、撤权和退出行为各自独立。

## 在隔离目录构建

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
cargo test --locked -p codux-runtime --features smoke-loopback --lib -- managed_desktop_pipe_auth_and_same_device_reconnect --ignored --test-threads=1
```

### 验证内嵌画面和接管

控制端需要 Windows、WebView2 和带 `libx264` 的 FFmpeg。以下驱动在隔离配置中启动原生 GPUI 窗口和测试 Host。它在回环协议上使用生成的 H.264 测试图及模拟输入接收器，无需桌面采集、系统输入或 Tailscale。它验证真实 WebView2 解码、可靠控制通道和关闭。生产 HTTPS 证书、Serve、跨机 ICE、真实输入命中和音频仍需在两台授权测试机上验证。

```powershell
$artifacts = cargo test --locked -p codux --bin codux --features smoke-loopback --no-run --message-format=json
if ($LASTEXITCODE -ne 0) { throw "Codux test build failed" }
$testExe = ($artifacts | ForEach-Object { $_ | ConvertFrom-Json } |
    Where-Object { $_.reason -eq 'compiler-artifact' -and $_.target.name -eq 'codux' -and $_.executable -and $_.profile.test } |
    Select-Object -Last 1).executable
python tools/machine-workspace-smoke.py $testExe desktop target/desktop-provider/build/Release/codux-managed-host-test.exe target/desktop-provider/tailremote/Web
```

同一驱动省略最后三个参数可验证整机切换，使用 `streams` 作为第二个参数可验证单项目窗口与整机窗口共享真实终端。

## B 上的网络和授权

1. 在 A、B 都能访问的私有 Tailscale 网络中核对 B 的 DNS 名和 HTTPS 证书。B 的管理员应为受管实例单独配置 Tailscale Serve，将私有 HTTPS 端口 `8443` 的根路径转到 `http://127.0.0.1:17583`。请在启用前核对已有网络配置与端口归属，关闭 Funnel。受管实例只读取并验证现有 Serve 配置。不要占用或重写独立版的端点。
2. 在 B 上打开 Codux 远程设置，启用远程主机并配对 A。选择“TailRemote · 受管模式”，填入 B 的完整 HTTPS 根地址（例如 `https://workstation.example.ts.net:8443`），允许桌面访问，再单独授权 A。首次配对默认没有桌面权限。切换提供方会清空地址并重置桌面授权。
3. 在 A 上点击 Codux 下方的计算机名，选择 B，进入统计之后的“桌面”。首次使用或地址变化时，先同 B 上的地址核对。系统 WebView 会发起带一次性请求头的首个 HTTPS 请求。浏览器地址只含随机启动编号。不要把凭据附加到地址，也不要向任何人发送 Cookie、SDP、诊断原文或实际桌面内容。
4. “释放控制”会终止本轮输入和传输，视频和音频选择保留。收到确认后才能重新接管。控制状态不确定时，查看器退出。A 的“断开桌面”只关闭自己的启动记录。B 在设备行可查看启动记录数量、断开该设备的受管会话或关闭该设备的桌面权限。撤销整个工作区访问必须移除配对。
5. 退出所有受管会话后，Codux 会关闭辅助进程。B 的 Codux 退出导致控制管道关闭，辅助进程会自行清理。独立版始终由它自己的管理员控制。

此构建只接入普通桌面。锁屏、安全桌面、提权提示、虚拟屏驱动安装和远程解锁不在受管子进程能力范围内。被控端暂限 Windows，控制端的 WKWebView 仍需在 macOS 真机验证。HTTPS 可访问但无视频时，检查私网的双向 UDP 路径、ICE 和解码状态。受管配置无效时不会改用独立版或自动改动系统网络。

## 回退与来源

在 B 停止受管会话、关闭桌面访问，再退出 Codux。可以移走整个受管组件目录，按原有安装流程恢复应用，并由网络管理员移除专用的 Serve 映射。保留原有工作区、配对、本机项目和独立版数据。

本适配层以 AGPL-3.0-only 提供。保留上游的 `LICENSE` 与 `THIRD_PARTY_LICENSES.md`，补丁见 `upstream.patch`。受管查看器工具栏的“AGPL-3.0 ↓”提供本次构建的对应源码，包含已应用补丁的 TailRemote 源码、构建脚本、适配层和经过摘要校验的 Mbed TLS 归档。使用归档复现时，可在拥有固定提交的 Git 镜像旁执行其中 `CoduxAdapter/build.py`，或在解压后的 `TailRemote` 下按脚本中的 CMake 命令直接编译。对外发布前还需复核最终安装包的签名和许可范围。
