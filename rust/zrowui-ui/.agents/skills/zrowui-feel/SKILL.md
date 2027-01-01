---
name: zrowui-feel
description: Sounds and haptics of a zrowui interface in Blood. Covers which control sounds like what, silencing or changing a cue, volume levels and the trackpad. Use when an app should be heard or felt, or a click sounds wrong. For the sound of a video see zrowui-film-sound.
---

# Sound and haptics

On the desktop every control is heard and felt without a word at the call site; the cue comes from its role, its state and the gesture.

On a phone (`run_app`, `run_app_jobs`, `run_of`) controls make no sound, and these are felt by themselves, at most one a turn:

| What the finger does | Felt as |
|---|---|
| a `switch`, `checkBox` or `toggleButton` goes over | `Level` |
| another `tab`, `radio` or `option` | `Selection` |
| a `slider` under the finger says something new, at most 12 times a second | `Selection` |
| a long press opens a menu, takes a word or lifts what can be dragged | `Medium` |
| a sheet or a list is pulled so far that letting go does something | `Light` |

- A plain button is not felt. Say how something ended with `desk.haptic(.Success)`, `.Warning` or `.Error`; it comes in place of the control's own in that turn.
- A slider needs its value in the label, which a screen reader needs too: `.with_role("slider").with_ax_label("Volume, $n %")`.
- `desk.feels_controls = false` (in `start`, or from a switch in your settings) turns off the table, not `desk.haptic`. `.with_cue(zrowui_ui.CUE_NONE)` silences one control. The person's setting in the system stands above both.
- **No meaning in the strength of a tap.** On the one Android phone tried, `Select`, `Light`, `Medium` and `Heavy` felt the same in the hand; only `Success`, `Warning` and `Error` could be told apart. Use those three for meaning, and always show it too.
- `PhoneStage.felt` holds what was felt, once `screen.caps` has `.Haptics`.

For standard apps, use `zrowui_ui.run_with_feel` inside `provide { zrowui_ui.Desktop, std.sys.Host }`: it enables `sess.set_feel(true)`, plays cues after input and mount, and warms recordings on idle turns.

With a custom `AppSession` loop:

```blood
// Inside `provide { zrowui_ui.Desktop, std.sys.Host }` (or `MacosC`, `Win32C`, `HapticsC`):
sess.set_feel(true)
let player = zrowui_ui.FeelPlayer.new()
defer player.close()
// each turn, after `next_delivery` ran dry and again after `mount`:
let _ = player.play(sess.take_cues().view_of(), now_ms, zrowui_ui.FeelLevel.full(), sess.cue_side())
let _ = player.warm(1u32)                        // in idle turns: makes one more recording
```

- `view.with_cue("copied")` on a control replaces the cue of its click; on a page, palette or card it is heard when that appears (give it a key that changes). `CUE_NONE` is silence.
- `FeelLevel { volume, sounds, haptics, notices }`: `zrowui_feel.Amount` `.Off`, `.Minimal` (only what changes something), `.More`.
- `zrowui_haptics.perform(.Selection)` works on every target: trackpad on macOS, UIKit generators on iOS, the motor of an Android phone in an app of `zrowui run` or `pack`, `set_performer_fn(fn)` (or raw `set_performer(addr)`) elsewhere, otherwise nothing. `device()` says which.
- A click alone rings on; a row of clicks is short and soft (`Mixer.pace`), for the ear and the finger alike.
