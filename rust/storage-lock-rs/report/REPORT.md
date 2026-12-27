## `storage-lock-rs` in Rust

![storage-lock-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `src/ui/dialogs/storage_lock.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 294 / 294 |
| Speedup, call included | 1.3x (geometric mean) |
| Fallback to the original | 0.0% (0 of 294 recorded cases) |
| Switched on | on |
| End state | not chosen |

### What was checked

Matches the original on everything tried. This is a test result, not a proof. Other inputs may differ. Gate of 2026-12-27.

| What | Result | How it is known |
| --- | --- | --- |
| recorded calls, all exports | passed | tested |
| the replay with 8 changed answers | passed | tested |
| new inputs, all exports (fresh+perturbed, seed 782346527) | passed | tested |

### Not known

- 44 condition outcomes (such as src/ui/dialogs/storage\_lock.py:54:9 \`except Exception as e\` never ran): no recorded call reached them. For a person: add an input that gets there with \`record --inputs FILE\`, or decide that it is not worth a case.
- Inputs nobody recorded or generated, and how often callers reach them.

### Data

- `cases.jsonl` holds the inputs and the original's answers of 294 recorded cases: 253 were generated, 41 came from a person, a test or traffic. It is meant to be committed, so whoever can read the repository can read them.
- No recorded input is shown on this page. rust-anything uploads nothing; what a coding agent sent to its model is not known here.

### Speed

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `_shorten_path` | 294 | 578 ns | 439 ns | 1.3x |

Measured with `rust-anything report` on Intel(R) Xeon(R) CPU E5-2666 v3 @ 2.90GHz, 20 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
