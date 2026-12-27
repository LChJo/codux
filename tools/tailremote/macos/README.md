# Codux TailRemote for macOS

This directory builds a modified [TailRemote v2.5.1](https://github.com/LewisOrton/tailremote/releases/tag/v2.5.1) under GNU AGPL v3. See LICENSE and THIRD_PARTY_LICENSES.md in the source archive for attribution and terms. The bundled version uses CoduxHost.swift in place of the standalone entry point. The patch adapts the viewer to the session URL, serves translations locally and removes standalone management features. Capture, encoding, WebRTC, browser rendering and input come from TailRemote.

Build on macOS with Xcode, SwiftPM, CMake and Python 3. Run from the extracted source.zip directory to use both included, hash-checked source archives offline.

```sh
python3 build.py --contents output/Codux.app/Contents --arch arm64 --cache .
codesign --force --sign - output/Codux.app/Contents/Helpers/CoduxTailRemote.app
```

Use an empty output directory. The other supported targets are x86_64 and universal. In the Codux tree the macOS packaging script runs the build and signs the nested application before signing its parent. Never copy the helper to /Applications or set it as a login item. It has no standalone server mode.

An authorized Codux session opens the helper with --codux and sends one JSON line with launchId, address and ticket on a private stdin pipe. The reply is ready followed by the chosen TCP port, permission if screen access is missing, or unavailable. Closing the pipe ends all direct viewers and stops the helper. The separate --permissions, --request-screen and --request-control commands check or request local macOS permissions and exit without serving any network requests.
