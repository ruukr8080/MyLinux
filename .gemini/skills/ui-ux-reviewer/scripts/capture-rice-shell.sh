#!/usr/bin/env bash
set -euo pipefail

OUT_DIR="${1:-/tmp/rice-ux-review}"
RS="${RICE_SHELL_BIN:-$HOME/.rice-dev/bin/rice-shell}"
DELAY="${CAPTURE_DELAY:-0.35}"

if ! command -v grim >/dev/null 2>&1; then
  echo "error: grim is not installed" >&2
  exit 1
fi

if [[ ! -x "$RS" ]]; then
  echo "error: rice-shell binary not found at $RS" >&2
  exit 1
fi

mkdir -p "$OUT_DIR"

capture() {
  local name="$1"
  sleep "$DELAY"
  grim "$OUT_DIR/${name}.png"
  echo "captured: $OUT_DIR/${name}.png"
}

cleanup() {
  "$RS" ipc "drawer close" >/dev/null 2>&1 || true
}
trap cleanup EXIT

# 1. Drawer 4개 탭 캡처
"$RS" ipc "drawer open" >/dev/null
sleep 0.5
"$RS" ipc "tab ai" >/dev/null
capture "01_tab_ai"

"$RS" ipc "tab translate" >/dev/null
capture "02_tab_translate"

"$RS" ipc "tab apps" >/dev/null
capture "03_tab_apps"

"$RS" ipc "tab term" >/dev/null
capture "04_tab_term"

# 2. Wide 모드 비교 (AI 탭 기준)
"$RS" ipc "tab ai" >/dev/null
"$RS" ipc "wide toggle" >/dev/null
capture "05_wide_ai"
"$RS" ipc "wide toggle" >/dev/null

# 3. 치트시트 오버레이
"$RS" ipc "drawer close" >/dev/null
"$RS" ipc "cheatsheet toggle" >/dev/null
capture "06_cheatsheet"
"$RS" ipc "cheatsheet toggle" >/dev/null

# 4. OSD & 토스트
"$RS" ipc "volume show" >/dev/null
capture "07_osd_volume"

"$RS" ipc "toast UI/UX 리뷰 테스트 토스트" >/dev/null
capture "08_toast"

echo "done: saved screenshots to $OUT_DIR"
