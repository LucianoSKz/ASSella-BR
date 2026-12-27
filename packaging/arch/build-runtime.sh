#!/usr/bin/env bash
# Builds the relocatable runtime tree packaged by packaging/arch/PKGBUILD.in:
# .venv/ (python-build-standalone 3.13 + pinned requirements.txt) and src/.
# Usage: packaging/arch/build-runtime.sh <output.tar.zst>
set -euo pipefail

OUTPUT="${1:?usage: build-runtime.sh <output.tar.zst>}"
REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PYTHON_VERSION="3.13.18"
PBS_RELEASE="20261026"
ARCH="x86_64"
PBS_URL="https://github.com/astral-sh/python-build-standalone/releases/download/${PBS_RELEASE}/cpython-${PYTHON_VERSION}+${PBS_RELEASE}-${ARCH}-unknown-linux-gnu-install_only_stripped.tar.gz"

WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT
RUNTIME_DIR="$WORK_DIR/runtime"
mkdir -p "$RUNTIME_DIR"

echo "Downloading relocatable Python ${PYTHON_VERSION} runtime (${ARCH})..."
curl -fsSL --retry 3 -o "$WORK_DIR/cpython-standalone.tar.gz" "$PBS_URL"
tar -xzf "$WORK_DIR/cpython-standalone.tar.gz" -C "$RUNTIME_DIR"
mv "$RUNTIME_DIR/python" "$RUNTIME_DIR/.venv"

echo "Installing application dependencies..."
"$RUNTIME_DIR/.venv/bin/python3" -m pip install --no-cache-dir --upgrade pip setuptools wheel
"$RUNTIME_DIR/.venv/bin/python3" -m pip install --no-cache-dir -r "$REPO_DIR/requirements.txt"

echo "Pruning unused Qt6 subsystems, QML, and translations..."
SITE_PKGS="$RUNTIME_DIR/.venv/lib/python3.13/site-packages"
QT6_DIR="$SITE_PKGS/PyQt6/Qt6"
rm -rf "$QT6_DIR/qml" "$QT6_DIR/translations" "$QT6_DIR/qsci" \
       "$QT6_DIR/plugins/sqldrivers" "$QT6_DIR/plugins/multimedia" \
       "$QT6_DIR/plugins/sceneparsers" "$QT6_DIR/plugins/geometryloaders"

find "$QT6_DIR/lib" -maxdepth 1 -name "libQt6*.so*" \
  ! -name "libQt6Core*" ! -name "libQt6Gui*" ! -name "libQt6Widgets*" \
  ! -name "libQt6DBus*" ! -name "libQt6Network*" ! -name "libQt6Svg*" \
  ! -name "libQt6Wayland*" ! -name "libQt6WlShellIntegration*" \
  ! -name "libQt6XcbQpa*" ! -name "libQt6OpenGL*" \
  -delete

find "$SITE_PKGS/PyQt6" -maxdepth 1 \( -name "Qt*.so" -o -name "Qt*.pyi" \) \
  ! -name "QtCore*" ! -name "QtGui*" ! -name "QtWidgets*" \
  ! -name "QtNetwork*" ! -name "QtSvg*" ! -name "QtOpenGL*" \
  -delete
rm -rf "$SITE_PKGS/PyQt6/bindings"

echo "Purging build residue and unused stdlib modules..."
rm -rf "$RUNTIME_DIR/.venv/lib/python3.13/ensurepip" \
       "$SITE_PKGS"/pip* \
       "$SITE_PKGS"/setuptools* \
       "$SITE_PKGS"/wheel* \
       "$RUNTIME_DIR/.venv/bin"/pip* \
       "$RUNTIME_DIR/.venv/bin"/wheel* \
       "$RUNTIME_DIR/.venv/bin/ruff"
rm -rf "$RUNTIME_DIR/.venv/include" \
       "$RUNTIME_DIR/.venv/lib/python3.13"/config-3.13-*-linux-gnu \
       "$RUNTIME_DIR/.venv/lib/python3.13/tkinter" \
       "$RUNTIME_DIR/.venv/lib/python3.13/idlelib" \
       "$RUNTIME_DIR/.venv/lib/python3.13"/tcl* \
       "$RUNTIME_DIR/.venv/lib/python3.13"/tk* \
       "$RUNTIME_DIR/.venv/lib"/tcl* \
       "$RUNTIME_DIR/.venv/lib"/tk* \
       "$RUNTIME_DIR/.venv/lib"/Tix* \
       "$RUNTIME_DIR/.venv/lib"/itcl* \
       "$RUNTIME_DIR/.venv/lib"/thread* \
       "$RUNTIME_DIR/.venv/share/terminfo" \
       "$RUNTIME_DIR/.venv/share/man"
find "$RUNTIME_DIR/.venv" -type d -name "__pycache__" -exec rm -rf {} + 2>/dev/null || true
find "$RUNTIME_DIR/.venv" -name "*.pyc" -delete 2>/dev/null || true

echo "Copying application source..."
cp -r "$REPO_DIR/src" "$RUNTIME_DIR/src"
cp -r "$REPO_DIR/rust" "$RUNTIME_DIR/rust"
find "$RUNTIME_DIR/rust" -type d \( -name "target" -o -name "__pycache__" -o -name ".rust-anything" \) -prune -exec rm -rf {} + 2>/dev/null || true
find "$RUNTIME_DIR/src" -type d -name "__pycache__" -exec rm -rf {} + 2>/dev/null || true
rm -rf "$RUNTIME_DIR/src/deps/Goldberg" "$RUNTIME_DIR/src/deps/Steamless" "$RUNTIME_DIR/src/deps/SLScheevo" "$RUNTIME_DIR/src/deps/schema-grabber" "$RUNTIME_DIR/src/deps/wireproxy" "$RUNTIME_DIR/src/data/steam_headers.db"
rm -rf "$RUNTIME_DIR/src/res/jumpscare" "$RUNTIME_DIR/src/res/intro"

BUILD_DATE_UTC="$(date -u +%Y-%m-%d)"
BUILD_TS_UTC="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
"$RUNTIME_DIR/.venv/bin/python3" -c 'import re, sys; p = sys.argv[3]; t = open(p, "r", encoding="utf-8").read(); t = re.sub(r"^BUILD_DATE\s*=.*$", f"BUILD_DATE = \"{sys.argv[1]}\"", t, flags=re.M); t = re.sub(r"^BUILD_TIMESTAMP\s*=.*$", f"BUILD_TIMESTAMP = \"{sys.argv[2]}\"", t, flags=re.M); open(p, "w", encoding="utf-8").write(t); print(f"Stamped {p}: {sys.argv[1]} / {sys.argv[2]}")' "$BUILD_DATE_UTC" "$BUILD_TS_UTC" "$RUNTIME_DIR/src/utils/version.py"

echo "Verifying runtime imports..."
QT_QPA_PLATFORM=offscreen "$RUNTIME_DIR/.venv/bin/python3" -c "import PyQt6.QtCore, PyQt6.QtGui, PyQt6.QtWidgets, PyQt6.QtSvg, PyQt6.QtNetwork, requests, yaml, cryptography, Cryptodome, rich, vdf, steam, steam.client, zstandard, curl_cffi; app = PyQt6.QtWidgets.QApplication(['app', '-platform', 'offscreen']); print('Runtime verification: all critical dependencies imported and QApplication created successfully!')"

mkdir -p "$(dirname "$OUTPUT")"
echo "Creating $OUTPUT..."
tar --zstd -cf "$OUTPUT" -C "$RUNTIME_DIR" .venv src
du -sh "$RUNTIME_DIR/.venv" "$RUNTIME_DIR/src"
ls -lh "$OUTPUT"
sha256sum "$OUTPUT"
