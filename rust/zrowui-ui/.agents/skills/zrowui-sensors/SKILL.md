---
name: zrowui-sensors
description: How a phone is held and moved, its compass, and the steps of the person, for a zrowui app in Blood. Covers HostAsk.WatchMotion and its readings (pitch, roll, yaw, gravity, push, spin, heading) with one convention on iOS and Android, WatchSteps, CountSteps, the use "motion" in zrowui.pack.json, and a made-up movement in the simulator. Use for a level, a tilt or shake control, a compass or a step count. For the place on the earth see zrowui-abilities, for animation zrowui-motion.
---

# Motion and steps

```json
"uses": { "motion": "Counts your steps while an agent works." }
```

Both parts need this key. Only the steps bring up a question (`Permission.Motion`); how the phone is held needs no permission. Ask `desk.can(.Motion)` and `desk.can(.Steps)` one by one: a device may have either.

## How it is held

```blood
fn opened(mut desk: zrowui_host.Desk) { let _ = desk.ask(.WatchMotion { hz: 60u32 }) }     // `Done`, then readings
fn left(mut desk: zrowui_host.Desk) { let _ = desk.ask(.StopMotion) }                      // `Done`, and none after it

fn system(mut s: State, move e: zrowui_host.SystemEvent, mut _desk: zrowui_host.Desk) {
    match e {
        // A bubble goes against gravity. The screen counts `y` down, the axes count it up.
        .Motion { now } => { s.bubble_x = 0.0f32 - now.gravity.x * 80.0f32; s.bubble_y = now.gravity.y * 80.0f32 },
        _ => {},
    }
}
```

| Field of `MotionReading` | What it is |
| --- | --- |
| `gravity` | where down is, 1 g long: `(0, 0, -1)` on the table, `(0, -1, 0)` upright. The best one for a level: it never jumps |
| `pitch` | upper edge lifted: 0 lying, π/2 upright |
| `roll` | right edge down, -π/2 to π/2, lying or upright: a steering wheel |
| `yaw` | turned around the line upwards, against the clock. 0 is anywhere: use differences |
| `push` | how the hand speeds it up, in g without gravity. A shake is its length over about 1.5 |
| `spin` | radians a second around each axis, by the right hand |
| `heading` | `Option`: degrees from magnetic north, clockwise. `.None` without a compass |
| `at_ms` | a clock for differences, not the time of day |

- `x` is to the right of the screen, `y` up, `z` out of it. The axes turn with the screen, so nothing is to be done for landscape. A game that is steered by tilting keeps one orientation (`mobile.orientations`, which large Android screens ignore), or its screen turns away under the hand.
- `hz` is 1 to 100 and a limit, not a promise. 60 is enough for what is drawn, 10 for "which way up". Each reading builds the view again.
- A slow app finds only the newest reading. Do not add up `push` or `spin` over readings without `at_ms`: some are missing.
- It rests while the app is off the screen and goes on by itself. Stop it when the page is left: it costs power.
- A second `WatchMotion` replaces the first, also to change `hz`.
- Near magnets and in a car `heading` is wrong by tens of degrees. Neither system says how sure it is through here.

## Steps

```blood
let id = desk.ask(.WatchSteps)                                                   // `Done` once allowed, `Denied` after a no
.Steps { count } => s.steps = count,                                             // SystemEvent: all since then, not since the last one
let _ = desk.ask(.CountSteps { from_ms: desk.unix_ms - 86_400_000i64, until_ms: desk.unix_ms })   // `Steps { count }`
let _ = desk.ask(.StopSteps)
```

- The first event comes with the first steps, some seconds late, so show 0 after `Done`.
- Steps taken while the app is off the screen are in the first event after it is back, as long as the system has not ended the app. Keep what matters: a new `WatchSteps` begins at 0.
- `CountSteps` is only on iOS, for the last seven days. Android answers `Unavailable` and brings up no question.
- `Cancelled` means that `StopSteps` or a second `WatchSteps` came while the question was still on the screen.

## Try it without a phone

| | |
| --- | --- |
| iOS simulator | has none of it. `SIMCTL_CHILD_ZROWUI_TEST_MOTION=1 xcrun simctl launch <udid> <app>` gives a movement that is always the same and two steps a second, with the real question; `xcrun simctl privacy <udid> grant motion <app>` answers it (iOS ends the app). `axe rotate left` turns the screen |
| Android emulator | `adb emu sensor set acceleration 0:9.81:0` stands it upright, `0:0:9.81` lays it down; `adb emu sensor set magnetic-field 0:22:-43` is north ahead of a lying one. Give it a second to settle. It has no step counter |
| Test | `phone.tell(.Motion { now: reading })`, and with `PretendHost` `phone.will(.Steps, .Steps { count: 412u32 })` for `CountSteps` (`WatchSteps` gets the same answer) |

Android has motion only on a phone with a gyroscope; cheap ones have none.

`app/phone_demo/motion.blood` is a level with north on its rim, and the steps.
