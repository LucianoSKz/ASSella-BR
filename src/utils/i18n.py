# Catálogo JSON chaveado pelo texto-fonte (EN); fallback = própria chave.
# Adicionar idioma = novo arquivo em res/i18n/<code>.json (ver README na pasta).
import json
import locale
import logging
import os
from pathlib import Path

_log = logging.getLogger(__name__)

_catalog: dict[str, str] = {}
_lang = "en"

_DISPLAY_NAMES = {
    "en": "English",
    "pt_BR": "Português (Brasil)",
    "pt": "Português",
    "es": "Español",
    "de": "Deutsch",
    "fr": "Français",
}


def _i18n_dir() -> Path:
    try:
        from utils.paths import Paths

        return Paths.RES / "i18n"
    except Exception:
        return Path(__file__).resolve().parent.parent / "res" / "i18n"


def available_languages() -> list[str]:
    """Idiomas com catálogo em res/i18n/*.json (o nome do arquivo é o código)."""
    try:
        return sorted(p.stem for p in _i18n_dir().glob("*.json"))
    except Exception:
        return []


def language_name(code: str) -> str:
    return _DISPLAY_NAMES.get(code, code)


def _variants(code: str | None) -> list[str]:
    if not code:
        return []
    code = code.split(".")[0].split("@")[0].strip()
    if not code or code in ("C", "POSIX"):
        return []
    out = [code]
    if "_" in code:
        out.append(code.replace("_", "-"))
    if "-" in code:
        out.append(code.replace("-", "_"))
    base = code.replace("-", "_").split("_")[0]
    out.append(base)
    if base == "pt":
        out.append("pt_BR")
    return list(dict.fromkeys(out))


def _resolve(code: str | None) -> str:
    available = available_languages()
    for variant in _variants(code):
        if variant in available:
            return variant
    return "en"


def detect_language(explicit: str | None = None) -> str:
    """Ordem: explícito > QSettings 'language' > ASSELLA_LANG > locale do sistema."""
    if explicit:
        return _resolve(explicit)
    candidates: list[str] = []
    try:
        from utils.settings import get_settings

        saved = get_settings().value("language", None)
        if saved and str(saved).lower() not in ("auto", "system"):
            return _resolve(str(saved))
    except Exception as exc:
        _log.debug("i18n detect fallback: %s", exc)
    for env in ("ASSELLA_LANG", "ASSELLA_LANGUAGE"):
        if os.environ.get(env):
            return _resolve(os.environ[env])
    try:
        from PyQt6.QtCore import QCoreApplication, QLocale

        if QCoreApplication.instance() is not None:
            candidates.append(QLocale.system().name())
    except Exception as exc:
        _log.debug("i18n detect fallback: %s", exc)
    try:
        candidates.append(locale.getlocale()[0] or "")
    except Exception as exc:
        _log.debug("i18n detect fallback: %s", exc)
    for env in ("LANGUAGE", "LC_ALL", "LANG"):
        if os.environ.get(env):
            candidates.append(os.environ[env].split(":")[0])
    for candidate in candidates:
        resolved = _resolve(candidate)
        if resolved != "en":
            return resolved
    return "en"


def set_language(lang: str | None) -> str:
    global _catalog, _lang
    resolved = _resolve(lang) if lang else detect_language()
    catalog: dict[str, str] = {}
    if resolved != "en":
        path = _i18n_dir() / f"{resolved}.json"
        try:
            catalog = json.loads(path.read_text(encoding="utf-8"))
        except Exception as exc:
            _log.debug("i18n catalog load fallback: %s", exc)
            catalog = {}
    _catalog = catalog
    _lang = resolved
    return _lang


def init_i18n(lang: str | None = None) -> str:
    return set_language(lang)


def current_language() -> str:
    return _lang


def tr(text: str, *args, **kwargs) -> str:
    """Traduz `text` (chave = texto-fonte EN); sem tradução, devolve o próprio texto."""
    result = _catalog.get(text, text)
    if args or kwargs:
        try:
            return result.format(*args, **kwargs)
        except (IndexError, KeyError, ValueError):
            return result
    return result


_ = tr
t = tr
# >>> rust-anything: i18n-rs is on. `rust-anything disable ../../rust/i18n-rs` removes this block. (newline added)
# While this block is here, callers get the Rust port: edits to the functions it lists have no effect until the port changes too. `rust-anything map --check` tells when the original changed.
def _rust_anything_i18n_rs():
    import importlib, os, sys
    mode = os.environ.get("RUST_ANYTHING_MODE")
    if mode == "old" or os.environ.get("RUST_ANYTHING_UNIT_I18N") == "original":
        return
    at = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../rust/i18n-rs/python"))
    sys.path.insert(0, at)
    try:
        native = importlib.import_module("i18n_rs")
        missing = [name for name in ["language_name"] if not callable(getattr(native, name, None))]
        if missing:
            raise ImportError("the Rust module does not provide " + ", ".join(missing))
    except ImportError:
        if mode == "new":
            raise
        return
    finally:
        sys.path.remove(at)
    globals().update({name: getattr(native, name) for name in ["language_name"]})


_rust_anything_i18n_rs()
del _rust_anything_i18n_rs
# <<< rust-anything: i18n-rs
