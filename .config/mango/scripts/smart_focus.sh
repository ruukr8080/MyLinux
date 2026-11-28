#!/usr/bin/env bash
# ==============================================================================
# Smart horizontal focus navigation treating open rice-shell drawer as the
# rightmost tile on the active workspace.
# ==============================================================================

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib_mango.sh
source "$SCRIPT_DIR/lib_mango.sh"

dir="${1:-left}"
drawer_state=$("$RICE_BIN/rice-shell" ipc drawer state 2>/dev/null || echo "closed")

if [ "$dir" = "left" ]; then
    if [ "$drawer_state" = "focused" ]; then
        "$RICE_BIN/rice-shell" ipc drawer unfocus 2>/dev/null || true
        mon_name="$(mango_active_monitor_name)"
        if [ -n "$mon_name" ]; then
            rightmost_id=$(mmsg get all-clients 2>/dev/null | jq -r --arg mon "$mon_name" '
                [.clients[] | select(.monitor == $mon and .is_visible == true and .is_minimized == false)]
                | max_by(.x + .width)
                | .id // empty
            ')
            if [ -n "$rightmost_id" ]; then
                mmsg dispatch focusid client,"$rightmost_id" 2>/dev/null || true
            fi
        fi
    else
        mmsg dispatch focusdir,left 2>/dev/null || true
    fi
    exit 0
fi

# dir == "right"
if [ "$drawer_state" = "focused" ]; then
    exit 0
fi

if [ "$drawer_state" = "open" ]; then
    mon_name="$(mango_active_monitor_name)"
    cur_info=$(mmsg get focusing-client 2>/dev/null)
    cur_id=$(echo "$cur_info" | jq -r '.id // empty' 2>/dev/null)
    cur_rx=$(echo "$cur_info" | jq -r 'if .x != null and .width != null then (.x + .width) else empty end' 2>/dev/null)

    rightmost_info=""
    if [ -n "$mon_name" ]; then
        rightmost_info=$(mmsg get all-clients 2>/dev/null | jq -c --arg mon "$mon_name" '
            [.clients[] | select(.monitor == $mon and .is_visible == true and .is_minimized == false)]
            | max_by(.x + .width)
            | {id, rx: (.x + .width)}
        ' 2>/dev/null)
    fi
    rightmost_id=$(echo "$rightmost_info" | jq -r '.id // empty' 2>/dev/null)
    rightmost_rx=$(echo "$rightmost_info" | jq -r '.rx // empty' 2>/dev/null)

    if [ -z "$cur_id" ] || [ -z "$rightmost_id" ] || [ "$cur_id" = "$rightmost_id" ] || { [ -n "$cur_rx" ] && [ -n "$rightmost_rx" ] && [ "$cur_rx" -ge "$((rightmost_rx - 5))" ]; }; then
        "$RICE_BIN/rice-shell" ipc drawer focus 2>/dev/null || true
        exit 0
    fi
fi

mmsg dispatch focusdir,right 2>/dev/null || true
