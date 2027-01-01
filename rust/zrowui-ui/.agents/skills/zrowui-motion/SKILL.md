---
name: zrowui-motion
description: Motion in a zrowui interface in Blood. Covers transitions and springs, how a node enters and leaves, panels that open and close, a mark that glides from row to row, keyframes and stagger, and Reduce Motion. Use when something should glide, fade, collapse or loop, or when it jumps instead. For a jerk or a stop on the way see zrowui-diagnose, for scrolling and drags zrowui-input, for videos zrowui-film.
---

# Motion

The view says where things are; the engine moves them there, in its own frames. Do not keep a progress in the state, and do not build a view for every frame.

## Which one

| It should | Ask |
| --- | --- |
| Change color, size or place smoothly | `.with_transition(t)` |
| Give way when neighbours come, go or grow | `.with_layout_transition(t)` on those that move |
| Appear | `.with_transition(t).with_enter(EnterMotion.fade().from_offset(0.0f32, 8.0f32))` |
| Leave | `.with_exit(ExitMotion.fade(t).to_scale(0.96f32))`: it stays on screen until it is over |
| Open and close with its height | `.with_collapsible_motion(t)`, and `.clip(true)` in its style; what stands around follows |
| Come row after row in a panel that opens | `.with_enter(EnterMotion.fade().nested().after(stagger_delay(i, 40u32)))` |
| Glide from the old row to the new one | the same `.with_key` and one layer for the mark, or `.with_layout_id("mark")` when it is another node each time |
| Loop: a spinner, a pulse | `.with_keyframes(Keyframes.new(900u32).stop(..).repeat(..))` |
| Press at once, let go softly | `.with_press_transition(press, leave)` |

```blood
let t = zrowui_engine.Transition.spring(260u32, 0.0f32)
if s.open {
    kids.push(zrowui_ui.col<Msg>(zrowui_ui.Style.new().clip(true), rows(s)).with_key("body").with_collapsible_motion(t))
}
```

## Timing

- `Transition.spring(ms, bounce)`, `.spring_smooth()`, `.spring_snappy()`, `.ease_out(ms)`, `.bezier(ms, ..)`; `.after(ms)` waits.
- `.only(groups)` moves a part: `MOTION_LOOK` (colors, opacity, transform, radius, blur), `MOTION_LAYOUT` (place and size), `MOTION_POSITION`, `MOTION_COLORS`. A box whose place comes from a scroll or a drag gets `MOTION_LOOK`, or it trails behind the hand.
- Take the timings of the app from one place. An exit is shorter than an enter.

## Traps

- **It jumps**: no `with_key`, or the key changed: that is another node. Keys are ids, not indexes.
- **It enters again on each build**: the same.
- **It does not enter**: the enter needs a transition. A node that comes together with its parent does not play its own, unless `nested()`.
- **The text arrives after the box that closed**: put the motion on the box that holds the text, not on both.
- **It glides over half the window after a scroll**: the node was moved by the app; keep it in the scroll area.
- `Reduce Motion` is the engine's: things are there at once, fades stay. Do not ask for it in the view; a test sets it with `sess.set_reduced_motion(true)`.

## Check it

`zrowui-ui-testing` for a contact sheet of the frames; `zrowui-measure` and `zrowui-diagnose` find a stop, a jump and a step back by themselves.
