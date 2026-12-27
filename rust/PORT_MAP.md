# Port map: ASSella-BR

65 of 65 units have a Rust port; no original changed since it was recorded.

| Stage | Done | Progress |
| --- | ---: | --- |
| Ported | 65 of 65 units | `████████████████████` 100% |
| Recorded | 65 of 65 ports | `████████████████████` 100% |
| Matching the original | 65 of 65 ports | `████████████████████` 100% |
| Gate passed | 65 of 65 ports | `████████████████████` 100% |
| Switched on | 65 of 65 ports | `████████████████████` 100% |

**Next:** `src/core/branch_bundle.py` (gate passed): measure the speedup with `rust-anything report rust/branch-bundle-rs`. 59 more ports have a next step in the table below.

## Ports

| Unit | Crate | Status | Cases | Last diff | Last gate | Next step |
| --- | --- | --- | ---: | ---: | --- | --- |
| [`src/core/branch_bundle.py`](../src/core/branch_bundle.py) | [`rust/branch-bundle-rs`](../rust/branch-bundle-rs) | gate passed, switched on | 321 | 321/321 | passed | measure the speedup with `rust-anything report rust/branch-bundle-rs` |
| [`src/core/lua_tools_api.py`](../src/core/lua_tools_api.py) | [`rust/lua-tools-api-rs`](../rust/lua-tools-api-rs) | gate passed, switched on | 213 | 213/213 | passed | measure the speedup with `rust-anything report rust/lua-tools-api-rs` |
| [`src/core/native_steam/steam_manifest_pinning.py`](../src/core/native_steam/steam_manifest_pinning.py) | [`rust/steam-manifest-pinning-rs`](../rust/steam-manifest-pinning-rs) | gate passed, switched on | 141 | 141/141 | passed | measure the speedup with `rust-anything report rust/steam-manifest-pinning-rs` |
| [`src/core/steamdb_scraper.py`](../src/core/steamdb_scraper.py) | [`rust/steamdb-scraper-rs`](../rust/steamdb-scraper-rs) | gate passed, switched on | 775 | 775/775 | passed | measure the speedup with `rust-anything report rust/steamdb-scraper-rs` |
| [`src/core/tasks/depot_reconcile.py`](../src/core/tasks/depot_reconcile.py) | [`rust/depot-reconcile-rs`](../rust/depot-reconcile-rs) | gate passed, switched on | 659 | 659/659 | passed | measure the speedup with `rust-anything report rust/depot-reconcile-rs` |
| [`src/core/verify_flow.py`](../src/core/verify_flow.py) | [`rust/verify-flow-rs`](../rust/verify-flow-rs) | gate passed, switched on | 230 | 230/230 | passed | measure the speedup with `rust-anything report rust/verify-flow-rs` |
| [`src/deps/steamless.py`](../src/deps/steamless.py) | [`rust/steamless-rs`](../rust/steamless-rs) | gate passed, switched on | 1627 | 1627/1627 | passed | measure the speedup with `rust-anything report rust/steamless-rs` |
| [`src/ui/dialogs/depot_selection/depot_metadata.py`](../src/ui/dialogs/depot_selection/depot_metadata.py) | [`rust/depot-metadata-rs`](../rust/depot-metadata-rs) | gate passed, switched on | 374 | 374/374 | passed | measure the speedup with `rust-anything report rust/depot-metadata-rs` |
| [`src/ui/dialogs/depot_selection/executable_probe.py`](../src/ui/dialogs/depot_selection/executable_probe.py) | [`rust/executable-probe-rs`](../rust/executable-probe-rs) | gate passed, switched on | 132 | 132/132 | passed | measure the speedup with `rust-anything report rust/executable-probe-rs` |
| [`src/ui/dialogs/depot_selection/rules.py`](../src/ui/dialogs/depot_selection/rules.py) | [`rust/rules-rs`](../rust/rules-rs) | gate passed, switched on | 729 | 729/729 | passed | measure the speedup with `rust-anything report rust/rules-rs` |
| [`src/ui/dialogs/depot_selection/selection_policy.py`](../src/ui/dialogs/depot_selection/selection_policy.py) | [`rust/selection-policy-rs`](../rust/selection-policy-rs) | gate passed, switched on | 1189 | 1189/1189 | passed | measure the speedup with `rust-anything report rust/selection-policy-rs` |
| [`src/ui/dialogs/storage_lock.py`](../src/ui/dialogs/storage_lock.py) | [`rust/storage-lock-rs`](../rust/storage-lock-rs) | gate passed, switched on | 294 | 294/294 | passed | measure the speedup with `rust-anything report rust/storage-lock-rs` |
| [`src/ui/text_menus.py`](../src/ui/text_menus.py) | [`rust/text-menus-rs`](../rust/text-menus-rs) | gate passed, switched on | 2370 | 2370/2370 | passed | measure the speedup with `rust-anything report rust/text-menus-rs` |
| [`src/utils/activity.py`](../src/utils/activity.py) | [`rust/activity-rs`](../rust/activity-rs) | gate passed, switched on | 211 | 211/211 | passed | measure the speedup with `rust-anything report rust/activity-rs` |
| [`src/utils/assella_pending.py`](../src/utils/assella_pending.py) | [`rust/assella-pending-rs`](../rust/assella-pending-rs) | gate passed, switched on | 140 | 140/140 | passed | measure the speedup with `rust-anything report rust/assella-pending-rs` |
| [`src/utils/assfixer.py`](../src/utils/assfixer.py) | [`rust/assfixer-rs`](../rust/assfixer-rs) | gate passed, switched on | 1669 | 1669/1669 | passed | measure the speedup with `rust-anything report rust/assfixer-rs` |
| [`src/utils/atom_pending.py`](../src/utils/atom_pending.py) | [`rust/atom-pending-rs`](../rust/atom-pending-rs) | gate passed, switched on | 242 | 242/242 | passed | measure the speedup with `rust-anything report rust/atom-pending-rs` |
| [`src/utils/auto_tune.py`](../src/utils/auto_tune.py) | [`rust/auto-tune-rs`](../rust/auto-tune-rs) | gate passed, switched on | 2019 | 2019/2019 | passed | measure the speedup with `rust-anything report rust/auto-tune-rs` |
| [`src/utils/branch_helpers.py`](../src/utils/branch_helpers.py) | [`rust/branch-helpers-rs`](../rust/branch-helpers-rs) | gate passed, switched on | 276 | 276/276 | passed | measure the speedup with `rust-anything report rust/branch-helpers-rs` |
| [`src/utils/cef_store_injector.py`](../src/utils/cef_store_injector.py) | [`rust/cef-store-injector-rs`](../rust/cef-store-injector-rs) | gate passed, switched on | 267 | 267/267 | passed | measure the speedup with `rust-anything report rust/cef-store-injector-rs` |
| [`src/utils/color_utils.py`](../src/utils/color_utils.py) | [`rust/color-utils-rs`](../rust/color-utils-rs) | gate passed, switched on | 512 | 512/512 | passed | measure the speedup with `rust-anything report rust/color-utils-rs` |
| [`src/utils/companions.py`](../src/utils/companions.py) | [`rust/companions-rs`](../rust/companions-rs) | gate passed, switched on | 274 | 274/274 | passed | measure the speedup with `rust-anything report rust/companions-rs` |
| [`src/utils/component_manager.py`](../src/utils/component_manager.py) | [`rust/component-manager-rs`](../rust/component-manager-rs) | gate passed, switched on | 280 | 280/280 | passed | none |
| [`src/utils/depot_tag_helpers.py`](../src/utils/depot_tag_helpers.py) | [`rust/depot-tag-helpers-rs`](../rust/depot-tag-helpers-rs) | gate passed, switched on | 974 | 974/974 | passed | measure the speedup with `rust-anything report rust/depot-tag-helpers-rs` |
| [`src/utils/depot_utils.py`](../src/utils/depot_utils.py) | [`rust/depot-utils-rs`](../rust/depot-utils-rs) | gate passed, switched on | 1563 | 1563/1563 | passed | measure the speedup with `rust-anything report rust/depot-utils-rs` |
| [`src/utils/desktop_shortcuts.py`](../src/utils/desktop_shortcuts.py) | [`rust/desktop-shortcuts-rs`](../rust/desktop-shortcuts-rs) | gate passed, switched on | 1 | 1/1 | passed | measure the speedup with `rust-anything report rust/desktop-shortcuts-rs` |
| [`src/utils/dlc_helpers.py`](../src/utils/dlc_helpers.py) | [`rust/dlc-helpers-rs`](../rust/dlc-helpers-rs) | gate passed, switched on | 1326 | 1326/1326 | passed | measure the speedup with `rust-anything report rust/dlc-helpers-rs` |
| [`src/utils/edition_catalog.py`](../src/utils/edition_catalog.py) | [`rust/edition-catalog-rs`](../rust/edition-catalog-rs) | gate passed, switched on | 385 | 385/385 | passed | measure the speedup with `rust-anything report rust/edition-catalog-rs` |
| [`src/utils/edition_helpers.py`](../src/utils/edition_helpers.py) | [`rust/edition-helpers-rs`](../rust/edition-helpers-rs) | gate passed, switched on | 834 | 834/834 | passed | none |
| [`src/utils/executable_scanner.py`](../src/utils/executable_scanner.py) | [`rust/executable-scanner-rs`](../rust/executable-scanner-rs) | gate passed, switched on | 254 | 254/254 | passed | measure the speedup with `rust-anything report rust/executable-scanner-rs` |
| [`src/utils/game_modes.py`](../src/utils/game_modes.py) | [`rust/game-modes-rs`](../rust/game-modes-rs) | gate passed, switched on | 67 | 67/67 | passed | measure the speedup with `rust-anything report rust/game-modes-rs` |
| [`src/utils/helpers.py`](../src/utils/helpers.py) | [`rust/helpers-rs`](../rust/helpers-rs) | gate passed, switched on | 31 | 31/31 | passed | none |
| [`src/utils/i18n.py`](../src/utils/i18n.py) | [`rust/i18n-rs`](../rust/i18n-rs) | gate passed, switched on | 214 | 214/214 | passed | measure the speedup with `rust-anything report rust/i18n-rs` |
| [`src/utils/isp_bypass.py`](../src/utils/isp_bypass.py) | [`rust/isp-bypass-rs`](../rust/isp-bypass-rs) | gate passed, switched on | 1 | 1/1 | passed | measure the speedup with `rust-anything report rust/isp-bypass-rs` |
| [`src/utils/kuroko/config.py`](../src/utils/kuroko/config.py) | [`rust/kuroko-config-rs`](../rust/kuroko-config-rs) | gate passed, switched on | 370 | 370/370 | passed | measure the speedup with `rust-anything report rust/kuroko-config-rs` |
| [`src/utils/kuroko/pool.py`](../src/utils/kuroko/pool.py) | [`rust/kuroko-pool-rs`](../rust/kuroko-pool-rs) | gate passed, switched on | 543 | 543/543 | passed | measure the speedup with `rust-anything report rust/kuroko-pool-rs` |
| [`src/utils/kuroko/probe.py`](../src/utils/kuroko/probe.py) | [`rust/kuroko-probe-rs`](../rust/kuroko-probe-rs) | gate passed, switched on | 289 | 289/289 | passed | measure the speedup with `rust-anything report rust/kuroko-probe-rs` |
| [`src/utils/kuroko/profiles.py`](../src/utils/kuroko/profiles.py) | [`rust/kuroko-profiles-rs`](../rust/kuroko-profiles-rs) | gate passed, switched on | 240 | 240/240 | passed | measure the speedup with `rust-anything report rust/kuroko-profiles-rs` |
| [`src/utils/library_rules.py`](../src/utils/library_rules.py) | [`rust/library-rules-rs`](../rust/library-rules-rs) | gate passed, switched on | 210 | 210/210 | passed | measure the speedup with `rust-anything report rust/library-rules-rs` |
| [`src/utils/lua_parsing.py`](../src/utils/lua_parsing.py) | [`rust/lua-parsing-rs`](../rust/lua-parsing-rs) | gate passed, switched on | 2851 | 2851/2851 | passed | measure the speedup with `rust-anything report rust/lua-parsing-rs` |
| [`src/utils/manifest_verifier.py`](../src/utils/manifest_verifier.py) | [`rust/manifest-verifier-rs`](../rust/manifest-verifier-rs) | gate passed, switched on | 773 | 773/773 | passed | measure the speedup with `rust-anything report rust/manifest-verifier-rs` |
| [`src/utils/paths.py`](../src/utils/paths.py) | [`rust/paths-rs`](../rust/paths-rs) | gate passed, switched on | 422 | 422/422 | passed | measure the speedup with `rust-anything report rust/paths-rs` |
| [`src/utils/plugin_games.py`](../src/utils/plugin_games.py) | [`rust/plugin-games-rs`](../rust/plugin-games-rs) | gate passed, switched on | 1192 | 1192/1192 | passed | measure the speedup with `rust-anything report rust/plugin-games-rs` |
| [`src/utils/plugin_manager.py`](../src/utils/plugin_manager.py) | [`rust/plugin-manager-rs`](../rust/plugin-manager-rs) | gate passed, switched on | 533 | 533/533 | passed | measure the speedup with `rust-anything report rust/plugin-manager-rs` |
| [`src/utils/release_gate.py`](../src/utils/release_gate.py) | [`rust/release-gate-rs`](../rust/release-gate-rs) | gate passed, switched on | 200 | 200/200 | passed | measure the speedup with `rust-anything report rust/release-gate-rs` |
| [`src/utils/safe_paths.py`](../src/utils/safe_paths.py) | [`rust/safe-paths-rs`](../rust/safe-paths-rs) | gate passed, switched on | 436 | 436/436 | passed | measure the speedup with `rust-anything report rust/safe-paths-rs` |
| [`src/utils/search_ranking.py`](../src/utils/search_ranking.py) | [`rust/search-ranking-rs`](../rust/search-ranking-rs) | gate passed, switched on | 3386 | 3386/3386 | passed | measure the speedup with `rust-anything report rust/search-ranking-rs` |
| [`src/utils/single_instance.py`](../src/utils/single_instance.py) | [`rust/single-instance-rs`](../rust/single-instance-rs) | gate passed, switched on | 1 | 1/1 | passed | measure the speedup with `rust-anything report rust/single-instance-rs` |
| [`src/utils/sls_lua_config.py`](../src/utils/sls_lua_config.py) | [`rust/sls-lua-config-rs`](../rust/sls-lua-config-rs) | gate passed, switched on | 511 | 511/511 | passed | measure the speedup with `rust-anything report rust/sls-lua-config-rs` |
| [`src/utils/steam_acf.py`](../src/utils/steam_acf.py) | [`rust/steam-acf-rs`](../rust/steam-acf-rs) | gate passed, switched on | 2386 | 2386/2386 | passed | measure the speedup with `rust-anything report rust/steam-acf-rs` |
| [`src/utils/steam_install_paths.py`](../src/utils/steam_install_paths.py) | [`rust/steam-install-paths-rs`](../rust/steam-install-paths-rs) | gate passed, switched on | 589 | 589/589 | passed | measure the speedup with `rust-anything report rust/steam-install-paths-rs` |
| [`src/utils/steam_manifest.py`](../src/utils/steam_manifest.py) | [`rust/steam-manifest-rs`](../rust/steam-manifest-rs) | gate passed, switched on | 447 | 447/447 | passed | measure the speedup with `rust-anything report rust/steam-manifest-rs` |
| [`src/utils/steam_updates.py`](../src/utils/steam_updates.py) | [`rust/steam-updates-rs`](../rust/steam-updates-rs) | gate passed, switched on | 10 | 10/10 | passed | measure the speedup with `rust-anything report rust/steam-updates-rs` |
| [`src/utils/store_patch.py`](../src/utils/store_patch.py) | [`rust/store-patch-rs`](../rust/store-patch-rs) | gate passed, switched on | 24 | 24/24 | passed | measure the speedup with `rust-anything report rust/store-patch-rs` |
| [`src/utils/version.py`](../src/utils/version.py) | [`rust/version-rs`](../rust/version-rs) | gate passed, switched on | 1422 | 1422/1422 | passed | none |
| [`src/utils/workshop_helpers.py`](../src/utils/workshop_helpers.py) | [`rust/workshop-helpers-rs`](../rust/workshop-helpers-rs) | gate passed, switched on | 805 | 805/805 | passed | measure the speedup with `rust-anything report rust/workshop-helpers-rs` |
| [`src/utils/wrapper_metadata.py`](../src/utils/wrapper_metadata.py) | [`rust/wrapper-metadata-rs`](../rust/wrapper-metadata-rs) | gate passed, switched on | 234 | 234/234 | passed | measure the speedup with `rust-anything report rust/wrapper-metadata-rs` |
| [`src/utils/yaml/apps.py`](../src/utils/yaml/apps.py) | [`rust/yaml-apps-rs`](../rust/yaml-apps-rs) | gate passed, switched on | 398 | 398/398 | passed | measure the speedup with `rust-anything report rust/yaml-apps-rs` |
| [`src/utils/yaml/core.py`](../src/utils/yaml/core.py) | [`rust/yaml-core-rs`](../rust/yaml-core-rs) | gate passed, switched on | 1685 | 1685/1685 | passed | measure the speedup with `rust-anything report rust/yaml-core-rs` |
| [`src/utils/yaml/maintenance.py`](../src/utils/yaml/maintenance.py) | [`rust/maintenance-rs`](../rust/maintenance-rs) | gate passed, switched on | 716 | 716/716 | passed | measure the speedup with `rust-anything report rust/maintenance-rs` |
| [`src/utils/yaml/sls_settings.py`](../src/utils/yaml/sls_settings.py) | [`rust/sls-settings-rs`](../rust/sls-settings-rs) | gate passed, switched on | 282 | 282/282 | passed | measure the speedup with `rust-anything report rust/sls-settings-rs` |
| [`src/utils/yaml/slssteam.py`](../src/utils/yaml/slssteam.py) | [`rust/slssteam-rs`](../rust/slssteam-rs) | gate passed, switched on | 45 | 45/45 | passed | measure the speedup with `rust-anything report rust/slssteam-rs` |
| [`src/utils/yaml/tokens.py`](../src/utils/yaml/tokens.py) | [`rust/yaml-tokens-rs`](../rust/yaml-tokens-rs) | gate passed, switched on | 501 | 501/501 | passed | measure the speedup with `rust-anything report rust/yaml-tokens-rs` |
| [`src/utils/yaml/validation.py`](../src/utils/yaml/validation.py) | [`rust/yaml-validation-rs`](../rust/yaml-validation-rs) | gate passed, switched on | 718 | 718/718 | passed | measure the speedup with `rust-anything report rust/yaml-validation-rs` |
| [`src/utils/yaml/yaml_values.py`](../src/utils/yaml/yaml_values.py) | [`rust/yaml-values-rs`](../rust/yaml-values-rs) | gate passed, switched on | 307 | 307/307 | passed | none |

## Not ported yet

Every unit `analyze` found has a port.

## Port details

### `src/core/branch_bundle.py` in `rust/branch-bundle-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/branch-bundle-rs`
- **Source:** [`src/core/branch_bundle.py`](../src/core/branch_bundle.py)
- **Crate:** [`rust/branch-bundle-rs`](../rust/branch-bundle-rs), Python (`pyo3`): [`src/port.rs`](../rust/branch-bundle-rs/src/port.rs), [`cases.jsonl`](../rust/branch-bundle-rs/cases.jsonl), [`rust-anything.json`](../rust/branch-bundle-rs/rust-anything.json)
- **Recording:** 321 cases, 53.8 KB
- **Original:** unchanged
- **Last diff:** 321/321 cases match, 2026-12-27
- **Last gate:** passed, 321/321 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_rewrite_lua`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 321/321 cases match

### `src/core/lua_tools_api.py` in `rust/lua-tools-api-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/lua-tools-api-rs`
- **Source:** [`src/core/lua_tools_api.py`](../src/core/lua_tools_api.py)
- **Crate:** [`rust/lua-tools-api-rs`](../rust/lua-tools-api-rs), Python (`pyo3`): [`src/port.rs`](../rust/lua-tools-api-rs/src/port.rs), [`cases.jsonl`](../rust/lua-tools-api-rs/cases.jsonl), [`rust-anything.json`](../rust/lua-tools-api-rs/rust-anything.json)
- **Recording:** 213 cases, 20.6 KB
- **Original:** unchanged
- **Last diff:** 213/213 cases match, 2026-12-27
- **Last gate:** passed, 213/213 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_base64url`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 213/213 cases match

### `src/core/native_steam/steam_manifest_pinning.py` in `rust/steam-manifest-pinning-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/steam-manifest-pinning-rs`
- **Source:** [`src/core/native_steam/steam_manifest_pinning.py`](../src/core/native_steam/steam_manifest_pinning.py)
- **Crate:** [`rust/steam-manifest-pinning-rs`](../rust/steam-manifest-pinning-rs), Python (`pyo3`): [`src/port.rs`](../rust/steam-manifest-pinning-rs/src/port.rs), [`cases.jsonl`](../rust/steam-manifest-pinning-rs/cases.jsonl), [`rust-anything.json`](../rust/steam-manifest-pinning-rs/rust-anything.json)
- **Recording:** 141 cases, 21.9 KB
- **Original:** unchanged
- **Last diff:** 141/141 cases match, 2026-12-27
- **Last gate:** passed, 141/141 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `normalize_manifest_overrides`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 141/141 cases match

### `src/core/steamdb_scraper.py` in `rust/steamdb-scraper-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/steamdb-scraper-rs`
- **Source:** [`src/core/steamdb_scraper.py`](../src/core/steamdb_scraper.py)
- **Crate:** [`rust/steamdb-scraper-rs`](../rust/steamdb-scraper-rs), Python (`pyo3`): [`src/port.rs`](../rust/steamdb-scraper-rs/src/port.rs), [`cases.jsonl`](../rust/steamdb-scraper-rs/cases.jsonl), [`rust-anything.json`](../rust/steamdb-scraper-rs/rust-anything.json)
- **Recording:** 775 cases, 161.3 KB
- **Original:** unchanged
- **Last diff:** 775/775 cases match, 2026-12-27
- **Last gate:** passed, 775/775 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_looks_rate_limited`, `parse_size_to_bytes`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 775/775 cases match

### `src/core/tasks/depot_reconcile.py` in `rust/depot-reconcile-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/depot-reconcile-rs`
- **Source:** [`src/core/tasks/depot_reconcile.py`](../src/core/tasks/depot_reconcile.py)
- **Crate:** [`rust/depot-reconcile-rs`](../rust/depot-reconcile-rs), Python (`pyo3`): [`src/port.rs`](../rust/depot-reconcile-rs/src/port.rs), [`cases.jsonl`](../rust/depot-reconcile-rs/cases.jsonl), [`rust-anything.json`](../rust/depot-reconcile-rs/rust-anything.json)
- **Recording:** 659 cases, 99.1 KB
- **Original:** unchanged
- **Last diff:** 659/659 cases match, 2026-12-27
- **Last gate:** passed, 659/659 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `installed_manifest_id`, `reconcile_saved_depots`
- **Kept in the original:** `write_depot_file`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 659/659 cases match

### `src/core/verify_flow.py` in `rust/verify-flow-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/verify-flow-rs`
- **Source:** [`src/core/verify_flow.py`](../src/core/verify_flow.py)
- **Crate:** [`rust/verify-flow-rs`](../rust/verify-flow-rs), Python (`pyo3`): [`src/port.rs`](../rust/verify-flow-rs/src/port.rs), [`cases.jsonl`](../rust/verify-flow-rs/cases.jsonl), [`rust-anything.json`](../rust/verify-flow-rs/rust-anything.json)
- **Recording:** 230 cases, 22.9 KB
- **Original:** unchanged
- **Last diff:** 230/230 cases match, 2026-12-27
- **Last gate:** passed, 230/230 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `resolve_live_gids`
- **Kept in the original:** `read_bundle_gids`, `extract_bundle_token`, `get_live_depots`, `decide_verify_source`, `refresh_via_provider`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 230/230 cases match

### `src/deps/steamless.py` in `rust/steamless-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/steamless-rs`
- **Source:** [`src/deps/steamless.py`](../src/deps/steamless.py)
- **Crate:** [`rust/steamless-rs`](../rust/steamless-rs), Python (`pyo3`): [`src/port.rs`](../rust/steamless-rs/src/port.rs), [`cases.jsonl`](../rust/steamless-rs/cases.jsonl), [`rust-anything.json`](../rust/steamless-rs/rust-anything.json)
- **Recording:** 1627 cases, 253.7 KB
- **Original:** unchanged
- **Last diff:** 1627/1627 cases match, 2026-12-27
- **Last gate:** passed, 1627/1627 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `align_up`, `pattern_find`, `steam_xor`, `xtea_decrypt_pass2`
- **Kept in the original:** `AesHelper`, `Section`, `PEFile`, `Options`, `Variant10x86`, `Variant20x86`, `Variant21x86`, `Variant30x86`, `Variant30x64`, `Variant31x86`, `Variant31x64`, `DSSProtector`, `xtea_decrypt_pass1`, `unpack`, `main`, `VARIANTS`
- **Switched on:** yes
- **Last change:** 2026-12-24: switched on, 1627/1627 cases match

### `src/ui/dialogs/depot_selection/depot_metadata.py` in `rust/depot-metadata-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/depot-metadata-rs`
- **Source:** [`src/ui/dialogs/depot_selection/depot_metadata.py`](../src/ui/dialogs/depot_selection/depot_metadata.py)
- **Crate:** [`rust/depot-metadata-rs`](../rust/depot-metadata-rs), Python (`pyo3`): [`src/port.rs`](../rust/depot-metadata-rs/src/port.rs), [`cases.jsonl`](../rust/depot-metadata-rs/cases.jsonl), [`rust-anything.json`](../rust/depot-metadata-rs/rust-anything.json)
- **Recording:** 374 cases, 39.0 KB
- **Original:** unchanged
- **Last diff:** 374/374 cases match, 2026-12-27
- **Last gate:** passed, 374/374 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `is_placeholder_desc`, `needs_name`, `needs_size`, `manifest_size`
- **Kept in the original:** `merge_enrichments`, `load_ini_names`, `resolve_missing_metadata`, `manifest_dirs`, `manifest_on_disk`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 374/374 cases match

### `src/ui/dialogs/depot_selection/executable_probe.py` in `rust/executable-probe-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/executable-probe-rs`
- **Source:** [`src/ui/dialogs/depot_selection/executable_probe.py`](../src/ui/dialogs/depot_selection/executable_probe.py)
- **Crate:** [`rust/executable-probe-rs`](../rust/executable-probe-rs), Python (`pyo3`): [`src/port.rs`](../rust/executable-probe-rs/src/port.rs), [`cases.jsonl`](../rust/executable-probe-rs/cases.jsonl), [`rust-anything.json`](../rust/executable-probe-rs/rust-anything.json)
- **Recording:** 132 cases, 20.3 KB
- **Original:** unchanged
- **Last diff:** 132/132 cases match, 2026-12-27
- **Last gate:** passed, 132/132 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `executable_filename`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 132/132 cases match

### `src/ui/dialogs/depot_selection/rules.py` in `rust/rules-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/rules-rs`
- **Source:** [`src/ui/dialogs/depot_selection/rules.py`](../src/ui/dialogs/depot_selection/rules.py)
- **Crate:** [`rust/rules-rs`](../rust/rules-rs), Python (`pyo3`): [`src/port.rs`](../rust/rules-rs/src/port.rs), [`cases.jsonl`](../rust/rules-rs/cases.jsonl), [`rust-anything.json`](../rust/rules-rs/rust-anything.json)
- **Recording:** 729 cases, 170.1 KB
- **Original:** unchanged
- **Last diff:** 729/729 cases match, 2026-12-27
- **Last gate:** passed, 729/729 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `is_bonus_or_media_depot`, `get_smart_default_depots`, `format_size`, `get_effective_single_depot`
- **Kept in the original:** `is_effectively_single_depot`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 729/729 cases match

### `src/ui/dialogs/depot_selection/selection_policy.py` in `rust/selection-policy-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/selection-policy-rs`
- **Source:** [`src/ui/dialogs/depot_selection/selection_policy.py`](../src/ui/dialogs/depot_selection/selection_policy.py)
- **Crate:** [`rust/selection-policy-rs`](../rust/selection-policy-rs), Python (`pyo3`): [`src/port.rs`](../rust/selection-policy-rs/src/port.rs), [`cases.jsonl`](../rust/selection-policy-rs/cases.jsonl), [`rust-anything.json`](../rust/selection-policy-rs/rust-anything.json)
- **Recording:** 1189 cases, 224.4 KB
- **Original:** unchanged
- **Last diff:** 1189/1189 cases match, 2026-12-27
- **Last gate:** passed, 1189/1189 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `counts_toward_select_all`, `depot_data`, `is_dlc_row`, `platform_label`, `edition_clean_name`, `edition_button_text`, `edition_button_tooltip`
- **Kept in the original:** `DepotRowFacts`, `DlcAutoSelection`, `EditionChoice`, `EditionMenuGroup`, `dlc_auto_selection`, `recommended_depots`, `edition_menu`, `tr`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 1189/1189 cases match

### `src/ui/dialogs/storage_lock.py` in `rust/storage-lock-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/storage-lock-rs`
- **Source:** [`src/ui/dialogs/storage_lock.py`](../src/ui/dialogs/storage_lock.py)
- **Crate:** [`rust/storage-lock-rs`](../rust/storage-lock-rs), Python (`pyo3`): [`src/port.rs`](../rust/storage-lock-rs/src/port.rs), [`cases.jsonl`](../rust/storage-lock-rs/cases.jsonl), [`rust-anything.json`](../rust/storage-lock-rs/rust-anything.json)
- **Recording:** 294 cases, 30.7 KB
- **Original:** unchanged
- **Last diff:** 294/294 cases match, 2026-12-27
- **Last gate:** passed, 294/294 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_shorten_path`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 294/294 cases match

### `src/ui/text_menus.py` in `rust/text-menus-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/text-menus-rs`
- **Source:** [`src/ui/text_menus.py`](../src/ui/text_menus.py)
- **Crate:** [`rust/text-menus-rs`](../rust/text-menus-rs), Python (`pyo3`): [`src/port.rs`](../rust/text-menus-rs/src/port.rs), [`cases.jsonl`](../rust/text-menus-rs/cases.jsonl), [`rust-anything.json`](../rust/text-menus-rs/rust-anything.json)
- **Recording:** 2370 cases, 412.9 KB
- **Original:** unchanged
- **Last diff:** 2370/2370 cases match, 2026-12-27
- **Last gate:** passed, 2370/2370 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_calculate_os_priority`, `_calculate_lang_priority`, `_sort_depots`, `_format_size`, `_format_os`, `_parse_numeric_selection`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-27: switched on, 2370/2370 cases match

### `src/utils/activity.py` in `rust/activity-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/activity-rs`
- **Source:** [`src/utils/activity.py`](../src/utils/activity.py)
- **Crate:** [`rust/activity-rs`](../rust/activity-rs), Python (`pyo3`): [`src/port.rs`](../rust/activity-rs/src/port.rs), [`cases.jsonl`](../rust/activity-rs/cases.jsonl), [`rust-anything.json`](../rust/activity-rs/rust-anything.json)
- **Recording:** 211 cases, 16.9 KB
- **Original:** unchanged
- **Last diff:** 211/211 cases match, 2026-12-27
- **Last gate:** passed, 211/211 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `is_our_logger`
- **Kept in the original:** `log_event`, `log_quiet`, `log_step`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 211/211 cases match

### `src/utils/assella_pending.py` in `rust/assella-pending-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/assella-pending-rs`
- **Source:** [`src/utils/assella_pending.py`](../src/utils/assella_pending.py)
- **Crate:** [`rust/assella-pending-rs`](../rust/assella-pending-rs), Python (`pyo3`): [`src/port.rs`](../rust/assella-pending-rs/src/port.rs), [`cases.jsonl`](../rust/assella-pending-rs/cases.jsonl), [`rust-anything.json`](../rust/assella-pending-rs/rust-anything.json)
- **Recording:** 140 cases, 27.3 KB
- **Original:** unchanged
- **Last diff:** 140/140 cases match, 2026-12-27
- **Last gate:** passed, 140/140 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_extract_additional_apps_with_metadata`, `_extract_dlc_data_appids`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-27: switched on, 140/140 cases match

### `src/utils/assfixer.py` in `rust/assfixer-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/assfixer-rs`
- **Source:** [`src/utils/assfixer.py`](../src/utils/assfixer.py)
- **Crate:** [`rust/assfixer-rs`](../rust/assfixer-rs), Python (`pyo3`): [`src/port.rs`](../rust/assfixer-rs/src/port.rs), [`cases.jsonl`](../rust/assfixer-rs/cases.jsonl), [`rust-anything.json`](../rust/assfixer-rs/rust-anything.json)
- **Recording:** 1669 cases, 218.4 KB
- **Original:** unchanged
- **Last diff:** 1669/1669 cases match, 2026-12-27
- **Last gate:** passed, 1669/1669 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `extract_template_yaml`, `sanitize_title`, `infer_key_types`, `dedup_list`, `dedup_map`, `is_generic_or_missing_comment`, `merge_config`
- **Kept in the original:** `ConfigEntry`, `SimpleYAMLReader`, `info`, `ok`, `warn`, `error`, `get_bundled_or_cached_template`, `get_boot_template`, `fetch_template`, `get_app_details`, `get_formatted_name`, `get_depot_to_app_map`, `resolve_missing_names`, `fetch_raw_app_info`, `resolve_and_print_manifests`, `validate_config`, `make_backup_with_rotation`, `get_latest_backup_path`, `restore_latest_backup`, `run_boot_config_check`, `check_config_status`, `repair_and_sync_config`, `restore_config_backup`, `has_config_backup`, `run_asshead_migration`, `main`, `DEFAULT_CONFIG_PATH`
- **Switched on:** yes
- **Last change:** 2026-12-27: switched on, 1669/1669 cases match

### `src/utils/atom_pending.py` in `rust/atom-pending-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/atom-pending-rs`
- **Source:** [`src/utils/atom_pending.py`](../src/utils/atom_pending.py)
- **Crate:** [`rust/atom-pending-rs`](../rust/atom-pending-rs), Python (`pyo3`): [`src/port.rs`](../rust/atom-pending-rs/src/port.rs), [`cases.jsonl`](../rust/atom-pending-rs/cases.jsonl), [`rust-anything.json`](../rust/atom-pending-rs/rust-anything.json)
- **Recording:** 242 cases, 19.4 KB
- **Original:** unchanged
- **Last diff:** 242/242 cases match, 2026-12-27
- **Last gate:** passed, 242/242 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_read_acf`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 242/242 cases match

### `src/utils/auto_tune.py` in `rust/auto-tune-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/auto-tune-rs`
- **Source:** [`src/utils/auto_tune.py`](../src/utils/auto_tune.py)
- **Crate:** [`rust/auto-tune-rs`](../rust/auto-tune-rs), Python (`pyo3`): [`src/port.rs`](../rust/auto-tune-rs/src/port.rs), [`cases.jsonl`](../rust/auto-tune-rs/cases.jsonl), [`rust-anything.json`](../rust/auto-tune-rs/rust-anything.json)
- **Recording:** 2019 cases, 246.5 KB
- **Original:** unchanged
- **Last diff:** 2019/2019 cases match, 2026-12-27
- **Last gate:** passed, 2019/2019 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `clamp`, `should_learn`, `decide_next`, `get_cmd_concurrency`, `set_cmd_concurrency`, `format_speed`
- **Kept in the original:** `read_int`, `read_bool`, `read_float`, `is_auto_enabled`, `get_cap`, `get_storage_tag`, `get_connection_id`, `get_start_concurrency`, `get_learned_display`, `record_result`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 2019/2019 cases match

### `src/utils/branch_helpers.py` in `rust/branch-helpers-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/branch-helpers-rs`
- **Source:** [`src/utils/branch_helpers.py`](../src/utils/branch_helpers.py)
- **Crate:** [`rust/branch-helpers-rs`](../rust/branch-helpers-rs), Python (`pyo3`): [`src/port.rs`](../rust/branch-helpers-rs/src/port.rs), [`cases.jsonl`](../rust/branch-helpers-rs/cases.jsonl), [`rust-anything.json`](../rust/branch-helpers-rs/rust-anything.json)
- **Recording:** 276 cases, 31.0 KB
- **Original:** unchanged
- **Last diff:** 276/276 cases match, 2026-12-27
- **Last gate:** passed, 276/276 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `resolve_branch_manifest_gid`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-24: switched on, 276/276 cases match

### `src/utils/cef_store_injector.py` in `rust/cef-store-injector-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/cef-store-injector-rs`
- **Source:** [`src/utils/cef_store_injector.py`](../src/utils/cef_store_injector.py)
- **Crate:** [`rust/cef-store-injector-rs`](../rust/cef-store-injector-rs), Python (`pyo3`): [`src/port.rs`](../rust/cef-store-injector-rs/src/port.rs), [`cases.jsonl`](../rust/cef-store-injector-rs/cases.jsonl), [`rust-anything.json`](../rust/cef-store-injector-rs/rust-anything.json)
- **Recording:** 267 cases, 36.6 KB
- **Original:** unchanged
- **Last diff:** 267/267 cases match, 2026-12-27
- **Last gate:** passed, 267/267 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_extract_appid`, `_build_inject_script`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 267/267 cases match

### `src/utils/color_utils.py` in `rust/color-utils-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/color-utils-rs`
- **Source:** [`src/utils/color_utils.py`](../src/utils/color_utils.py)
- **Crate:** [`rust/color-utils-rs`](../rust/color-utils-rs), Python (`pyo3`): [`src/port.rs`](../rust/color-utils-rs/src/port.rs), [`cases.jsonl`](../rust/color-utils-rs/cases.jsonl), [`rust-anything.json`](../rust/color-utils-rs/rust-anything.json)
- **Recording:** 512 cases, 70.8 KB
- **Original:** unchanged
- **Last diff:** 512/512 cases match, 2026-12-27
- **Last gate:** passed, 512/512 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `get_relative_luminance`, `get_contrast_ratio`
- **Kept in the original:** `get_cached_thumbnail_color`, `flush_color_cache`, `extract_dominant_color`, `get_best_foreground_color`, `is_light_color`, `surface_overlay_rgb`, `get_raised_surface_tokens`, `get_dark_container_color`, `get_semantic_colors`, `get_grayscale_color`, `make_svg_icon`, `render_svg_pixmap`, `load_assella_app_icon`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 512/512 cases match

### `src/utils/companions.py` in `rust/companions-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/companions-rs`
- **Source:** [`src/utils/companions.py`](../src/utils/companions.py)
- **Crate:** [`rust/companions-rs`](../rust/companions-rs), Python (`pyo3`): [`src/port.rs`](../rust/companions-rs/src/port.rs), [`cases.jsonl`](../rust/companions-rs/cases.jsonl), [`rust-anything.json`](../rust/companions-rs/rust-anything.json)
- **Recording:** 274 cases, 27.2 KB
- **Original:** unchanged
- **Last diff:** 274/274 cases match, 2026-12-27
- **Last gate:** passed, 274/274 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_version_tuple`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 274/274 cases match

### `src/utils/component_manager.py` in `rust/component-manager-rs`

- **Status:** gate passed, switched on
- **Source:** [`src/utils/component_manager.py`](../src/utils/component_manager.py)
- **Crate:** [`rust/component-manager-rs`](../rust/component-manager-rs), Python (`pyo3`): [`src/port.rs`](../rust/component-manager-rs/src/port.rs), [`cases.jsonl`](../rust/component-manager-rs/cases.jsonl), [`rust-anything.json`](../rust/component-manager-rs/rust-anything.json), [`report/REPORT.md`](../rust/component-manager-rs/report/REPORT.md)
- **Recording:** 280 cases, 39.9 KB
- **Original:** unchanged
- **Last diff:** 280/280 cases match, 2026-12-27
- **Last gate:** passed, 280/280 cases match, 2026-12-27
- **Speed:** 122.0x slower (`report`, 2026-12-27 (previous port))
- **In Rust:** `_install_dir_name`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 280/280 cases match

### `src/utils/depot_tag_helpers.py` in `rust/depot-tag-helpers-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/depot-tag-helpers-rs`
- **Source:** [`src/utils/depot_tag_helpers.py`](../src/utils/depot_tag_helpers.py)
- **Crate:** [`rust/depot-tag-helpers-rs`](../rust/depot-tag-helpers-rs), Python (`pyo3`): [`src/port.rs`](../rust/depot-tag-helpers-rs/src/port.rs), [`cases.jsonl`](../rust/depot-tag-helpers-rs/cases.jsonl), [`rust-anything.json`](../rust/depot-tag-helpers-rs/rust-anything.json)
- **Recording:** 974 cases, 90.6 KB
- **Original:** unchanged
- **Last diff:** 974/974 cases match, 2026-12-27
- **Last gate:** passed, 974/974 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `extract_language_code`, `extract_arch_code`, `get_os_tag`, `get_os_display_name`
- **Kept in the original:** `get_os_icon`, `format_depot_row_label`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 974/974 cases match

### `src/utils/depot_utils.py` in `rust/depot-utils-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/depot-utils-rs`
- **Source:** [`src/utils/depot_utils.py`](../src/utils/depot_utils.py)
- **Crate:** [`rust/depot-utils-rs`](../rust/depot-utils-rs), Python (`pyo3`): [`src/port.rs`](../rust/depot-utils-rs/src/port.rs), [`cases.jsonl`](../rust/depot-utils-rs/cases.jsonl), [`rust-anything.json`](../rust/depot-utils-rs/rust-anything.json)
- **Recording:** 1563 cases, 154.3 KB
- **Original:** unchanged
- **Last diff:** 1563/1563 cases match, 2026-12-27
- **Last gate:** passed, 1563/1563 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `extract_depot_ids`, `is_redist_or_dependency`, `is_zero_byte_depot`, `extract_depot_size`, `is_os_filtered`, `_is_not_in_branch`, `iter_depot_manifest_gids`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 1558/1558 cases match

### `src/utils/desktop_shortcuts.py` in `rust/desktop-shortcuts-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/desktop-shortcuts-rs`
- **Source:** [`src/utils/desktop_shortcuts.py`](../src/utils/desktop_shortcuts.py)
- **Crate:** [`rust/desktop-shortcuts-rs`](../rust/desktop-shortcuts-rs), Python (`pyo3`): [`src/port.rs`](../rust/desktop-shortcuts-rs/src/port.rs), [`cases.jsonl`](../rust/desktop-shortcuts-rs/cases.jsonl), [`rust-anything.json`](../rust/desktop-shortcuts-rs/rust-anything.json)
- **Recording:** 1 case, 58 bytes
- **Original:** unchanged
- **Last diff:** 1/1 case matches, 2026-12-27
- **Last gate:** passed, 1/1 case matches, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `supported`
- **Kept in the original:** `find_shortcut`, `has_shortcut`, `create_shortcut`, `remove_shortcut`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 1/1 case matches

### `src/utils/dlc_helpers.py` in `rust/dlc-helpers-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/dlc-helpers-rs`
- **Source:** [`src/utils/dlc_helpers.py`](../src/utils/dlc_helpers.py)
- **Crate:** [`rust/dlc-helpers-rs`](../rust/dlc-helpers-rs), Python (`pyo3`): [`src/port.rs`](../rust/dlc-helpers-rs/src/port.rs), [`cases.jsonl`](../rust/dlc-helpers-rs/cases.jsonl), [`rust-anything.json`](../rust/dlc-helpers-rs/rust-anything.json)
- **Recording:** 1326 cases, 306.7 KB
- **Original:** unchanged
- **Last diff:** 1326/1326 cases match, 2026-12-27
- **Last gate:** passed, 1326/1326 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `is_dlc_depot`, `is_base_game_main_depot`, `filter_dlc_depots_only`
- **Kept in the original:** `DlcCandidate`, `DlcDiscovery`, `build_app_to_depots_map`, `resolve_dlc_mapping_for_selection`, `is_dlc_only_mode`, `is_dlc_only_context`, `discover_dlc_depots`, `get_dlc_only_info`, `get_all_dlcs_for_app`, `is_goldberg_applied`, `restore_goldberg_backups`, `get_base_depot_ids_for_app`, `get_installed_depot_ids`, `resolve_depot_scope`, `get_saved_depot_selection`, `purge_and_sanitize_for_dlc_only`, `sync_dlc_only_sls_config`, `get_dlc_uninstall_message`, `has_game_dlcs`, `get_injected_dlcs_from_config`, `get_owned_dlcs_from_steam`, `enrich_dlc_names_with_byparr_or_store`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 1326/1326 cases match

### `src/utils/edition_catalog.py` in `rust/edition-catalog-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/edition-catalog-rs`
- **Source:** [`src/utils/edition_catalog.py`](../src/utils/edition_catalog.py)
- **Crate:** [`rust/edition-catalog-rs`](../rust/edition-catalog-rs), Python (`pyo3`): [`src/port.rs`](../rust/edition-catalog-rs/src/port.rs), [`cases.jsonl`](../rust/edition-catalog-rs/cases.jsonl), [`rust-anything.json`](../rust/edition-catalog-rs/rust-anything.json)
- **Recording:** 385 cases, 43.0 KB
- **Original:** unchanged
- **Last diff:** 385/385 cases match, 2026-12-27
- **Last gate:** passed, 385/385 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `is_currency_option`
- **Kept in the original:** `clean_package_name`, `fetch_app_facts`, `get_app_name`, `get_supported_platforms`, `get_dlc_appids`, `discover_bundle_ids`, `fetch_bundles_batch`, `fetch_bundle`, `bundle_editions`, `fetch_store_packages`, `fetch_package_apps_batch`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 385/385 cases match

### `src/utils/edition_helpers.py` in `rust/edition-helpers-rs`

- **Status:** gate passed, switched on
- **Source:** [`src/utils/edition_helpers.py`](../src/utils/edition_helpers.py)
- **Crate:** [`rust/edition-helpers-rs`](../rust/edition-helpers-rs), Python (`pyo3`): [`src/port.rs`](../rust/edition-helpers-rs/src/port.rs), [`cases.jsonl`](../rust/edition-helpers-rs/cases.jsonl), [`rust-anything.json`](../rust/edition-helpers-rs/rust-anything.json), [`report/REPORT.md`](../rust/edition-helpers-rs/report/REPORT.md)
- **Recording:** 834 cases, 103.8 KB
- **Original:** unchanged
- **Last diff:** 834/834 cases match, 2026-12-27
- **Last gate:** passed, 834/834 cases match, 2026-12-27
- **Speed:** 1.2x faster (`report`, 2026-12-25)
- **In Rust:** `clean_package_name`, `make_short_edition_name`, `match_selection_to_edition`
- **Kept in the original:** `get_available_platforms`, `get_default_platform`, `fetch_store_packages`, `fetch_package_contents_batch`, `resolve_edition_depots`, `resolve_multi_platform_editions`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 834/834 cases match

### `src/utils/executable_scanner.py` in `rust/executable-scanner-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/executable-scanner-rs`
- **Source:** [`src/utils/executable_scanner.py`](../src/utils/executable_scanner.py)
- **Crate:** [`rust/executable-scanner-rs`](../rust/executable-scanner-rs), Python (`pyo3`): [`src/port.rs`](../rust/executable-scanner-rs/src/port.rs), [`cases.jsonl`](../rust/executable-scanner-rs/cases.jsonl), [`rust-anything.json`](../rust/executable-scanner-rs/rust-anything.json)
- **Recording:** 254 cases, 28.4 KB
- **Original:** unchanged
- **Last diff:** 254/254 cases match, 2026-12-27
- **Last gate:** passed, 254/254 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `format_size`, `is_ignored_exe`
- **Kept in the original:** `scan_game_executables`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 254/254 cases match

### `src/utils/game_modes.py` in `rust/game-modes-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/game-modes-rs`
- **Source:** [`src/utils/game_modes.py`](../src/utils/game_modes.py)
- **Crate:** [`rust/game-modes-rs`](../rust/game-modes-rs), Python (`pyo3`): [`src/port.rs`](../rust/game-modes-rs/src/port.rs), [`cases.jsonl`](../rust/game-modes-rs/cases.jsonl), [`rust-anything.json`](../rust/game-modes-rs/rust-anything.json)
- **Recording:** 67 cases, 6.2 KB
- **Original:** unchanged
- **Last diff:** 67/67 cases match, 2026-12-27
- **Last gate:** passed, 67/67 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `is_accela_managed`, `is_atom_managed`
- **Kept in the original:** `resolve_install_layout`, `is_standalone_game`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 67/67 cases match

### `src/utils/helpers.py` in `rust/helpers-rs`

- **Status:** gate passed, switched on
- **Source:** [`src/utils/helpers.py`](../src/utils/helpers.py)
- **Crate:** [`rust/helpers-rs`](../rust/helpers-rs), Python (`pyo3`): [`src/port.rs`](../rust/helpers-rs/src/port.rs), [`cases.jsonl`](../rust/helpers-rs/cases.jsonl), [`rust-anything.json`](../rust/helpers-rs/rust-anything.json), [`report/REPORT.md`](../rust/helpers-rs/report/REPORT.md)
- **Recording:** 31 cases, 2.6 KB
- **Original:** unchanged
- **Last diff:** 31/31 cases match, 2026-12-27
- **Last gate:** passed, 31/31 cases match, 2026-12-27
- **Speed:** 1.3x faster (`report`, 2026-12-25)
- **In Rust:** `format_bytes`
- **Kept in the original:** `is_arm64`, `is_nixos`, `is_armada_os`, `get_dotnet_env`, `get_dotnet_path`, `install_dotnet_9`, `ensure_dotnet_availability`, `resource_path`, `get_base_path`, `get_cache_dir`, `get_manifests_dir`, `get_data_dir`, `get_data_file_path`, `migrate_databases_to_db_folder`, `get_slscheevo_path`, `get_schema_grabber_path`, `get_slscheevo_save_path`, `is_running_in_pyinstaller`, `check_venv`, `get_venv_path`, `get_venv_python`, `get_venv_activate`, `add_gradient_border`, `create_slider_setting`, `create_checkbox_setting`, `create_text_setting`, `create_color_setting`, `create_font_setting`, `create_font_from_settings`, `get_machine_id`, `get_encryption_key`, `encrypt_string`, `decrypt_string`, `get_steam_stats_dir`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 31/31 cases match

### `src/utils/i18n.py` in `rust/i18n-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/i18n-rs`
- **Source:** [`src/utils/i18n.py`](../src/utils/i18n.py)
- **Crate:** [`rust/i18n-rs`](../rust/i18n-rs), Python (`pyo3`): [`src/port.rs`](../rust/i18n-rs/src/port.rs), [`cases.jsonl`](../rust/i18n-rs/cases.jsonl), [`rust-anything.json`](../rust/i18n-rs/rust-anything.json)
- **Recording:** 214 cases, 20.1 KB
- **Original:** unchanged
- **Last diff:** 214/214 cases match, 2026-12-27
- **Last gate:** passed, 214/214 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `language_name`
- **Kept in the original:** `available_languages`, `detect_language`, `set_language`, `init_i18n`, `current_language`, `tr`, `t`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 214/214 cases match

### `src/utils/isp_bypass.py` in `rust/isp-bypass-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/isp-bypass-rs`
- **Source:** [`src/utils/isp_bypass.py`](../src/utils/isp_bypass.py)
- **Crate:** [`rust/isp-bypass-rs`](../rust/isp-bypass-rs), Python (`pyo3`): [`src/port.rs`](../rust/isp-bypass-rs/src/port.rs), [`cases.jsonl`](../rust/isp-bypass-rs/cases.jsonl), [`rust-anything.json`](../rust/isp-bypass-rs/rust-anything.json)
- **Recording:** 1 case, 134 bytes
- **Original:** unchanged
- **Last diff:** 1/1 case matches, 2026-12-27
- **Last gate:** passed, 1/1 case matches, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `get_default_wirecutter_endpoint`
- **Kept in the original:** `TorManager`, `get_assella_proxy_token`, `HubcapRateLimitError`, `get_wirecutter_endpoint`, `get_custom_proxy`, `rewrite_url_for_wirecutter`, `categorize_error`, `is_html_or_blocked_payload`, `test_gateway_direct`, `test_gateway_doh`, `test_gateway_tor`, `test_gateway_wirecutter`, `test_gateway_proxy`, `resolve_doh`, `execute_hubcap_request`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 1/1 case matches

### `src/utils/kuroko/config.py` in `rust/kuroko-config-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/kuroko-config-rs`
- **Source:** [`src/utils/kuroko/config.py`](../src/utils/kuroko/config.py)
- **Crate:** [`rust/kuroko-config-rs`](../rust/kuroko-config-rs), Python (`pyo3`): [`src/port.rs`](../rust/kuroko-config-rs/src/port.rs), [`cases.jsonl`](../rust/kuroko-config-rs/cases.jsonl), [`rust-anything.json`](../rust/kuroko-config-rs/rust-anything.json)
- **Recording:** 370 cases, 63.4 KB
- **Original:** unchanged
- **Last diff:** 370/370 cases match, 2026-12-27
- **Last gate:** passed, 370/370 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `assemble_kuroko_config`
- **Kept in the original:** `_generate_x25519_keypair`, `generate_warp_config`, `get_cached_warp_config_path`, `get_or_create_warp_config`, `assemble_wireproxy_config`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 370/370 cases match

### `src/utils/kuroko/pool.py` in `rust/kuroko-pool-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/kuroko-pool-rs`
- **Source:** [`src/utils/kuroko/pool.py`](../src/utils/kuroko/pool.py)
- **Crate:** [`rust/kuroko-pool-rs`](../rust/kuroko-pool-rs), Python (`pyo3`): [`src/port.rs`](../rust/kuroko-pool-rs/src/port.rs), [`cases.jsonl`](../rust/kuroko-pool-rs/cases.jsonl), [`rust-anything.json`](../rust/kuroko-pool-rs/rust-anything.json)
- **Recording:** 543 cases, 61.4 KB
- **Original:** unchanged
- **Last diff:** 543/543 cases match, 2026-12-27
- **Last gate:** passed, 543/543 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `is_network_or_proxy_error`, `_normalize_proxy_url`
- **Kept in the original:** `StealthPoolManager`, `StealthChoice`, `resolve_stealth_proxy_url`, `prompt_stealth_fallback`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 543/543 cases match

### `src/utils/kuroko/probe.py` in `rust/kuroko-probe-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/kuroko-probe-rs`
- **Source:** [`src/utils/kuroko/probe.py`](../src/utils/kuroko/probe.py)
- **Crate:** [`rust/kuroko-probe-rs`](../rust/kuroko-probe-rs), Python (`pyo3`): [`src/port.rs`](../rust/kuroko-probe-rs/src/port.rs), [`cases.jsonl`](../rust/kuroko-probe-rs/cases.jsonl), [`rust-anything.json`](../rust/kuroko-probe-rs/rust-anything.json)
- **Recording:** 289 cases, 50.7 KB
- **Original:** unchanged
- **Last diff:** 289/289 cases match, 2026-12-27
- **Last gate:** passed, 289/289 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_parse_cf_trace`
- **Kept in the original:** `test_connection`, `probe_alive`, `probe_stealth_ready`, `measure_speed`, `test_and_benchmark_endpoint`, `test_stealth_proxy_connection`
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 289/289 cases match

### `src/utils/kuroko/profiles.py` in `rust/kuroko-profiles-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/kuroko-profiles-rs`
- **Source:** [`src/utils/kuroko/profiles.py`](../src/utils/kuroko/profiles.py)
- **Crate:** [`rust/kuroko-profiles-rs`](../rust/kuroko-profiles-rs), Python (`pyo3`): [`src/port.rs`](../rust/kuroko-profiles-rs/src/port.rs), [`cases.jsonl`](../rust/kuroko-profiles-rs/cases.jsonl), [`rust-anything.json`](../rust/kuroko-profiles-rs/rust-anything.json)
- **Recording:** 240 cases, 165.1 KB
- **Original:** unchanged
- **Last diff:** 240/240 cases match, 2026-12-27
- **Last gate:** passed, 240/240 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `validate_wireguard_config`
- **Kept in the original:** `WireguardProfileManager`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 240/240 cases match

### `src/utils/library_rules.py` in `rust/library-rules-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/library-rules-rs`
- **Source:** [`src/utils/library_rules.py`](../src/utils/library_rules.py)
- **Crate:** [`rust/library-rules-rs`](../rust/library-rules-rs), Python (`pyo3`): [`src/port.rs`](../rust/library-rules-rs/src/port.rs), [`cases.jsonl`](../rust/library-rules-rs/cases.jsonl), [`rust-anything.json`](../rust/library-rules-rs/rust-anything.json)
- **Recording:** 210 cases, 20.8 KB
- **Original:** unchanged
- **Last diff:** 210/210 cases match, 2026-12-27
- **Last gate:** passed, 210/210 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `is_placeholder_game_name`, `is_demo_game_name`
- **Kept in the original:** `resolve_best_game_name`, `extract_depot_ids_from_file`, `all_depots_are_dlc`, `has_decryption_key_for_game`, `compute_directory_size`, `repair_cached_game_names`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 210/210 cases match

### `src/utils/lua_parsing.py` in `rust/lua-parsing-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/lua-parsing-rs`
- **Source:** [`src/utils/lua_parsing.py`](../src/utils/lua_parsing.py)
- **Crate:** [`rust/lua-parsing-rs`](../rust/lua-parsing-rs), Python (`pyo3`): [`src/port.rs`](../rust/lua-parsing-rs/src/port.rs), [`cases.jsonl`](../rust/lua-parsing-rs/cases.jsonl), [`rust-anything.json`](../rust/lua-parsing-rs/rust-anything.json)
- **Recording:** 2851 cases, 292.8 KB
- **Original:** unchanged
- **Last diff:** 2851/2851 cases match, 2026-12-27
- **Last gate:** passed, 2851/2851 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `comment_spans`, `is_placeholder_key`, `is_real_key`, `smart_merge_lua`, `coerce_depot_id`, `coerce_manifest_gid`, `extract_token`, `extract_all_tokens`
- **Kept in the original:** `iter_live_matches`, `find_live`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 2851/2851 cases match

### `src/utils/manifest_verifier.py` in `rust/manifest-verifier-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/manifest-verifier-rs`
- **Source:** [`src/utils/manifest_verifier.py`](../src/utils/manifest_verifier.py)
- **Crate:** [`rust/manifest-verifier-rs`](../rust/manifest-verifier-rs), Python (`pyo3`): [`src/port.rs`](../rust/manifest-verifier-rs/src/port.rs), [`cases.jsonl`](../rust/manifest-verifier-rs/cases.jsonl), [`rust-anything.json`](../rust/manifest-verifier-rs/rust-anything.json)
- **Recording:** 773 cases, 138.8 KB
- **Original:** unchanged
- **Last diff:** 773/773 cases match, 2026-12-27
- **Last gate:** passed, 773/773 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `parse_utc_timestamp`, `verify_hubcap_freshness`, `verify_extracted_zip_manifest`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 773/773 cases match

### `src/utils/paths.py` in `rust/paths-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/paths-rs`
- **Source:** [`src/utils/paths.py`](../src/utils/paths.py)
- **Crate:** [`rust/paths-rs`](../rust/paths-rs), Python (`pyo3`): [`src/port.rs`](../rust/paths-rs/src/port.rs), [`cases.jsonl`](../rust/paths-rs/cases.jsonl), [`rust-anything.json`](../rust/paths-rs/rust-anything.json)
- **Recording:** 422 cases, 39.0 KB
- **Original:** unchanged
- **Last diff:** 422/422 cases match, 2026-12-27
- **Last gate:** passed, 422/422 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `is_blacklisted_system_path`, `is_valid_download_directory`
- **Kept in the original:** `Paths`, `get_jumpscare_gif`, `normalize_to_library_root`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on (it was already on)

### `src/utils/plugin_games.py` in `rust/plugin-games-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/plugin-games-rs`
- **Source:** [`src/utils/plugin_games.py`](../src/utils/plugin_games.py)
- **Crate:** [`rust/plugin-games-rs`](../rust/plugin-games-rs), Python (`pyo3`): [`src/port.rs`](../rust/plugin-games-rs/src/port.rs), [`cases.jsonl`](../rust/plugin-games-rs/cases.jsonl), [`rust-anything.json`](../rust/plugin-games-rs/rust-anything.json)
- **Recording:** 1192 cases, 180.8 KB
- **Original:** unchanged
- **Last diff:** 1192/1192 cases match, 2026-12-27
- **Last gate:** passed, 1192/1192 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `build_depot_comment`, `build_key_comment`, `comment_has_owner_tag`
- **Kept in the original:** `PluginLibraryCorruptError`, `get_plugin_library_path`, `load_plugin_library`, `save_plugin_library`, `is_valid_plugin_record`, `get_plugin_game`, `is_plugin_game`, `get_all_plugin_games`, `get_game_for_depot`, `build_dlc_reverse_map`, `register_plugin_game`, `unregister_plugin_game`, `convert_plugin_game_to_accela`, `sync_plugin_game_to_config`, `sync_all_plugin_games_to_config`, `get_atom_game_install_info`, `get_atom_game_install_path`, `collect_game_depots_and_keys`, `revert_goldberg_if_applied`, `revert_eos_proxy_if_applied`, `detect_migration_complications`, `can_use_atom_mode`, `refetch_missing_keys`, `migrate_game_to_atom`, `batch_convert_games_to_atom`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 1192/1192 cases match

### `src/utils/plugin_manager.py` in `rust/plugin-manager-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/plugin-manager-rs`
- **Source:** [`src/utils/plugin_manager.py`](../src/utils/plugin_manager.py)
- **Crate:** [`rust/plugin-manager-rs`](../rust/plugin-manager-rs), Python (`pyo3`): [`src/port.rs`](../rust/plugin-manager-rs/src/port.rs), [`cases.jsonl`](../rust/plugin-manager-rs/cases.jsonl), [`rust-anything.json`](../rust/plugin-manager-rs/rust-anything.json)
- **Recording:** 533 cases, 73.1 KB
- **Original:** unchanged
- **Last diff:** 533/533 cases match, 2026-12-27
- **Last gate:** passed, 533/533 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `read_plugin_meta`, `extract_plugin_version`
- **Kept in the original:** `offline_manifest`, `manifest_plugin_names`, `get_essential_plugin_names`, `plugin_policy`, `is_plugin_wanted`, `calculate_sha256`, `get_cached_plugin_path`, `get_cached_manifest_path`, `verify_manifest_signature`, `fetch_plugins_manifest`, `get_manifest_source`, `get_manifest_plugin_info`, `get_retired_plugins`, `is_plugin_deployable`, `is_plugin_installed`, `get_plugin_role`, `is_interceptor_plugin`, `is_ticket_splicer`, `get_companion_plugin_filenames`, `get_plugin_version`, `download_plugin`, `is_plugin_installed_and_valid`, `is_plugin_check_bypassed`, `enforce_plugin_policy`, `archive_redundant_legacy_plugins`, `get_active_interceptor_filename`, `are_all_plugins_installed`, `are_plugins_present`, `get_plugin_status`, `deploy_plugin`, `undeploy_plugin`, `is_plugin_user_disabled`, `set_plugin_user_disabled`, `get_default_interceptor_from_manifest`, `deploy_all_plugins`, `autodeploy_lobster_if_needed`, `sync_plugins_if_enabled`, `plan_plugin_maintenance`, `snooze_plugin_actions`, `apply_plugin_actions`, `run_plugin_maintenance`, `find_unlisted_plugins`, `detect_non_katamari_plugins`, `archive_unlisted_plugins`, `archive_non_katamari_plugins`, `check_and_prompt_legacy_plugins`, `get_plugins_cache_dir`, `R2_PLUGINS_BASE_URL`, `FALLBACK_COMPANION_PLUGINS`, `get_plugins_manifest`, `get_active_download_plugin`, `get_plugin_state`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 533/533 cases match

### `src/utils/release_gate.py` in `rust/release-gate-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/release-gate-rs`
- **Source:** [`src/utils/release_gate.py`](../src/utils/release_gate.py)
- **Crate:** [`rust/release-gate-rs`](../rust/release-gate-rs), Python (`pyo3`): [`src/port.rs`](../rust/release-gate-rs/src/port.rs), [`cases.jsonl`](../rust/release-gate-rs/cases.jsonl), [`rust-anything.json`](../rust/release-gate-rs/rust-anything.json)
- **Recording:** 200 cases, 47.2 KB
- **Original:** unchanged
- **Last diff:** 200/200 cases match, 2026-12-27
- **Last gate:** passed, 200/200 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `unreleased_tooltip`
- **Kept in the original:** `ReleaseGate`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 200/200 cases match

### `src/utils/safe_paths.py` in `rust/safe-paths-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/safe-paths-rs`
- **Source:** [`src/utils/safe_paths.py`](../src/utils/safe_paths.py)
- **Crate:** [`rust/safe-paths-rs`](../rust/safe-paths-rs), Python (`pyo3`): [`src/port.rs`](../rust/safe-paths-rs/src/port.rs), [`cases.jsonl`](../rust/safe-paths-rs/cases.jsonl), [`rust-anything.json`](../rust/safe-paths-rs/rust-anything.json)
- **Recording:** 436 cases, 69.9 KB
- **Original:** unchanged
- **Last diff:** 436/436 cases match, 2026-12-27
- **Last gate:** passed, 436/436 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `safe_path_component`
- **Kept in the original:** `is_within`, `contained_path`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 436/436 cases match

### `src/utils/search_ranking.py` in `rust/search-ranking-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/search-ranking-rs`
- **Source:** [`src/utils/search_ranking.py`](../src/utils/search_ranking.py)
- **Crate:** [`rust/search-ranking-rs`](../rust/search-ranking-rs), Python (`pyo3`): [`src/port.rs`](../rust/search-ranking-rs/src/port.rs), [`cases.jsonl`](../rust/search-ranking-rs/cases.jsonl), [`rust-anything.json`](../rust/search-ranking-rs/rust-anything.json)
- **Recording:** 3386 cases, 391.2 KB
- **Original:** unchanged
- **Last diff:** 3386/3386 cases match, 2026-12-27
- **Last gate:** passed, 3386/3386 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `normalize_for_match`, `extract_game_name`, `extract_app_id`, `manifest_size`, `is_blacklisted`, `is_blacklisted_result`, `is_likely_media_variant`, `relevance_score`, `relevance_sort_key`, `dedupe_results_by_name`, `filter_and_rank_results`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 3386/3386 cases match

### `src/utils/single_instance.py` in `rust/single-instance-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/single-instance-rs`
- **Source:** [`src/utils/single_instance.py`](../src/utils/single_instance.py)
- **Crate:** [`rust/single-instance-rs`](../rust/single-instance-rs), Python (`pyo3`): [`src/port.rs`](../rust/single-instance-rs/src/port.rs), [`cases.jsonl`](../rust/single-instance-rs/cases.jsonl), [`rust-anything.json`](../rust/single-instance-rs/rust-anything.json)
- **Recording:** 1 case, 90 bytes
- **Original:** unchanged
- **Last diff:** 1/1 case matches, 2026-12-27
- **Last gate:** passed, 1/1 case matches, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `get_ipc_server_name`
- **Kept in the original:** `SingleInstanceIPC`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 1/1 case matches

### `src/utils/sls_lua_config.py` in `rust/sls-lua-config-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/sls-lua-config-rs`
- **Source:** [`src/utils/sls_lua_config.py`](../src/utils/sls_lua_config.py)
- **Crate:** [`rust/sls-lua-config-rs`](../rust/sls-lua-config-rs), Python (`pyo3`): [`src/port.rs`](../rust/sls-lua-config-rs/src/port.rs), [`cases.jsonl`](../rust/sls-lua-config-rs/cases.jsonl), [`rust-anything.json`](../rust/sls-lua-config-rs/rust-anything.json)
- **Recording:** 511 cases, 47.4 KB
- **Original:** unchanged
- **Last diff:** 511/511 cases match, 2026-12-27
- **Last gate:** passed, 511/511 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `escape_lua_string`, `is_valid_hubcap_key`
- **Kept in the original:** `get_sls_config_dir`, `get_lobster_conf_path`, `get_hubcap_key_conf_path`, `read_lobster_conf`, `write_lobster_conf`, `generate_hubcap_timestamp`, `sync_hubcap_api_key`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 511/511 cases match

### `src/utils/steam_acf.py` in `rust/steam-acf-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/steam-acf-rs`
- **Source:** [`src/utils/steam_acf.py`](../src/utils/steam_acf.py)
- **Crate:** [`rust/steam-acf-rs`](../rust/steam-acf-rs), Python (`pyo3`): [`src/port.rs`](../rust/steam-acf-rs/src/port.rs), [`cases.jsonl`](../rust/steam-acf-rs/cases.jsonl), [`rust-anything.json`](../rust/steam-acf-rs/rust-anything.json)
- **Recording:** 2386 cases, 487.7 KB
- **Original:** unchanged
- **Last diff:** 2386/2386 cases match, 2026-12-27
- **Last gate:** passed, 2386/2386 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_find_vdf_block`, `_detect_broken_acf`, `_normalize_state_flags`, `_parse_installed_depots`, `_format_depot_entry`, `_merge_installed_depots`, `_insert_installed_depots_block`
- **Kept in the original:** `steam_is_running`, `atomic_write_acf`, `set_acf_state_flags`, `find_appmanifest_path`, `parse_acf_file`, `ensure_acf_has_installed_depots`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 2386/2386 cases match

### `src/utils/steam_install_paths.py` in `rust/steam-install-paths-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/steam-install-paths-rs`
- **Source:** [`src/utils/steam_install_paths.py`](../src/utils/steam_install_paths.py)
- **Crate:** [`rust/steam-install-paths-rs`](../rust/steam-install-paths-rs), Python (`pyo3`): [`src/port.rs`](../rust/steam-install-paths-rs/src/port.rs), [`cases.jsonl`](../rust/steam-install-paths-rs/cases.jsonl), [`rust-anything.json`](../rust/steam-install-paths-rs/rust-anything.json)
- **Recording:** 589 cases, 202.9 KB
- **Original:** unchanged
- **Last diff:** 589/589 cases match, 2026-12-27
- **Last gate:** passed, 589/589 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `describe_untracked_install`, `untracked_install_badge_tooltip`
- **Kept in the original:** `read_acf_installdir`, `find_library_installdir`, `is_install_tracked_by_steam`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 589/589 cases match

### `src/utils/steam_manifest.py` in `rust/steam-manifest-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/steam-manifest-rs`
- **Source:** [`src/utils/steam_manifest.py`](../src/utils/steam_manifest.py)
- **Crate:** [`rust/steam-manifest-rs`](../rust/steam-manifest-rs), Python (`pyo3`): [`src/port.rs`](../rust/steam-manifest-rs/src/port.rs), [`cases.jsonl`](../rust/steam-manifest-rs/cases.jsonl), [`rust-anything.json`](../rust/steam-manifest-rs/rust-anything.json)
- **Recording:** 447 cases, 46.0 KB
- **Original:** unchanged
- **Last diff:** 447/447 cases match, 2026-12-27
- **Last gate:** passed, 447/447 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `sanitize_game_name`, `get_install_folder_name`
- **Kept in the original:** `get_game_directory`, `build_acf_content`, `write_acf_file`, `tolerant_read_zip_member`, `safe_extract_zip`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 447/447 cases match

### `src/utils/steam_updates.py` in `rust/steam-updates-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/steam-updates-rs`
- **Source:** [`src/utils/steam_updates.py`](../src/utils/steam_updates.py)
- **Crate:** [`rust/steam-updates-rs`](../rust/steam-updates-rs), Python (`pyo3`): [`src/port.rs`](../rust/steam-updates-rs/src/port.rs), [`cases.jsonl`](../rust/steam-updates-rs/cases.jsonl), [`rust-anything.json`](../rust/steam-updates-rs/rust-anything.json)
- **Recording:** 10 cases, 834 bytes
- **Original:** unchanged
- **Last diff:** 10/10 cases match, 2026-12-27
- **Last gate:** passed, 10/10 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `is_blocking`
- **Kept in the original:** `candidate_paths`, `find_steam_cfg`, `target_steam_cfg`, `are_steam_updates_blocked`, `set_steam_updates_blocked`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 10/10 cases match

### `src/utils/store_patch.py` in `rust/store-patch-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/store-patch-rs`
- **Source:** [`src/utils/store_patch.py`](../src/utils/store_patch.py)
- **Crate:** [`rust/store-patch-rs`](../rust/store-patch-rs), Python (`pyo3`): [`src/port.rs`](../rust/store-patch-rs/src/port.rs), [`cases.jsonl`](../rust/store-patch-rs/cases.jsonl), [`rust-anything.json`](../rust/store-patch-rs/rust-anything.json)
- **Recording:** 24 cases, 3.7 KB
- **Original:** unchanged
- **Last diff:** 24/24 cases match, 2026-12-27
- **Last gate:** passed, 24/24 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `blockers`
- **Kept in the original:** `shared_settings_path`, `is_enabled`, `set_enabled`, `get_cef_sentinel_path`, `is_cef_sentinel_present`, `set_cef_sentinel_enabled`, `is_decky_running`, `is_uran_managing_store`, `cef_status`, `host_status`, `describe`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 24/24 cases match

### `src/utils/version.py` in `rust/version-rs`

- **Status:** gate passed, switched on
- **Source:** [`src/utils/version.py`](../src/utils/version.py)
- **Crate:** [`rust/version-rs`](../rust/version-rs), Python (`pyo3`): [`src/port.rs`](../rust/version-rs/src/port.rs), [`cases.jsonl`](../rust/version-rs/cases.jsonl), [`rust-anything.json`](../rust/version-rs/rust-anything.json), [`report/REPORT.md`](../rust/version-rs/report/REPORT.md)
- **Recording:** 1422 cases, 217.7 KB
- **Original:** unchanged
- **Last diff:** 1422/1422 cases match, 2026-12-27
- **Last gate:** passed, 1422/1422 cases match, 2026-12-27
- **Speed:** 1.1x slower (`report`, 2026-12-25 (previous port))
- **In Rust:** `normalize_update_server`, `get_r2_channel_manifest_url`, `extract_semver`, `parse_version`, `get_branch_from_version`
- **Kept in the original:** `get_build_date`, `get_build_timestamp`, `get_build_date_display`, `get_effective_update_channel`, `get_platform_key`, `get_expected_platform_assets`, `release_has_matching_assets`, `check_for_updates`, `app_version`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 1422/1422 cases match

### `src/utils/workshop_helpers.py` in `rust/workshop-helpers-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/workshop-helpers-rs`
- **Source:** [`src/utils/workshop_helpers.py`](../src/utils/workshop_helpers.py)
- **Crate:** [`rust/workshop-helpers-rs`](../rust/workshop-helpers-rs), Python (`pyo3`): [`src/port.rs`](../rust/workshop-helpers-rs/src/port.rs), [`cases.jsonl`](../rust/workshop-helpers-rs/cases.jsonl), [`rust-anything.json`](../rust/workshop-helpers-rs/rust-anything.json)
- **Recording:** 805 cases, 81.8 KB
- **Original:** unchanged
- **Last diff:** 805/805 cases match, 2026-12-27
- **Last gate:** passed, 805/805 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `strip_emojis`, `extract_workshop_id`, `parse_workshop_ids`
- **Kept in the original:** `fetch_workshop_details`, `delete_workshop_item`, `check_game_has_workshop`, `has_downloaded_workshop_content`, `check_game_workshop_available_async`, `check_game_has_workshop_async`, `build_prewarmed_workshop_keys`, `is_workshop_key_missing`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 805/805 cases match

### `src/utils/wrapper_metadata.py` in `rust/wrapper-metadata-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/wrapper-metadata-rs`
- **Source:** [`src/utils/wrapper_metadata.py`](../src/utils/wrapper_metadata.py)
- **Crate:** [`rust/wrapper-metadata-rs`](../rust/wrapper-metadata-rs), Python (`pyo3`): [`src/port.rs`](../rust/wrapper-metadata-rs/src/port.rs), [`cases.jsonl`](../rust/wrapper-metadata-rs/cases.jsonl), [`rust-anything.json`](../rust/wrapper-metadata-rs/rust-anything.json)
- **Recording:** 234 cases, 24.4 KB
- **Original:** unchanged
- **Last diff:** 234/234 cases match, 2026-12-27
- **Last gate:** passed, 234/234 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `load_selected_dlcs`
- **Kept in the original:** `persist_selected_dlcs`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 234/234 cases match

### `src/utils/yaml/apps.py` in `rust/yaml-apps-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/yaml-apps-rs`
- **Source:** [`src/utils/yaml/apps.py`](../src/utils/yaml/apps.py)
- **Crate:** [`rust/yaml-apps-rs`](../rust/yaml-apps-rs), Python (`pyo3`): [`src/port.rs`](../rust/yaml-apps-rs/src/port.rs), [`cases.jsonl`](../rust/yaml-apps-rs/cases.jsonl), [`rust-anything.json`](../rust/yaml-apps-rs/rust-anything.json)
- **Recording:** 398 cases, 76.4 KB
- **Original:** unchanged
- **Last diff:** 398/398 cases match, 2026-12-27
- **Last gate:** passed, 398/398 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_append_to_additional_apps`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-26: switched on, 398/398 cases match

### `src/utils/yaml/core.py` in `rust/yaml-core-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/yaml-core-rs`
- **Source:** [`src/utils/yaml/core.py`](../src/utils/yaml/core.py)
- **Crate:** [`rust/yaml-core-rs`](../rust/yaml-core-rs), Python (`pyo3`): [`src/port.rs`](../rust/yaml-core-rs/src/port.rs), [`cases.jsonl`](../rust/yaml-core-rs/cases.jsonl), [`rust-anything.json`](../rust/yaml-core-rs/rust-anything.json)
- **Recording:** 1685 cases, 264.5 KB
- **Original:** unchanged
- **Last diff:** 1685/1685 cases match, 2026-12-27
- **Last gate:** passed, 1685/1685 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_newline_style`, `_get_section_bounds`, `_expand_flow_section_if_needed`, `_find_section_insert_pos`, `_fix_additional_apps_indentation`
- **Kept in the original:** -
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 1685/1685 cases match

### `src/utils/yaml/maintenance.py` in `rust/maintenance-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/maintenance-rs`
- **Source:** [`src/utils/yaml/maintenance.py`](../src/utils/yaml/maintenance.py)
- **Crate:** [`rust/maintenance-rs`](../rust/maintenance-rs), Python (`pyo3`): [`src/port.rs`](../rust/maintenance-rs/src/port.rs), [`cases.jsonl`](../rust/maintenance-rs/cases.jsonl), [`rust-anything.json`](../rust/maintenance-rs/rust-anything.json)
- **Recording:** 716 cases, 152.3 KB
- **Original:** unchanged
- **Last diff:** 716/716 cases match, 2026-12-27
- **Last gate:** passed, 716/716 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `build_bypass_launch_command`, `extract_bypass_exe`, `is_legacy_bypass`
- **Kept in the original:** `backup_config_on_startup`, `harden_existing_config_permissions`, `get_denuvo_games`, `save_denuvo_games`, `clean_denuvo_games_section`, `get_netsock_tools_dir`, `find_existing_netsock_so`, `get_netsock_so_launch_path`, `ensure_netsock_binary`, `get_launch_option`, `add_launch_option`, `remove_launch_option`, `get_bypass_exe`, `set_bypass_exe`, `remove_bypass`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 716/716 cases match

### `src/utils/yaml/sls_settings.py` in `rust/sls-settings-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/sls-settings-rs`
- **Source:** [`src/utils/yaml/sls_settings.py`](../src/utils/yaml/sls_settings.py)
- **Crate:** [`rust/sls-settings-rs`](../rust/sls-settings-rs), Python (`pyo3`): [`src/port.rs`](../rust/sls-settings-rs/src/port.rs), [`cases.jsonl`](../rust/sls-settings-rs/cases.jsonl), [`rust-anything.json`](../rust/sls-settings-rs/rust-anything.json)
- **Recording:** 282 cases, 151.0 KB
- **Original:** unchanged
- **Last diff:** 282/282 cases match, 2026-12-27
- **Last gate:** passed, 282/282 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `format_value`
- **Kept in the original:** `SlsSetting`, `read_sls_settings`, `read_descriptions`, `write_sls_setting`, `ADVANCED_SETTINGS`, `LOGGING_SETTINGS`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 282/282 cases match

### `src/utils/yaml/slssteam.py` in `rust/slssteam-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/slssteam-rs`
- **Source:** [`src/utils/yaml/slssteam.py`](../src/utils/yaml/slssteam.py)
- **Crate:** [`rust/slssteam-rs`](../rust/slssteam-rs), Python (`pyo3`): [`src/port.rs`](../rust/slssteam-rs/src/port.rs), [`cases.jsonl`](../rust/slssteam-rs/cases.jsonl), [`rust-anything.json`](../rust/slssteam-rs/rust-anything.json)
- **Recording:** 45 cases, 4.7 KB
- **Original:** unchanged
- **Last diff:** 45/45 cases match, 2026-12-27
- **Last gate:** passed, 45/45 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `ensure_smart_tickets_enabled`
- **Kept in the original:** `ensure_slssteam_api_enabled`, `ensure_slssteam_logging_enabled`, `is_smart_tickets_enabled`, `ensure_slssteam_prerequisites`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 45/45 cases match

### `src/utils/yaml/tokens.py` in `rust/yaml-tokens-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/yaml-tokens-rs`
- **Source:** [`src/utils/yaml/tokens.py`](../src/utils/yaml/tokens.py)
- **Crate:** [`rust/yaml-tokens-rs`](../rust/yaml-tokens-rs), Python (`pyo3`): [`src/port.rs`](../rust/yaml-tokens-rs/src/port.rs), [`cases.jsonl`](../rust/yaml-tokens-rs/cases.jsonl), [`rust-anything.json`](../rust/yaml-tokens-rs/rust-anything.json)
- **Recording:** 501 cases, 59.0 KB
- **Original:** unchanged
- **Last diff:** 501/501 cases match, 2026-12-27
- **Last gate:** passed, 501/501 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_get_app_tokens_section`, `_fix_app_tokens_indentation`
- **Kept in the original:** `add_app_token`, `get_app_tokens`, `remove_app_token`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 501/501 cases match

### `src/utils/yaml/validation.py` in `rust/yaml-validation-rs`

- **Status:** gate passed, switched on
- **Next step:** measure the speedup with `rust-anything report rust/yaml-validation-rs`
- **Source:** [`src/utils/yaml/validation.py`](../src/utils/yaml/validation.py)
- **Crate:** [`rust/yaml-validation-rs`](../rust/yaml-validation-rs), Python (`pyo3`): [`src/port.rs`](../rust/yaml-validation-rs/src/port.rs), [`cases.jsonl`](../rust/yaml-validation-rs/cases.jsonl), [`rust-anything.json`](../rust/yaml-validation-rs/rust-anything.json)
- **Recording:** 718 cases, 67.6 KB
- **Original:** unchanged
- **Last diff:** 718/718 cases match, 2026-12-27
- **Last gate:** passed, 718/718 cases match, 2026-12-27
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `_sanitize_comment`, `_sanitize_id`, `_is_valid_hex64`
- **Kept in the original:** `_validate_yaml_content`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 718/718 cases match

### `src/utils/yaml/yaml_values.py` in `rust/yaml-values-rs`

- **Status:** gate passed, switched on
- **Source:** [`src/utils/yaml/yaml_values.py`](../src/utils/yaml/yaml_values.py)
- **Crate:** [`rust/yaml-values-rs`](../rust/yaml-values-rs), Python (`pyo3`): [`src/port.rs`](../rust/yaml-values-rs/src/port.rs), [`cases.jsonl`](../rust/yaml-values-rs/cases.jsonl), [`rust-anything.json`](../rust/yaml-values-rs/rust-anything.json), [`report/REPORT.md`](../rust/yaml-values-rs/report/REPORT.md)
- **Recording:** 307 cases, 40.3 KB
- **Original:** unchanged
- **Last diff:** 307/307 cases match, 2026-12-27
- **Last gate:** passed, 307/307 cases match, 2026-12-27
- **Speed:** 6.4x faster (`report`, 2026-12-25)
- **In Rust:** `set_yaml_boolean_content`
- **Kept in the original:** `get_yaml_boolean_value`, `update_yaml_boolean_value`
- **Switched on:** yes
- **Last change:** 2026-12-25: switched on, 307/307 cases match

Regenerate with `rust-anything map --write`. Commit this file: when the original changes upstream, the next map marks every port whose recording it outdated.
