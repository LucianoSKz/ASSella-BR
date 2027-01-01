---
name: zrowui
description: Start here to write a native interface in pure Blood with pkg/zrowui_ui. Covers the View/update/AppSession model, view builders, events, the window host, hot reload, the EngineContext escape hatch, and the smallest app that runs. For how things look see zrowui-style, for scrolling, keys and drags zrowui-input, for motion zrowui-motion, for long or slow lists zrowui-lists, for slow work beside the main thread zrowui-lane.
---

# zrowui (Pure Blood Native UI)

Use `pkg/zrowui_ui` (`zrowui_ui`) for declarative Elm/TEA native UI applications in pure Blood — zero JavaScript/TypeScript, zero Bun/Node runtime, zero wire encoding. Drop down to `zrowui_engine.EngineContext` directly whenever you need retained-mode mutations or custom headless tooling.

## Which skill next

| Task | Skill |
| --- | --- |
| Layout, colors, themes, ready-made components | `zrowui-style` |
| Scrolling, pointer, keys, drag, menus, tooltips | `zrowui-input` |
| Things that glide, fade, open and close | `zrowui-motion` |
| Long lists, streams, views that are built too often | `zrowui-lists` |
| Shaders of your own, on every system | `zrowui-shaders` |
| Files, network, processes, anything that waits | `zrowui-lane`: nothing on the main thread may wait |
| Passwords, tokens and keys in the store of the system | `zrowui-secrets` |
| Sounds and haptics of controls | `zrowui-feel` |
| Tray icon, its window, badges on the icons | `zrowui-tray` |
| Camera, microphone, location, photos, notices of a phone, and permissions | `zrowui-abilities` |
| Tilt, turns, compass and steps of a phone | `zrowui-sensors` |
| People of the address book | `zrowui-contacts` |
| Events of the calendar | `zrowui-calendar` |
| Bluetooth devices near the phone | `zrowui-bluetooth` |
| NFC tags | `zrowui-nfc` |
| Live activities, the Dynamic Island, widgets, and their buttons | `zrowui-glance` |
| Desktop packaging, installers, signed releases, updates (external, e.g. Zroship) | `zrowui-release` |
| Cut a tagged release of the zrowui library (version bump, UPGRADE.txt) | `zrowui-lib-release` |
| An app on a phone: pages, sheets, keyboard, large text | `zrowui-phone` |
| Look at it and test it without a window | `zrowui-ui-testing` |
| Is it fast; it jerks, freezes or shows something old | `zrowui-measure`; `zrowui-diagnose` |

## Architecture

```
View<Msg> (flat arena) -> Reconciler<Msg> (keyed diff) -> EngineContext -> Metal / D3D12 / Vulkan GPU
```

- **Declarative, zero stored closures**: Blood closures are second-class, so events bind tagged `Msg` values (`on_click(.Increment)`).
- **Contiguous arena**: `View<Msg>` stores `nodes: Vec<ViewNode<Msg>>` + `children: Vec<u32>` for cache-friendly, non-recursive reconciliation.
- **Native windowing + headless parity**: the exact same `view_fn`/`update_fn` runs inside `run` (a real window on every system via `zrowui_host`: an `NSWindow` with a `CAMetalLayer`, a Wayland window with Vulkan, a Win32 window with D3D12) and headless `AppSession` (`step_frame`, `click_test_id`, `render_png`, `save_png`).
- **Prebuilt GPU shaders & media codecs**: Metal embeds prebuilt `.metallib` (`ZRMTLLB\0` + 23 builtin effects); the builtin effects are written once in `pkg/gpu_metal/c/shaders/builtin_effects/*.metal`, and `tools/gen_builtin_effects.py`, then `tools/gen_spv_shaders_c.py` and `tools/gen_hlsl_shaders_c.py` make the Vulkan and D3D12 ones from them (only those that do not read the content of their node: no backend draws the others yet); D3D12 embeds DXBC of all its shaders beside their SM 5.1 HLSL (after a change of a shader `tools/windows/dxbc.c` makes the bytecode again on Windows, and HLSL without bytecode goes through the inbox `d3dcompiler_47.dll`), with a WARP fallback for headless work; Vulkan supports Linux, Android, and Windows (`vulkan-1.dll` + `VK_KHR_win32_surface`) with full image batches + FX6a; `pkg/image` supports PNG, multi-frame APNG, and Animated WebP.
- **Live effects**: `View.with_live_effect(LiveEffect.new(name, words).clocked(..).eased(word, ms).following(word, rate).running(word).with_pointer(word, rate))` runs a shader whose uniforms ease, add up over time (`running`: a speed that may change without a leap), follow the pointer (x, y, presence, stir) or run on a clock inside the frame, with no rebuild of the view and no motion under Reduce Motion.
- **Shaders of the application**: one `.glsl` file, compiled for every system by `zrowui shaders`, then `sess.register_built_shader(name_shader())` and `LiveEffect.new("name", words)`: skill `zrowui-shaders`. For frames that go to a file `sess.engine.take_whole_pictures(bytes)` uploads every picture with its frame; a window spreads large ones over several.

## Flat `View<Msg>` Arena Builders

- **Containers**: `col<Msg>(style, children)`, `row<Msg>(style, children)`, `box_view<Msg>(style, children)`, `spacer<Msg>(grow)`, `divider<Msg>(color, thickness)`
- **Text & Controls**: `text<Msg>(content, style)`, `raw_text_node<Msg>(content)`, `badge<Msg>(label, style)`, `button<Msg>(label, style, on_click)`, `text_input<Msg>(input_id, value, placeholder, style)`
- **Scrolling, Virtualization & Overlays**: `scroll_area<Msg>(style, children)` and `scroll_area_x` (the engine scrolls them; `scroll_view<Msg>(style, offset_y, children)` only for an offset the app has to own), `virtual_list_of` (`zrowui-lists`), `virtual_list<Msg>(style, total_items, row_height, scroll_offset_y, visible_children)`, `VirtualGridState` + `virtual_grid_view` + `sess.virtual_grid_sync`, `modal<Msg>(open, backdrop_style, dialog_style, content)`
- **Terminal**: `terminal_view<Msg>(cols, rows, lines, container_style, fg, font_size)` (low-level lines view) or `TerminalPane` (backed by `zrowui_terminal` / `pkg/vt`)
- **View JSON (Hot-Reload)**: `view_json_encode<Msg>(title, tree) -> str`, `view_json_decode<Msg>(json_str) -> View<Msg> fails { std.json.Bad }`, `view_from_json_doc<Msg>(doc)`
- **Modifiers**: `.with_key(k)`, `.with_key_id(id)` (zero-alloc `u64` sibling key), `.with_test_id(id)`, `.with_id(id)` (sets both `key` and `test_id`), `.with_style(s)`, `.merge_style(s)`, `.with_background_gradient(from, to, stops)` (2..=32 stops stored sparsely; `Style.background_gradient` holds up to 4 inline), `.with_text(t)`, `.with_children(cs)`, `.child(c)`, `.with_underlay(u)`, `.with_ax_label(label)`, `.with_ax_role(role)`, `.with_clickable(on)`, `.with_focusable(on)`, `.with_disabled(d)`, `.with_input_id(id)`, `.with_placeholder(p)`, `.with_secure(on)`, `.with_scroll_offset(x, y)`, `.when(state, style)`, `.map(f)` and `.map_env(env, f)` (move a child's messages into the parent's type, including non-`Copy` `Msg`)
- **Event bindings**: `.on_click(msg)`, `.on_press_down(msg)`, `.on_press_up(msg)`, `.on_hover(msg)`, `.on_hover_end(msg)`, `.on_focus(msg)`, `.on_blur(msg)`, `.on_text_change(input_id, msg)`, `.on_key(chord, msg)`, `.on_key_down(msg)`, `.on_scroll(msg)`, `.on_context_menu(msg)`; the rest and who hears them first in `zrowui-input`
- **Behaviours**: `.autofocus()`, `.on_dismiss(msg)` (press outside or Escape, topmost layer), `.on_submit(msg)`, `.tooltip(text, placement)` + `sess.set_tooltip_look(look)`, `.tooltip_when_cut(placement)` (the whole text, only while an ellipsis cuts it), `.roving(axis)`, `.follow_end()`, `.keep_in_view(on)`, `.wheel_sideways()`, `.multiline(max_height, enter)`, `.on_change(msg)`, `.read_only(on)`, `.draggable(kind, data)`, `.drop_target(kind)`, `.on_drag_start/move/end(msg)`, `.on_drag_over/leave(msg)`, `.on_drop(msg)`

## `AppSession<Msg>` & Native macOS Host

- `AppConfig.default_with(title, width, height) -> AppConfig` (chain `.with_integrated_titlebar(height)` on desktop so the view extends under transparent window controls; read `screen.caption` for button insets and set `Style.window_drag(true)` on drag regions)
- `AppSession.new<Msg>(config)` / `AppSession.new_with_text<Msg>(config, move tc)` (always `defer sess.close()`)
- `sess.mount(move view)` — reconciles `View<Msg>` into `EngineContext`
- `sess.layout_only()` — runs layout without GPU draw
- `sess.step_frame() -> FrameReport` / `sess.step_frame_laid_out(laid_out) -> FrameReport` — layout + render + GPU submit (`frame_index`, `layout_ns`, `render_ns`, `encode_ns`, `gpu_ns`, `total_ns`)
- `sess.click_test_id(id)`, `sess.hover_test_id(id)`, `sess.click_at(x, y)`, `sess.hover_at(x, y)`, `sess.press_down_at(x, y)`, `sess.release_at(x, y)`, `sess.type_text(input_id, text)` — all return `Vec<Msg>`
- `sess.box_of_test_id(id) -> Option<[f32; 4]>`, `sess.scroll_content_offset(id) -> Option<(f32, f32)>`, `sess.has_active_modal_layer() -> bool`, `sess.pointer_feedback_stamp() -> u64`, `sess.set_reduced_motion(on)`, `sess.pixel_at(x, y) -> Color`, `sess.render_png() -> Vec<u8>`, `sess.save_png(path)`
- `diff_rgba_region(a, b, width, x0, y0, x1, y1, threshold) -> u64`
- **Service bundles**: `zrowui_ui.Headless` (offscreen tests/tools), `zrowui_ui.Native` (window host), `zrowui_ui.Desktop` (native windows + Feel audio/haptics + tray)
- **Runners**: `run<State, Msg>(config, move initial_state, view_fn, update_fn) -> i32`, `run_text` (delivers `text: str` to `update(mut state, move msg, move text)` for `text_input`), `run_events`, `run_jobs`, `run_with_worker` (1-line `Lane` + `HostWake`), `run_with_feel` (integrated `FeelPlayer`), `run_app`, `run_app_jobs`, `run_of` (optional `App.reset_kept(mut s)` for automatic `kept()` rebuild)
- **Several windows**: `impl Windows<Win, Msg>` says as data which windows there are, `run_windows<State, Win, Msg>(state) -> i32` shows them (macOS, Linux and Windows; a phone opens the first one), and `WindowStage` plays the same app in a test. `Windows.tray` is the icon in the menu bar, see the skill `zrowui-tray`. A whole app: `app/notes_demo`
- Cross-platform desktop primitives in `zrowui_ui`: `desktop_win_*`, `desktop_caption_insets`, `DesktopClipboard`, `desktop_appearance_read`, `desktop_os_*`, `desktop_primary_modifier` (`"Mod+..."` = Cmd on macOS, Ctrl on Windows/Linux), `DesktopLoopWake`. They run on macOS, Windows and Linux (Wayland); what Wayland leaves to the person answers `DESKTOP_WIN_UNAVAILABLE`, see the head of `pkg/zrowui_ui/desktop_linux.blood`. A function that opens windows needs `DesktopHostC`, or the bundle `Desktop`

## Menu bar

`Windows.menu` gives the menus of the app on macOS, from the state in every turn. "Quit" and "Window" with "Close Window" (Cmd+W) and "Minimize" are always there; do not name them:

```blood
fn menu(s: State) -> Vec<zrowui_ui.BarMenu<Msg>> {
    [zrowui_ui.BarMenu.new<Msg>("File", [zrowui_ui.MenuEntry.item<Msg>("New Note", .New).keys("Mod+N")]), zrowui_ui.BarMenu.edit<Msg>([])]
}
```

- A choice comes to `update` with the window in front as `from`; `.None` when none is. Test it with `WindowStage.menu_pick(label)`.
- `BarMenu.edit(more)` has Undo to Select All, which reach a control as their keys do, and also the fields of the panel that opens files. Without it Cmd+C still works in the app, not in that panel.
- A chord in the bar comes before `on_key` with the same chord. Do not name one twice.
- Windows and Linux show no bar and use no `keys`: give the windows a control and an `on_key` for what is in it. `zrowui_ui.run` has no menu of its own.

## Work beside the windows

`run_windows_jobs<State, Win, Msg, Job>(state, asks, lane)` is `run_windows` with workers, see `zrowui-lane`. `run_windows_with<State, Win, Msg, Rt>(state, mut rt, work)` calls `work(mut rt, mut state, mut desk, mut wakes) -> bool` once a turn on the main thread, for what an app holds beside its state; true means the state changed. It must not wait: name a `Watch` instead, in every turn as long as you want it. One window needs it as well: there is no `run` with watches

```blood
fn Shells.step(mut r: Shells, mut s: State, mut wakes: zrowui_ui.Watches) -> bool {
    let some = wakes.ready(.Readable(r.fd))
    if some { r.read(mut s) }                              // until it would block; at its end set r.ended
    if !r.ended { wakes.watch(.Readable(r.fd)) }           // not named = let go
    if wakes.ready(.Exit(r.pid)) { r.reap(mut s); return true }   // told once; reap it yourself with waitpid
    if !r.reaped { wakes.watch(.Exit(r.pid)) }
    some
}
```

Call `wakes.forget(.Readable(fd))` before you close a descriptor that is still named: its number may come again for another file. 64 watches at once. On Windows `Readable` takes a handle that can be waited for, which a pipe is not.

## Native <100ms Hot-Reload (`HotReloader`)

`HotReloader` watches a compiled cdylib (`std.sys.Fs.lstat`), copies updates to a versioned staging path (`zrowui_hot_v<gen>.dylib`) so macOS `dyld` loads the new image, verifies `zrowui_hot_abi_version() == HOT_RELOAD_ABI_VERSION` (`1`), swaps handles, preserves `@derive(std.Json)` app state across reloads, and invokes `zrowui_hot_view_render`:

```blood
let cfg = zrowui_ui.HotReloadConfig.default_for("build/libmy_view.dylib", ".scriptc/tmp/hot")
let reloader = zrowui_ui.HotReloader.new(cfg)
defer reloader.close()
reloader.load_now()?
let (reloaded, next_state, view_json) = reloader.reload_if_changed<AppState>(state)?
```

## Direct `EngineContext` Escape Hatch

When writing custom tools or direct retained-mode trees, use `zrowui_engine.EngineContext`:

1. `let e = zrowui_engine.EngineContext.new()` (always `defer e.close()`)
2. `let tc = zrowui_ai_harness.make_default_text_ctx()?` then `e.set_text_context(move tc)`
3. `e.create_window(w, h)?`, `e.create_view()`, `e.create_text("hello")`, `e.append_child(parent, child)`
4. `e.set_flex_direction`, `e.set_size_px`, `e.set_padding`, `e.set_gap`, `e.set_bg`, `e.set_radius`, `e.set_border`, `e.set_opacity`, `e.set_clip`, `e.set_font_size`, `e.set_text_color`, `e.set_clickable`, `e.set_semantics`
5. `e.layout_and_render_frame(win, w_px, h_px, scale, clear, mut out_rgba)?`

## Minimal Runnable Counter App

`app/hello_demo` is a whole app in 34 lines, with its manifest.

```blood
namespace my_counter

@derive(std.Json, Eq, Show)
pub struct CounterState {
    pub count: i64
}

@derive(Copy, Eq, Show)
pub enum CounterMsg {
    Increment,
    Decrement,
    Reset,
}

pub fn update_counter(mut state: CounterState, move msg: CounterMsg) {
    match msg {
        .Increment => { state.count += 1i64 }
        .Decrement => { state.count -= 1i64 }
        .Reset => { state.count = 0i64 }
    }
}

pub fn view_counter(state: CounterState) -> zrowui_ui.View<CounterMsg> {
    let th = zrowui_ui.Theme.dark()
    zrowui_ui.col<CounterMsg>(
        zrowui_ui.Style.new()
            .flex_grow(1.0f32)
            .padding(24.0f32)
            .gap(16.0f32)
            .align_items(.Center)
            .justify_content(.Center)
            .background_color(th.bg_canvas),
        [
            zrowui_ui.text<CounterMsg>(
                "${state.count}",
                zrowui_ui.Style.new().font_size(40.0f32).bold().color(th.text_primary),
            ).with_key("count-val").with_test_id("count-val"),
            zrowui_ui.row<CounterMsg>(
                zrowui_ui.Style.new().gap(10.0f32),
                [
                    zrowui_ui.secondary_button<CounterMsg>(th, "-1", .Decrement).with_key("dec").with_test_id("btn-dec"),
                    zrowui_ui.primary_button<CounterMsg>(th, "+1", .Increment).with_key("inc").with_test_id("btn-inc"),
                    zrowui_ui.danger_button<CounterMsg>(th, "Reset", .Reset).with_key("rst").with_test_id("btn-reset"),
                ],
            ).with_key("controls"),
        ],
    ).with_key("root")
}

pub fn main() -> u8 {
    provide {
        zrowui_ui.Native,
        std.sys.Host,
    } {
        let cfg = zrowui_ui.AppConfig.default_with("Counter", 480u32, 320u32)
        let rc = zrowui_ui.run<CounterState, CounterMsg>(
            cfg,
            CounterState { count: 0i64 },
            view_counter,
            update_counter,
        )
        if rc == 0i32 { 0u8 } else { 1u8 }
    }
}
```

## Blood Quick Card

- `namespace foo` per file; NO imports (use full `pkg_name.sym` / `std.*` paths).
- Comments: `//` and `///` ONLY (`/* */` fails to parse). Omit trailing `;`.
- `let x = 0` is mutable by default (`let mut` is rejected).
- Parameters borrow by default; `mut x: T` for exclusive borrow, `move x: T` for ownership.
- `@derive(Copy, Eq, Ord, Hash, Show, Default)` — never derive `Clone` (`.clone()` is automatic). Do not put `Copy` on structs holding `str`/`Vec`/`Map`.
- NO `as` casts — use `.to_u8()`, `.to_u32()`, `.to_u64()`, `.to_i32()`, `.to_i64()`, `.to_f32()`, `.to_f64()`, `std.f32.to_bits(x)`.
- Arithmetic checks overflow in all modes; annotate hash/bit/pixel helpers with `@overflow(wrap)`.
- Option/Result variants: `.Some(v)`, `.None`, `.Ok(v)`, `.Err(e)`, `if x is .Some(v) { ... }`.
- Zero-clone reads: `v[i]`, `v.get_view(i)`, `m.get_view(k)`.
- Never mutate payloads inside `Vec<Option<Struct>>` via `get_view` — use flat `Vec<Struct>` + presence index/bitset.
- Always qualify generic trait calls: `Trait.method(mut x, ...)`.
- Never name production files `*_spec.blood` (excluded on `blood build`).
- Always `defer sess.close()` / `defer e.close()` / `defer reloader.close()` on `linear struct` handles.
- Verify with `blood check app/<app>/` and `blood test pkg/<pkg>/`.
- Scaffold pure-Blood Extension ABI `1.5` plugins with `zrowui ext-init --name <name> --out-dir <DIR>` and generate TS/C11 bindings with `zrowui ext-codegen --manifest <DIR> --out-dir <GEN> --target ts|c|all`.
