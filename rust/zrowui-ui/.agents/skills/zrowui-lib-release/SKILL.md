---
name: zrowui-lib-release
description: Cut a new release of zrowui itself (vX.Y.Z) and publish it on GitHub with the ready `zrowui` tool. Covers versions, ABI hashes, UPGRADE.txt, generated docs, checks, tools/release.sh and the site. Use when releasing zrowui for apps that depend on it. For packaging or updating end-user desktop apps (via external tools such as Zroship) see zrowui-release.
---

# Release of zrowui (`vX.Y.Z`)

A release is a tag of `github.com/StringNick/zrowui`, which apps depend on, and a GitHub release with the ready `zrowui` tool, which `https://ui.zrow.dev/install.sh` fetches. Do **not** use it to package or ship end-user desktop apps or updaters — see `zrowui-release` (external tools such as Zroship).

## Release Checklist

Run everything from the root of the repository.

### 1. Bump versions, check ABI hashes, guard symlinks

1. Bump `version: "X.Y.Z"` across every `pkg/*/package.blood` and `app/*/package.blood`, and `VERSION` in `app/zrowui_cli/new_cmd.blood`: a new app depends on that tag.
2. Inspect `ABI_HASH` in `pkg/abi/domains.blood` and `EXT_ABI_HASH` in `pkg/abi/ext_abi.blood`. Record both values; if either changed, mark the release breaking for C ABI / extension consumers.
3. Confirm no symlinks exist inside `pkg/` (Blood refuses to load any package containing a symlink, including relative ones):

```sh
grep -rn 'version:' pkg/*/package.blood app/*/package.blood
grep -E 'pub const (ABI_HASH|EXT_ABI_HASH):' pkg/abi/domains.blood pkg/abi/ext_abi.blood
find pkg -type l   # must print nothing
```

### 2. Write `upgrades/vX.Y.Z.txt` and prepend `UPGRADE.txt`

Create `upgrades/vX.Y.Z.txt` using the fixed plain-text template below, then prepend a concise summary section for `vX.Y.Z` to root `UPGRADE.txt` pointing to `upgrades/vX.Y.Z.txt`. Keep every heading literal so humans and agents can parse it deterministically.

Required fields:
- `Version`
- `From`
- `Blood Toolchain`
- `ABI Hashes`
- `Breaking Changes`
- `Renamed / Removed Symbols`
- `Before -> After Migration`
- `Remote Dependency Pin` (exact `blood pkg add` command + `Dep` snippet + transitive `Grant` note)
- `Verify`

### 3. Regenerate, test, commit

```sh
python3 tools/as_dependency.py          # rights of inner packages, shared headers, what Blood refuses in a fetched package
python3 tools/gen_kit_code.py
python3 tools/gen_skills_docs.py
blood test                              # split it by package when it is slow: blood test pkg/zrowui_ui
blood build app/web_demo --target wasm32-unknown-unknown --emit cdylib --opt z -o /tmp/web_demo.wasm   # no test builds for the web; BLOOD_WASM_LD as in step 5
git add -A && git commit -m "chore(release): vX.Y.Z"
tools/release.sh check                  # native CLI, archive and checksum in target/release-vX.Y.Z
tools/release.sh check-all              # Apple silicon Mac with Docker for Linux amd64 and arm64
```

Try it as a user before it is out. An app made from the commit has to build and pass its test:

```sh
target/release-vX.Y.Z/zrowui new /tmp/try --from "file://$PWD" --rev "$(git rev-parse HEAD)"
cd /tmp/try && export BLOOD_PKG_ALLOW_LOCAL=1 && blood pkg lock && blood test
```

### 4. Publish

Publishing needs the word of the person you work for. Use an Apple silicon Mac with Docker that runs both Linux architectures. `publish` builds and checks `macos-arm64`, `linux-x86_64` and `linux-arm64` before tagging, then uploads the archives and their SHA-256 files. Write the notes for people into a file. Then, on `main`:

```sh
tools/release.sh publish notes.md       # pushes main and the tag, moves `latest`, makes the GitHub release with the tool in it
```

### 5. The site

The site is another repository, `zrowdev/index`, and a push to its `main` goes live.

```sh
WEB=../zrowui-web
blood build app/web_demo --target wasm32-unknown-unknown --emit cdylib --opt z -o "$WEB/public/wasm/zrowui_demo.wasm"   # BLOOD_WASM_LD=$WEB/scripts/wasm-ld.sh
python3 tools/gen_web_docs.py --root . --out "$WEB/public/docs/docs.json" --sync-public "$WEB/public"
(cd "$WEB" && bun run gen:releases && bun run measure:wasm && bun run ci)
```

`gen:releases` reads the releases from GitHub: the changelog and the version in every example come from there. Empty `src/changelog/next.md` if it holds notes of this version. Then commit and push the site.

`gen_web_docs.py` takes the commit from `git log -n 1 --format=%h -- workspace.blood pkg app skills docs UPGRADE.txt upgrades`, so run it after the commit of the release.

## Concrete Example (`upgrades/v0.2.0.txt`)

```text
zrowui Upgrade Guide: v0.2.0
============================
Version: v0.2.0
From: v0.1.0
Blood Toolchain: 0.0.26
ABI Hashes: ABI_HASH = 0x9dd9a725 (unchanged), EXT_ABI_HASH = 0x0f18d535 (unchanged)

Breaking Changes:
- Example: Rename `foo_bar` to `baz_qux` in `pkg/zrowui_ui`.

Renamed / Removed Symbols:
- zrowui_ui.foo_bar -> zrowui_ui.baz_qux

Before -> After Migration:
- Before: let x = zrowui_ui.foo_bar(cfg)
- After:  let x = zrowui_ui.baz_qux(cfg)

Remote Dependency Pin:
- CLI:
  blood pkg add github:StringNick/zrowui@v0.2.0 --name zrowui_ui --path pkg/zrowui_ui --caps Clock,Env,Fs,Random,Scheduler,Stdio --allow-ffi
  blood pkg lock
- Manifest (Dep):
  Dep { name: "zrowui_ui", source: .Git { url: "https://github.com/StringNick/zrowui.git", tag: "v0.2.0", path: "pkg/zrowui_ui" }, caps: [.Clock, .Env, .Fs, .Random, .Scheduler, .Stdio], allow_ffi: true }
- Transitive Grants:
  Put Grant entries in workspace.blood (or package.blood if no workspace).
  Fetched packages' own grants do not count; direct deps cannot also have a Grant.
  Example: Grant { via: ["zrowui_ui", "zrowui_terminal"], caps: [.Env] }
  Add allow_ffi: true grants for transitive FFI deps printed by `blood pkg add`.

Verify:
- blood check
- blood test pkg/zrowui_ui
- zrowui install-skills --dir . --llms
```

## Traps

| Trap | Rule |
| --- | --- |
| Missing `--name` in `blood pkg add` | Blood `0.0.26` requires `--name zrowui_ui` when adding a subfolder with `--path pkg/zrowui_ui` if the alias is not inferred; always pass `--name zrowui_ui` explicitly. |
| Missing `--caps` in `blood pkg add` | Without it the command ends with `exceeds own caps ceiling`. With it the command stops once and prints the `Grant` lines: put them in and run it again. |
| Transitive `Grant` rules | In the consumer's `workspace.blood` or standalone `package.blood`, set `source: .Git { url, path }` for zrowui packages and `source: .Blood` for `pty` and `vt`. Do not put a tag or revision in a grant. Blood ignores fetched packages' `grants` and refuses a `Grant` on a direct `Dep`. Run `blood pkg lock` after edits. |
| Symlinks inside `pkg/` | Blood refuses to load any package containing a symlink (even relative). Never put `CLAUDE.md` symlinks inside `pkg/*`; place them in `pkg/` or repo root. |
| Hand-editing generated files | Never hand-edit `pkg/ai_harness/skills_docs.blood` or `zrowui-web/public/docs/docs.json`. Always regenerate via `tools/gen_skills_docs.py` and `tools/gen_web_docs.py`. |
| Stale `repoCommit` after tagging | Run `gen_web_docs.py` again **after** committing release files so `docs.json` pins the final commit SHA, then verify with `--check`. |
| A tag that has to be corrected | The tag of a version never moves: `package.lock` of every app pins its bytes. Raise the version instead. Only `latest` moves, and `tools/release.sh publish` does it. |
| Confusing library vs app releases | `zrowui-lib-release` cuts Git tags (`vX.Y.Z`), the ready tool and `UPGRADE.txt`. `zrowui-release` hands off desktop app packaging and updates to external tools such as standalone Zroship. |
