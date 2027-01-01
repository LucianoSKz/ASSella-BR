---
name: zrowui-measure
description: Benchmark a zrowui component or a whole app in Blood with pkg/measure. Pass the component, made-up data of several sizes and scenarios, get the cost of a frame part by part (p50, p95, p99, instructions, allocations, memory), what grows with the data, and a comparison with an earlier run; also on iOS and Linux, and in the real window with missed frames and touch latency. Use to find out whether an interface is fast, to compare before and after a change, or to profile it. When something jerks, freezes, shows something old or needs fuzzing, start with zrowui-diagnose.
---

# Measure an interface

A program of a few lines: the component as the app has it, a function that makes data, scenarios. No window, no screen recording; frames are drawn by the GPU as in the app.

```blood
namespace my_bench

fn many_rows(n: u64) -> my_app.State { ... }                 // made-up data of size n

pub fn main() -> u8 {
    provide { zrowui_ui.Headless, zrowui_measure.ProcessCountersC, std.sys.Host } {
        let bench = zrowui_measure.Bench.start("my")
        bench.run(zrowui_measure.Subject.new("list", many_rows).sizes([100u64, 10_000u64]), my_app.view, my_app.update, [
            zrowui_measure.Scenario.new("scroll", [.Scroll { over: "rows", dx: 0.0f32, dy: 2_000.0f32, ms: 400u32 }]),
            zrowui_measure.Scenario.new("pick", [.Click("row-3"), .Rest]),
        ])
        bench.finish()
    }
}
```

`app/bench_demo` is a whole program with its `package.blood`.

```sh
blood build my_bench -o target/bench             # not --dev: its numbers say little
target/bench --out target/before
target/bench --against target/before             # exit 1 when something costs over 5 % more
target/bench --only list/100                     # also: --list, --rounds, --limit, --strict
target/bench --fuzz --fuzz-steps 60              # also: --fuzz-seed, --fuzz-full, --fuzz-no-audit, --fuzz-no-kept, --fuzz-no-identity, --fuzz-no-invariants, --fuzz-leak
```

## In the window, on a phone, on Linux

`run_shown` and `run_shown_with` are `run` and `run_with` for a program that provides `zrowui_ui.Native`. With `--window` they first play each scenario in the window with a finger, on the clock of the display.

```sh
zrowui bench ios app/my_bench_mobile --device "iPhone 17 Pro" --out target/phone -- --only list
zrowui bench android app/my_bench_mobile --out target/droid     # a device by cable, or an emulator
zrowui bench linux app/my_bench --out target/linux-run          # Linux arm64 in Docker, Vulkan in software
zrowui bench ios app/my_bench_mobile --against target/phone     # exit 1 when something is worse
```

- The phone needs a package of its own: `app/bench_demo_mobile` is one, with `Bench.on_device` and `finish_on_device`. The computer (`app/bench_demo`) has `Bench.start` and `finish`; both depend on a shared library package (`app/bench_demo_lib`, without `entry:`) that defines `measure(mut bench)`.
- `window` line: missed ticks (of the rate the display had then: `60 to 120 Hz` is a display that slowed down), ms of standing still in a second of movement (5 is good, 10 is bad), time from a touch to its picture.
- A simulator has the processor and GPU of the Mac and does not tell when a picture is seen. Speed comes from an iPhone only: `--device` as `xcrun devicectl list devices` names it. The certificate and the profile are looked for, as with `zrowui run`.
- Linux in a container and most phones with Android count no instructions. Reports then compare by the middle time, and only a fifth more counts as worse.
- `hot`: the device slowed itself down. Let it cool and measure again. Reports of two machines are not compared.
- `Hover` and `Resize` do nothing in the window: a finger does neither.

## Which `run`

| The component | Call |
| --- | --- |
| `view(state)` and `update(state, msg)` | `run` |
| has a virtual list or `kept` parts | `run_with(subject, look(state, full), hear, sync, scenarios)` |
| an app with its own loop | `run_app`: `take` hears `.Message`, `.Input` and once a turn `.Turn(ms)` |

For stateful UI fuzzing on the same subject, call `fuzz`, `fuzz_with`, or `fuzz_app`. See `zrowui-diagnose` for options, violations, and shrinking.

## Data and scenarios

- Two sizes, a small and a very large one: only then `grows` can be told.
- Window size and clear background: `.window(w, h)` and `.ground(color)` (default white).
- `subject.meanwhile("an agent reports", 40u32, fn)`: happens every 40 ms beside the steps, for streams. `fn(mut State, n)`, `n` counts.
- Steps go through the same input as a window: `Click`, `ClickAt`, `DoubleClick`, `Hover`, `HoverAt`, `HoverNeutral`, `PointerLeave`, `PointerCancel`, `PressDown`, `PressUpAt`, `Scroll`, `Drag`, `Key("Meta+K")`, `Type`, `Focus`, `Resize`, `Send(msg)`, `Beside`, `Wait(ms)`, `Rest`. Names are test ids. `HoverNeutral` moves to unoccupied window space (or leaves), `PointerLeave` sends `PointerExit`, and `Beside` runs a `Subject.beside` callback.
- Opt-in visual return contracts: `Scenario.expect_returns(["row-1"])`. Targeted suppression: `Scenario.suppress_diag(code, element_prefix)`.
- A caret or a spinner on screen: `.endless_motion()`. Meant to jump: `.may_jump(["toast-"])`.
- Data comes from the count alone: no clock, no random number, no file. `uneven` tells when it does not.

## Read it

- Columns are times and millions of instructions (`M`). Compare instructions: they hardly depend on what else the machine does. Times say whether a frame fits (8.3 ms at 120 Hz).
- `view` is your function, `mount` the comparison with what is there, `layout`, `draw`. `view` and `mount` grow: `zrowui-lists`. `layout` grows: rows out of sight are mounted. `input` grows: `update` walks over all data.
- The GPU column has the way back of the picture in it; the app does not pay that.
- Each report prints a `memory` line (`Memory`) with start, end, and peak footprint in MB, plus live nodes, view slots, and tree nodes.
- Findings begin with `!`; `zrowui-diagnose` says what to do about each.

## Where the instructions go

```sh
blood profile my_bench.main --sample --runs 1 --warmup 0 --limit 30 --folded target/stacks.txt -- --only list/10000/scroll --loop 8
```

The entry is the name of the function, not a path. `--loop` plays without measuring, so the profile has only your scenario. Fix the widest thing, measure with `--against`, keep the change only when it shows.
