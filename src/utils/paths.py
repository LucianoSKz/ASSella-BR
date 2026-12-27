from utils.i18n import tr
import logging
import sys
from pathlib import Path

logger = logging.getLogger(__name__)


class Paths:
    BASE_DIR = Path(getattr(sys, "_MEIPASS", Path(__file__).parent.parent)).resolve()
    RES = BASE_DIR / "res"
    DEPS = BASE_DIR / "deps"

    @classmethod
    def deps(cls, relative_path=None) -> Path:
        """Grabs from the dependencies folder by relative name.

        If no relative path is specified, it returns the /deps/ folder.
        """
        if relative_path is not None:
            primary = cls.DEPS / relative_path
            if primary.exists():
                return primary

            # Fallback to bundled DEPS in BASE_DIR if Paths.DEPS was redirected to writable storage
            bundled = cls.BASE_DIR / "deps" / relative_path
            if bundled.exists():
                return bundled

            # Fallback to ~/.local/share/ACCELA/src/deps
            user_deps = Path.home() / ".local" / "share" / "ACCELA" / "src" / "deps" / relative_path
            if user_deps.exists():
                return user_deps

            return primary
        return cls.DEPS

    @classmethod
    def resource(cls, relative_path=None) -> Path:
        """Grabs a resource by relative name.

        If no relative path is specified, it returns the /res/ folder.
        """
        if relative_path is not None:
            return cls.RES / relative_path
        return cls.RES

    @classmethod
    def icon(cls, filename: str) -> Path:
        """Returns Path to an SVG icon from bundled /res/icons/ or user media/icons/ fallback."""
        res_icon = cls.RES / "icons" / filename
        if res_icon.exists():
            return res_icon
        try:
            from utils.helpers import get_base_path
            media_icon = get_base_path() / "media" / "icons" / filename
            if media_icon.exists():
                return media_icon
        except Exception:
            pass
        return res_icon

    @classmethod
    def base(cls, relative_path=None) -> Path:
        """Grabs a resource from the base path.

        If no relative path is specified, it returns the base path.
        """
        if relative_path is not None:
            return cls.BASE_DIR / relative_path
        return cls.BASE_DIR

    @classmethod
    def absolute(cls, path: str) -> Path:
        """Return the absolute, expanded path as a Path object."""
        return Path(path).expanduser().resolve()

    @classmethod
    def workshop_keys(cls) -> Path:
        """Returns Path to db/workshop_keys.txt, automatically migrating any legacy root file."""
        import shutil
        from utils.helpers import get_base_path
        base = get_base_path()
        db_dir = base / "db"
        db_dir.mkdir(parents=True, exist_ok=True)
        target = db_dir / "workshop_keys.txt"
        legacy = base / "workshop_keys.txt"
        if legacy.exists():
            try:
                if not target.exists():
                    shutil.move(str(legacy), str(target))
                else:
                    existing = set(target.read_text(encoding="utf-8").splitlines()) if target.exists() else set()
                    with open(target, "a", encoding="utf-8") as tf:
                        for line in legacy.read_text(encoding="utf-8").splitlines():
                            s = line.strip()
                            if s and s not in existing:
                                tf.write(s + "\n")
            except Exception:
                pass
        return target

    @classmethod
    def depot_downloader_dll(cls) -> Path:
        """Returns the Path to the active DepotDownloader DLL."""
        return cls.deps("DepotDownloader.dll")


def get_jumpscare_gif(filename: str) -> str:
    """Resolve path to a jumpscare GIF from bundled /res/jumpscare/ or ~/.local/share/ACCELA/jumpscare/."""
    # 1. Bundled in AppImage / source tree
    bundled = Paths.resource(f"jumpscare/{filename}")
    if bundled.exists():
        return str(bundled)
    # 2. User directory fallback
    user_path = Path.home() / ".local" / "share" / "ACCELA" / "jumpscare" / filename
    if user_path.exists():
        return str(user_path)
    return ""


def is_blacklisted_system_path(path: str) -> bool:
    """Check if a path points to a forbidden system or transient directory (/tmp, /proc, AppImage mount, etc.).

    Used to sanitize saved preferences without wiping temporarily unmounted external drives or removable media.
    """
    if not path or not isinstance(path, str):
        return True
    clean = path.strip()
    if not clean:
        return True
    try:
        p = Path(clean).expanduser()
        raw_str = str(p)
        if raw_str in ("/tmp", "/var/tmp", "/proc", "/sys", "/dev", "/"):
            return True
        if raw_str.startswith(("/tmp/", "/var/tmp/", "/proc/", "/sys/", "/dev/")):
            return True
        if "/.mount_" in raw_str:
            return True
        try:
            resolved_str = str(p.resolve())
            if resolved_str in ("/tmp", "/var/tmp", "/proc", "/sys", "/dev", "/"):
                return True
            if resolved_str.startswith(("/tmp/", "/var/tmp/", "/proc/", "/sys/", "/dev/")):
                return True
            if "/.mount_" in resolved_str:
                return True
        except (OSError, RuntimeError) as err:
            logger.debug(tr("[paths] is_blacklisted_system_path resolve failed: %s"), err)
        return False
    except (TypeError, ValueError) as err:
        logger.debug(tr("[paths] is_blacklisted_system_path failed: %s"), err)
        return True


def normalize_to_library_root(path_str: str) -> str:
    """If path_str points inside a steamapps folder (e.g. install_path), trim to library root."""
    if not path_str or not isinstance(path_str, str):
        return ""
    clean = path_str.strip()
    if not clean:
        return ""
    try:
        import os
        real = os.path.realpath(os.path.expanduser(clean))
        if "steamapps" in real.lower():
            parts = real.split(os.sep)
            for i, part in enumerate(parts):
                if part.lower() == "steamapps":
                    root = os.sep.join(parts[:i])
                    if root and os.path.isdir(root):
                        return root
        return real
    except Exception:
        return clean


def is_valid_download_directory(path: str) -> bool:
    """Validates that a directory path is usable as a download/Steam library location.

    Rejects empty paths, non-existent directories, and transient system/mount directories
    such as /tmp, /var/tmp, AppImage mount directories, /proc, /dev, root, etc.
    """
    if not path or not isinstance(path, str):
        return False
    clean = path.strip()
    if not clean or is_blacklisted_system_path(clean):
        return False
    try:
        p = Path(clean).expanduser().resolve()
        if not p.is_dir():
            return False
        return True
    except Exception:
        return False


# >>> rust-anything: paths-rs is on. `rust-anything disable ../../rust/paths-rs` removes this block.
# While this block is here, callers get the Rust port: edits to the functions it lists have no effect until the port changes too. `rust-anything map --check` tells when the original changed.
def _rust_anything_paths_rs():
    import importlib, os, sys
    mode = os.environ.get("RUST_ANYTHING_MODE")
    if mode == "old" or os.environ.get("RUST_ANYTHING_UNIT_PATHS") == "original":
        return
    at = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../rust/paths-rs/python"))
    sys.path.insert(0, at)
    try:
        native = importlib.import_module("paths_rs")
        missing = [name for name in ["is_blacklisted_system_path", "is_valid_download_directory"] if not callable(getattr(native, name, None))]
        if missing:
            raise ImportError("the Rust module does not provide " + ", ".join(missing))
    except ImportError:
        if mode == "new":
            raise
        return
    finally:
        sys.path.remove(at)
    globals().update({name: getattr(native, name) for name in ["is_blacklisted_system_path", "is_valid_download_directory"]})


_rust_anything_paths_rs()
del _rust_anything_paths_rs
# <<< rust-anything: paths-rs
