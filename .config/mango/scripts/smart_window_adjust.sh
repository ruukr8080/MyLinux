#!/usr/bin/env bash
# ==============================================================================
# 🥭 Smart Window Adjust (Floating Move / Tiled Resize)
# ==============================================================================
# - Floating 창: movewin 으로 위치 이동
# - 일반 Tiled 창: resizewin 으로 크기 조절
# - Scroller(S) 레이아웃:
#     * 맨 왼쪽(Leftmost) 타일창 조절 시: 나머지 모든 타일창도 동일한 비율로 동기화
#     * 맨 왼쪽이 아닌 타일창 조절 시: 해당 창만 독립적인 사이즈 유지
# ==============================================================================
set -euo pipefail

dir="${1:-right}"

case "$dir" in
    left)  dx="-50"; dy="+0" ;;
    right) dx="+50"; dy="+0" ;;
    up)    dx="+0";  dy="-50" ;;
    down)  dx="+0";  dy="+50" ;;
    *)     exit 1 ;;
esac

focused=$(mmsg get focusing-client 2>/dev/null || true)
if [ -z "$focused" ]; then
    exit 0
fi

monitor=$(echo "$focused" | jq -r '.monitor // empty')
tag=$(echo "$focused" | jq -r '.tags[0] // empty')
focused_id=$(echo "$focused" | jq -r '.id // empty')

# 1. Floating 창은 위치 이동
if echo "$focused" | jq -e '.is_floating == true' >/dev/null 2>&1; then
    if [ -n "$focused_id" ]; then
        mmsg dispatch movewin,"$dx","$dy" client,"$focused_id"
    else
        mmsg dispatch movewin,"$dx","$dy"
    fi
    exit 0
fi

if [ -z "$monitor" ] || [ -z "$tag" ] || [ -z "$focused_id" ]; then
    mmsg dispatch resizewin,"$dx","$dy"
    exit 0
fi

# 2. 현재 태그의 레이아웃 확인
layout=$(mmsg get tags "$monitor" 2>/dev/null | jq -r --argjson t "$tag" '.tags[] | select(.index == $t) | .layout // empty')

# Scroller("S" 또는 "scroller")가 아니면 일반 타일 리사이즈
if [ "$layout" != "S" ] && [ "$layout" != "scroller" ]; then
    mmsg dispatch resizewin,"$dx","$dy" client,"$focused_id"
    exit 0
fi

# 3. Scroller 레이아웃 처리
all_clients=$(mmsg get all-clients 2>/dev/null || true)
tiled_ids=$(echo "$all_clients" | jq -r --arg m "$monitor" --argjson t "$tag" '
  [.clients[] | select(.monitor == $m and (.tags | index($t)) and .is_floating == false and .is_scratchpad == false)]
  | sort_by(.x)
  | map(.id)
  | .[]
')

leftmost_id=$(echo "$tiled_ids" | head -n1)

# 맨 왼쪽 창이 포커스되어 있는 경우: 크기 조절 후 나머지 창 모두 동일 비율로 동기화
if [ "$focused_id" = "$leftmost_id" ]; then
    mmsg dispatch resizewin,"$dx","$dy" client,"$focused_id"
    
    # 새롭게 변경된 비율(proportion) 획득
    new_prop=$(mmsg get client "$focused_id" 2>/dev/null | jq -r '.scroller_proportion // empty')
    if [ -n "$new_prop" ]; then
        for other_id in $tiled_ids; do
            if [ "$other_id" != "$leftmost_id" ]; then
                mmsg dispatch set_proportion,"$new_prop" client,"$other_id"
            fi
        done
    fi
else
    # 맨 왼쪽이 아닌 창: 해당 창만 독립적인 사이즈로 조절
    mmsg dispatch resizewin,"$dx","$dy" client,"$focused_id"
fi
