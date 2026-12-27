## `edition-helpers-rs` in Rust

![edition-helpers-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `src/utils/edition_helpers.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 834 / 834 |
| Speedup, call included | 1.2x (geometric mean) |
| Fallback to the original | 0.0% (0 of 834 recorded cases) |
| Switched on | on |
| End state | not chosen |

Note: error messages not compared: 71 recorded errors checked by class only ('record --messages' compares the text too)

### What was checked

Matches the original on everything tried. This is a test result, not a proof. Other inputs may differ. Gate of 2026-12-25.

| What | Result | How it is known |
| --- | --- | --- |
| recorded calls, all exports | passed | tested |
| the replay with 16 changed answers | passed | tested |
| new inputs, all exports (fresh+boundary+perturbed, seed 622336156) | passed | tested |

Rests on: 71 error messages not compared, 6 functions kept in the original.

### Not known

- 395 condition outcomes (such as src/utils/edition\_helpers.py:51:8 \`"complete" in name\_lower\` was never true): no recorded call reached them. For a person: add an input that gets there with \`record --inputs FILE\`, or decide that it is not worth a case.
- what 71 recorded errors said, compared by class only. Run `rust-anything record --messages rust/edition-helpers-rs`: compare again.
- Inputs nobody recorded or generated, and how often callers reach them.

### Data

- `cases.jsonl` holds the inputs and the original's answers of 834 recorded cases: 834 were generated. It is meant to be committed, so whoever can read the repository can read them.
- No recorded input is shown on this page. rust-anything uploads nothing; what a coding agent sent to its model is not known here.

### Speed

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `clean_package_name` | 246 | 1.6 µs | 520 ns | 3.0x |
| `make_short_edition_name` | 388 | 2.2 µs | 1.1 µs | 2.1x |
| `match_selection_to_edition` | 200 | 860 ns | 3.3 µs | 3.9x slower |

### Kept in Python

| Export | Where | Reason |
| --- | --- | --- |
| `get_available_platforms` | `src/utils/edition_helpers.py:87` | uses edition_catalog network and settings |
| `get_default_platform` | `src/utils/edition_helpers.py:163` | calls get_available_platforms |
| `fetch_store_packages` | `src/utils/edition_helpers.py:179` | network, disk cache and module globals |
| `fetch_package_contents_batch` | `src/utils/edition_helpers.py:201` | uses steam worker and module globals |
| `resolve_edition_depots` | `src/utils/edition_helpers.py:304` | uses Qt helpers and dlc_helpers |
| `resolve_multi_platform_editions` | `src/utils/edition_helpers.py:618` | calls get_available_platforms and resolve_edition_depots |

Measured with `rust-anything report` on Intel(R) Xeon(R) CPU E5-2666 v3 @ 2.90GHz, 20 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
