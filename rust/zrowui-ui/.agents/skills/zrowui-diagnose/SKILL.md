---
name: zrowui-diagnose
description: Find out why a zrowui interface in Blood jerks, stutters, freezes, shows stale styles or state after interactions, resolves the wrong anchor or focus target, builds too often, keeps drawing at rest or breaks under unexpected input. Covers non-mutating kept and virtual view checks, identity/anchor/focus audits, interaction lifecycle invariants, opt-in contracts, motion jerks, round-trip stateful UI fuzzing with automatic shrinking, and main-thread stalls. Use for a UI bug of this kind or before shipping a view. For frame timings and instructions see zrowui-measure, for pictures zrowui-ui-testing.
---

# Diagnose an interface

| What you see | Start with |
| --- | --- |
| Something old stays on screen after hover, click, collapse, or leave | kept views and `--fuzz` |
| Popover or focus lands on the wrong pane | identity and anchor checks (`--only kept` or `--fuzz`) |
| Hover, press, capture, or focus sticks after cancel, disable, or layout shift | interaction invariants (`--fuzz`) |
| Slow while a stream runs, warm at rest | kept views, then `zrowui-measure` |
| It jerks, jumps or stands still on its way | motion |
| The window freezes, the beach ball | stalls |

## Kept views and interaction state

Give the component mock data and either `happens` events or interactive scenarios (including `PointerLeave`, `HoverNeutral`, `HoverAt`, `PressDown`, `PressUpAt`, `PointerCancel`):

```blood
fn an_agent_reports(mut s: State, n: u64) { ... }            // n is 0, 1, 2

bench.run_with(
    zrowui_measure.Subject.new("side", busy_state).happens("nothing", nothing).happens("an agent reports", an_agent_reports),
    look, hear, sync, [
        zrowui_measure.Scenario.new("toggle", [.Hover("row-1"), .Click("row-1"), .Click("row-1"), .PointerLeave]).expect_returns(["row-1-title"]),
    ])
```

`target/bench --only kept` compares the live session read-only against `look(state, true)` without mounting the reference view into the live session. For multi-step scenarios it also runs a clean unprobed pass so cache resets inside `look(state, true)` cannot mask multi-step bugs.

- `stale-interaction-style` / `stale-kept-view` / `stale-state-rules` / `stale-handler` / `stale-missed-rebuild`: proven stale UI. Checks resolved and base styles (formatted as `#RRGGBB`), inactive `.when`/`.when_group` rules, `state_bits`, accessibility props, children (missing, extra, reordered), and missed rebuilds (`dirty == false`).
- Vector icons are compared by resource key, not a session handle. Change the key when the drawing changes. An explicit vector tint overrides style rules: for a hover tint, pass `.None` and set both colors with `Style.tint_color`.
- Add `.handler_tag(u64)` on a `View` to detect stale handler `Msg` payloads on `kept()` subtrees without requiring `Eq` on `Msg`.
- `incomplete-reference-view` (warning): `look(state, true)` emitted a `kept()` sentinel; call `invalidate_all()` on `VirtualListState` and `begin(true)` on `KeptParts` when `full == true`.
- `conflicting-hover-style` (warning): fires only when a node with both `on_hover` and `.when(.Hovered, ...)` mutates its own base style on a `.Hovered`-owned property (never warns when `on_hover` loads previews or updates other nodes).
- `needless` / `idle`: builds that changed nothing. Check signatures for clocks, scroll offsets, or per-message counters (`zrowui-lists`).
- Secure input contents (`with_secure(true)`) are always redacted as `<redacted>` in diagnostic output.

## Identity, anchors, focus, and contracts

Enabled automatically in `--fuzz` and `--only kept` (`PlayOptions.check_identity`):

| Code | Severity | Meaning |
| --- | --- | --- |
| `duplicate-key` | error | Two siblings under one parent share a `key` (causes remount thrash and broken `kept`) |
| `ambiguous-anchor`, `missing-anchor`, `hidden-anchor` | error | `.anchored_to(id)` matches multiple live nodes, none, or a hidden/self target; lists all matching paths and resolved target |
| `ambiguous-focus-target`, `focus-lost-on-rebuild` | error | Unscoped `Focus(id)` matches multiple nodes (scoped paths like `"right-pane/input"` are clean), or rebuild drops focus from a field at the same scoped path (a reused `test_id` on another page does not count) |
| `duplicate-test-id`, `orphaned-test-id` | warn / error | Global lookup uses the most recently registered live owner, falling back on removal or rename. Duplicate ids still warn; a missing mapping for a surviving node is an error |
| `contract-failed` | error | An element declared in `Scenario.expect_returns([...])` did not return to baseline visual/state properties after the scenario settled |

Suppress intentional exceptions with `Scenario.suppress_diag(code, element_prefix)` or `Fuzz.suppress_diag(code, element_prefix)`.

## Interaction lifecycle invariants

Enabled automatically in `--fuzz` and diagnostic `play` runs (`PlayOptions.check_invariants`). Every finding states `owner` (`engine` vs `app`):

- `engine-focus-invalid`, `engine-focus-visible-invalid`, `engine-focus-within-desync`
- `engine-hover-invalid`, `engine-stale-hover-after-layout`, `engine-press-stuck`, `engine-capture-invalid`
- `engine-state-bit-desync`, `engine-stale-text-target`, `engine-hit-geometry-mismatch`

Hit geometry is compared after the same lazy publication as a real hit. A clean but stale snapshot still fails. A transition difference with `position=true` vs `false` can mean the end of a glide did not schedule a rebuild.

## Motion: stops, jumps, steps back, torn seams

| Finding | Usual cause |
| --- | --- |
| `stop` | a frame without progress: the view set the end value again, or two animations hand over |
| `jump` | no transition on what moved, a key that changed, a measured height that came late |
| `back` | two owners of one value: the app sets a scroll offset while the engine moves it |
| `torn` | something opens or closes and lies over its neighbour, or hangs out of a parent sized to its content |
| `restless` | an animation without an end, or a view that asks for frames |
| `idle-build`, `same-picture` | messages that change nothing |

`--out DIR` writes `motion.tsv` and `sheet.png`. In a unit test: `assert zrowui_measure.seams<Msg>(sess) == []`.

## Stalls of the main thread

`ZROWUI_STALL=stderr ZROWUI_STALL_MS=50 ./app` names what holds the main thread, innermost function first. Build with `blood build --dev` for symbols. For shipped logs: `MainGuard.start(250u32, false)`, then `zrowui stalls --log stalls.log`. Move slow work to a lane (`zrowui-lane`).

## Fuzz an interface

The fuzzer inspects live DOM targets on each step and drives clicks, hovers, scrolls, key chords, adversarial text, `beside` events, resizes, and multi-step reversible round-trips (`Hover -> PointerLeave`, `Hover -> Click -> Click -> PointerLeave`, `PressDown -> PressUpAt -> PointerLeave`, `PressDown -> PointerCancel`, `Focus -> blur`, `Scroll -> Scroll back`, `Resize -> restore`).

```sh
target/bench --fuzz --fuzz-steps 60 --fuzz-seed 1      # flags: --fuzz-full, --fuzz-no-audit, --fuzz-no-kept, --fuzz-no-identity, --fuzz-no-invariants, --fuzz-leak
```

Run it directly in a Blood test:

```blood
let .Ok(_) = zrowui_measure.fuzz_with<State, Msg>(subject, look, hear, sync, zrowui_measure.Fuzz.new().seed(1u64).steps(60u32)) else { assert false; return }
```

| Violation | Caught when |
| --- | --- |
| `StaleKept` | Read-only reference diff (or final unprobed pass) finds stale kept view, style, rule, handler, or missed rebuild |
| `Diagnostic` | Identity/anchor/focus error (`owner: app`) or interaction lifecycle invariant violation (`owner: engine`) |
| `NaNOrNegativeBox`, `SyncNeverConverged`, `SessionFailed` | Invalid layout boxes, 5 non-converging `sync` passes, or frame failure |
| `AuditFailed` | `audit_scene` reports an error (skip with `.no_audit()` or `.audit_ignore([...])`) |
| `MotionJerk`, `Restless` | Motion jerks, tears (`Torn`), or never settles in 3 s when `.full()` / `--fuzz-full` is set |
| `InstructionBudget`, `AllocBudget`, `NodeLeak`, `FootprintLeak` | Exceeds `.budgets(...)` or `.leak_limits(...)` (`--fuzz-leak`: 500 slots / 32 MiB) |

On failure, the delta shrinker minimizes steps and `.Type` payloads within `shrink_budget` (default 48 replays). `FuzzFailure.say` prints the structured `Diag` (fact, cause candidate, engine state, retained ancestor, hint) and pasteable Blood `Step` replay code.
