---
name: zrowui-shipping-media
description: Produce shipping screenshots, repeatable scene/size/theme/locale media matrices, validated Apple and cross-platform icons/splashes/DMG backgrounds, and zroship pack macos JSON background/dark_background handoffs. Use when preparing store, installer, or release media across platforms. Use zrowui-ui-testing for unit UI assertions and bug replay, zrowui-film for videos, zrowui-release for macOS channel packaging and updates, and zrowui-lib-release for cutting zrowui library tags.
---

# Shipping media and installer assets

Capture shipping media headless from deterministic scenes and synthetic data. Validate generated assets before handing images to `zroship dmg` or `zroship pack macos`. Never open a window or record the screen.

| Task | Load |
| --- | --- |
| Shipping stills, matrices, platform asset checks, `zroship` installer art | `zrowui-shipping-media` (this skill) |
| Headless tests, PNG/contact-sheet checks, `.zrepro` bug replay | `zrowui-ui-testing` |
| UI capture videos and promo clips (`pkg/film`, `ffmpeg`) | `zrowui-film` |
| macOS `.app`/`.dmg` channel releases, deltas, notarization, self-update | `zrowui-release` |
| Tagged `zrowui` library release (`vX.Y.Z`, `UPGRADE.txt`) | `zrowui-lib-release` |

## 1. Capture fast headless screenshots

Built-in scenes (`counter`, `button_grid`, `text_input`, `scroll_list`, `virtual_list`, `flex_grid`, `modal`, `terminal`, `audit_bad_demo`) render directly through `zrowui`:

```sh
OUT="$(mktemp -d "${TMPDIR:-/tmp}/zrowui-media.XXXXXX")"
trap 'rm -rf "$OUT"' EXIT

zrowui shot   --scene counter --width 1280 --height 720 --gpu auto --out "$OUT/counter.png" --json "$OUT/counter.json"
zrowui audit  --scene counter --width 1280 --height 720 --json "$OUT/audit.json"
zrowui record --scene counter --frames 12 --fps 60 --width 1280 --height 720 --filmstrip "$OUT/strip.png" --gif "$OUT/counter.gif"
zrowui diff   --a "$BASE/counter.png" --b "$OUT/counter.png" --heatmap "$OUT/diff.png" --tolerance 0
zrowui replay --repro bug.zrepro --frame 8 --out "$OUT/frame8.png"
```

Pass `--fonts <dir>` when pinning fonts across machines. `audit` exits `1` on errors. For your own app views, render PNGs from existing `AppSession` tests (`set_time_ms`, `mount`, `step_frame`, `save_png`) or `PhoneStage` (`show_on`, `wait`, `save`) rather than screen capture.

## 2. Run a repeatable matrix

Keep every capture keyed by `<scene>-<w>x<h>-<theme>-<locale>.png` so diffs stay apples-to-apples across runs.

| Axis | Where it is controlled today |
| --- | --- |
| Scene | `zrowui shot --scene <name>`, or your own `AppSession` / `PhoneStage` test scenes |
| Size / DPR | `zrowui shot --width <w> --height <h>`, or `AppConfig` / `Screen` (`width`, `height`, `scale`) |
| Theme / accessibility | `Screen.scheme` (`ColorScheme.Light` or `ColorScheme.Dark`), `text_scale`, `more_contrast`, `bold_text`, `reduced_motion` |
| Direction / locale | `Screen.right_to_left` controls RTL layout. `Screen` has no locale field, so pass locale fixtures through app state |
| Motion stills | `zrowui record --frames <N> --fps <fps> --filmstrip <p>`, or fixed `set_time_ms` steps before `step_frame` |

`zrowui shot` accepts `--scene`, `--out`, `--json`, `--width`, `--height`, `--fonts`, and `--gpu`. It has no `--theme`, `--scheme`, `--locale`, or `--scale` flags, so run custom app matrices through `AppSession` or `PhoneStage`.

Example size matrix on built-in scenes:

```sh
OUT="$(mktemp -d "${TMPDIR:-/tmp}/zrowui-matrix.XXXXXX")"
trap 'rm -rf "$OUT"' EXIT

for scene in counter flex_grid modal scroll_list; do
  for size in 390x844 1280x720 1440x900; do
    w="${size%x*}"
    h="${size#*x}"
    zrowui shot  --scene "$scene" --width "$w" --height "$h" --out "$OUT/${scene}-${size}.png" --json "$OUT/${scene}-${size}.json"
    zrowui audit --scene "$scene" --width "$w" --height "$h" --json "$OUT/${scene}-${size}.audit.json"
  done
done
```

Keep temporary capture directories under `${TMPDIR:-/tmp}` with `trap` cleanup. Store approved baselines separately and compare with `zrowui diff --a <base> --b <curr> --heatmap <diff.png>`.

## 3. Keep private data out of media

- Use synthetic fixture records, placeholder names, fake emails, and invented paths.
- Never capture real user profiles, clipboard contents, tokens, host paths, or live notifications.
- Pin fonts (`--fonts <dir>`), clock (`set_time_ms` or `desk.now_ms` / `unix_ms`), and data so reruns match byte for byte.
- Check every PNG and contact sheet visually before committing or uploading.

## 4. Generate and validate platform assets

Run `zroship assets` against `zroship.json`:

```sh
zroship assets --config zroship.json --platform all --out "$OUT/assets"
# Or target one platform: macos | windows | linux | ios | android
zroship assets --config zroship.json --platform macos --out "$OUT/assets-macos" --profile stable
```

| Platform | Generated outputs | Key specs / `zroship.json` fields |
| --- | --- | --- |
| `macos` | `AppIcon.icns`, optional `Assets.car`, optional `AppIcon.icon` (`Assets/light.png`, `dark.png`, `tinted.png`, `icon.json`), `splash_manifest.json` | `.icns` chunks `icp4`..`ic10` (`16`..`1024` px). `splash_manifest.json` carries `background_hex` (`#FFFFFF` default) and `dark_background_hex` (`#14161B` default) |
| `windows` | Multi-res `.ico` (optional dark `.ico`), `splash_manifest.json` | PNG-in-ICO entries `16, 24, 32, 48, 64, 128, 256` px from `icons.windows_ico` or `icons.source`, plus optional `icons.windows_dark_ico` |
| `linux` | `share/icons/hicolor/` PNGs, optional `icon_theme.json`, `share/applications/<app>.desktop`, `splash_manifest.json` | PNG sizes `16, 32, 48, 64, 128, 256, 512` px from `icons.source` |
| `ios` | `AppIcon.appiconset/` (`Contents.json`, `AppIcon-1024.png`, optional `-dark`/`-tinted`), `LaunchScreen.storyboard`, `SplashBackground.colorset/Contents.json`, optional `SplashLogo.imageset/` | `1024x1024` master PNGs from `icons.source` (plus `icons.ios_dark`, `icons.ios_tinted`) |
| `android` | `res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/ic_launcher.png`, adaptive foreground/monochrome, `res/mipmap-anydpi-v26/ic_launcher.xml`, night variants, `res/values/styles_splash.xml`, `res/values-night/styles_splash.xml`, optional `res/drawable/splash_icon.png` | Launcher `48, 72, 96, 144, 192` px; foreground `108, 162, 216, 324, 432` px |

For macOS DMG backgrounds, `zroship dmg` accepts `dmg.background` in `zroship.json` (defaults: `window_width: 600`, `window_height: 380`, `icon_size: 120`, `app_pos: [165, 190]`, `apps_pos: [435, 190]`). Supply a PNG at `window_width * 2` by `window_height * 2` and 144 DPI (`pHYs` = `5669` px/m). Keep it light behind icon labels because Finder draws DMG icon names in black even in Dark Mode, and keep edges white to avoid seams.

Verify dimensions and DPI on macOS before shipping:

```sh
sips -g pixelWidth -g pixelHeight -g dpiWidth -g dpiHeight "$OUT/dmg-bg.png"
file "$OUT/assets/macos/AppIcon.icns" "$OUT/assets/windows/"*.ico "$OUT/assets/ios/AppIcon.appiconset/"*.png
```

Preview packaging without building or signing certificates:

```sh
zroship dmg --config zroship.json --app path/to/App.app --out "$OUT/App.dmg" --ad-hoc --dry-run
zroship pack --config zroship.json --platform macos --arch arm64 --ad-hoc --dry-run
```

## 5. Hand off backgrounds to `zroship pack macos`

`zroship` builds macOS `.pkg` installers separately from `zroship dmg`. It reads a JSON config matching `MacInstaller`:

```json
{
  "app": "dist/MyApp.app",
  "title": "My App",
  "identifier": "com.example.myapp",
  "version": "1.0.0",
  "background": "media/installer-light.png",
  "dark_background": "media/installer-dark.png"
}
```

Run:

```sh
zroship pack macos installer.json -o dist/MyApp.pkg
```

Rules enforced by `ship_pack.build_macos`:

- `app` must be an existing directory ending in `.app`.
- `title` must be non-empty valid XML text. `identifier` and `version` must be non-empty without whitespace, slashes, or control characters.
- `background` (optional) must be a regular file with a valid basename.
- `dark_background` (optional) requires `background`. When distinct from `background`, it is staged as `dark-<basename>` in installer resources. When omitted or identical, `<background-darkAqua>` reuses `background`.
- Generated `distribution.xml` emits `<background file="..." alignment="bottomleft" scaling="proportional"/>` and `<background-darkAqua file="..." alignment="bottomleft" scaling="proportional"/>`.
- Output must end in `.pkg`, must not already exist, and must lie outside the `.app` bundle.

## Traps

| Trap | Rule |
| --- | --- |
| Reusing dark `.pkg` art as `dmg.background` | Finder draws DMG icon labels in black in Dark Mode too. Use light-under-labels PNG for DMG and pass dark art only to `zroship` `dark_background` |
| Setting `dark_background` without `background` | `zroship pack macos` rejects it. Always set both, or omit `dark_background` |
| Expecting `zrowui shot` theme or locale flags | `zrowui shot` has no `--theme`, `--scheme`, `--locale`, or `--scale`. Drive theme, `text_scale`, `right_to_left`, and locale fixtures through `AppSession` or `PhoneStage` |
| Overwriting an existing `.pkg` | `zroship pack macos` refuses existing outputs and paths inside the `.app` bundle |
| Missing `zrowui` or `zroship` on `PATH` | Build or locate the binaries in your toolchain checkout before running matrix or pack scripts |
| Using GIF to judge colors | GIF is 256 colors. Inspect shipping color and contrast from PNG renders |
