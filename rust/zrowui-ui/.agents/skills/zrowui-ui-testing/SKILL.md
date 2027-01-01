---
name: zrowui-ui-testing
description: Test and look at zrowui interfaces headless (no window, no screen recording). Use when changing a view, layout, animation or input, when asked for a screenshot, contact sheet or GIF of the UI, and for pixel diffs, accessibility audits and replay of a UI bug. For promo videos use zrowui-film.
---

# Testing an interface headless

`AppSession` runs the same view and update functions as the native window, on a fixed clock, and leaves RGBA in `sess.last_rgba`.
Never open a window or record the screen to check a view.

## Loop

1. Write the behaviour as a test: mount, act, assert on state and boxes.
2. Render a PNG and look at it. A passing test does not show a broken layout.
3. If it moves, render a contact sheet and read it frame by frame. One still never proves motion.
4. Fix, render again at the same size and time, compare.

Check narrow and wide widths, dark and light, and the empty, long and error states.

## Recipe

```blood
test "a view answers a press, and its pictures go to files" {
    provide { zrowui_ui.Headless, std.sys.Host } {
        let s = zrowui_ui.AppSession.new<Msg>(zrowui_ui.AppConfig.default_with("test", 200u32, 100u32))?
        defer s.close()
        s.set_time_ms(0u64)
        s.mount(view(state))
        let _ = s.step_frame()?

        for m in s.click_test_id("more") { update(mut state, m) }
        assert state.count == 1u32

        let frames: Vec<zrowui_ai_harness.FilmFrame> = []
        let gif = zrowui_ai_harness.GifAnimWriter.new(200u32, 100u32, 0u32)
        for i in 0u32..8u32 {
            s.set_time_ms(i.to_u64() * 33u64)
            s.mount(view(state))
            let _ = s.step_frame()?
            gif.push_rgba(s.last_rgba.view_of(), 3u32)
            frames.push(zrowui_ai_harness.FilmFrame { index: i, t_ms: i.to_u64() * 33u64, w: 200u32, h: 100u32, rgba: s.last_rgba.clone() })
        }
        s.save_png("last.png")?
        std.sys.Fs.write("sheet.png", zrowui_ai_harness.build_filmstrip_png(frames.view_of(), 4u32, 200u32, 100u32)?)?
        std.sys.Fs.write("moves.gif", gif.finish())?
    }
}
```

The same code runs in `pkg/film/film_tests.blood`. Write pictures to a temporary directory.

## What to use

| Need | Call |
|---|---|
| Press, hover, type | `click_test_id`, `hover_test_id`, `click_at`, `press_down_at`, `release_at`, `type_text`: they return messages, give them to `update` and mount again |
| Real keys, drag, wheel | `sess.feed(HostInput.key_press(..))`, `.pointer(..)`, `.wheel(..)`, `.text_insert(..)`, then `sess.next_delivery()` |
| Focus, selection, scroll | `sess.run(.Focus { id })`, `.SelectAll`, `.ScrollTo` |
| Where a thing is | `box_of_test_id(id)`: `[x, y, w, h]` in points, `.None` when it is not mounted |
| Cut text | `text_is_cut(id)` |
| A colour | `pixel_at(x, y)`, in pixels |
| What changed | `diff_rgba_region(a, b, width, x0, y0, x1, y1, threshold)` |
| Time | `set_time_ms`, `advance_time_ms` before `step_frame` |

## Which picture

- **PNG** (`save_png`): layout, type, colour.
- **Contact sheet** (`build_filmstrip_png`): motion, for you to read. 8 to 16 frames, large enough to read the text.
- **GIF** (`GifAnimWriter`): motion, for a person. 256 colours, so never judge colour by it.
- **mp4, webm**: for a plain UI recording of how a view looks or works, use the app's headless behaviour capture (`--behaviour <file> --film` or `--movie`) or `zrowui-film` in UI capture mode (window and pointer only, no title cards, captions, or music). Use promo mode in `zrowui-film` only when asked for a promo or release clip.

## Without writing a test

`zrowui` draws the built-in scenes (`counter`, `button_grid`, `text_input`, `scroll_list`, `virtual_list`, `flex_grid`, `modal`, `terminal`, `audit_bad_demo`):

```sh
zrowui shot   --scene counter --out frame.png --json dom.json
zrowui record --scene counter --frames 12 --fps 60 --filmstrip strip.png --gif out.gif
zrowui audit  --scene counter --json audit.json [--ignore text_overflow]  # exit 1 on errors
zrowui diff   --a base.png --b curr.png --heatmap diff.png           # changed_pixels, psnr_db, bbox
zrowui replay --repro bug.zrepro --frame 8 --out frame8.png          # the same bytes on every run
```

`audit` finds overlapping hit targets, zero-size or clipped controls, contrast below WCAG 2.1, missing labels, dialogs with nothing to focus, and overflowing text. Pass `--ignore <kind[,kind...]>` (or call `audit_scene_with_ignore` in Blood) to suppress intentional rules. It respects scroll offsets and live scroll axes when checking clipped controls, scopes overlap checks to an active modal, and skips overlaps across separate floating overlays.

## Traps

- After `update` nothing changes on screen until `mount` and `step_frame`.
- `set_time_ms` and `advance_time_ms` move the engine clock. For a delay the app owns, such as a hover card, run the app’s timer update at the same time before mounting. Check that the card is absent just before the delay and visible just after it.
- `click_test_id` on a missing id returns no messages and does not fail: assert the box first.
- `test_id` is for tests, `key` is for identity: a list without keys animates the wrong rows.
- Points are not pixels: with `config.scale = 2` boxes are in points, `pixel_at` and `last_rgba` in pixels.
- An animation needs frames between its start and its end. Do not jump the clock over it and call it checked.

Contrast audit uses style backgrounds, not pixels inside sibling vector paths. For text over diagrams, check the actual fill under the glyphs in a rendered frame before changing colors.
