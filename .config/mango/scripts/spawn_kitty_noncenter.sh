#!/usr/bin/env bash
# ==============================================================================
# Spawn kitty without taking the center (master) slot in center_tile layout.
# If center_tile (CT) is active and a tiled center window already exists,
# demote the newly spawned kitty to a side tile and keep focus on kitty.
# ==============================================================================

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib_mango.sh
source "$SCRIPT_DIR/lib_mango.sh"

mon_info="$(mango_active_monitor_json)"
if [ -z "$mon_info" ]; then
    exec kitty "$@"
fi

mon_name=$(echo "$mon_info" | jq -r '.name')
mon_cx=$(echo "$mon_info" | jq -r '(.x + .width / 2)')
active_layout=$(echo "$mon_info" | jq -r '.tags[] | select(.is_active==true) | .layout' | head -n 1)

if [ "$active_layout" != "CT" ] && [ "$active_layout" != "center_tile" ]; then
    exec kitty "$@"
fi

clients_json=$(mmsg get all-clients 2>/dev/null)
prev_center_id=$(echo "$clients_json" | jq -r --arg mon "$mon_name" --argjson mcx "$mon_cx" '
    [.clients[]
     | select(.monitor == $mon and .is_visible == true and .is_floating == false and .is_fullscreen == false and .is_minimized == false)]
    | min_by(((.x + .width / 2) - $mcx) | length)
    | .id // empty
')

if [ -z "$prev_center_id" ]; then
    exec kitty "$@"
fi

existing_ids=$(echo "$clients_json" | jq -r '[.clients[].id] | join(",")')

kitty "$@" &

new_id=""
for _ in $(seq 1 50); do
    sleep 0.03
    cur_clients=$(mmsg get all-clients 2>/dev/null)
    new_info=$(echo "$cur_clients" | jq -c --arg ids ",$existing_ids," --arg mon "$mon_name" '
        .clients[]
        | select(.appid == "kitty" and .monitor == $mon and (($ids | contains("," + (.id|tostring) + ",")) | not))
    ' | head -n 1)

    if [ -n "$new_info" ]; then
        new_id=$(echo "$new_info" | jq -r '.id')
        is_floating=$(echo "$new_info" | jq -r '.is_floating')
        is_centered=$(echo "$new_info" | jq -r --argjson mcx "$mon_cx" '((.x + .width / 2) - $mcx | length) < 60')
        if [ "$is_floating" != "true" ] && [ "$is_centered" = "true" ]; then
            mmsg dispatch focusid client,"$prev_center_id" 2>/dev/null || true
            mmsg dispatch zoom 2>/dev/null || true
            mmsg dispatch focusid client,"$new_id" 2>/dev/null || true
        fi
        break
    fi
done
