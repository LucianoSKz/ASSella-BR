## `component-manager-rs` in Rust

![component-manager-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `src/utils/component_manager.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 280 / 280 |
| Speedup, call included | 122x slower (geometric mean) |
| Fallback to the original | 0.0% (0 of 280 recorded cases) |
| Switched on | on |
| End state | not chosen |

### What was checked

Matches the original on everything tried. This is a test result, not a proof. Other inputs may differ. Gate of 2026-12-27.

| What | Result | How it is known |
| --- | --- | --- |
| recorded calls, all exports | passed | tested |
| the replay with 8 changed answers | passed | tested |
| new inputs, all exports (fresh+boundary+perturbed, seed 602506108) | passed | tested |

### Not known

- 108 condition outcomes (such as src/utils/component\_manager.py:67:5 \`except OSError\` never ran): no recorded call reached them. For a person: add an input that gets there with \`record --inputs FILE\`, or decide that it is not worth a case.
- Inputs nobody recorded or generated, and how often callers reach them.

### Data

- `cases.jsonl` holds the inputs and the original's answers of 280 recorded cases: 252 were generated, 28 came from a person, a test or traffic. It is meant to be committed, so whoever can read the repository can read them.
- No recorded input is shown on this page. rust-anything uploads nothing; what a coding agent sent to its model is not known here.

### Speed

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `_install_dir_name` | 280 | 475 ns | 58.0 µs | 122x slower |

Measured with `rust-anything report` on Intel(R) Xeon(R) CPU E5-2666 v3 @ 2.90GHz, 20 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
