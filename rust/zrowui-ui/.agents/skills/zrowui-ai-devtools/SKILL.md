---
name: zrowui-ai-devtools
description: Reference of zrowui beyond pictures. Use for Blood-to-TypeScript/C/shader codegen, Extension ABI plugin scaffolding and bindings, and installing the skills and llms.txt. To test or look at an interface use zrowui-ui-testing; to benchmark one zrowui-measure; to record a video use zrowui-film.
---

# zrowui-ai-devtools (`zrowui`)

Standalone native Blood CLI: no window, no Screen Recording permission, no Bun or Node.
GPU subcommands accept `--gpu auto|metal|vulkan|d3d12` (Metal on Apple Silicon, D3D12 on Windows, Vulkan on Linux/Windows).

`shot`, `record`, `audit`, `diff` and `replay` are explained in the `zrowui-ui-testing` skill; their flags are in the table below.

## `.zrepro` bundles

`zrowui_ai_harness.ReproBundle` (`@derive(std.Json)`): `{ version, seed, width, height, scale, fps, scene_name, events: StepEvent[] }`.
Events: `pointer_move`, `pointer_down`, `pointer_up`, `scroll`, `key_down`, `text_input`, `set_text`, `set_bg`, `set_opacity`, `set_size`.

## Benchmark of the built-in scenes (`bench`)

For a check of the engine itself. For your own component use the `zrowui-measure` skill.

```sh
zrowui bench --suite all --rounds 10 --warmups 2 --width 400 --height 300 --json curr.json --gpu auto
zrowui bench --suite all --rounds 10 --json curr.json --compare base.json
```

`--compare` prints per-scene regression/improvement deltas (`total_delta_pct`, etc.).

## Single Source of Truth Codegen (`codegen`)

Emit all 8 host/C/shader bindings directly from `zrowui_abi` + `zrowui_vulkan_gen`:

```sh
zrowui codegen --out-dir ./generated
```

Emits: `abi.gen.ts`, `key-codes.gen.ts`, `style-values.gen.ts`, `ext-abi.gen.ts`, `zrowui_ext.h` (C11 with `_Static_assert`), `inst.gen.glsl`, `shader_layout.metal`, `shader_layout.wgsl`.

## Precompiled Shaders vs Runtime Compilation

When startup latency or first-frame p99 matters, prefer built-in effects / precompiled shader libraries (Metal `.metallib`, D3D12 DXBC, Vulkan SPIR-V) over runtime `register_shader_body` / `newLibraryWithSource` on the main thread. Custom runtime MSL/HLSL/GLSL compiles on first use; register and warm custom shaders early, and animate uniforms via `LiveEffect` words instead of recompiling per frame.

## Blood Plugin / Extension SDK (`ext-init` & `ext-codegen`)

Scaffold a pure-Blood Extension ABI `1.5` (`EXT_ABI_HASH = 0x0f18d535`) plugin package and generate modular TypeScript (Bun + Solid) and C11 bindings (`--target ts|c|all`; Blisk AOT target intentionally omitted for now):

```sh
zrowui ext-init --name zrow-editor --out-dir ./zrow-editor
zrowui ext-codegen --manifest ./zrow-editor --out-dir ./zrow-editor/gen --target all
cc -std=c11 -Wall -Wextra -Werror -x c -fsyntax-only ./zrow-editor/gen/zrow_editor_ext.h
bun build ./zrow-editor/gen/zrow_editor.gen.ts --target=bun --outdir=/tmp/zrow-editor-bun
```

- `ext-init` writes `package.blood`, `zrowui-ext.json` (rich editor schema when `--name` contains `editor`), and `plugin.blood` (ABI `1.5` metadata + `zrowui_ui.View<Msg>` wrapper + `zrowui_ext_entry` stub).
- `ext-codegen --manifest <file-or-dir>` accepts a manifest JSON file or a plugin directory (auto-scanning `@export("...")` symbols from `.blood` files if `exports` is empty).
- `--target ts` emits `<snake_name>.gen.ts` (`DataView` binary codecs, `EventRing` decoder, `load<Pascal>`, `register<Pascal>`, `create<Pascal>Component`, `<Pascal>`).
- `--target c` emits `<snake_name>_ext.h` (enums, aligned C11 structs, `_Static_assert`, `zrowui_ext_entry`).

## Docs & Skills Installer

```sh
zrowui install-skills [--dir .] [--llms]   # .agents/skills, and links to it in .claude/skills; --dir ~ for all projects
zrowui llms [--full] [--out llms.txt]
```

## Built-in Scenes

- **Clean (8, used by `bench --suite all`)**: `counter`, `button_grid`, `text_input`, `scroll_list`, `virtual_list`, `flex_grid`, `modal`, `terminal`
- **Lint fixture (1)**: `audit_bad_demo` (triggers all 7 audit checks)

## All Subcommands & Flags

| Subcommand | Flags |
| --- | --- |
| `shot` | `--scene <name>` `--out <frame.png>` `[--json <dom.json>]` `[--width 400]` `[--height 300]` `[--fonts <dir>]` `[--gpu auto\|metal\|vulkan\|d3d12]` |
| `record` | `--scene <name>` `--frames <12>` `--fps <60>` `[--filmstrip <p>]` `[--y4m <p>]` `[--gif <p>]` `[--json <p>]` `[--width 400]` `[--height 300]` `[--fonts <dir>]` `[--gpu auto\|metal\|vulkan\|d3d12]` |
| `audit` | `--scene <name>` `[--json <audit.json>]` `[--width 400]` `[--height 300]` |
| `diff` | `--a <a.png>` `--b <b.png>` `--heatmap <diff.png>` `[--tolerance 0]` |
| `replay` | `--repro <file.zrepro>` `--frame <N>` `--out <frame.png>` `[--fonts <dir>]` `[--gpu auto\|metal\|vulkan\|d3d12]` |
| `bench` | `--suite <all\|name>` `--rounds <5>` `[--warmups 1]` `[--width 400]` `[--height 300]` `[--json <p>]` `[--compare <base.json>]` `[--fonts <dir>]` `[--gpu auto\|metal\|vulkan\|d3d12]` |
| `stalls` | `--log <stalls.log>`: what held the main thread, see the `zrowui-diagnose` skill |
| `codegen` | `--out-dir <DIR>` |
| `ext-init` | `--name <name>` `--out-dir <DIR>` `[--ext-id <id>]` |
| `ext-codegen` | `--manifest <path-or-dir>` `--out-dir <DIR>` `[--target ts\|c\|all]` `[--platform macos\|windows\|linux]` |
| `run` | `<ios\|android> [PACKAGE \| --config zrowui.pack.json] [--device <name\|id>] [--logs] [--release] [--headless] [--identity <cert> --provision <profile>] [--engine <dir>] [-- ARGS...]` |
| `pack` | `<ios\|android> [PACKAGE \| --config zrowui.pack.json] [--profile <name>] [--out <dir>] [--simulator] [--build-num <N>] [--engine <dir>]` (desktop packaging is external, e.g. Zroship) |
| `install-skills` | `[--dir .]` `[--llms]` |
| `llms` | `[--full]` `[--out <path>]` |

## Run & Verify

```sh
blood check pkg/ai_harness/ app/zrowui_cli/
blood test pkg/ai_harness/
blood run app/zrowui_cli -- shot --scene counter --out /tmp/counter.png --json /tmp/counter.json
```
