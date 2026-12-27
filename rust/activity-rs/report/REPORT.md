## `activity-rs` in Rust

![activity-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `src/utils/activity.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 211 / 211 |
| Speedup, call included | 1.8x (geometric mean) |
| Fallback to the original | 0.0% (0 of 211 recorded cases) |
| Switched on | on |
| End state | not chosen |

### What was checked

Matches the original on everything tried. This is a test result, not a proof. Other inputs may differ. Gate of 2026-12-27.

| What | Result | How it is known |
| --- | --- | --- |
| recorded calls, all exports | passed | tested |
| the replay with 8 changed answers | passed | tested |
| new inputs, all exports (fresh+boundary+perturbed, seed 550171063) | passed | tested |

Rests on: 3 functions kept in the original.

### Not known

- 13 condition outcomes (such as src/utils/activity.py:47:16 \`name == p\` was never true): no recorded call reached them. For a person: add an input that gets there with \`record --inputs FILE\`, or decide that it is not worth a case.
- Inputs nobody recorded or generated, and how often callers reach them.

### Data

- `cases.jsonl` holds the inputs and the original's answers of 211 recorded cases: 211 were generated. It is meant to be committed, so whoever can read the repository can read them.
- No recorded input is shown on this page. rust-anything uploads nothing; what a coding agent sent to its model is not known here.

### Speed

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `is_our_logger` | 211 | 930 ns | 531 ns | 1.8x |

### Kept in Python

| Export | Where | Reason |
| --- | --- | --- |
| `log_event` | `src/utils/activity.py:63` | logging side effects |
| `log_quiet` | `src/utils/activity.py:96` | logging side effects |
| `log_step` | `src/utils/activity.py:113` | logging and clock time |

Measured with `rust-anything report` on Intel(R) Xeon(R) CPU E5-2666 v3 @ 2.90GHz, 20 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
