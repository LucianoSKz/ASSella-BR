"""
executable_scanner.py - Scans game directories for launch executables.

Provides categorized executable scanning (Root vs Subdirectory) with filtering
for redistributables, uninstallers, and crash reporting tools.
"""

from utils.i18n import tr
from pathlib import Path
from typing import Any, Dict, List, Tuple, Union

import logging as _logging

logger = _logging.getLogger(__name__)

IGNORED_DIR_NAMES = {
    "_commonredist",
    "directx",
    "vcredist",
    "dotnet",
    "crashreportclient",
    "easyanticheat",
    "battleye",
    "installer",
    "installers",
    "redist",
    "support",
    "__pycache__",
    ".git",
    ".svn",
}

IGNORED_EXE_PREFIXES = (
    "unitycrashhandler",
    "crashreportclient",
    "dxsetup",
    "vcredist",
    "dotnet",
    "easyanticheat",
    "eac_",
    "unins",
    "uninstall",
    "cleanup",
    "vc_redist",
    "dotnetfx",
    "physx",
    "setup_",
)


def format_size(size_bytes: int) -> str:
    """Format file size in bytes to a human-readable string."""
    if size_bytes < 1024:
        return f"{size_bytes} B"
    elif size_bytes < 1024 * 1024:
        return f"{size_bytes / 1024:.1f} KB"
    elif size_bytes < 1024 * 1024 * 1024:
        return f"{size_bytes / (1024 * 1024):.1f} MB"
    else:
        return f"{size_bytes / (1024 * 1024 * 1024):.2f} GB"


def is_ignored_exe(filename: str) -> bool:
    """Return True if an executable file is a known installer or crash tool."""
    lower = filename.lower()
    if not lower.endswith(".exe"):
        return True
    return any(lower.startswith(p) for p in IGNORED_EXE_PREFIXES)


def scan_game_executables(
    install_path: Union[str, Path],
    max_depth: int = 3,
) -> Tuple[List[Dict[str, Any]], List[Dict[str, Any]]]:
    """Scan a game directory for candidate executables.

    Returns:
        (root_executables, subdir_executables) where each item is a dict with:
        name, relative_path, path, size_bytes, size_str, is_root
    """
    if not install_path:
        return [], []

    p = Path(install_path).resolve()
    if not p.is_dir():
        return [], []

    root_exes: List[Dict[str, Any]] = []
    subdir_exes: List[Dict[str, Any]] = []

    # 1. Root executables
    try:
        for entry in p.iterdir():
            if entry.is_file() and not is_ignored_exe(entry.name):
                try:
                    sz = entry.stat().st_size
                except OSError:
                    sz = 0
                root_exes.append({
                    "name": entry.name,
                    "relative_path": entry.name,
                    "path": str(entry),
                    "size_bytes": sz,
                    "size_str": format_size(sz),
                    "is_root": True,
                })
    except (PermissionError, OSError) as _silent_err:
        logger.debug(tr("[executable_scanner] scan_game_executables: ignored %s"), _silent_err, exc_info=False)

    # 2. Subdirectory executables
    def _walk_subdirs(current_dir: Path, current_depth: int) -> None:
        if current_depth > max_depth:
            return
        try:
            for item in current_dir.iterdir():
                if item.name.startswith("."):
                    continue
                if item.is_dir():
                    if item.name.lower() in IGNORED_DIR_NAMES:
                        continue
                    _walk_subdirs(item, current_depth + 1)
                elif item.is_file() and not is_ignored_exe(item.name):
                    try:
                        sz = item.stat().st_size
                    except OSError:
                        sz = 0
                    rel = item.relative_to(p).as_posix()
                    subdir_exes.append({
                        "name": item.name,
                        "relative_path": rel,
                        "path": str(item),
                        "size_bytes": sz,
                        "size_str": format_size(sz),
                        "is_root": False,
                    })
        except (PermissionError, OSError) as _silent_err:
            logger.debug(tr("[executable_scanner] scan_game_executables: ignored %s"), _silent_err, exc_info=False)

    try:
        for entry in p.iterdir():
            if entry.is_dir() and not entry.name.startswith("."):
                if entry.name.lower() not in IGNORED_DIR_NAMES:
                    _walk_subdirs(entry, 1)
    except (PermissionError, OSError) as _silent_err:
        logger.debug(tr("[executable_scanner] scan_game_executables: ignored %s"), _silent_err, exc_info=False)

    root_exes.sort(key=lambda x: x["name"].lower())
    subdir_exes.sort(key=lambda x: x["relative_path"].lower())
    return root_exes, subdir_exes

# >>> rust-anything: executable-scanner-rs is on. `rust-anything disable ../../rust/executable-scanner-rs` removes this block.
# While this block is here, callers get the Rust port: edits to the functions it lists have no effect until the port changes too. `rust-anything map --check` tells when the original changed.
def _rust_anything_executable_scanner_rs():
    import importlib, os, sys
    mode = os.environ.get("RUST_ANYTHING_MODE")
    if mode == "old" or os.environ.get("RUST_ANYTHING_UNIT_EXECUTABLE_SCANNER") == "original":
        return
    at = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../rust/executable-scanner-rs/python"))
    sys.path.insert(0, at)
    try:
        native = importlib.import_module("executable_scanner_rs")
        missing = [name for name in ["format_size", "is_ignored_exe"] if not callable(getattr(native, name, None))]
        if missing:
            raise ImportError("the Rust module does not provide " + ", ".join(missing))
    except ImportError:
        if mode == "new":
            raise
        return
    finally:
        sys.path.remove(at)
    globals().update({name: getattr(native, name) for name in ["format_size", "is_ignored_exe"]})


_rust_anything_executable_scanner_rs()
del _rust_anything_executable_scanner_rs
# <<< rust-anything: executable-scanner-rs
