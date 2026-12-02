---
name: design-clone-inspector
description: >-
  타겟 레퍼런스 웹사이트(예: raycast.com, linear.app, 21st.dev 등)에 chromium-agent(CDP)로
  직접 접속·캡처한 뒤, 로컬 Neuzot 0S GUI 결과물(neuzot-shell, neuzot-portal, neuzot-polkit 등)과
  픽셀·토큰·여백·글래스 질감 단위로 대조하여 UI 키트가 복제 수준(Clone-Grade)으로 구현되었는지
  검수하는 디자인 클론 검수 전용 스킬입니다.
---

# Design Clone Inspector (`chromium-agent` × Local GUI Fidelity Audit)

레퍼런스 웹사이트의 실제 UI와 우리 로컬 구현물을 **나란히 시각 대조**하여, "비슷한 느낌"이 아닌 **실제 복제(Clone) 수준**의 완성도인지 객관적으로 채점·검수하는 전용 스킬입니다.

> **원칙:** 감상적 칭찬을 금지한다. 반드시 **브라우저 레퍼런스 캡처 PNG**와 **로컬 GUI 캡처 PNG**를 둘 다 `read_file`로 직접 눈으로 대조한 뒤, 수치(px, alpha, radius, font_size)와 파일 경로 기준으로 결함만 날카롭게 리포트한다.

---

## 1. 표준 검수 워크플로우

### Step 1. 타겟 도메인 레퍼런스 캡처 (`chromium-agent` + CDP)
`chromium-agent`로 대상 도메인 URL에 접속해 레퍼런스 스크린샷을 확보한다. (CAPTCHA나 봇 차단이 뜨면 우회하지 말고 즉시 중단·보고한다.)

```bash
# 1) Chromium 에이전트 기동 및 타겟 URL 캡처 (기본 CDP 9222)
python3 ~/.gemini/skills/design-clone-inspector/scripts/capture-url.py \
  "https://www.raycast.com/blog/a-technical-deep-dive" \
  /tmp/clone-audit/ref.png \
  --wait 2.5
```
- 특정 섹션이 스크롤 아래에 있으면 `--scroll-y <px>` 옵션을 사용한다.
- `chromium-agent`가 화면에 떠 있는 상태에서 특정 영역을 직접 잡아야 하면 `grim` + Python PIL crop을 병행할 수 있다.

### Step 2. 로컬 Neuzot 0S 결과물 캡처 (`grim` + IPC)
검수 대상 로컬 UI를 띄워 동일한 스케일/조명 조건에서 캡처한다.
- **Locus**: `rice-shell ipc locus open && sleep 0.6 && grim /tmp/clone-audit/local.png && rice-shell ipc locus close`
- **Control Center**: `rice-shell ipc control audio && sleep 0.6 && grim /tmp/clone-audit/local.png && rice-shell ipc control close`
- **AI / Translate / Apps 탭**: `rice-shell ipc tab ai && sleep 0.6 && grim /tmp/clone-audit/local.png && rice-shell ipc drawer close`
- **Portal / Polkit**: `neuzot-portal gui-picker ...` 또는 `neuzot-polkit gui-prompt ...` 백그라운드 실행 후 `grim` + `$!` PID 종료

### Step 3. 1:1 크롭 및 동시 시각 대조 (`read_file`)
레퍼런스 PNG와 로컬 PNG(및 모션 검수 시 `filmstrip.png`)를 모두 `read_file`로 열어 아래 **8개 Clone Fidelity 축**을 엄격하게 채점한다.

| 축 | 배점 | 핵심 점검 항목 |
|---|---:|---|
| 1. **서페이스 & 글래스 질감** | 20 | 배경 알파/블러 투과율, sRGB 선형 색공간 정확도(`0.007~0.035`), 1px 외곽 림 보더 |
| 2. **박스 공해(Boxitis) 제거** | 15 | 불필요한 알약(pill) 박스, 아이콘 배경 타일, 이중 보더가 없는가 |
| 3. **선택·포커스 상태 절제** | 15 | 레퍼런스와 동일한 포커스 강도 (예: Raycast는 세로 막대·보더 없는 단일 반투명 하이라이트) |
| 4. **타이포그래피 & 대소문자** | 15 | 크기 위계, Bold 남발 여부, Title Case vs ALL CAPS 일치 여부 |
| 5. **여백·정렬·행 밀도** | 10 | 행 높이, 좌우 패딩, 제목–서브타이틀 간격, 외곽/내부 radius 비례 |
| 6. **헤더·푸터·키캡 디테일** | 10 | 헤더 단순성, 푸터 분리감(어두운 띠 vs 심리스 1px 헤어라인), 얇은 외곽선 키캡 |
| 7. **클리핑 & 무결성** | 5 | 리스트 하단 오버플로우, 텍스트 겹침, 잘림, 정렬 어긋남 여부 |
| 8. **애니메이션 & 모션 질감** | 10 | 열림/닫힘·포커스 전환 시 0ms 뚝 끊김 없이 120~220ms ease-out/spring 감쇠가 자연스럽게 동작하는가 |

#### 모션 검수 보조 명령 (`capture-motion.py`)
```bash
# 1) 레퍼런스 웹의 CSS transition / Web Animations 타이밍 추출
python3 ~/.gemini/skills/design-clone-inspector/scripts/capture-motion.py \
  inspect-web "https://www.raycast.com/core-features/ai"

# 2) 로컬 Wayland UI 열림 전환 키프레임 필름스트립(6프레임 @ 40ms) 생성 + 프레임간 픽셀 델타 측정
python3 ~/.gemini/skills/design-clone-inspector/scripts/capture-motion.py \
  filmstrip \
  --cmd "rice-shell ipc locus open" \
  --cleanup "rice-shell ipc locus close" \
  --out /tmp/clone-audit/locus-motion.png \
  --frames 6 --interval 0.04
```
*(정적 스냅샷 전용 검수 시 8번 축은 코드상 애니메이션 파라미터/단위 테스트 확인 또는 N/A 보정 후 100점 환산)*

- **합격 기준 (PASS):** 총점 **85점 이상** & 치명적 결함(`P0`) 0건
- **불합격 (FAIL):** 85점 미만 또는 `P0` 결함 존재 → 메인 오케스트레이터가 수정 후 재검수 루프 실행

---

## 2. 필수 출력 리포트 형식

```markdown
## Design Clone Audit Report
- **Reference URL:** <URL>
- **Local Target:** <대상 화면/바이너리>
- **Verdict:** PASS / FAIL (**XX / 100**)

### 축별 점수
| 항목 | 점수 | 요약 |
|---|---:|---|
| ... | ... | ... |

### 발견된 차이점 & 수정 지시 (코드 수치 포함)
1. **[P0/P1/P2] 요소명**
   - **Reference:** (레퍼런스 캡처에서 관찰된 구체적 스타일)
   - **Local:** (로컬 캡처에서 관찰된 차이)
   - **Fix:** `파일경로` — `현재값 -> 목표값`
```

---

## 3. 제약 조건
- 검수 에이전트는 **소스 코드를 직접 수정하지 않는다.** (진단·채점·수치 리포트만 반환하고 수정은 메인 오케스트레이터/구현 워커가 수행)
- CAPTCHA / "Verify you are human" / 로그인 벽이 나타나면 우회하지 않고 즉시 중단·보고한다.
- 검수 완료 후 열어둔 로컬 오버레이(`locus`, `drawer`, 테스트 프로세스)는 반드시 닫아 사용자 화면을 원상 복구한다.
