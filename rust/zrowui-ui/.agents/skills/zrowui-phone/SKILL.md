---
name: zrowui-phone
description: Interfaces for a phone or a tablet in Blood with zrowui. Covers the App trait and run_of, Screen with safe areas and the keyboard, page stacks with the way back, sheets, pull to refresh, larger system text, and PhoneStage, which taps, swipes, types, photographs and films such an app on the Mac without a simulator. Use when an app should run on iOS or Android, or a view has to fit 390 points. For styles see zrowui-style, for long lists zrowui-lists.
---

# An app on a phone

## The app

```blood
impl zrowui_ui.App<Msg> for State {
    fn start(mut s: State, mut desk: zrowui_host.Desk) { let _ = desk.after(1_000u32) }        // once, before the first view
    fn view(mut s: State, screen: zrowui_host.Screen) -> zrowui_ui.View<Msg> { ... }
    fn update(mut s: State, move msg: Msg, move ev: zrowui_ui.UiEvent, mut desk: zrowui_host.Desk) { ... }
    fn system(mut s: State, move e: zrowui_host.SystemEvent, mut desk: zrowui_host.Desk) { ... }   // alarms, answers of the system, life of the app
    fn settle(mut s: State, mut sess: zrowui_ui.AppSession<Msg>) -> bool { false }             // after layout; true: build once more
}

@export("zrowui_app_main")
pub fn app_main() -> i32 { provide { zrowui_ui.Native, std.sys.Host } { zrowui_ui.run_of<State, Msg>(config, State.new()) } }
```

- `desk` is all an app asks of the system: `after(ms)` for a timer (`forget(id)` stops it), `ask(HostAsk)`, `haptic(kind)` (switches, tabs, sliders and pulls are felt without it, see zrowui-feel), `now_ms` for differences, `unix_ms` for the time the person reads. Take the time from it, never from a clock, or the app cannot be filmed.
- A `virtual_list` has its `virtual_sync` in `settle`.
- Keep `app_main` in a package of its own beside a `zrowui.pack.json` (`app/phone_demo_mobile`), and the state and views in a library, so that the stage can load them.
- `zrowui run <ios|android> <package> --device <name> [--headless] [--logs] [--release]`. On iOS the name is that of a simulator or of an iPhone, which has to trust the Mac and to have Developer Mode on. The certificate and the profile are looked for; `--identity` and `--provision` name them. What is missing is said before the build.

## Layout

| For | Write |
| --- | --- |
| Pages over each other | `page_stack(screen, pages)`, a key on each, `.on_back(msg)` on all but the first. It is the swipe from the edge and the back button; the pages below stay mounted |
| A page | `page(screen, ground, head, body, foot)`: clear of the bar, the home indicator and the keyboard. The body gets `flex_grow(1)` and `min_height(0)`, the composer or the tabs are the foot |
| A sheet | `sheet(SheetLook, screen, id, content, on_close)`, written where it belongs and only while it is open. A list in it is a `scroll_area` with `flex_shrink(1)`; `sheet_room(screen)` is the height there is |
| Pull to refresh | `.on_refresh(busy, msg)` on the scroll area |
| By hand | `screen.safe`, `screen.keyboard`, `screen.bottom()` (the larger of the keyboard and the edge), `screen.narrow()` |

- `mobile.orientations` (`portrait`, `landscape`) in `zrowui.pack.json` holds on phones only. From Android 16 on, a screen of 600dp and more turns and resizes the app all the same, so its views have to work in both.
- What finishes a sheet with a field stands beside its title. Under the field, the keyboard and large text push it off the screen.
- A target is at least 44 points in both directions. Nothing may be reachable by hover or by a right click alone; a long press comes as `on_context_menu`.
- Every row takes `min_height`, never `height`: the person can set the text to 1.6 times its size and more.
- The engine scales the type by `App.text_scale`, which is that of the system. Return 1 from it if your tokens grow with `screen.text_scale` themselves, otherwise it is applied twice.
- The name in a row gets `.min_width(0).flex_shrink(1)` and `.max_lines(2).ellipsis()`; a word that is too long is broken then.
- A field is `text_field(id, ..)`, with `.multiline(...)` for more lines: the keyboard of the system writes only into a field of the engine, not into one that you draw.

## Drive it on the Mac

`PhoneStage` runs the same `App` with a clock of its own, a keyboard and a status bar that it draws:

```blood
provide { zrowui_ui.Native, std.sys.Host } {
    let p = zrowui_ui.PhoneStage.new<State, Msg>(State.new(), zrowui_host.Screen.phone(390.0f32, 844.0f32))?   // or 430 x 932, 375 x 667
    defer p.close()
    p.tap("session-7")?                      // also tap_at, hold, swipe, swipe_from, scroll_to, back, type_text, key
    p.wait(400u32)?                          // time of the app; rest() runs until nothing moves
    assert p.shows("page-back") && p.states[0].shown == "session-7"
    p.save("target/looks/session.png")?
}
```

- The helper that makes the stage of a test only returns it: a `?` after `new` in it leaves the linear value open.
- Change `p.desk.screen` with `show_on(screen)`: `scheme`, `text_scale`, `safe`, `more_contrast`.
- For a film set `p.film = .Frames` and give the program to `zrowui_film.Clip.of_program`; a second run with `.Track` prints `p.track()`, to which `p.note("caption", title, line)` adds rows. `p.chrome.finger = true` shows where it is touched.
- Look at each page dark and light, at 390 and 430, with `text_scale` 1.6 and with the keyboard up. Then once on a simulator: the real keyboard, the real safe areas and the speed are not on the stage.

## Seen before

| What you see | Why |
| --- | --- |
| A row overlaps the next one with large text | a `height` where `min_height` belongs, or the text is scaled twice |
| The composer hides behind the keyboard | it is in the body, not in the foot |
| Everything in a sheet is too light or too dark | the content was given the tokens of the page; make them for the ground of the sheet |
| A list in a sheet closes the sheet | it does not scroll: `flex_shrink(1)` and `min_height(0)` are missing |
| A tap in a test changes nothing | its target lies under the foot or off the screen: `scroll_to(list, id, true)` first |
