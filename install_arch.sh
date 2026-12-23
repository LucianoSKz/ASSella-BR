#!/usr/bin/env bash
set -euo pipefail

# Arch Linux installer for ASSella-BR (self-contained, single script).
# Adds the ASSella pacman repository to pacman.conf and installs the assella
# package. In a terminal it mirrors the install.sh wizard: logo animation,
# status strip, Headcrab (SLSsteam) step and stable/beta selection.
# Safe to run repeatedly.

if (( BASH_VERSINFO[0] < 4 )); then
    echo "This installer requires Bash 4.0 or newer (detected version: $BASH_VERSION)." >&2
    exit 1
fi

# ------------------------------------------------------------------------------
#  1. Terminal Colors & Styling (respect NO_COLOR, TERM=dumb, non-interactive)
# ------------------------------------------------------------------------------
ESC=$'\033'
if [ -t 1 ] && [ -z "${NO_COLOR:-}" ] && [ "${TERM:-}" != "dumb" ]; then
    RED="${ESC}[38;2;224;108;117m"
    GREEN="${ESC}[38;2;145;200;155m"
    YELLOW="${ESC}[38;2;229;192;123m"
    BLUE="${ESC}[38;2;77;154;191m"
    CYAN="${ESC}[38;2;136;192;208m"
    BOLD="${ESC}[1m"
    DIM="${ESC}[2m"
    NC="${ESC}[0m"
    RESET="${ESC}[0m"
    PEACH="${ESC}[38;2;244;200;171m"
    CORAL="${ESC}[38;2;240;144;130m"
    GOLD="${ESC}[38;2;241;190;88m"
    PURE_WHITE="${ESC}[38;2;220;224;232m"
    SLS_ORANGE="${ESC}[38;2;226;152;104m"
    STEAM_BLUE="${ESC}[38;2;130;188;228m"
    FLATPAK_BLUE="${ESC}[38;2;114;166;218m"
else
    RED=''
    GREEN=''
    YELLOW=''
    BLUE=''
    CYAN=''
    BOLD=''
    DIM=''
    NC=''
    RESET=''
    PEACH=''
    CORAL=''
    GOLD=''
    PURE_WHITE=''
    SLS_ORANGE=''
    STEAM_BLUE=''
    FLATPAK_BLUE=''
fi

# ------------------------------------------------------------------------------
#  2. Shared State (UI, distro and Headcrab detection)
# ------------------------------------------------------------------------------
STEAM_TYPE="none"
STEAM_DIR=""
SLS_CONFIG_DIR=""
SLS_CONFIG_FILE=""
HEADCRAB_INSTALLED=false
DISTRO_ID="unknown"
DISTRO_NAME="Generic Linux"
DISTRO_LIKE=""
IS_STEAM_DECK=false
IS_NIXOS=false
IS_CACHYOS=false
NO_ANIM=false
ORIG_STTY=""
TTY_READER_PID=""
JS_READER_PID=""
UI_FIFO=""

cleanup() {
    [ -n "${TTY_READER_PID:-}" ] && kill "$TTY_READER_PID" 2>/dev/null || true
    [ -n "${JS_READER_PID:-}" ] && kill "$JS_READER_PID" 2>/dev/null || true
    [ -n "${UI_FIFO:-}" ] && rm -f "$UI_FIFO" 2>/dev/null || true
    if [ -n "${ORIG_STTY:-}" ] && [ -e /dev/tty ]; then
        stty "$ORIG_STTY" </dev/tty 2>/dev/null || true
        ORIG_STTY=""
    fi
    if [ -t 1 ] && [ -z "${NO_COLOR:-}" ] && [ "${TERM:-}" != "dumb" ]; then
        printf '%s%s' "${RESET:-}" "${ESC}[?25h" 2>/dev/null || true
    fi
}
trap cleanup EXIT
trap 'cleanup; exit 130' INT TERM

# ------------------------------------------------------------------------------
#  3. System, Steam & Headcrab Detection
# ------------------------------------------------------------------------------
detect_distro() {
    DISTRO_ID="unknown"
    DISTRO_NAME="Generic Linux"
    DISTRO_LIKE=""
    IS_STEAM_DECK=false
    IS_NIXOS=false
    IS_CACHYOS=false

    if [ -f /etc/os-release ]; then
        set +e
        . /etc/os-release
        set -e
        DISTRO_ID="${ID:-unknown}"
        DISTRO_NAME="${PRETTY_NAME:-${NAME:-Generic Linux}}"
        DISTRO_LIKE="${ID_LIKE:-}"
    fi

    if [[ "$DISTRO_ID" == "steamos" ]] || [[ -f /etc/steamos-release ]] || [[ "$HOME" == *deck* ]]; then
        IS_STEAM_DECK=true
    fi

    if [[ "$DISTRO_ID" == "nixos" ]] || [[ -f /etc/NIXOS ]] || [[ -f /run/current-system/nixos-version ]]; then
        IS_NIXOS=true
    fi

    if [[ "$DISTRO_ID" == "cachyos" ]] || [[ "$DISTRO_NAME" == *"CachyOS"* ]]; then
        IS_CACHYOS=true
    fi
}

detect_steam_paths() {
    STEAM_TYPE="none"
    STEAM_DIR=""
    SLS_CONFIG_DIR=""
    SLS_CONFIG_FILE=""

    # 1. Check where SLSsteam configuration exists
    if [ -f "$HOME/.var/app/com.valvesoftware.Steam/.config/SLSsteam/config.yaml" ]; then
        STEAM_TYPE="flatpak"
        SLS_CONFIG_DIR="$HOME/.var/app/com.valvesoftware.Steam/.config/SLSsteam"
    elif [ -f "$HOME/.config/SLSsteam/config.yaml" ]; then
        STEAM_TYPE="native"
        SLS_CONFIG_DIR="$HOME/.config/SLSsteam"
    elif [ -d "$HOME/.var/app/com.valvesoftware.Steam/.config/SLSsteam" ]; then
        STEAM_TYPE="flatpak"
        SLS_CONFIG_DIR="$HOME/.var/app/com.valvesoftware.Steam/.config/SLSsteam"
    elif [ -d "$HOME/.config/SLSsteam" ]; then
        STEAM_TYPE="native"
        SLS_CONFIG_DIR="$HOME/.config/SLSsteam"
    fi

    # 2. Check Steam client installation directories if SLS not located yet
    if [ "$STEAM_TYPE" = "none" ]; then
        if [ -d "$HOME/.var/app/com.valvesoftware.Steam/.steam/steam" ] || [ -d "$HOME/.var/app/com.valvesoftware.Steam/.local/share/Steam" ]; then
            STEAM_TYPE="flatpak"
            SLS_CONFIG_DIR="$HOME/.var/app/com.valvesoftware.Steam/.config/SLSsteam"
        elif [ -d "$HOME/.local/share/Steam" ] || [ -d "$HOME/.steam/steam" ] || [ -d "$HOME/.steam/root" ]; then
            STEAM_TYPE="native"
            SLS_CONFIG_DIR="$HOME/.config/SLSsteam"
        elif [ -d "$HOME/snap/steam/common/.steam/steam" ]; then
            STEAM_TYPE="snap"
            SLS_CONFIG_DIR="$HOME/snap/steam/common/.config/SLSsteam"
        else
            STEAM_TYPE="native"
            SLS_CONFIG_DIR="$HOME/.config/SLSsteam"
        fi
    fi

    # 3. Resolve Steam directory
    if [ "$STEAM_TYPE" = "flatpak" ]; then
        STEAM_DIR="$HOME/.var/app/com.valvesoftware.Steam/.local/share/Steam"
        [ -d "$STEAM_DIR" ] || STEAM_DIR="$HOME/.var/app/com.valvesoftware.Steam/.steam/steam"
    elif [ "$STEAM_TYPE" = "snap" ]; then
        STEAM_DIR="$HOME/snap/steam/common/.local/share/Steam"
        [ -d "$STEAM_DIR" ] || STEAM_DIR="$HOME/snap/steam/common/.steam/steam"
    else
        STEAM_DIR="$HOME/.local/share/Steam"
        [ -d "$STEAM_DIR" ] || STEAM_DIR="$HOME/.steam/steam"
    fi

    SLS_CONFIG_FILE="$SLS_CONFIG_DIR/config.yaml"
}

check_headcrab_status() {
    HEADCRAB_INSTALLED=false
    detect_steam_paths
    local native_so="$HOME/.local/share/SLSsteam/SLSsteam.so"
    local flatpak_so="$HOME/.var/app/com.valvesoftware.Steam/.local/share/SLSsteam/SLSsteam.so"
    if [ -f "$native_so" ] || [ -f "$flatpak_so" ]; then
        HEADCRAB_INSTALLED=true
    elif [ -f "$SLS_CONFIG_FILE" ] && { [ -f "$HOME/.local/share/applications/headcrab.desktop" ] || [ -d "$HOME/.headcrab" ]; }; then
        HEADCRAB_INSTALLED=true
    elif [ -f "$SLS_CONFIG_FILE" ] || [ -d "$SLS_CONFIG_DIR" ] || [ -d "/tmp/SLSsteam" ]; then
        HEADCRAB_INSTALLED=true
    elif command -v systemctl &>/dev/null && systemctl --user is-active slssteam &>/dev/null; then
        HEADCRAB_INSTALLED=true
    fi
}

fetch_github_json() {
    local url="$1"
    local tries=3
    local delay=2
    local auth_header=()

    if [ -n "${ASSELLA_GH_TOKEN:-}" ]; then
        auth_header=(-H "Authorization: Bearer $ASSELLA_GH_TOKEN")
    elif [ -n "${GITHUB_TOKEN:-}" ]; then
        auth_header=(-H "Authorization: Bearer $GITHUB_TOKEN")
    fi

    while (( tries-- > 0 )); do
        local body
        if body=$(curl -fsSL -H "Accept: application/vnd.github+json" \
                -H "User-Agent: ASSella-Installer" \
                "${auth_header[@]}" \
                --max-time 15 \
                "$url" 2>/dev/null); then
            printf '%s' "$body"
            return 0
        fi
        sleep "$delay"
        delay=$(( delay * 2 ))
    done
    return 1
}

run_headcrab_installer() {
    echo -e "\n${CYAN}${BOLD}=== Running Headcrab (SLSsteam) Installer ===${NC}"
    detect_steam_paths
    local config_file="$SLS_CONFIG_FILE"
    local backup_config=""
    if [ -n "$config_file" ] && [ -f "$config_file" ]; then
        backup_config=$(mktemp "${config_file}.pre_headcrab.XXXXXX")
        cp -a "$config_file" "$backup_config"
        echo -e "${YELLOW}[INFO] Backed up SLSsteam config before running Headcrab.${NC}"
    fi

    local tmp_headcrab
    tmp_headcrab="$(mktemp -t headcrab.XXXXXX.sh)"
    echo -e "${YELLOW}[INFO] Downloading latest Headcrab installer...${NC}"
    if curl -fsSL --retry 3 --retry-delay 2 "https://raw.githubusercontent.com/Deadboy666/h3adcr-b/main/headcrab.sh" -o "$tmp_headcrab"; then
        chmod +x "$tmp_headcrab"
        if [ -t 0 ]; then
            bash "$tmp_headcrab" || true
        elif [ -r /dev/tty ]; then
            bash "$tmp_headcrab" </dev/tty || true
        else
            bash "$tmp_headcrab" || true
        fi
    else
        echo -e "${RED}[ERROR] Failed to download Headcrab installer.${NC}"
    fi
    rm -f "$tmp_headcrab"

    # Restore and merge any custom sections (AdditionalDepots, DecryptionKeys) that Headcrab stripped
    if [ -n "$backup_config" ] && [ -f "$backup_config" ]; then
        detect_steam_paths
        config_file="$SLS_CONFIG_FILE"
        if [ -n "$config_file" ] && [ -f "$config_file" ]; then
            python3 -c '
import sys

backup_path = sys.argv[1]
current_path = sys.argv[2]

try:
    with open(backup_path, "r", encoding="utf-8") as f:
        bak_lines = f.readlines()
    with open(current_path, "r", encoding="utf-8") as f:
        curr_lines = f.readlines()

    bak_sections = {}
    curr_key = None
    curr_content = []

    for line in bak_lines:
        if line.strip() and not line.startswith(" ") and not line.startswith("\t") and not line.startswith("#") and ":" in line:
            if curr_key:
                bak_sections[curr_key] = "".join(curr_content)
            curr_key = line.split(":", 1)[0].strip()
            curr_content = [line]
        elif curr_key:
            curr_content.append(line)
    if curr_key:
        bak_sections[curr_key] = "".join(curr_content)

    curr_text = "".join(curr_lines)
    missing_sections = []
    protected_keys = ["AdditionalDepots", "DecryptionKeys", "ExtraDepots", "DlcData", "FakeAppIds", "AppList"]
    for k in protected_keys:
        if k in bak_sections and f"{k}:" not in curr_text:
            missing_sections.append(bak_sections[k])

    if missing_sections:
        # Append in-place to preserve system inode
        with open(current_path, "a", encoding="utf-8") as f:
            f.write("\n# Restored by ASSella (protected from Headcrab wipe):\n")
            for sec in missing_sections:
                f.write(sec)
                if not sec.endswith("\n"):
                    f.write("\n")
        print("[INFO] Re-injected protected sections (AdditionalDepots/DecryptionKeys) into SLSsteam config.")
except Exception as e:
    print(f"[WARN] Error restoring protected config sections: {e}")
' "$backup_config" "$config_file" 2>/dev/null || true
        fi
        rm -f "$backup_config"
    fi

    check_headcrab_status
    if [ "$HEADCRAB_INSTALLED" = true ]; then
        echo -e "${GREEN}[OK] Headcrab (SLSsteam) installation completed.${NC}"
    else
        echo -e "${YELLOW}[WARN] Headcrab finished, but ~/.config/SLSsteam was not detected.${NC}"
    fi
}

# ------------------------------------------------------------------------------
#  4. UI Layer, Logo Animation & Unified Keyboard/Gamepad Input
# ------------------------------------------------------------------------------
ui_is_tty() {
    [ -t 1 ] && [ "${TERM:-}" != "dumb" ]
}

ui_colors_enabled() {
    ui_is_tty && [ -z "${NO_COLOR:-}" ]
}

ui_supports_unicode() {
    local loc="${LC_ALL:-${LC_CTYPE:-${LANG:-}}}"
    case "$loc" in
        *UTF-8*|*utf-8*|*UTF8*|*utf8*) return 0 ;;
        C|POSIX) return 1 ;;
    esac
    case "${TERM_PROGRAM:-}" in
        Apple_Terminal|iTerm.app|vscode|WezTerm|Alacritty|kitty|ghostty) return 0 ;;
    esac
    if command -v locale &>/dev/null && [ "$(locale charmap 2>/dev/null || true)" = "UTF-8" ]; then
        return 0
    fi
    return 1
}

ui_distro_color() {
    ui_colors_enabled || return 0
    case "${1,,}" in
        cachyos)             printf '%s' "${ESC}[38;2;0;212;170m" ;;
        arch|archlinux)      printf '%s' "${ESC}[38;2;23;147;209m" ;;
        steamos)             printf '%s' "${ESC}[38;2;26;159;255m" ;;
        bazzite)             printf '%s' "${ESC}[38;2;138;79;255m" ;;
        endeavouros)         printf '%s' "${ESC}[38;2;140;90;220m" ;;
        manjaro)             printf '%s' "${ESC}[38;2;53;191;92m" ;;
        garuda)              printf '%s' "${ESC}[38;2;235;64;120m" ;;
        fedora|nobara)       printf '%s' "${ESC}[38;2;81;162;218m" ;;
        ubuntu)              printf '%s' "${ESC}[38;2;233;84;32m" ;;
        debian)              printf '%s' "${ESC}[38;2;215;10;83m" ;;
        linuxmint|mint)      printf '%s' "${ESC}[38;2;135;207;62m" ;;
        pop|pop_os)          printf '%s' "${ESC}[38;2;72;185;199m" ;;
        opensuse*|suse*)     printf '%s' "${ESC}[38;2;115;186;37m" ;;
        nixos)               printf '%s' "${ESC}[38;2;82;119;195m" ;;
        chimeraos|holoiso)   printf '%s' "${ESC}[38;2;255;105;97m" ;;
        alpine)              printf '%s' "${ESC}[38;2;13;89;127m" ;;
        void)                printf '%s' "${ESC}[38;2;71;128;97m" ;;
        gentoo)              printf '%s' "${ESC}[38;2;160;140;210m" ;;
        *)                   printf '%s' "${PURE_WHITE}" ;;
    esac
}

ui_draw_logo_frame() {
    local phase="$1"
    local flash="${2:-0}"
    local move_home="${3:-1}"
    local frame=""
    if [ "$move_home" = "1" ] && ui_is_tty; then
        frame="${ESC}[H"
    fi
    local c_left="$CORAL" c_right="$BLUE" c_top="$GOLD" c_fill="$PEACH"
    local px="██"
    ui_supports_unicode || px="##"

    if [ "$flash" = "1" ]; then
        c_left="$PURE_WHITE"; c_right="$PURE_WHITE"; c_top="$PURE_WHITE"; c_fill="$PURE_WHITE"
    elif [ "$phase" -ge 4 ]; then
        c_left="$PEACH"; c_right="$PEACH"; c_top="$PEACH"; c_fill="$PEACH"
    fi

    local y x color cell
    for y in 0 1 2 3 4 5 6 7; do
        frame+="  "
        for x in 0 1 2 3 4 5 6 7 8; do
            color=""
            case "$y,$x" in
                0,4)                     [ "$phase" -ge 2 ] && color="$c_top" ;;
                1,3|1,5)                 [ "$phase" -ge 2 ] && color="$c_top" ;;
                1,4)                     [ "$phase" -ge 3 ] && color="$c_fill" ;;
                2,2|3,1|4,0|5,0|6,1|6,2) [ "$phase" -ge 0 ] && color="$c_left" ;;
                2,6|3,7|4,8|5,8|6,7|6,6) [ "$phase" -ge 1 ] && color="$c_right" ;;
                2,3|2,4|2,5|3,2|3,3|3,4|3,5|3,6|4,1|4,2|4,6|4,7|5,1|5,2|5,3|5,5|5,6|5,7)
                                         [ "$phase" -ge 3 ] && color="$c_fill" ;;
                4,3|4,4|4,5|5,4)         [ "$phase" -eq 3 ] && color="$CORAL" ;;
                7,2|7,3|7,5|7,6)         [ "$phase" -ge 3 ] && color="$c_fill" ;;
            esac
            if [ -n "$color" ]; then
                cell="${color}${px}${RESET}"
            else
                cell="  "
            fi
            frame+="$cell"
        done
        frame+="\n"
    done
    printf '%b' "$frame"
}

ui_play_logo_animation() {
    if ! ui_is_tty || [ "${NO_ANIM:-false}" = true ] || [ -n "${NO_COLOR:-}" ]; then
        if ui_is_tty; then
            printf '\n'
            ui_draw_logo_frame 4 0 0
            printf '\n'
        fi
        return 0
    fi

    printf '%s%s%s' "${ESC}[?25l" "${ESC}[2J" "${ESC}[H"
    ui_draw_logo_frame 0 0 1; sleep 0.14
    ui_draw_logo_frame 1 0 1; sleep 0.14
    ui_draw_logo_frame 2 0 1; sleep 0.14
    ui_draw_logo_frame 3 0 1; sleep 0.18
    ui_draw_logo_frame 3 1 1; sleep 0.08
    ui_draw_logo_frame 4 0 1; sleep 0.18
    ui_draw_logo_frame 4 1 1; sleep 0.08
    ui_draw_logo_frame 4 0 1; sleep 0.25
    printf '%s\n' "${ESC}[?25h"
}

ui_start_tty_reader() {
    local fifo="$1"
    local etx=$'\003'
    (
        local b1 b2 b3
        while IFS= read -r -s -n 1 b1 </dev/tty; do
            case "$b1" in
                "$etx")
                    printf 'INT\n' >"$fifo"
                    ;;
                ""|$'\r'|$'\n')
                    printf 'ENTER\n' >"$fifo"
                    ;;
                "$ESC")
                    if IFS= read -r -s -n 1 -t 0.05 b2 </dev/tty; then
                        if [ "$b2" = "[" ] && IFS= read -r -s -n 1 -t 0.05 b3 </dev/tty; then
                            case "$b3" in
                                A|D) printf 'UP\n' >"$fifo" ;;
                                B|C) printf 'DOWN\n' >"$fifo" ;;
                            esac
                        fi
                    else
                        printf 'ESC\n' >"$fifo"
                    fi
                    ;;
                k|K) printf 'UP\n' >"$fifo" ;;
                j|J) printf 'DOWN\n' >"$fifo" ;;
                *)   printf 'KEY:%s\n' "$b1" >"$fifo" ;;
            esac
        done
        printf 'EOF\n' >"$fifo"
    ) 2>/dev/null &
    TTY_READER_PID=$!
}

ui_start_gamepad_reader() {
    local fifo="$1"
    [ -r /dev/input/js0 ] || return 0
    command -v python3 >/dev/null 2>&1 || return 0

    python3 - "$fifo" <<'PY' >/dev/null 2>&1 &
import os, struct, sys, time

fifo_path = sys.argv[1]
try:
    fd = os.open("/dev/input/js0", os.O_RDONLY)
    out = open(fifo_path, "w", buffering=1)
except OSError:
    sys.exit(0)

FMT = "IhBB"
SIZE = struct.calcsize(FMT)
last_nav = 0.0

while True:
    try:
        data = os.read(fd, SIZE)
    except OSError:
        break
    if len(data) < SIZE:
        break
    _ts, val, etype, num = struct.unpack(FMT, data)
    etype_clean = etype & ~0x80
    if etype & 0x80:
        continue
    now = time.monotonic()

    if etype_clean == 1 and val == 1:
        if num == 0:    out.write("ENTER\n")
        elif num == 1:  out.write("ESC\n")
        elif num == 13: out.write("UP\n")
        elif num == 14: out.write("DOWN\n")
    elif etype_clean == 2 and num in (1, 7):
        if val < -16000 and now - last_nav > 0.18:
            out.write("UP\n")
            last_nav = now
        elif val > 16000 and now - last_nav > 0.18:
            out.write("DOWN\n")
            last_nav = now
PY
    JS_READER_PID=$!
}

# ui_select_menu RESULT_VAR TITLE HINT_KEYS "color|label" ...
#   Returns 0 on selection (RESULT_VAR set to 0-based index), or 1 if no interactive TTY / EOF.
ui_select_menu() {
    local result_var="$1"
    local title="$2"
    local hotkeys="$3"
    shift 3
    local entries=("$@")
    local count=${#entries[@]}
    local selected=0
    local i

    if ! ui_is_tty || [ ! -r /dev/tty ]; then
        return 1
    fi

    local fifo
    fifo=$(mktemp -u "${TMPDIR:-/tmp}/assella-ui-fifo.XXXXXX")
    UI_FIFO="$fifo"
    mkfifo "$fifo"

    ORIG_STTY=$(stty -g </dev/tty 2>/dev/null || true)
    stty -echo -icanon </dev/tty 2>/dev/null || true
    printf '%s' "${ESC}[?25l"

    exec 3<>"$fifo"
    ui_start_tty_reader "$fifo"
    ui_start_gamepad_reader "$fifo"

    local rendered_lines=$((count + 4))
    local first_draw=true
    local pointer="❯"
    ui_supports_unicode || pointer=">"
    local aborted=false

    while true; do
        if [ "$first_draw" = false ]; then
            printf '%s' "${ESC}[${rendered_lines}A"
        fi
        first_draw=false

        printf '\r\033[K  %b\n' "$title"
        printf '\r\033[K\n'
        for ((i = 0; i < count; i++)); do
            local spec="${entries[$i]}"
            local cname="${spec%%|*}"
            local label="${spec#*|}"
            local ccode="$PURE_WHITE"
            case "$cname" in
                green)  ccode="$GREEN" ;;
                peach)  ccode="$PEACH" ;;
                orange) ccode="$SLS_ORANGE" ;;
                white)  ccode="$PURE_WHITE" ;;
            esac

            if [ "$i" -eq "$selected" ]; then
                printf '\r\033[K  %s%s %s%s\n' "$ccode$BOLD" "$pointer" "$label" "$RESET"
            else
                printf '\r\033[K    %s%s%s\n' "$ccode" "$label" "$RESET"
            fi
        done
        printf '\r\033[K\n'
        printf '\r\033[K  %s%s%s\n' "$DIM" "↑/↓ or D-Pad · Enter / A · $hotkeys" "$RESET"

        local ev=""
        if ! IFS= read -r ev <&3; then
            aborted=true
            break
        fi

        case "$ev" in
            INT)  cleanup; exit 130 ;;
            EOF)  aborted=true; break ;;
            UP)   selected=$(( (selected - 1 + count) % count )) ;;
            DOWN) selected=$(( (selected + 1) % count )) ;;
            ENTER) break ;;
            ESC)   selected=$((count - 1)); break ;;
            KEY:1) selected=0; break ;;
            KEY:2) [ "$count" -ge 2 ] && { selected=1; break; } ;;
            KEY:3|KEY:n|KEY:N|KEY:q|KEY:Q) selected=$((count - 1)); break ;;
            KEY:s|KEY:S) selected=0; break ;;
            KEY:b|KEY:B) [ "$count" -ge 2 ] && { selected=1; break; } ;;
            KEY:y|KEY:Y) selected=0; break ;;
        esac
    done

    [ -n "${TTY_READER_PID:-}" ] && kill "$TTY_READER_PID" 2>/dev/null || true
    [ -n "${JS_READER_PID:-}" ] && kill "$JS_READER_PID" 2>/dev/null || true
    TTY_READER_PID=""
    JS_READER_PID=""
    exec 3>&-
    rm -f "$fifo"
    UI_FIFO=""

    if [ -n "${ORIG_STTY:-}" ]; then
        stty "$ORIG_STTY" </dev/tty 2>/dev/null || true
        ORIG_STTY=""
    fi

    printf '%s' "${ESC}[${rendered_lines}A"
    for ((i = 0; i < rendered_lines; i++)); do
        printf '\r\033[K\n'
    done
    printf '%s%s' "${ESC}[${rendered_lines}A" "${ESC}[?25h"

    if [ "$aborted" = true ]; then
        return 1
    fi
    printf -v "$result_var" '%s' "$selected"
    return 0
}

# ------------------------------------------------------------------------------
#  5. Arch Linux Pacman Repository Management
# ------------------------------------------------------------------------------
REPO_NAME="assella"
REPO_SERVER_STABLE="https://github.com/LucianoSKz/ASSella-BR/releases/download/arch-repo"
REPO_SERVER_BETA="https://github.com/LucianoSKz/ASSella-BR/releases/download/arch-repo-beta"
PACMAN_CONF="${ASSELLA_PACMAN_CONF:-/etc/pacman.conf}"
MAX_ATTEMPTS="${ASSELLA_INSTALL_ATTEMPTS:-5}"
RETRY_DELAY="${ASSELLA_RETRY_DELAY:-2}"
RELEASES_API_URL="${ASSELLA_RELEASES_API_URL:-https://api.github.com/repos/LucianoSKz/ASSella-BR/releases?per_page=100}"

ARCH_NON_INTERACTIVE=false
ARCH_CHANNEL=""
ARCH_LOCAL_PKGVER=""
ARCH_LOCAL_VER="Não instalado"
ARCH_STABLE_VER=""
ARCH_BETA_VER=""

SUDO=()

die() {
    echo "Erro: $*" >&2
    exit 1
}

arch_print_help() {
    echo "ASSella Arch Linux Installer"
    echo "Uso: ./install_arch.sh [OPÇÕES]"
    echo ""
    echo "Opções de canal:"
    echo "  --stable         Usa o repositório estável (arch-repo)"
    echo "  --beta           Usa o repositório beta (arch-repo-beta)"
    echo "  --yes, -y        Modo não interativo (sem assistente)"
    echo "  --install, -i    Instala ou atualiza o ASSella diretamente"
    echo "  --no-anim        Desativa a animação do logo no assistente"
    echo "  --help, -h       Mostra esta ajuda"
    echo ""
    echo "Sem opções em um terminal, o assistente pergunta se deseja instalar o"
    echo "Headcrab (SLSsteam) e se a versão é Estável ou Beta."
}

detect_privileges() {
    if [ "$(id -u)" -eq 0 ]; then
        return 0
    fi
    command -v sudo >/dev/null 2>&1 || die "este instalador precisa de root (instale sudo ou execute como root)."
    SUDO=(sudo)
}

repo_is_configured() {
    grep -q "^\[${REPO_NAME}\]" "$PACMAN_CONF"
}

get_configured_server() {
    awk -v want="$REPO_NAME" '
        /^\[/ {
            in_section = ($0 == "[" want "]")
            next
        }
        in_section && /^[[:space:]]*Server[[:space:]]*=/ {
            line = $0
            sub(/^[[:space:]]*Server[[:space:]]*=[[:space:]]*/, "", line)
            print line
            exit
        }
    ' "$PACMAN_CONF"
}

configured_channel() {
    if ! repo_is_configured; then
        echo ""
        return 0
    fi
    local server
    server=$(get_configured_server || true)
    case "$server" in
        "$REPO_SERVER_STABLE") echo "stable" ;;
        "$REPO_SERVER_BETA")   echo "beta" ;;
        "")                      echo "custom" ;;
        *)                       echo "custom" ;;
    esac
}

append_repo() {
    local server="$1"
    "${SUDO[@]}" tee -a "$PACMAN_CONF" >/dev/null <<EOF

[${REPO_NAME}]
SigLevel = Optional TrustAll
Server = ${server}
EOF
}

update_repo_server() {
    local new_server="$1"
    local tmp
    tmp=$(mktemp "${TMPDIR:-/tmp}/assella-pacman-conf.XXXXXX")

    awk -v want="$REPO_NAME" -v server="$new_server" '
        function flush_section() {
            if (in_section && !server_written) {
                print "Server = " server
                server_written = 1
            }
        }
        /^\[/ {
            if (in_section) flush_section()
            in_section = ($0 == "[" want "]")
            server_written = 0
            print
            next
        }
        in_section && /^[[:space:]]*Server[[:space:]]*=/ {
            if (!server_written) {
                print "Server = " server
                server_written = 1
            }
            next
        }
        { print }
        END {
            if (in_section) flush_section()
        }
    ' "$PACMAN_CONF" > "$tmp"

    if ! cmp -s "$tmp" "$PACMAN_CONF"; then
        "${SUDO[@]}" tee "$PACMAN_CONF" >/dev/null < "$tmp"
    fi
    rm -f "$tmp"
}

arch_prepare_repo() {
    local target_channel="${1:-}"
    local existing_channel
    existing_channel=$(configured_channel)

    if [ -n "$target_channel" ]; then
        local target_server=""
        if [ "$target_channel" = "beta" ]; then
            target_server="$REPO_SERVER_BETA"
        else
            target_server="$REPO_SERVER_STABLE"
        fi

        if repo_is_configured; then
            if [ "$(get_configured_server || true)" = "$target_server" ]; then
                echo "Repositório [${REPO_NAME}] já está configurado em ${PACMAN_CONF} (canal ${target_channel})."
            else
                echo "Atualizando o repositório [${REPO_NAME}] para o canal ${target_channel} em ${PACMAN_CONF}..."
                update_repo_server "$target_server"
            fi
        else
            echo "Adicionando o repositório [${REPO_NAME}] (canal ${target_channel}) em ${PACMAN_CONF}..."
            append_repo "$target_server"
        fi
        return 0
    fi

    if repo_is_configured; then
        case "$existing_channel" in
            stable) echo "Repositório [${REPO_NAME}] já está configurado em ${PACMAN_CONF} (canal estável)." ;;
            beta)   echo "Repositório [${REPO_NAME}] já está configurado em ${PACMAN_CONF} (canal beta)." ;;
            *)      echo "Repositório [${REPO_NAME}] personalizado em ${PACMAN_CONF} mantido sem alterações." ;;
        esac
        return 0
    fi

    echo "Adicionando o repositório [${REPO_NAME}] (canal estável) em ${PACMAN_CONF}..."
    append_repo "$REPO_SERVER_STABLE"
}

arch_local_version() {
    ARCH_LOCAL_PKGVER=""
    ARCH_LOCAL_VER="Não instalado"
    local out=""
    if command -v pacman >/dev/null 2>&1; then
        out=$(pacman -Q "$REPO_NAME" 2>/dev/null || true)
    fi
    if [ -n "$out" ]; then
        ARCH_LOCAL_PKGVER="${out##* }"
        ARCH_LOCAL_VER="${ARCH_LOCAL_PKGVER%-*}"
        [ -n "$ARCH_LOCAL_VER" ] || ARCH_LOCAL_VER="Desconhecido"
    fi
}

arch_is_installed_version() {
    local lower
    lower=$(printf '%s' "${1:-}" | tr '[:upper:]' '[:lower:]' | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')
    [ -n "$lower" ] && [ "$lower" != "unknown" ] && [ "$lower" != "não instalado" ] && [ "$lower" != "not installed" ] && [ "$lower" != "desconhecido" ]
}

arch_is_downgrade() {
    local target="$1"
    local current="$2"
    if command -v vercmp >/dev/null 2>&1; then
        local cmp
        cmp=$(vercmp "$target" "$current" 2>/dev/null || echo 0)
        [ "$cmp" -lt 0 ]
        return $?
    fi
    return 1
}

arch_resolve_channel_versions() {
    local rel_json=""
    rel_json=$(fetch_github_json "$RELEASES_API_URL" 2>/dev/null || true)
    [ -n "$rel_json" ] || return 0

    if command -v python3 >/dev/null 2>&1; then
        printf '%s' "$rel_json" | python3 -c '
import json, re, sys

data = json.load(sys.stdin)
releases = data if isinstance(data, list) else ([data] if isinstance(data, dict) else [])
beta_re = re.compile(r"(beta|alpha|rc|dev|canary)", re.IGNORECASE)

def semver(tag):
    clean = str(tag or "").strip().lstrip("vV")
    m = re.match(r"^(\d+)\.(\d+)(?:\.(\d+))?", clean)
    if not m:
        return None
    return (int(m.group(1)), int(m.group(2)), int(m.group(3) or 0))

stable = []
beta = []
for rel in releases:
    if not isinstance(rel, dict) or rel.get("draft"):
        continue
    tag = str(rel.get("tag_name") or "").strip()
    if not tag or tag.lower().startswith("arch-repo"):
        continue
    key = semver(tag)
    if key is None:
        continue
    clean = tag.lstrip("vV")
    ts = str(rel.get("published_at") or rel.get("created_at") or "")
    if rel.get("prerelease") or beta_re.search(tag):
        beta.append((ts, clean))
    else:
        stable.append((key, clean))

if stable:
    print("ARCH_STABLE_VER=" + max(stable, key=lambda item: item[0])[1])
if beta:
    print("ARCH_BETA_VER=" + max(beta, key=lambda item: item[0])[1])
' || true
    fi
}

arch_ui_print_status_strip() {
    local arch="${ASSELLA_ARCH:-$(uname -m 2>/dev/null || echo x86_64)}"
    local d_color steam_badge sls_badge repo_badge ver_color
    d_color=$(ui_distro_color "${DISTRO_ID:-unknown}")

    case "${STEAM_TYPE:-none}" in
        native)  steam_badge="${STEAM_BLUE}native${RESET} ${PURE_WHITE}(steam)${RESET}" ;;
        flatpak) steam_badge="${FLATPAK_BLUE}flatpak${RESET} ${PURE_WHITE}(steam)${RESET}" ;;
        snap)    steam_badge="${PURE_WHITE}snap (steam)${RESET}" ;;
        *)       steam_badge="${PURE_WHITE}not detected (steam)${RESET}" ;;
    esac

    if [ "${HEADCRAB_INSTALLED:-false}" = true ]; then
        sls_badge="${SLS_ORANGE}SLSsteam ok${RESET}"
    else
        sls_badge="${PURE_WHITE}SLSsteam não detectado${RESET}"
    fi

    case "$(configured_channel)" in
        stable) repo_badge="${GREEN}repo estável${RESET}" ;;
        beta)   repo_badge="${SLS_ORANGE}repo beta${RESET}" ;;
        custom) repo_badge="${PEACH}repo personalizado${RESET}" ;;
        *)      repo_badge="${PURE_WHITE}repo não configurado${RESET}" ;;
    esac

    ver_color="$PEACH"
    case "${ARCH_LOCAL_VER,,}" in
        *beta*|*canary*|*dev*|*rc*) ver_color="$SLS_ORANGE" ;;
        "não instalado"|unknown|"") ver_color="$DIM" ;;
    esac

    printf '  %sASSella Installer%s\n\n' "$BOLD" "$RESET"
    printf '  %s%s (%s)%s %s|%s %b %s|%s %b %s|%s %b %s|%s %sinstalado - %s%s%s\n' \
        "$d_color" "${DISTRO_NAME:-Generic Linux}" "$arch" "$RESET" \
        "$DIM" "$RESET" \
        "$steam_badge" \
        "$DIM" "$RESET" \
        "$sls_badge" \
        "$DIM" "$RESET" \
        "$repo_badge" \
        "$DIM" "$RESET" \
        "$PURE_WHITE" "$ver_color" "${ARCH_LOCAL_VER}" "$RESET"
    printf '\n'
}

# ------------------------------------------------------------------------------
#  6. Package Installation
# ------------------------------------------------------------------------------
run_pacman_install() {
    if { true </dev/tty; } 2>/dev/null; then
        "${SUDO[@]}" pacman --disable-download-timeout -Sy --needed assella </dev/tty
    else
        "${SUDO[@]}" pacman --disable-download-timeout -Sy --needed assella
    fi
}

install_package() {
    echo "Instalando assella..."
    local attempt=1
    while true; do
        if run_pacman_install; then
            return 0
        fi
        if [ "$attempt" -ge "$MAX_ATTEMPTS" ]; then
            die "falha ao instalar assella após ${MAX_ATTEMPTS} tentativas."
        fi
        echo "Falha ao baixar/instalar (tentativa ${attempt} de ${MAX_ATTEMPTS}). Retomando..." >&2
        attempt=$((attempt + 1))
        sleep "$RETRY_DELAY"
    done
}

arch_print_done() {
    echo
    echo "ASSella instalado. Abra pelo menu do sistema ou execute: assella"
}

# ------------------------------------------------------------------------------
#  7. Interactive Wizard
# ------------------------------------------------------------------------------
arch_interactive_flow() {
    detect_distro
    check_headcrab_status
    arch_local_version

    local rel_tmp
    rel_tmp=$(mktemp "${TMPDIR:-/tmp}/assella-arch-rel.XXXXXX")
    (
        arch_resolve_channel_versions >"$rel_tmp" 2>/dev/null || true
    ) &
    local rel_pid=$!

    ui_play_logo_animation
    wait "$rel_pid" 2>/dev/null || true
    if [ -s "$rel_tmp" ]; then
        local key value
        while IFS='=' read -r key value; do
            case "$key" in
                ARCH_STABLE_VER) ARCH_STABLE_VER="$value" ;;
                ARCH_BETA_VER) ARCH_BETA_VER="$value" ;;
            esac
        done <"$rel_tmp"
    fi
    rm -f "$rel_tmp"

    arch_ui_print_status_strip

    local tick="✓"
    ui_supports_unicode || tick="ok"

    # Passo 1: Headcrab / SLSsteam
    local hc_choice=0
    if [ "$HEADCRAB_INSTALLED" = true ]; then
        if ! ui_select_menu hc_choice \
            "${BOLD}Headcrab (SLSsteam)${RESET} ${DIM}|${RESET} ${GREEN}Instalado${RESET}" \
            "1=Pular · 2=Atualizar · 3/Esc=Sair" \
            "orange|Pular (manter atual)" \
            "green|Atualizar / reinstalar Headcrab" \
            "white|Sair do instalador"; then
            hc_choice=0
        fi
        case "$hc_choice" in
            0) printf '  %s%s%s %sHeadcrab mantido%s %s(pulado)%s\n' \
                   "$GREEN" "$tick" "$RESET" "$SLS_ORANGE" "$RESET" "$DIM" "$RESET" ;;
            1) run_headcrab_installer ;;
            2) printf '  %sSaindo do instalador.%s\n' "$PURE_WHITE" "$RESET"; exit 0 ;;
        esac
    else
        if ! ui_select_menu hc_choice \
            "${BOLD}Headcrab (SLSsteam)${RESET} ${DIM}|${RESET} ${PURE_WHITE}Não detectado${RESET}" \
            "1/y=Instalar · 2=Pular · 3/Esc=Sair" \
            "green|Instalar Headcrab (recomendado)" \
            "orange|Pular por enquanto" \
            "white|Sair do instalador"; then
            hc_choice=1
        fi
        case "$hc_choice" in
            0) run_headcrab_installer ;;
            1) printf '  %s!%s %sHeadcrab pulado%s\n' "$SLS_ORANGE" "$RESET" "$SLS_ORANGE" "$RESET" ;;
            2) printf '  %sSaindo do instalador.%s\n' "$PURE_WHITE" "$RESET"; exit 0 ;;
        esac
    fi

    # Passo 2: ASSella (Estável / Beta / Pular)
    local local_ver_color="$PEACH"
    case "${ARCH_LOCAL_VER,,}" in
        *beta*|*canary*|*dev*|*rc*) local_ver_color="$SLS_ORANGE" ;;
        "não instalado"|unknown|"") local_ver_color="$DIM" ;;
    esac

    local stable_label="Estável    Indisponível"
    local beta_label="Beta       Indisponível"
    [ -n "$ARCH_STABLE_VER" ] && stable_label="Estável    ${ARCH_STABLE_VER} (recomendado)"
    [ -n "$ARCH_BETA_VER" ] && beta_label="Beta       ${ARCH_BETA_VER}"

    local rel_choice=0
    if ! ui_select_menu rel_choice \
        "${BOLD}ASSella Installer${RESET} ${DIM}|${RESET} ${PURE_WHITE}instalado localmente :${RESET} ${local_ver_color}${ARCH_LOCAL_VER}${RESET}" \
        "1/s=Estável · 2/b=Beta · 3/n=Pular" \
        "green|${stable_label}" \
        "peach|${beta_label}" \
        "orange|Pular"; then
        echo "TTY interativo indisponível; usando o repositório já configurado." >&2
        arch_prepare_repo ""
        install_package
        arch_print_done
        return 0
    else
        case "$rel_choice" in
            0) ARCH_CHANNEL="stable" ;;
            1) ARCH_CHANNEL="beta" ;;
            2) printf '  %s!%s %sInstalação do ASSella pulada%s\n\n' "$SLS_ORANGE" "$RESET" "$SLS_ORANGE" "$RESET"
               return 0 ;;
        esac
    fi

    local target_ver="" channel_label="estável"
    if [ "$ARCH_CHANNEL" = "beta" ]; then
        target_ver="$ARCH_BETA_VER"
        channel_label="beta"
    else
        target_ver="$ARCH_STABLE_VER"
    fi

    if [ "$ARCH_CHANNEL" = "beta" ] && [ -n "$ARCH_BETA_VER" ]; then
        printf '  %s%s%s %sASSella %s%s\n\n' "$GREEN" "$tick" "$RESET" "$PEACH" "$ARCH_BETA_VER" "$RESET"
    elif [ "$ARCH_CHANNEL" = "stable" ] && [ -n "$ARCH_STABLE_VER" ]; then
        printf '  %s%s%s %sASSella %s%s\n\n' "$GREEN" "$tick" "$RESET" "$GREEN" "$ARCH_STABLE_VER" "$RESET"
    else
        printf '  %s%s%s %sASSella (%s)%s\n\n' "$GREEN" "$tick" "$RESET" "$PEACH" "$channel_label" "$RESET"
    fi

    if [ -n "$target_ver" ] && arch_is_installed_version "$ARCH_LOCAL_VER" && arch_is_downgrade "$target_ver" "$ARCH_LOCAL_VER"; then
        local dg_choice=1
        if ! ui_select_menu dg_choice \
            "${YELLOW}Aviso de downgrade${RESET} ${DIM}|${RESET} ${ARCH_LOCAL_VER} -> ${target_ver} (${channel_label})" \
            "1/y=Continuar · 2/n=Cancelar" \
            "orange|Continuar com o downgrade" \
            "white|Cancelar"; then
            dg_choice=1
        fi
        if [ "$dg_choice" -ne 0 ]; then
            printf '  %s!%s %sDowngrade cancelado.%s\n' "$SLS_ORANGE" "$RESET" "$SLS_ORANGE" "$RESET"
            return 0
        fi
    fi

    arch_prepare_repo "$ARCH_CHANNEL"
    install_package
    arch_print_done
}

# ------------------------------------------------------------------------------
#  8. Entry Point
# ------------------------------------------------------------------------------
arch_main() {
    local action="interactive"
    local channel_flag=""

    while [ $# -gt 0 ]; do
        case "$1" in
            --stable)
                channel_flag="stable"
                ;;
            --beta)
                channel_flag="beta"
                ;;
            --yes|-y)
                ARCH_NON_INTERACTIVE=true
                ;;
            --install|-i)
                action="install"
                ;;
            --no-anim)
                NO_ANIM=true
                ;;
            --help|-h)
                action="help"
                ;;
            *)
                echo "Opção desconhecida: $1" >&2
                echo "Use ./install_arch.sh --help para ver as opções." >&2
                exit 1
                ;;
        esac
        shift
    done

    if [ "$action" = "help" ]; then
        arch_print_help
        return 0
    fi

    command -v pacman >/dev/null 2>&1 || die "pacman não encontrado. Este instalador é apenas para Arch Linux e derivados."
    [ -f "$PACMAN_CONF" ] || die "arquivo ${PACMAN_CONF} não encontrado."

    detect_privileges

    if [ -n "$channel_flag" ] || [ "$action" = "install" ] || [ "$ARCH_NON_INTERACTIVE" = true ] || [ ! -t 1 ] || [ "${TERM:-}" = "dumb" ] || { [ ! -t 0 ] && [ ! -r /dev/tty ]; }; then
        arch_prepare_repo "$channel_flag"
        install_package
        arch_print_done
        return 0
    fi

    arch_interactive_flow
}

arch_main "$@"
