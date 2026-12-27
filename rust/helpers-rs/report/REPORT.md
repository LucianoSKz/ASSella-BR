## `helpers-rs` in Rust

![helpers-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `src/utils/helpers.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 31 / 31 |
| Speedup, call included | 1.3x (geometric mean) |
| Fallback to the original | 0.0% (0 of 31 recorded cases) |
| Switched on | on |
| End state | not chosen |

### What was checked

Matches the original on everything tried. This is a test result, not a proof. Other inputs may differ. Gate of 2026-12-25.

| What | Result | How it is known |
| --- | --- | --- |
| recorded calls, all exports | passed | tested |
| the replay with 8 changed answers | passed | tested |
| new inputs, all exports (perturbed, seed 479611464) | passed | tested |

Rests on: 34 functions kept in the original.

### Not known

- 319 condition outcomes (such as src/utils/helpers.py:61:5 \`except (ValueError, TypeError)\` never ran): no recorded call reached them. For a person: add an input that gets there with \`record --inputs FILE\`, or decide that it is not worth a case.
- Inputs nobody recorded or generated, and how often callers reach them.

### Data

- `cases.jsonl` holds the inputs and the original's answers of 31 recorded cases: 31 were generated. It is meant to be committed, so whoever can read the repository can read them.
- No recorded input is shown on this page. rust-anything uploads nothing; what a coding agent sent to its model is not known here.

### Speed

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `format_bytes` | 31 | 515 ns | 396 ns | 1.3x |

### Kept in Python

| Export | Where | Reason |
| --- | --- | --- |
| `is_arm64` | `src/utils/helpers.py:74` | reads the environment ('os.environ'): the recording would hold this machine's value |
| `is_nixos` | `src/utils/helpers.py:89` | reads the environment ('os.environ'): the recording would hold this machine's value |
| `is_armada_os` | `src/utils/helpers.py:110` | reads the environment ('os.environ'): the recording would hold this machine's value |
| `get_dotnet_env` | `src/utils/helpers.py:148` | reads the environment ('os.environ'): the recording would hold this machine's value |
| `get_dotnet_path` | `src/utils/helpers.py:217` | reads the environment ('shutil.which'): the recording would hold this machine's value |
| `install_dotnet_9` | `src/utils/helpers.py:299` | calls '_install_dotnet_9_windows', which reads the environment ('os.environ'): the recording would hold this machine's value |
| `ensure_dotnet_availability` | `src/utils/helpers.py:509` | reads the environment ('os.environ'): the recording would hold this machine's value |
| `resource_path` | `src/utils/helpers.py:544` | reads the environment ('sys.argv'): the recording would hold this machine's value |
| `get_base_path` | `src/utils/helpers.py:559` | reads the environment ('os.environ'): the recording would hold this machine's value |
| `get_cache_dir` | `src/utils/helpers.py:611` | calls 'get_base_path', which reads the environment ('os.environ'): the recording would hold this machine's value |
| `get_manifests_dir` | `src/utils/helpers.py:628` | calls 'get_base_path', which reads the environment ('os.environ'): the recording would hold this machine's value |
| `get_data_dir` | `src/utils/helpers.py:645` | calls 'get_base_path', which reads the environment ('os.environ'): the recording would hold this machine's value |
| `get_data_file_path` | `src/utils/helpers.py:673` | calls 'get_base_path', which reads the environment ('os.environ'): the recording would hold this machine's value |
| `migrate_databases_to_db_folder` | `src/utils/helpers.py:699` | calls 'get_base_path', which reads the environment ('os.environ'): the recording would hold this machine's value |
| `get_slscheevo_path` | `src/utils/helpers.py:788` | reads environment and filesystem |
| `get_schema_grabber_path` | `src/utils/helpers.py:792` | reads the environment ('Path.home'): the recording would hold this machine's value |
| `get_slscheevo_save_path` | `src/utils/helpers.py:840` | calls '_get_slscheevo_save_path', which calls 'get_base_path', which reads the environment ('os.environ'): the recording would hold this machine's value |
| `is_running_in_pyinstaller` | `src/utils/helpers.py:844` | reads sys globals |
| `check_venv` | `src/utils/helpers.py:849` | filesystem |
| `get_venv_path` | `src/utils/helpers.py:865` | reads the environment ('os.environ'): the recording would hold this machine's value |
| `get_venv_python` | `src/utils/helpers.py:918` | calls 'get_venv_path', which reads the environment ('os.environ'): the recording would hold this machine's value |
| `get_venv_activate` | `src/utils/helpers.py:934` | calls 'get_venv_path', which reads the environment ('os.environ'): the recording would hold this machine's value |
| `add_gradient_border` | `src/utils/helpers.py:950` | Qt widgets |
| `create_slider_setting` | `src/utils/helpers.py:989` | Qt widgets |
| `create_checkbox_setting` | `src/utils/helpers.py:1038` | Qt widgets |
| `create_text_setting` | `src/utils/helpers.py:1059` | Qt widgets |
| `create_color_setting` | `src/utils/helpers.py:1093` | Qt widgets |
| `create_font_setting` | `src/utils/helpers.py:1125` | Qt widgets |
| `create_font_from_settings` | `src/utils/helpers.py:1189` | Qt fonts |
| `get_machine_id` | `src/utils/helpers.py:1216` | filesystem and system info |
| `get_encryption_key` | `src/utils/helpers.py:1250` | uses cryptography and machine_id |
| `encrypt_string` | `src/utils/helpers.py:1265` | uses cryptography and machine_id |
| `decrypt_string` | `src/utils/helpers.py:1278` | uses cryptography and machine_id |
| `get_steam_stats_dir` | `src/utils/helpers.py:1310` | reads the environment ('Path.home'): the recording would hold this machine's value |

Measured with `rust-anything report` on Intel(R) Xeon(R) CPU E5-2666 v3 @ 2.90GHz, 20 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
