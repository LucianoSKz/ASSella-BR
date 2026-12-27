## `yaml-values-rs` in Rust

![yaml-values-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `src/utils/yaml/yaml_values.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 307 / 307 |
| Speedup, call included | 6.4x (geometric mean) |
| Fallback to the original | 0.0% (0 of 307 recorded cases) |
| Switched on | on |
| End state | not chosen |

### What was checked

The gate has not run for this version of the port. Run `rust-anything gate rust/yaml-values-rs`.

### Not known

- new inputs, the static rules and everything else the gate checks: no gate result for this version. Run `rust-anything gate rust/yaml-values-rs`: make this report again.
- Inputs nobody recorded or generated, and how often callers reach them.

### Data

- `cases.jsonl` holds the inputs and the original's answers of 307 recorded cases: 307 were generated. It is meant to be committed, so whoever can read the repository can read them.
- No recorded input is shown on this page. rust-anything uploads nothing; what a coding agent sent to its model is not known here.

### Speed

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `set_yaml_boolean_content` | 307 | 7.5 µs | 1.2 µs | 6.4x |

### Kept in Python

| Export | Where | Reason |
| --- | --- | --- |
| `get_yaml_boolean_value` | `src/utils/yaml/yaml_values.py:132` | filesystem |
| `update_yaml_boolean_value` | `src/utils/yaml/yaml_values.py:221` | filesystem |

Measured with `rust-anything report` on Intel(R) Xeon(R) CPU E5-2666 v3 @ 2.90GHz, 20 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
