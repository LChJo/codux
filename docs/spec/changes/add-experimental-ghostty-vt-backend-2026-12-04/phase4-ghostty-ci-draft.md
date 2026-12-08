# T4.4 Linux feature-on CI 草案（未启用）

此草案不属于当前 workflow。现有 CI 文件保持原样。启用前须取得固定 1.0.2 Linux 产物、G3 Debian 10 基线与完整 agent 链接材料；核验签名链、ABI、glibc 下限及对应 SHA-256，确保 runner 可取得本地已核验产物。现有 feature-off 矩阵必须全绿。禁止以跳过 native 用例或回退 Alacritty 当作 Ghostty 通过。

拟新增 job 的核心步骤（环境变量由后续批准的材料准备步骤提供，路径/哈希未定，不可直接启用）：

```yaml
ghostty-linux:
  runs-on: ubuntu-latest
  env:
    CARGO_NET_OFFLINE: "true"
    RUST_TEST_THREADS: "1"
  steps:
    # Checkout, existing Rust toolchain and verified offline cache preparation.
    # Material step must set GHOSTTY_VT_INCLUDE_DIR and CODUX_T21_TEST_DLL
    # to absolute paths in a verified Linux artifact bundle.
    - name: Verify material and native ABI
      run: |
        test -r "$CODUX_T21_TEST_DLL"
        test -r "$GHOSTTY_VT_INCLUDE_DIR/ghostty/vt/version.h"
        printf '%s  %s\n' "$GHOSTTY_LINUX_EXPECTED_SHA256" "$CODUX_T21_TEST_DLL" | sha256sum -c -
    - name: Core feature-on with isolated native fixture
      env:
        CODUX_T21_EXPECT_REASON: "ghostty-init-failed: native library unavailable"
      run: cargo test --locked --offline -p codux-terminal-core --features ghostty-vt -- --include-ignored --test-threads=1
    # Deploy the verified .so next to the test executables in an isolated
    # target directory before native Runtime/agent smoke.
    - name: Runtime host native tests
      env:
        CODUX_T26_EXPECT_GHOSTTY: "1"
      run: cargo test --locked --offline -p codux-runtime-live --features codux-terminal-core/ghostty-vt terminal_pty::tests -- --test-threads=1
```

后续补全：Linux .so 部署路径、运行时真实 Ghostty/缺库回退及 agent 真实 PTY 冒烟、基线容器链接验证、发布包清单，以及与原有 CI off 矩阵的并行检查。Linux 产物获取、构建、运行和 CI 均未执行。
