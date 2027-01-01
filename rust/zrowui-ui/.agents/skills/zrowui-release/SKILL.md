---
name: zrowui-release
description: Handoff for desktop app packaging, installers, signing, delta patches, mobile store delivery, and updates using external tools such as standalone Zroship v0.3.0. Use when shipping apps or choosing between external release tools and mobile zrowui commands. For releasing zrowui itself use zrowui-lib-release.
---

# Desktop Releases and Updates

ZrowUI has no built-in desktop packager or updater and does not depend on Zroship. Package, sign, and update desktop apps with any external tool. One standalone option is [Zroship v0.3.0](https://github.com/StringNick/zroship), which needs no UI framework or hosted service.

Mobile stays in `zrowui`, configured with `zrowui.pack.json` and backed by `zrowui_mobile` (`pkg/mobile`):

- `zrowui run ios|android`
- `zrowui pack ios|android`
- `zrowui export ios|android PACKAGE --out NEW_DIR --build-num N` prepares `ios.json` or `android.json` for an external packager. The iOS device bundle is unsigned. Android exports DEX, native libraries, resources and a manifest without using a debug key. Keep the output directory in place. Zroship v0.3.0 consumes these inputs via `zroship build|pack ios|android` and uploads finished store artifacts via `zroship release ios|android`.
- `zrowui bench ios|android`
- `zrowui shaders`

## Install standalone Zroship v0.3.0

Prebuilt CLI hosts are macOS 15+ (Apple silicon) and Linux (ARM64 or x86-64, glibc 2.34+):

```sh
curl -fsSL https://raw.githubusercontent.com/StringNick/zroship/v0.3.0/install.sh | sh -s -- --release v0.3.0
export PATH="$HOME/.local/bin:$PATH"
zroship --version
```

To build from source instead, run `sh install.sh` in a Zroship checkout with Blood 0.0.28 and native build tools.

## Common Zroship commands

| Task | Command |
| --- | --- |
| macOS DMG | `zroship dmg --config zroship.json --app Demo.app --out Demo.dmg --ad-hoc` then `hdiutil verify Demo.dmg` |
| macOS PKG | `zroship pack macos examples/installer.json -o Demo.pkg` |
| Windows portable folder | `zroship pack --config portable.json --platform windows --arch x64 --out dist` |
| Windows NSIS installer | `zroship pack windows examples/windows.json -o Setup.exe` |
| Windows MSI / MSIX | `zroship pack msi examples/msi.json -o Demo.msi` / `zroship pack msix examples/msix.json -o Demo.msix` |
| Linux `.deb` / AppImage / RPM | `zroship pack linux examples/linux.json -o Demo.deb` / `appimage` / `rpm` |
| Mobile toolchain check | `zroship doctor ios --json` / `zroship doctor android --json` |
| iOS IPA & TestFlight | `zroship pack ios --config distribution.json --format ipa --out Demo.ipa` then `zroship release ios --channel testflight --file Demo.ipa --dry-run` |
| Android APK / AAB & Play internal | `zroship pack android --config android.json --format aab --out Demo.aab` then `zroship release android --channel internal --package com.example.app --file Demo.aab --dry-run` |
| Icon / asset generation | `zroship assets --config zroship.json --platform all --out icons` |
| Channel release dry run | `zroship release --config examples/release.json --channel canary --ad-hoc --dry-run` |
| Local channel release | `zroship release --config zroship.json --channel canary --build-num 1 --no-build --ad-hoc --out dist` |
| Single-file patch | `zroship delta create old.bin new.bin -o change.zrwd`, `inspect`, `apply old.bin change.zrwd -o restored.bin` |
| Large-file resumable patch | `zroship stream create old.pak new.pak -o level.patch --block 262144`, `inspect`, `apply old.pak level.patch -o restored.pak --resume level.partial --events` |

Add `--dmg` to `zroship release` to build a disk image alongside updates. Pass `--metadata-key` and `--metadata-pub` to emit `latest.signed.json`; pin the public key in the client and never fall back to unsigned metadata.

## Embedded updater SDK (optional)

For custom update UI or headless clients, read Zroship's own documentation instead of vendoring update code into ZrowUI:

- `README.md` and `skills/zroship-release/SKILL.md` for packaging and channel flags
- `docs/updater.md` for `ship_updater.Updater` (macOS), signed feeds, and health probes
- `skills/zroship-update/SKILL.md` for `ship_install.apply_with`, `ship_client.verify_feed`, and custom transports
- `docs/macos.md`, `docs/windows.md`, `docs/linux.md`, `docs/testflight.md`, `docs/android-release.md`, and `docs/cli-updates.md` for platform signing, stores, and tool prerequisites

## Traps

- `--ad-hoc` is for local testing only. Sign the `.app` before running `zroship dmg`; the command signs the image, not the app.
- Keep `.zroship/` between channel releases on the same build host so the next release can build a delta.
- Use fresh output paths for `delta`, `stream`, and `pack --platform windows`; `dmg` can replace an existing image.
- `delta` is for single files up to 64 MiB (patches up to 80 MiB). Use `stream` for larger archives.
