#!/usr/bin/env bash
set -euo pipefail

# rice-shell architecture guardrail script.
# 목적: 자주 깨지는 경계 규칙을 빠르게 검사한다.
# 주의:
# - 현재 레거시 코드 상태에서는 실패할 수 있다(=정리 대상 목록).
# - CI에 넣기 전에는 allowlist/단계별 strict 모드를 조정해야 한다.

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fail=0
report() {
  local title="$1"
  local pattern="$2"
  shift 2
  local paths=("$@")
  echo "== $title =="
  if command -v rg >/dev/null 2>&1; then
    if rg -n --color=never "$pattern" "${paths[@]}"; then
      fail=1
    else
      echo "ok"
    fi
  else
    # fallback to grep -R (coarser)
    if grep -RInE "$pattern" "${paths[@]}"; then
      fail=1
    else
      echo "ok"
    fi
  fi
  echo
}

echo "rice-shell architecture check"
echo "repo: $ROOT"
echo

# 1) Domain/state layer should not do IO / system access.
report \
  "Rule 1: state/domain should not use fs/process/env/time-now" \
  'std::fs|fs::|std::process::Command|Command::new\(|std::env::|env::var|SystemTime::now\(|Instant::now\(' \
  src/state

# 2) Domain/state should not depend on UI/platform layers.
report \
  "Rule 2: state/domain should not import ui/wayland" \
  'crate::ui|crate::wayland|crate::renderer' \
  src/state

# 3) UI should not perform IO directly (render layer boundary).
report \
  "Rule 6 (partial): ui should not perform direct IO" \
  'std::fs|fs::|std::process::Command|Command::new\(|std::env::|env::var' \
  src/ui

# 4) Services/adapters should not depend on UI.
report \
  "Rule 3 (boundary sanity): services should not import ui" \
  'crate::ui|crate::renderer' \
  src/services

# 5) Known cross-domain smell: domain state file saving mixed concerns.
report \
  "Rule 5 (smell): domain state persistence cross-domain calls" \
  'save_drawer_persistence\(|save_persisted_state\(' \
  src/state src/app src/wayland.rs

if [ "$fail" -ne 0 ]; then
  echo "FAILED: architecture violations or smells found."
  echo "Treat this as a refactoring backlog, not necessarily a blocker for this commit."
  exit 1
fi

echo "PASSED"