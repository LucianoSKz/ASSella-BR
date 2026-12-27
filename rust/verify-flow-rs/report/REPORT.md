## `verify-flow-rs` in Rust

![verify-flow-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `src/core/verify_flow.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 230 / 230 |
| Speedup, call included | 1.3x (geometric mean) |
| Fallback to the original | 0.0% (0 of 230 recorded cases) |
| Switched on | on |
| End state | not chosen |

Note: error messages not compared: 14 recorded errors checked by class only ('record --messages' compares the text too)

### What was checked

Matches the original on everything tried. This is a test result, not a proof. Other inputs may differ. Gate of 2026-12-27.

| What | Result | How it is known |
| --- | --- | --- |
| recorded calls, all exports | passed | tested |
| new inputs, all exports (fresh+boundary+perturbed, seed 997986811) | passed | tested |

Rests on: 14 error messages not compared, 5 functions kept in the original.

### Not known

- 99 condition outcomes (such as src/core/verify\_flow.py:46:5 \`except Exception\` never ran): no recorded call reached them. For a person: add an input that gets there with \`record --inputs FILE\`, or decide that it is not worth a case.
- the replay with changed answers: no plain recorded answer to change. For a person: record an input whose answer is a plain string, number or boolean.
- what 14 recorded errors said, compared by class only. Run `rust-anything record --messages rust/verify-flow-rs`: compare again.
- Inputs nobody recorded or generated, and how often callers reach them.

### Data

- `cases.jsonl` holds the inputs and the original's answers of 230 recorded cases: 230 were generated. It is meant to be committed, so whoever can read the repository can read them.
- No recorded input is shown on this page. rust-anything uploads nothing; what a coding agent sent to its model is not known here.

### Speed

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `resolve_live_gids` | 230 | 1.1 µs | 808 ns | 1.3x |

### Kept in Python

| Export | Where | Reason |
| --- | --- | --- |
| `read_bundle_gids` | `src/core/verify_flow.py:37` | reads tempdir and manifest files |
| `extract_bundle_token` | `src/core/verify_flow.py:103` | reads the bundle zip from disk |
| `get_live_depots` | `src/core/verify_flow.py:117` | network (Steam PICS/steamcmd/Web API) |
| `decide_verify_source` | `src/core/verify_flow.py:133` | reads QSettings (hide_macos/hide_android) and parses depots.ini |
| `refresh_via_provider` | `src/core/verify_flow.py:193` | takes or returns a function |

Measured with `rust-anything report` on Intel(R) Xeon(R) CPU E5-2666 v3 @ 2.90GHz, 20 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
