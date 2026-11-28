#!/usr/bin/env bash
set -euo pipefail

KBD_DIR="$HOME/.config/KBD"
QMK_DIR="${QMK_HOME:-$HOME/.rice-dev/src/qmk_firmware}"
KEYMAP_SRC="$KBD_DIR/crkbd"
KEYMAP_DST="$QMK_DIR/keyboards/crkbd/keymaps/han"
KEYMAP_REV_DST="$QMK_DIR/keyboards/crkbd/rev4_1/standard/keymaps/han"
UF2_NAME="crkbd_rev4_1_standard_han.uf2"
UF2_BUILD="$QMK_DIR/$UF2_NAME"
UF2_OUT="$KBD_DIR/$UF2_NAME"
FLASH_ONLY=false

if [ "${1:-}" = "--flash-only" ]; then
    FLASH_ONLY=true
fi

ensure_symlink() {
    local src="$1"
    local dst="$2"
    mkdir -p "$(dirname "$dst")"
    if [ ! -L "$dst" ] || [ "$(readlink -f "$dst")" != "$(readlink -f "$src")" ]; then
        rm -rf "$dst"
        ln -s "$src" "$dst"
    fi
}

if [ "$FLASH_ONLY" = false ]; then
    QMK_BIN="${QMK_BIN:-$HOME/.local/bin/qmk}"
    if [ ! -x "$QMK_BIN" ]; then
        QMK_BIN="$(command -v qmk || true)"
    fi
    if [ -z "$QMK_BIN" ]; then
        echo "오류: qmk CLI를 찾을 수 없습니다." >&2
        exit 1
    fi

    if [ ! -f "$QMK_DIR/Makefile" ]; then
        echo "[0/3] qmk_firmware가 없어 자동으로 준비합니다 (shallow clone): $QMK_DIR"
        mkdir -p "$(dirname "$QMK_DIR")"
        git clone --depth 1 https://github.com/qmk/qmk_firmware.git "$QMK_DIR"
        XDG_CONFIG_HOME="$HOME/.config" "$QMK_BIN" config user.qmk_home="$QMK_DIR" >/dev/null
        XDG_CONFIG_HOME="$HOME/.config" "$QMK_BIN" git-submodule --sync
    fi

    echo "[1/3] 키맵 단일 원본 링크 확인 및 QMK 컴파일 중..."
    ensure_symlink "$KEYMAP_SRC" "$KEYMAP_DST"
    ensure_symlink "$KEYMAP_SRC" "$KEYMAP_REV_DST"

    XDG_CONFIG_HOME="$HOME/.config" \
        "$QMK_BIN" compile -kb crkbd/rev4_1/standard -km han

    cp "$UF2_BUILD" "$UF2_OUT"
    echo "[2/3] 빌드 완료: $UF2_OUT"
else
    if [ ! -f "$UF2_OUT" ]; then
        echo "오류: 기존 빌드 파일이 없습니다: $UF2_OUT" >&2
        exit 1
    fi
    echo "[1/2] 기존 펌웨어로 바로 플래싱합니다: $UF2_OUT"
fi

echo "[3/3] RPI-RP2 부트로더 대기 중 (최대 120초)... 지금 QK_BOOT로 진입하세요."
for _ in $(seq 1 240); do
    if [ -d "/run/media/$USER/RPI-RP2" ]; then
        MNT="/run/media/$USER/RPI-RP2"
        cp "$UF2_OUT" "$MNT/" && sync
        echo "플래싱 완료: $MNT"
        exit 0
    elif [ -e /dev/disk/by-label/RPI-RP2 ]; then
        OUT=$(udisksctl mount -b /dev/disk/by-label/RPI-RP2 --no-user-interaction 2>&1 || true)
        MNT=$(echo "$OUT" | sed -n 's/.*at \(\/.*\)/\1/p' | tr -d '.')
        if [ -n "$MNT" ] && [ -d "$MNT" ]; then
            cp "$UF2_OUT" "$MNT/" && sync
            echo "플래싱 완료: $MNT"
            exit 0
        fi
    fi
    sleep 0.5
done

echo "시간 초과: RPI-RP2 부트로더가 감지되지 않았습니다." >&2
exit 1
