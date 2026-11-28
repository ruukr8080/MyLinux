# 21st.dev Bookmarks Design & Animation DNA (29 Components)

> **출처**: 사용자 북마크 컬렉션 (`https://21st.dev/community/bookmarks/components`, 총 29개 컴포넌트 시각 점검 완료)  
> **용도**: `ui-ux-reviewer`가 `rice-shell` 및 데스크톱 GUI를 리뷰·설계할 때 기준으로 삼는 **공식 디자인·모션 레퍼런스 스펙**입니다.

---

## 1. 공통 디자인 DNA (5대 핵심 원칙)

1. **초미니멀 모노크롬 + 고대비 포인트**:
   - 표면은 절제된 다크/라이트 뉴트럴 톤 + `1px` 미세 헤어라인 보더(`rgba(255,255,255,0.08~0.14)` / `rgba(0,0,0,0.08)`)로 계층을 나눈다.
   - **Primary CTA**는 배경과 확실히 대비되는 고대비 원형/캡슐 버튼(예: 다크 배경 위 흰색 원형 `↑` 버튼, 라이트 배경 위 검정 필 `Allow` / `Confirm`)으로 시선을 단번에 모은다.
   - 유채색은 장식이 아니라 **시맨틱 상태**(완료=초록, 진행 중=파랑/액센트, 에러=빨강, 데이터 비율 바)에만 절제해 사용한다.
2. **필(Pill) & 중첩 라운딩 기하학**:
   - 탭 트랙, 입력창, 버튼, 상태 배지, 페이지네이션 도트 모두 일관된 둥근 모서리 리듬을 따르며, 중첩된 컨테이너는 `outer_radius = inner_radius + padding` 비율을 지킨다.
3. **모노스페이스 수치 정렬 (`tabular-nums`)**:
   - 타이머(`3m 2.6s`, `00:00`), 토큰 수(`75,100`), 비용(`$0.30`), HEX 코드(`#22C55EEB`), 투명도(`92%`), 시간(`01:30:00`) 등 변하는 숫자는 모노스페이스 + 고정폭 숫자로 흔들림(jitter)을 없앤다.
4. **물리 기반 스프링 모션 & 인플레이스 모핑**:
   - 딱딱한 즉시 전환 대신 **슬라이딩 필(Shared Layout)**, **도트→알약 모핑**, **트리거→팝오버 모핑**, **버튼 인플레이스 상태 전환** 등 시선이 맥락을 잃지 않는 연속 모션을 사용한다.
   - 권장 모션 기준(60~120Hz `rice-shell` 대응):
     - **Micro-interaction (호버/탭/토글)**: `120~180ms`, ease-out / critically damped spring
     - **Layout morph (탭 슬라이드/도트 확장/팝오버 전개)**: `200~280ms`, spring (`stiffness ~380, damping ~30` 근사 감속)
     - **Ambient loop (Agent Progress 도트 매트릭스, AI Orb, Voice 파형)**: 저진폭·일정 주기 루프, 완료 시 즉시 정지
5. **인지 부하를 줄이는 점진적 노출 (Progressive Disclosure)**:
   - 생각 과정(`Thought Chain`), 확장 버튼(`Expandable Content Button`), 팝오버(`Morph Popover`, `Notification Inbox`)처럼 보조 정보는 기본 접힘·최소화 상태를 유지하고 필요 시 부드럽게 펼쳐진다.

---

## 2. 북마크 29개 컴포넌트별 디자인 & 애니메이션 정의

### A. AI & 에이전트 워크플로우 (9개)

| 컴포넌트 (제작자) | 시각 디자인 구조 | 핵심 애니메이션 / 모션 스펙 |
| :--- | :--- | :--- |
| **Assistant Tabs** (`ShadcnSpace`) | 상단 플로팅 필 탭바(`Chat · Voice · Video · Settings`) + 둥근 채팅 컨테이너 + 하단 캡슐 입력창과 우측 원형 전송 버튼(`↑`) | 활성 탭 필이 트랙 위를 수평 슬라이딩(Shared Layout), 모드 전환 시 본문 크로스페이드 |
| **Thought Chain** | 수직 타임라인 레일 + 단계별 상태 아이콘(초록 체크 / 파랑 스피너+`In progress` 필 / 빈 원) + 접기/펼치기 서브 불릿 | 진행 중 링 회전, 단계 완료 시 체크 아이콘 스케일 팝, 서브 리스트 아코디언 높이 보간 |
| **Agent Progress** (`beUi`) | 중앙 정렬 미니멀 3×3 도트 매트릭스 + 상태 라벨(`Churning`) + 모노스페이스 경과 타이머(`3m 2.6s`) | 3×3 도트가 파도/시퀀스 형태로 명도 순환, 텍스트 미세 쉬머(shimmer), 타이머 실시간 카운트업 |
| **LLM Token & Context Window Visualizer** (`themeocean`) | 상단 모델 배지 + 우측 대형 퍼센트/비용(`59% $0.30`) + 다색 세그먼트 진행 바 + 하단 컬러 도트 범례 및 슬라이더 | 값 변화 시 각 세그먼트 폭이 스프링 보간으로 연동, 프리셋 칩 클릭 시 수치/바 동시 전이 |
| **AI Orb** (`OSAGI`) | 상단 상태 헤더바 + 10가지 에이전트 상태(`idle`, `listening`, `thinking`, `reasoning`, `tool-call`, `tool-result`, `streaming`, `waiting-approval`, `error`, `done`) 도트/링 비주얼라이저 | 상태마다 고유한 3D/파동/회전 모션 패턴으로 전환(유기적 상태 피드백) |
| **AI Voice Input** (`Kokonut UI`) | 중앙 마이크 아이콘 + 모노스페이스 타이머(`00:00`) + 가로 정렬 수직 파형 바 + 하단 안내 문구 | 녹음 활성화 시 마이크 버튼 펄스 + 음성 레벨에 맞춘 다중 세로 바 높이 실시간 웨이브 |
| **AI Tool Approval** (`Kokonut UI`) | 카드 헤더(`Run a command bash`) + 모노스페이스 커맨드 박스(`$ bun test ...`) + 설명 + `Don't ask again` 체크박스 + `Deny`(Ghost) / `Allow`(고대비 필) | 카드 진입 시 슬라이드-업+페이드, 승인/거부 시 상태 배지로 인플레이스 전환 |
| **AI prompt Box** (`Moderato`) | 배경 위 플로팅 다크 캡슐 입력창 + 좌측 아이콘 툴바(첨부/웹/도구/폴더) + 우측 흰색 원형 액션 버튼 | 포커스 시 미세 글로우/보더 강조, 텍스트 입력 유무에 따라 음성↔전송 아이콘 모핑 |
| **Ai Chat Input** (`Ruixen UI`) | 화이트/뉴트럴 라운드 입력창(`press '/' for commands`) + 좌우 미니멀 아이콘 액션(첨부/이모지/삭제/전송) | 멀티라인 자동 높이 확장, `/` 커맨드 트리거 시 팝오버 전개 |

### B. 텍스트 · 탭 · 페이지네이션 모션 (7개)

| 컴포넌트 (제작자) | 시각 디자인 구조 | 핵심 애니메이션 / 모션 스펙 |
| :--- | :--- | :--- |
| **Encrypted Text** (`Aceternity UI`) | 볼드 헤드라인 타이포그래피 | 랜덤 기호/문자가 좌→우 순차적으로 실제 문자로 디코딩되는 스크램블 리빌 |
| **Fade Slide Tabs** (`Ruixen UI`) | 둥근 외곽 트랙 안의 수평 탭 + 활성 탭 라이트/다크 필 배경 | 활성 필 슬라이드 이동 + 본문 콘텐츠가 이동 방향에 맞춰 페이드+수평 슬라이드(`±12px`) |
| **Wheel Pagination** (`Ruixen UI`) | 원형 숫자 버튼 열(활성=검정 원, 비활성=연회색 원) + 좌우 화살표 | 활성 인덱스 이동 시 휠처럼 크기·명도 그라데이션 스케일링 |
| **Scroll Pagination** (`Ruixen UI`) | 극단적 미니멀 숫자(`1 >`) 표시 | 스크롤/클릭 시 숫자가 수직 롤링 전환 |
| **Stack Pagination** (`Ruixen UI`) | 겹쳐진 미니 카드 스택 + 하단 `Prev / Next` | 페이지 전환 시 전면 카드가 옆으로 슬라이드 아웃되며 뒤 카드가 스케일업 전진 |
| **Animated Number Flip** (`Ruixen UI`) | 중앙 숫자 카드 + 하단 고대비 `Prev / Next` 버튼 | 숫자 증감 시 위/아래 방향에 맞춰 3D/수직 플립(slot-machine roll) 전환 |
| **Morphing Page Dots** (`Ruixen UI`) | `< ●●●● >` 미니멀 도트 인디케이터 | 활성 도트가 원형(`8px`)에서 가로 알약(`24px`)으로 부드럽게 스프링 모핑 |

### C. 인터랙티브 버튼 & 팝오버 (5개)

| 컴포넌트 (제작자) | 시각 디자인 구조 | 핵심 애니메이션 / 모션 스펙 |
| :--- | :--- | :--- |
| **Progress Button** (`Ruixen UI`) | 콤팩트 다크 필 버튼(`Submit`, `Pay`, `Upload`) | 클릭 시 버튼 폭/내부가 로딩 스피너·진행바로 인플레이스 모핑 후 완료 체크 표시 |
| **Split Action Button** (`Ruixen UI`) | 주 액션 텍스트 + 우측 드롭다운 화살표(`Save ∨`, `Export ∨`)가 하나로 결합된 다크 필 | 드롭다운 화살표 회전(`0° → 180°`) + 하단 액션 메뉴 페이드-드롭 |
| **Expandable Content Button** (`Ruixen UI`) | 작은 트리거 필(`Filters ∨`, `Share ∨`) | 클릭 시 버튼 자체가 인라인 패널로 부드럽게 확장/축소 |
| **Morph Popover** (`Kokonut UI`) | 작은 트리거 버튼이 둥근 그림자 팝오버 카드(`Feedback` + 입력창 + 단축키 힌트 + `Send`)로 변신 | 공유 레이아웃(width/height/border-radius) 연속 모핑 전환 |
| **Notification Inbox Popover** (`Ruixen UI`) | 종 아이콘 + 우측 상단 원형 숫자 배지(`2`) + 알림 리스트 팝오버 | 새 알림 시 배지 팝, 클릭 시 인박스 카드 스케일+페이드 전개 |
| **Animated Dropdown** (`Shatlyk1011` / Emerald UI) | 다크 라운드 컨테이너 + `1px` 외곽 보더 + 항목 간 `1px` 가로 헤어라인 구분선 + 쉐브론 회전 트리거 | 열기/닫기 시 높이 expand/collapse + 위→아래 항목별 스태거드 슬라이드·페이드인 |
| **Animated Copy Icon** (`abushaidislam7`) | 텍스트 없는 미니멀 복사 아이콘(`󰆏`) | 클릭 시 스프링 팝과 함께 에메랄드 그린 원형 링+체크(`✓`)로 모핑, 1.2초 후 원래 아이콘으로 복귀 |
| **Toggle Group** (`Intent UI`) | 단일 라운드 컨테이너 + `1px` 중앙 세로 구분선으로 나뉜 `[ 󰕰 Grid \| 󰉹 List ]` 세그먼트 | 선택 세그먼트가 좌우로 부드럽게 슬라이딩하며 뷰 모드 전환 |

### D. 정밀 입력 & 캘린더 유틸리티 (8개)

| 컴포넌트 (제작자) | 시각 디자인 구조 | 핵심 애니메이션 / 모션 스펙 |
| :--- | :--- | :--- |
| **Color Picker** (`Pasta UI`) | 좌측 큰 프리뷰 스와치 + 우측 모드 세그먼트(`Solid/Linear/Radial/Conic`), HEX/Opacity 입력, 검색바, 10×N 풀 컬러 팔레트 그리드 | 모드 탭 슬라이드, 스와치 호버 스케일, 선택 링 하이라이트 |
| **Color Input** (`Kokonut UI`) | 컬러 프리뷰 + `#22C55EEB` 입력 + 복사 버튼 + `Opacity` 그라디언트 슬라이더(`92%`) + 하단 `Swatches` 2줄(선택 시 체크) | 슬라이더 드래그 실시간 반영, 스와치 선택 체크 아이콘 팝, 복사 피드백 |
| **Duration Picker** (`SmoothUI`) | 다크 세그먼트 박스(`01 : 30 : 00`) + 하단 선택값 요약 | 활성 세그먼트 보더 하이라이트 + 증감 시 숫자 트랜지션 |
| **Calendar 5종** (`Ruixen UI`: `With Presets`, `Scheduler`, `Multi Select`, `Side Panel`, `Dropdown`) | 7열 미니멀 날짜 그리드 + 선택일 고대비 검정 원/라운드 박스 + 좌측 프리셋 또는 우측 시간/선택목록 사이드패널 + 하단 선택 칩 + 우측 하단 `Confirm` | 월 전환 슬라이드, 날짜 선택 스케일/배지 생성, 프리셋 클릭 시 범위 하이라이트 |

---

## 3. `rice-shell` 적용 매핑 가이드

`rice-shell`을 리뷰하거나 디자인 개선안을 제안할 때는 아래 매핑을 우선 참고한다:

1. **AI 탭 (`ai_tab.rs`)**:
   - **입력창 & 전송 버튼** ← `Assistant Tabs` + `AI prompt Box` (플로팅 캡슐 입력창 + 좌측 미니 필 칩 + 우측 고대비 원형 `↑` 버튼)
   - **AI 응답 대기/진행 상태** ← `Agent Progress` (3×3 도트 매트릭스 + `Churning 3.2s` 모노스페이스 경과 타이머) + `Thought Chain` (단계별 상태 표시)
2. **Translate 탭 (`translate_tab.rs`)**:
   - **최근 번역 페이지네이션** ← `Morphing Page Dots` (현재 작은 숫자 버튼 대신 활성 도트가 알약으로 늘어나는 모핑 도트)
   - **번역 실행/중지 버튼** ← `Progress Button` (번역 실행 시 인플레이스 진행/중지 상태 전환)
   - **번역 중 텍스트** ← `Encrypted Text` 또는 부드러운 페이드 리빌
3. **공통 탭 바 & 메뉴/모달 (`layout.rs`, `modals.rs`, `tr_popup.rs`)**:
   - **4-탭 전환** ← `Fade Slide Tabs` (슬라이딩 인디케이터 + 본문 미세 페이드-슬라이드)
   - **메뉴/설정 모달 & 번역 팝업** ← `Morph Popover` (부드러운 스케일+페이드 진입과 콘텐츠 맞춤 높이)
   - **Settings 모달 액센트/색상 설정** ← `Color Input` (HEX + Opacity 슬라이더 + 체크 표시 스와치 그리드)
