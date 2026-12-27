## `version-rs` in Rust

![version-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `src/utils/version.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 1422 / 1422 |
| Speedup, call included | 1.1x slower (geometric mean) |
| Fallback to the original | 0.0% (0 of 1422 recorded cases) |
| Switched on | on |
| End state | bindings: the bindings stay as public API: version and document them |

### What was checked

Matches the original on everything tried. This is a test result, not a proof. Other inputs may differ. Gate of 2026-12-25.

| What | Result | How it is known |
| --- | --- | --- |
| recorded calls, all exports | passed | tested |
| the replay with 32 changed answers | passed | tested |
| new inputs, all exports (fresh+boundary+perturbed, seed 307884437) | passed | tested |

Rests on: 9 functions kept in the original.

### Not known

- 396 condition outcomes (such as src/utils/version.py:23:19 \`val in VALID\_UPDATE\_SERVERS\` was never true): no recorded call reached them. For a person: add an input that gets there with \`record --inputs FILE\`, or decide that it is not worth a case.
- Inputs nobody recorded or generated, and how often callers reach them.

### Data

- `cases.jsonl` holds the inputs and the original's answers of 1422 recorded cases: 1422 were generated. It is meant to be committed, so whoever can read the repository can read them.
- No recorded input is shown on this page. rust-anything uploads nothing; what a coding agent sent to its model is not known here.

### Speed

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `normalize_update_server` | 287 | 306 ns | 1.0 µs | 3.3x slower |
| `get_r2_channel_manifest_url` | 278 | 407 ns | 1.2 µs | 2.9x slower |
| `extract_semver` | 297 | 1.3 µs | 546 ns | 2.4x |
| `parse_version` | 272 | 1.9 µs | 814 ns | 2.4x |
| `get_branch_from_version` | 288 | 3.0 µs | 3.3 µs | 1.1x slower |

### Kept in Python

| Export | Where | Reason |
| --- | --- | --- |
| `get_build_date` | `src/utils/version.py:99` | reads module globals app_version and BUILD_DATE patched by tests |
| `get_build_timestamp` | `src/utils/version.py:104` | reads module globals app_version and BUILD_TIMESTAMP/BUILD_DATE patched by tests |
| `get_build_date_display` | `src/utils/version.py:119` | reads module globals get_build_date/BUILD_DATE patched by tests |
| `get_effective_update_channel` | `src/utils/version.py:277` | reads module global app_version and tests patch it |
| `get_platform_key` | `src/utils/version.py:445` | reads sys.platform/platform.machine/os.environ and tests patch it |
| `get_expected_platform_assets` | `src/utils/version.py:462` | calls get_platform_key made patchable in tests |
| `release_has_matching_assets` | `src/utils/version.py:471` | calls get_platform_key and get_expected_platform_assets made patchable in tests |
| `check_for_updates` | `src/utils/version.py:598` | network requests use urllib and module globals |
| `app_version` | `src/utils/version.py:48` | made by calling '_load_version' when the module loads, so it may be a function |

Measured with `rust-anything report` on Intel(R) Xeon(R) CPU E5-2666 v3 @ 2.90GHz, 20 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
