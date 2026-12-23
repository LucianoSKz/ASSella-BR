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

echo "PASS: install_arch.sh"
