#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
TEST_DIR=$(mktemp -d)
trap 'rm -rf "$TEST_DIR"' EXIT

FAKE_BIN="$TEST_DIR/bin"
PACMAN_LOG="$TEST_DIR/pacman.log"
PACMAN_FAIL_FILE="$TEST_DIR/pacman.fail"
PACMAN_CONF="$TEST_DIR/pacman.conf"
PACMAN_ARGS='--disable-download-timeout -Sy --needed assella'
mkdir -p "$FAKE_BIN"

cat >"$FAKE_BIN/sudo" <<'EOF'
#!/usr/bin/env bash
exec "$@"
EOF

cat >"$FAKE_BIN/pacman" <<'EOF'
#!/usr/bin/env bash
if [ "$1" = "-Q" ]; then
    if [ -n "${PACMAN_LOCAL_PKGVER:-}" ]; then
        echo "assella ${PACMAN_LOCAL_PKGVER}"
        exit 0
    fi
    exit 1
fi
printf '%s\n' "$*" >> "$PACMAN_LOG"
if [ -s "$PACMAN_FAIL_FILE" ]; then
    remaining=$(cat "$PACMAN_FAIL_FILE")
    if [ "$remaining" -gt 0 ]; then
        echo $((remaining - 1)) >"$PACMAN_FAIL_FILE"
        exit 1
    fi
fi
EOF

chmod +x "$FAKE_BIN/sudo" "$FAKE_BIN/pacman"

echo 0 >"$PACMAN_FAIL_FILE"
export PATH="$FAKE_BIN:$PATH"
export PACMAN_LOG
export PACMAN_FAIL_FILE
export ASSELLA_PACMAN_CONF="$PACMAN_CONF"
export ASSELLA_RETRY_DELAY=0

EXPECTED_SERVER="Server = https://github.com/LucianoSKz/ASSella-BR/releases/download/arch-repo"
EXPECTED_BETA_SERVER="Server = https://github.com/LucianoSKz/ASSella-BR/releases/download/arch-repo-beta"

fail() {
    echo "FAIL: $*" >&2
    exit 1
}

# First run: appends the repository block and installs the package
printf '[options]\nColor\n' >"$PACMAN_CONF"
: >"$PACMAN_LOG"

bash "$REPO_DIR/install_arch.sh"

grep -qx '^\[options\]$' "$PACMAN_CONF" || fail "existing pacman.conf content was lost"
grep -qx '^\[assella\]$' "$PACMAN_CONF" || fail "repository section was not added"
grep -qx '^SigLevel = Optional TrustAll$' "$PACMAN_CONF" || fail "SigLevel line missing"
grep -qx "^${EXPECTED_SERVER}$" "$PACMAN_CONF" || fail "Server line missing"
grep -qx -- "$PACMAN_ARGS" "$PACMAN_LOG" || fail "pacman was not invoked to install assella"

# Second run: idempotent, no duplicated section
cp "$PACMAN_CONF" "$TEST_DIR/pacman.conf.once"
: >"$PACMAN_LOG"

bash "$REPO_DIR/install_arch.sh"

diff -u "$TEST_DIR/pacman.conf.once" "$PACMAN_CONF" || fail "second run changed pacman.conf"
[ "$(grep -c '^\[assella\]$' "$PACMAN_CONF")" -eq 1 ] || fail "repository section duplicated"
grep -qx -- "$PACMAN_ARGS" "$PACMAN_LOG" || fail "pacman was not invoked on second run"

# Existing custom [assella] section is preserved untouched
cat >"$PACMAN_CONF" <<'EOF'
[options]
Color

[assella]
SigLevel = Optional TrustAll
Server = https://example.invalid/custom-repo
EOF
cp "$PACMAN_CONF" "$TEST_DIR/pacman.conf.custom"
: >"$PACMAN_LOG"

bash "$REPO_DIR/install_arch.sh"

diff -u "$TEST_DIR/pacman.conf.custom" "$PACMAN_CONF" || fail "existing [assella] section was overwritten"

# Transient download failure: retries until pacman succeeds
cp "$PACMAN_CONF" "$TEST_DIR/pacman.conf.before-retry"
: >"$PACMAN_LOG"
echo 2 >"$PACMAN_FAIL_FILE"

ASSELLA_INSTALL_ATTEMPTS=3 bash "$REPO_DIR/install_arch.sh" >/dev/null 2>"$TEST_DIR/retry.log"

[ "$(grep -cx -- "$PACMAN_ARGS" "$PACMAN_LOG")" -eq 3 ] || fail "install_arch.sh did not retry after download failure"
diff -u "$TEST_DIR/pacman.conf.before-retry" "$PACMAN_CONF" || fail "retry changed pacman.conf"
[ "$(cat "$PACMAN_FAIL_FILE")" -eq 0 ] || fail "fake pacman did not consume the injected failures"

# Persistent failure: gives up after the configured number of attempts
: >"$PACMAN_LOG"
echo 5 >"$PACMAN_FAIL_FILE"

if ASSELLA_INSTALL_ATTEMPTS=2 bash "$REPO_DIR/install_arch.sh" >/dev/null 2>"$TEST_DIR/retry-fail.log"; then
    fail "install_arch.sh should fail after exhausting the attempts"
fi
grep -q 'após 2 tentativas' "$TEST_DIR/retry-fail.log" || fail "exhausted attempts error message not shown"
[ "$(grep -cx -- "$PACMAN_ARGS" "$PACMAN_LOG")" -eq 2 ] || fail "install_arch.sh did not stop after 2 attempts"
echo 0 >"$PACMAN_FAIL_FILE"

# Missing pacman.conf fails with a clear error
if ASSELLA_PACMAN_CONF="$TEST_DIR/missing.conf" bash "$REPO_DIR/install_arch.sh" 2>"$TEST_DIR/err.log"; then
    fail "missing pacman.conf should fail"
fi
grep -q 'não encontrado' "$TEST_DIR/err.log" || fail "missing pacman.conf error message not shown"

# --help prints usage
HELP_OUT=$(bash "$REPO_DIR/install_arch.sh" --help)
grep -q 'ASSella Arch Linux Installer' <<<"$HELP_OUT" || fail "--help output missing title"
grep -q -- '--stable' <<<"$HELP_OUT" || fail "--help output missing --stable"
grep -q -- '--beta' <<<"$HELP_OUT" || fail "--help output missing --beta"

# Unknown option fails
if bash "$REPO_DIR/install_arch.sh" --does-not-exist >/dev/null 2>"$TEST_DIR/unknown.log"; then
    fail "unknown option should fail"
fi
grep -q 'Opção desconhecida' "$TEST_DIR/unknown.log" || fail "unknown option error message missing"

# --beta appends the beta repository
printf '[options]\nColor\n' >"$PACMAN_CONF"
: >"$PACMAN_LOG"

bash "$REPO_DIR/install_arch.sh" --beta >/dev/null

grep -qx "^${EXPECTED_BETA_SERVER}$" "$PACMAN_CONF" || fail "--beta did not configure the beta repository"
[ "$(grep -c '^\[assella\]$' "$PACMAN_CONF")" -eq 1 ] || fail "--beta duplicated the repository section"
grep -qx -- "$PACMAN_ARGS" "$PACMAN_LOG" || fail "pacman was not invoked with --beta"

# --stable switches the beta repository back to stable in place
: >"$PACMAN_LOG"

bash "$REPO_DIR/install_arch.sh" --stable >/dev/null

grep -qx "^${EXPECTED_SERVER}$" "$PACMAN_CONF" || fail "--stable did not switch back to the stable repository"
[ "$(grep -c '^\[assella\]$' "$PACMAN_CONF")" -eq 1 ] || fail "--stable duplicated the repository section"

# Explicit channel replaces a custom Server line
cat >"$PACMAN_CONF" <<'EOF'
[options]
Color

[assella]
SigLevel = Optional TrustAll
Server = https://example.invalid/custom-repo
EOF

bash "$REPO_DIR/install_arch.sh" --beta >/dev/null

grep -qx "^${EXPECTED_BETA_SERVER}$" "$PACMAN_CONF" || fail "--beta did not replace the custom Server line"
[ "$(grep -c '^\[assella\]$' "$PACMAN_CONF")" -eq 1 ] || fail "--beta duplicated the custom repository section"

# Interactive wizard tests (pty)
if command -v python3 >/dev/null 2>&1 && command -v script >/dev/null 2>&1; then
    PTY_HOME="$TEST_DIR/home"
    PTY_CONF="$TEST_DIR/pacman-pty.conf"
    RELEASES_JSON="$TEST_DIR/releases.json"
    PTY_DRIVER="$TEST_DIR/pty_drive.py"
    mkdir -p "$PTY_HOME"

    cat >"$RELEASES_JSON" <<'EOF'
[
  {"tag_name": "v3.2.2", "prerelease": false, "draft": false, "published_at": "2026-12-23T20:45:18Z"},
  {"tag_name": "v3.2.2beta4", "prerelease": true, "draft": false, "published_at": "2026-12-23T18:14:01Z"},
  {"tag_name": "v3.2.1", "prerelease": false, "draft": false, "published_at": "2026-12-10T00:00:00Z"},
  {"tag_name": "arch-repo", "prerelease": true, "draft": false, "published_at": "2026-12-23T21:00:00Z"}
]
EOF

    # Hermetic vercmp: the CI runner (Ubuntu) has no pacman/vercmp, and the
    # installer's downgrade detection depends on it. This is a faithful port of
    # pacman 7.x rpmvercmp (validated against the real vercmp).
    cat >"$FAKE_BIN/vercmp" <<'PY'
#!/usr/bin/env python3
import sys


def is_delim(c):
    return not c.isalnum()


def segments(version):
    chars = list(version)
    i = 0
    n = len(chars)
    in_segment = False
    out = []
    while True:
        delim_count = 0
        while i < n and is_delim(chars[i]):
            delim_count += 1
            in_segment = False
            i += 1
        if i >= n:
            if delim_count:
                out.append(("segment", "", delim_count))
            return out
        first = chars[i]
        first_index = i
        if first.isdigit():
            while i < n and chars[i].isdigit():
                i += 1
        else:
            while i < n and chars[i].isalpha():
                i += 1
        text = version[first_index:i]
        if not in_segment:
            out.append(("segment", text, delim_count))
            in_segment = True
        else:
            out.append(("sub", text))
        if i >= n:
            return out


def cmp(a, b):
    if a == b:
        return 0
    sa, sb = segments(a), segments(b)
    ia = ib = 0
    while True:
        self_seg = sa[ia] if ia < len(sa) else None
        other_seg = sb[ib] if ib < len(sb) else None
        if self_seg is None and other_seg is None:
            return 0
        if self_seg is not None and other_seg is None:
            if self_seg[0] == "segment":
                return 1
            text = self_seg[1]
            if text and all(c.isalpha() for c in text):
                return -1
            return 1
        if self_seg is None and other_seg is not None:
            if other_seg[0] == "segment":
                return -1
            text = other_seg[1]
            if text and all(c.isalpha() for c in text):
                return 1
            return -1
        skind, stext = self_seg[0], self_seg[1]
        sdelim = self_seg[2] if len(self_seg) > 2 else 0
        okind, otext = other_seg[0], other_seg[1]
        odelim = other_seg[2] if len(other_seg) > 2 else 0
        if stext == "" and otext == "":
            return 0
        if stext == "":
            if all(c.isalpha() for c in otext):
                return 1
            return -1
        if otext == "":
            if all(c.isalpha() for c in stext):
                return -1
            return 1
        if skind == "segment" and okind == "segment":
            if sdelim != odelim:
                return 1 if sdelim > odelim else -1
        elif skind == "segment":
            return 1
        elif okind == "segment":
            return -1
        snum = bool(stext) and all(c.isdigit() for c in stext)
        onum = bool(otext) and all(c.isdigit() for c in otext)
        if snum and not onum:
            return 1
        if not snum and onum:
            return -1
        if snum and onum:
            sv, ov = int(stext), int(otext)
            if sv < ov:
                return -1
            if sv > ov:
                return 1
            ia += 1
            ib += 1
            continue
        if stext < otext:
            return -1
        if stext > otext:
            return 1
        ia += 1
        ib += 1


args = [a for a in sys.argv[1:] if not a.startswith("-")]
if len(args) != 2:
    sys.stderr.write("vercmp: expected two version arguments\n")
    sys.exit(2)
sys.stdout.write("%d\n" % cmp(args[0], args[1]))
PY
    chmod +x "$FAKE_BIN/vercmp"

    cat >"$PTY_DRIVER" <<'PY'
import os
import pty
import select
import sys
import time

spec = sys.argv[1]
steps = [part.split("::", 1) for part in spec.split(";") if part]
cmd = sys.argv[2:]

pid, fd = pty.fork()
if pid == 0:
    os.execvp(cmd[0], cmd)

buf = b""
step = 0
deadline = time.time() + 30
while True:
    if time.time() > deadline:
        try:
            os.kill(pid, 9)
        except ProcessLookupError:
            pass
        sys.stderr.write("PTY timeout waiting for: %s\n" % (steps[step][0] if step < len(steps) else "exit"))
        sys.exit(1)
    rlist, _, _ = select.select([fd], [], [], 0.2)
    if rlist:
        try:
            data = os.read(fd, 4096)
        except OSError:
            data = b""
        if not data:
            break
        sys.stdout.buffer.write(data)
        sys.stdout.flush()
        buf += data
    if step < len(steps):
        expected, key = steps[step]
        if expected.encode() in buf:
            time.sleep(0.15)
            os.write(fd, key.encode())
            buf = b""
            step += 1

_, status = os.waitpid(pid, 0)
sys.exit(os.waitstatus_to_exitcode(status))
PY

    run_pty() {
        local spec="$1"
        # Cores desligadas: o status strip intercala escapes ANSI entre os
        # campos (ver_color), o que quebraria os greps de texto contíguo.
        HOME="$PTY_HOME" \
        TERM=xterm-256color \
        NO_COLOR=1 \
        ASSELLA_PACMAN_CONF="$PTY_CONF" \
        ASSELLA_RELEASES_API_URL="file://$RELEASES_JSON" \
        ASSELLA_RETRY_DELAY=0 \
        ASSELLA_INSTALL_ATTEMPTS=3 \
        PATH="$FAKE_BIN:$PATH" \
        PACMAN_LOG="$PACMAN_LOG" \
        PACMAN_FAIL_FILE="$PACMAN_FAIL_FILE" \
        PACMAN_LOCAL_PKGVER="${PACMAN_LOCAL_PKGVER:-}" \
        python3 "$PTY_DRIVER" "$spec" bash "$REPO_DIR/install_arch.sh" --no-anim
    }

    # Wizard: skip Headcrab, choose Stable
    printf '[options]\nColor\n' >"$PTY_CONF"
    : >"$PACMAN_LOG"

    run_pty "Headcrab (SLSsteam)::2;2/b=Beta::1" >"$TEST_DIR/pty-stable.log" 2>&1 \
        || fail "interactive stable flow failed"
    grep -q 'Estável    3.2.2 (recomendado)' "$TEST_DIR/pty-stable.log" || fail "stable version label missing"
    grep -q 'Beta       3.2.2beta4' "$TEST_DIR/pty-stable.log" || fail "beta version label missing"
    grep -qx "^${EXPECTED_SERVER}$" "$PTY_CONF" || fail "interactive stable choice did not configure the stable repository"
    grep -qx -- "$PACMAN_ARGS" "$PACMAN_LOG" || fail "interactive stable choice did not invoke pacman"

    # Wizard: skip Headcrab, choose Beta
    printf '[options]\nColor\n' >"$PTY_CONF"
    : >"$PACMAN_LOG"

    run_pty "Headcrab (SLSsteam)::2;2/b=Beta::2" >"$TEST_DIR/pty-beta.log" 2>&1 \
        || fail "interactive beta flow failed"
    grep -qx "^${EXPECTED_BETA_SERVER}$" "$PTY_CONF" || fail "interactive beta choice did not configure the beta repository"
    grep -qx -- "$PACMAN_ARGS" "$PACMAN_LOG" || fail "interactive beta choice did not invoke pacman"

    # Wizard: skip Headcrab, skip ASSella
    printf '[options]\nColor\n' >"$PTY_CONF"
    : >"$PACMAN_LOG"

    run_pty "Headcrab (SLSsteam)::2;2/b=Beta::3" >"$TEST_DIR/pty-skip.log" 2>&1 \
        || fail "interactive skip flow failed"
    diff -u <(printf '[options]\nColor\n') "$PTY_CONF" || fail "interactive skip changed pacman.conf"
    [ ! -s "$PACMAN_LOG" ] || fail "interactive skip invoked pacman"

    # Wizard: downgrade warning shown and cancelled
    printf '[options]\nColor\n' >"$PTY_CONF"
    : >"$PACMAN_LOG"

    PACMAN_LOCAL_PKGVER="3.2.2-1" run_pty "Headcrab (SLSsteam)::2;2/b=Beta::2;Aviso de downgrade::2" >"$TEST_DIR/pty-dg-cancel.log" 2>&1 \
        || fail "interactive downgrade cancel flow failed"
    grep -q 'Aviso de downgrade' "$TEST_DIR/pty-dg-cancel.log" || fail "downgrade warning was not shown"
    diff -u <(printf '[options]\nColor\n') "$PTY_CONF" || fail "cancelled downgrade changed pacman.conf"
    [ ! -s "$PACMAN_LOG" ] || fail "cancelled downgrade invoked pacman"

    # Wizard: downgrade warning shown and accepted
    printf '[options]\nColor\n' >"$PTY_CONF"
    : >"$PACMAN_LOG"

    PACMAN_LOCAL_PKGVER="3.2.2-1" run_pty "Headcrab (SLSsteam)::2;2/b=Beta::2;Aviso de downgrade::1" >"$TEST_DIR/pty-dg-ok.log" 2>&1 \
        || fail "interactive downgrade accept flow failed"
    grep -qx "^${EXPECTED_BETA_SERVER}$" "$PTY_CONF" || fail "accepted downgrade did not configure the beta repository"
    grep -qx -- "$PACMAN_ARGS" "$PACMAN_LOG" || fail "accepted downgrade did not invoke pacman"

    # Wizard: existing beta repository is shown in the status strip
    printf '[options]\nColor\n\n[assella]\nSigLevel = Optional TrustAll\n%s\n' "$EXPECTED_BETA_SERVER" >"$PTY_CONF"
    : >"$PACMAN_LOG"

    run_pty "Headcrab (SLSsteam)::2;2/b=Beta::3" >"$TEST_DIR/pty-status.log" 2>&1 \
        || fail "interactive status strip flow failed"
    grep -q 'repo beta' "$TEST_DIR/pty-status.log" || fail "status strip did not show the beta repository"
    grep -q 'instalado - Não instalado' "$TEST_DIR/pty-status.log" || fail "status strip did not show the local version"
else
    echo "SKIP: interactive tests (python3 or script not available)"
fi

echo "PASS: install_arch.sh"
