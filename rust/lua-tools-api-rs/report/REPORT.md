## `lua-tools-api-rs` in Rust

![lua-tools-api-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `src/core/lua_tools_api.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 213 / 213 |
| Speedup, call included | 1.6x (geometric mean) |
| Fallback to the original | 0.0% (0 of 213 recorded cases) |
| Switched on | on |
| End state | not chosen |

Note: error messages not compared: 10 recorded errors checked by class only ('record --messages' compares the text too)

### What was checked

Matches the original on everything tried. This is a test result, not a proof. Other inputs may differ. Gate of 2026-12-27.

| What | Result | How it is known |
| --- | --- | --- |
| recorded calls, all exports | passed | tested |
| the replay with 8 changed answers | passed | tested |
| new inputs, all exports (fresh, seed 784744607) | passed | tested |

Rests on: 10 error messages not compared.

### Not known

- 207 condition outcomes (such as src/core/lua\_tools\_api.py:93:9 \`except Exception as e\` never ran): no recorded call reached them. For a person: add an input that gets there with \`record --inputs FILE\`, or decide that it is not worth a case.
- what 10 recorded errors said, compared by class only. For a person: compare again.
- Inputs nobody recorded or generated, and how often callers reach them.

### Data

- `cases.jsonl` holds the inputs and the original's answers of 213 recorded cases: 203 were generated, 10 came from a person, a test or traffic. It is meant to be committed, so whoever can read the repository can read them.
- No recorded input is shown on this page. rust-anything uploads nothing; what a coding agent sent to its model is not known here.

### Speed

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `_base64url` | 213 | 434 ns | 276 ns | 1.6x |

Measured with `rust-anything report` on Intel(R) Xeon(R) CPU E5-2666 v3 @ 2.90GHz, 20 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
