## `depot-reconcile-rs` in Rust

![depot-reconcile-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `src/core/tasks/depot_reconcile.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 659 / 659 |
| Speedup, call included | 1.8x (geometric mean) |
| Fallback to the original | 0.0% (0 of 659 recorded cases) |
| Switched on | on |
| End state | not chosen |

### What was checked

Matches the original on everything tried. This is a test result, not a proof. Other inputs may differ. Gate of 2026-12-27.

| What | Result | How it is known |
| --- | --- | --- |
| recorded calls, all exports | passed | tested |
| the replay with 7 changed answers | passed | tested |
| new inputs, all exports (fresh+boundary+perturbed, seed 67406182) | passed | tested |

Rests on: 1 function kept in the original.

### Not known

- 6 condition outcomes (such as src/core/tasks/depot\_reconcile.py:39:53 \`fname.endswith(".manifest")\` was never false): no recorded call reached them. For a person: add an input that gets there with \`record --inputs FILE\`, or decide that it is not worth a case.
- Inputs nobody recorded or generated, and how often callers reach them.

### Data

- `cases.jsonl` holds the inputs and the original's answers of 659 recorded cases: 496 were generated, 163 came from a person, a test or traffic. It is meant to be committed, so whoever can read the repository can read them.
- No recorded input is shown on this page. rust-anything uploads nothing; what a coding agent sent to its model is not known here.

### Speed

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `installed_manifest_id` | 334 | 2.8 µs | 1.8 µs | 1.6x |
| `reconcile_saved_depots` | 325 | 7.4 µs | 3.8 µs | 2.0x |

### Kept in Python

| Export | Where | Reason |
| --- | --- | --- |
| `write_depot_file` | `src/core/tasks/depot_reconcile.py:102` | writes the depot manifest file |

Measured with `rust-anything report` on Intel(R) Xeon(R) CPU E5-2666 v3 @ 2.90GHz, 20 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
