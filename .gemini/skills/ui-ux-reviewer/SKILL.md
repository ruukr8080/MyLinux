---
name: ui-ux-reviewer
description: >-
  UI/UX 디자인 전문가로서 rice-shell 및 데스크톱 GUI를 직접 실행·조작·시각 캡처하며
  리뷰하고 구체적인 디자인 개선방안을 제안하는 스킬입니다. Liquid Glass 테마,
  레이아웃, 타이포그래피, 명도 대비, 인터랙션 동선, 시각적 일관성 점검이 필요할 때
  사용하세요.
---

# UI/UX Design Reviewer (`rice-shell` & Desktop GUI)

개발 에이전트가 구현한 GUI 결과물(특히 `rice-shell`)을 **실제 사용자와 UI/UX 디자인 전문가의 시각**으로 직접 체험·관찰하고, 감상이 아닌 **시각 증거(스크린샷)와 코드 수치**에 기반해 개선안을 제시하는 스킬입니다.

> **필수 디자인 & 모션 레퍼런스**: 리뷰·개선안 작성 전 반드시 [21st_dev_design_dna.md](file:///home/han/.gemini/skills/ui-ux-reviewer/references/21st_dev_design_dna.md)를 읽어 사용자가 선호하는 29개 컴포넌트의 디자인 DNA(초미니멀 모노크롬, 고대비 원형/필 CTA, 모노스페이스 수치 정렬, 스프링 모핑/페이드-슬라이드 모션)를 기준으로 평가하고 개선안을 제안한다.

## 1. 관찰 및 조작 도구 선택 원칙

1. **`rice-shell` (Rust + `sctk` + `wgpu` 커스텀 Wayland 셸)**:
   - OS 접근성 트리(AT-SPI2)를 노출하지 않으므로 `agent-desktop` 대신 **`rice-shell` 자체 IPC + `grim` 시각 캡처** 조합을 사용한다.
   - `rice-shell` 바이너리 기본 경로:
     - `41dev` 격리 개발 환경(우선 대상): `~/.rice-dev/bin/rice-shell`
     - 소스 코드: `~/.rice-dev/src/rice-shell/src/` (`theme.rs`, `ui/*.rs`, `shader/liquid_glass.wgsl`, `renderer.rs`)
   - 캡처된 PNG 이미지는 반드시 `read_file`로 직접 열어 시각적으로 평가한다.
2. **일반 GUI 앱 (GTK / Qt / Electron / Firefox 등)**:
   - AT-SPI2를 지원하는 앱은 `agent-desktop snapshot` / `click` / `screenshot`으로 구조와 상태를 함께 점검한다.

## 2. `rice-shell` 리뷰 워크플로우

### Step 1. 대상 화면 순회 캡처
번들 스크립트 또는 직접 IPC 명령으로 주요 화면과 상태를 캡처한다.

```bash
# 전체 주요 뷰 일괄 캡처 (출력 디렉터리 지정 가능)
bash ~/.gemini/skills/ui-ux-reviewer/scripts/capture-rice-shell.sh /tmp/rice-ux-review
```

또는 특정 화면만 개별 점검할 때:
```bash
RS="$HOME/.rice-dev/bin/rice-shell"
"$RS" ipc "drawer open" && "$RS" ipc "tab ai" && sleep 0.35 && grim /tmp/rice-ux-review/ai.png
"$RS" ipc "tab translate" && sleep 0.35 && grim /tmp/rice-ux-review/translate.png
"$RS" ipc "tab apps" && sleep 0.35 && grim /tmp/rice-ux-review/apps.png
"$RS" ipc "tab term" && sleep 0.35 && grim /tmp/rice-ux-review/term.png
"$RS" ipc "cheatsheet toggle" && sleep 0.35 && grim /tmp/rice-ux-review/cheatsheet.png
"$RS" ipc "cheatsheet toggle" && "$RS" ipc "drawer close"
```

- 테마 점검 시 `theme default`, `theme dark`, `theme light`를 순회하고, 리뷰 종료 후에는 **원래 테마와 닫힘 상태**로 복원한다.
- 오버레이 요소(`volume show`, `toast "테스트 알림"`, `translate popup`)는 표시 직후 캡처한다.

### Step 2. 시각 평가 기준 (UI/UX Design Rubric)
캡처한 이미지를 `read_file`로 직접 보며 아래 6개 축을 점검한다.

1. **시각적 위계 (Visual Hierarchy)**: 핵심 정보(Primary) → 보조 정보(Secondary) → 메타 정보(Tertiary)의 크기·굵기·명도 차이가 명확한가?
2. **가독성 & 대비 (Readability & Contrast)**: Liquid Glass 반투명 배경 위에서 텍스트·아이콘이 WCAG AA(본문 4.5:1, 대형 텍스트/UI 3:1) 수준으로 또렷하게 읽히는가? 밝은 배경/어두운 배경 모두에서 깨지지 않는가?
3. **여백 & 정렬 리듬 (Spacing & Alignment)**: 4px/8px 기반 간격 체계가 일관적인가? 패딩·마진·코너 반경(`border_radius`)의 중첩 비율(`outer_radius = inner_radius + padding`)이 자연스러운가?
4. **Liquid Glass & 깊이감 (Surface & Elevation)**: 유리 질감의 하이라이트, 테두리(1px rim light), 그림자, 블러가 과하지 않으면서 레이어 구분을 명확히 해주는가?
5. **상태 피드백 & 어포던스 (Affordance & Feedback)**: 선택된 탭, 포커스된 입력창, 호버/비활성/로딩 상태가 직관적으로 구분되는가?
6. **사용자 동선 & 인지 부하 (UX Flow & Cognitive Load)**: 불필요한 텍스트·노이즈가 화면을 채우고 있지 않은가? 키보드 중심 워크플로우(MangoWC/Wayland)에서 시선 이동과 조작 단계가 최소인가?

### Step 3. 코드 수치 대조
시각적 문제를 발견하면 관련 소스 파일을 직접 읽어 실제 수치를 확인한다.
- 색상·투명도·폰트 크기: `~/.rice-dev/src/rice-shell/src/theme.rs`
- 레이아웃·여백·컴포넌트 배치: `~/.rice-dev/src/rice-shell/src/ui/layout.rs`, `tabs.rs`, `ai_tab.rs`, `translate_tab.rs`, `apps_tab.rs`, `term.rs`, `cheatsheet.rs`, `modals.rs`
- 유리 질감·테두리·그림자 셰이더: `~/.rice-dev/src/rice-shell/src/shader/liquid_glass.wgsl`

## 3. 산출물 형식 (리뷰 리포트 기준)

리뷰 결과는 모호한 미적 감상("좀 더 깔끔하게")을 금지하고, 아래 형식으로 작성한다.

1. **총평 (Executive Summary)**: 현재 완성도, 강점 2~3가지, 가장 시급한 개선 포인트 3가지
2. **우선순위별 이슈 목록 (`P0 치명적` / `P1 높음` / `P2 개선 권장`)**:
   - **대상 화면 & 요소**: (예: `AI 탭 > 하단 입력바`)
   - **관찰된 문제**: 스크린샷에서 확인된 구체적 증상
   - **UX/디자인 근거**: 왜 사용자 경험을 해치는지
   - **구체적 개선안 (코드 수치 포함)**: 파일 경로 + 현재 값 → 제안 값 (예: `padding: 8.0 -> 12.0`, `alpha: 0.45 -> 0.62`, `radius: 14.0 -> 10.0`)
3. **다음 액션 제안**: 수정 전 사용자 승인 및 대상 계층(`41dev` 우선 검증 후 `.41_rice` / `41han` 승격) 확인

## 4. 주의사항
- 이 스킬의 기본 역할은 **진단과 제안**이다. 사용자가 수정을 요청하기 전에는 소스를 임의로 변경하지 않는다.
- 셸 명령 작성 시 리터럴 `/home` 단독 인자나 `/home/<username>` 직접 표기를 피하고 `~` 또는 `$HOME`을 사용한다.
