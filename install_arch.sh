#!/usr/bin/env bash
set -euo pipefail

# Adds the rolling ASSella pacman repository to /etc/pacman.conf and installs
# the assella package. Safe to run repeatedly.

REPO_NAME="assella"
REPO_SERVER="https://github.com/LucianoSkx/ASSella-BR/releases/download/arch-repo"
PACMAN_CONF="${ASSELLA_PACMAN_CONF:-/etc/pacman.conf}"

SUDO=()

die() {
    echo "Erro: $*" >&2
    exit 1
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

add_repo() {
    if repo_is_configured; then
        echo "Repositório [${REPO_NAME}] já está configurado em ${PACMAN_CONF}."
        return 0
    fi

    echo "Adicionando o repositório [${REPO_NAME}] em ${PACMAN_CONF}..."
    "${SUDO[@]}" tee -a "$PACMAN_CONF" >/dev/null <<EOF

[${REPO_NAME}]
SigLevel = Optional TrustAll
Server = ${REPO_SERVER}
EOF
}

install_package() {
    echo "Instalando assella..."
    if { true </dev/tty; } 2>/dev/null; then
        "${SUDO[@]}" pacman -Sy --needed assella </dev/tty
    else
        "${SUDO[@]}" pacman -Sy --needed assella
    fi
}

main() {
    command -v pacman >/dev/null 2>&1 || die "pacman não encontrado. Este instalador é apenas para Arch Linux e derivados."
    [ -f "$PACMAN_CONF" ] || die "arquivo ${PACMAN_CONF} não encontrado."

    detect_privileges
    add_repo
    install_package

    echo
    echo "ASSella instalado. Abra pelo menu do sistema ou execute: assella"
}

main "$@"
