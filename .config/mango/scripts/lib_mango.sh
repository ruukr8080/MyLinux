#!/usr/bin/env bash
# ==============================================================================
# Shared MangoWM / 41dev shell helper library
# Source this file from scripts in config/mango/scripts/ or bin/.
# ==============================================================================

RICE_ROOT="${RICE_ROOT:-$HOME/.local}"
RICE_BIN="${RICE_BIN:-$RICE_ROOT/bin}"
RICE_CFG_DIR="${XDG_CONFIG_HOME:-$RICE_ROOT/config}"

# Return the active monitor JSON object (compact single line), or empty string.
mango_active_monitor_json() {
    mmsg get all-monitors 2>/dev/null \
        | jq -c 'first(.monitors[]? | select(.active == true)) // empty' 2>/dev/null \
        || true
}

# Return the active monitor name, or optional fallback ($1).
mango_active_monitor_name() {
    local fallback="${1:-}"
    local name
    name="$(mmsg get all-monitors 2>/dev/null \
        | jq -r 'first(.monitors[]? | select(.active == true) | .name) // empty' 2>/dev/null \
        || true)"
    printf '%s\n' "${name:-$fallback}"
}

# Return the active monitor horizontal center X, or optional fallback ($1).
mango_active_monitor_center_x() {
    local fallback="${1:-}"
    local cx
    cx="$(mmsg get all-monitors 2>/dev/null \
        | jq -r 'first(.monitors[]? | select(.active == true) | (.x + .width / 2)) // empty' 2>/dev/null \
        || true)"
    printf '%s\n' "${cx:-$fallback}"
}

# Return the active tag layout symbol on the active monitor, or empty string.
mango_active_layout() {
    mmsg get all-monitors 2>/dev/null \
        | jq -r 'first(.monitors[]? | select(.active == true) | .tags[]? | select(.is_active == true) | .layout) // empty' 2>/dev/null \
        || true
}

# Kill any older instances matching pattern ($1), keeping the current process.
mango_ensure_singleton() {
    local pattern="$1"
    local my_pid=$$
    local pid
    for pid in $(pgrep -f "$pattern" 2>/dev/null || true); do
        if [ "$pid" != "$my_pid" ]; then
            kill "$pid" 2>/dev/null || true
        fi
    done
}

# Resolve wallpaper path: explicit arg -> current_wallpaper -> swaybg -> first wallpaper.
mango_detect_wallpaper() {
    local wp="${1:-}"
    if [ -n "$wp" ] && [ -f "$wp" ]; then
        printf '%s\n' "$wp"
        return 0
    fi

    local current_file="$RICE_CFG_DIR/mango/current_wallpaper"
    if [ -f "$current_file" ]; then
        wp="$(cat "$current_file" 2>/dev/null || true)"
        if [ -n "$wp" ] && [ -f "$wp" ]; then
            printf '%s\n' "$wp"
            return 0
        fi
    fi

    wp="$(pgrep -a swaybg 2>/dev/null | grep -oE '/[^ ]+\.(jpg|jpeg|png|webp)' | head -n1 || true)"
    if [ -n "$wp" ] && [ -f "$wp" ]; then
        printf '%s\n' "$wp"
        return 0
    fi

    if [ -d "$HOME/Pictures/wallpapers" ]; then
        wp="$(find "$HOME/Pictures/wallpapers" -maxdepth 1 -type f \
            \( -iname '*.jpg' -o -iname '*.jpeg' -o -iname '*.png' -o -iname '*.webp' \) \
            2>/dev/null | sort | head -n1 || true)"
        if [ -n "$wp" ] && [ -f "$wp" ]; then
            printf '%s\n' "$wp"
            return 0
        fi
    fi

    return 0
}
