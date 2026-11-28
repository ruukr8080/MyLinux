#!/usr/bin/env bash

WALLPAPER_DIR="$HOME/Pictures/wallpapers"
MANGO_CFG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/mango"
CURRENT_FILE="$MANGO_CFG_DIR/current_wallpaper"

# 디렉토리 확인 및 기본 파일 설정
mkdir -p "$MANGO_CFG_DIR"

apply_wallpaper() {
    local img="$1"
    if [ -f "$img" ]; then
        echo "$img" > "$CURRENT_FILE"
        pkill -x swaybg 2>/dev/null
        nohup swaybg -i "$img" -m fill >/dev/null 2>&1 &
        if [ -x "$MANGO_CFG_DIR/scripts/generate_adaptive_theme.sh" ]; then
            "$MANGO_CFG_DIR/scripts/generate_adaptive_theme.sh" "$img" >/dev/null 2>&1 &
        fi
    fi
}

case "${1:-}" in
    select)
        # Fuzzel을 띄워 배경화면 목록에서 선택
        selected=$(find "$WALLPAPER_DIR" "$HOME/Pictures" -maxdepth 1 -type f \( -iname "*.jpg" -o -iname "*.png" -o -iname "*.jpeg" -o -iname "*.webp" \) -exec basename {} \; 2>/dev/null | sort -u | fuzzel --dmenu -p "󰸉 배경화면 선택: ")
        if [ -n "$selected" ]; then
            # 전체 경로 찾기
            target=$(find "$WALLPAPER_DIR" "$HOME/Pictures" -maxdepth 1 -name "$selected" | head -n1)
            apply_wallpaper "$target"
        fi
        ;;
    "")
        # 부팅 시: 저장된 마지막 배경화면 적용
        if [ -f "$CURRENT_FILE" ] && [ -f "$(cat "$CURRENT_FILE")" ]; then
            target=$(cat "$CURRENT_FILE")
        else
            # 기본 배경화면
            target=$(find "$WALLPAPER_DIR" -type f \( -iname "*.jpg" -o -iname "*.png" \) | head -n1)
        fi
        apply_wallpaper "$target"
        ;;
    *)
        # 인수로 전달된 이미지 적용
        apply_wallpaper "$1"
        ;;
esac
