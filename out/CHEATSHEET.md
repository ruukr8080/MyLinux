# rice-keymap — 단축키 치트시트

- **키보드**: Corne v4 (41-key Colemak QMK)
- **WM**: MangoWC
- **원칙**: `우메타(RGUI) + 방향키 = 포커싱/뷰`, `좌메타(LGUI) + 방향키 = 타일 이동/크기/태그 이동`

## 1. 포커싱 & 뷰 이동 (우메타 RGUI + 방향키 중심)

| 물리 입력 (Corne v4) | 논리 신호 (Wire) | 동작 |
| :--- | :--- | :--- |
| `RGUI + Left` | `SUPER,Left` | 왼쪽 타일/드로어로 포커스 이동 |
| `RGUI + Right` | `SUPER,Right` | 오른쪽 타일/드로어로 포커스 이동 |
| `RGUI + Shift + Up` | `SUPER,Up` | 위쪽 타일로 포커스 이동 |
| `RGUI + Shift + Down` | `SUPER,Down` | 아래쪽 타일로 포커스 이동 |
| `RGUI + Up` | `SUPER+ALT,Up` | 이전 워크스페이스(태그)로 이동 (뷰만, 타일 유지) |
| `RGUI + Down` | `SUPER+ALT,Down` | 다음 워크스페이스(태그)로 이동 (뷰만, 타일 유지) |
| `Meta + Wheel Up` | `SUPER,UP` | 마우스 휠 업으로 이전 워크스페이스 이동 |
| `Meta + Wheel Down` | `SUPER,DOWN` | 마우스 휠 다운으로 다음 워크스페이스 이동 |
| `Alt + Tab` | `ALT,Tab` | 직전/열린 창 빠른 점프 |
| `Meta + Tab` | `SUPER,Tab` | 전체 창 오버뷰 토글 |

## 2. 타일 이동 · 크기 조절 · 태그 이동 (좌메타 LGUI + 방향키 중심)

| 물리 입력 (Corne v4) | 논리 신호 (Wire) | 동작 |
| :--- | :--- | :--- |
| `LGUI + Left` | `SUPER+CTRL,Left` | 현재 타일을 왼쪽으로 이동 |
| `LGUI + Right` | `SUPER+CTRL,Right` | 현재 타일을 오른쪽으로 이동 |
| `LGUI + Up` | `SUPER+CTRL,Up` | 현재 타일을 위쪽으로 이동 |
| `LGUI + Down` | `SUPER+CTRL,Down` | 현재 타일을 아래쪽으로 이동 |
| `LGUI + Shift + Left` | `SUPER+CTRL+SHIFT,Left` | 타일/드로어 너비 축소 (-40px) |
| `LGUI + Shift + Right` | `SUPER+CTRL+SHIFT,Right` | 타일/드로어 너비 확대 (+40px) |
| `LGUI + Shift + Up` | `SUPER+CTRL+SHIFT,Up` | 타일 높이/비율 위쪽 조절 |
| `LGUI + Shift + Down` | `SUPER+CTRL+SHIFT,Down` | 타일 높이/비율 아래쪽 조절 |
| `LGUI + Alt + Up` | `SUPER+SHIFT,Up` | 현재 타일을 이전 워크스페이스로 함께 이동 |
| `LGUI + Alt + Down` | `SUPER+SHIFT,Down` | 현재 타일을 다음 워크스페이스로 함께 이동 |

## 3. 창 상태 제어

| 물리 입력 (Corne v4) | 논리 신호 (Wire) | 동작 |
| :--- | :--- | :--- |
| `Meta + A (왼손 새끼 홈로우)` | `SUPER,a` | 타일/드로어 너비 프리셋 순환 |
| `RGUI 더블탭 / F18 (XF86Launch9)` | `NONE,XF86Launch9` | 센터타일 승격 또는 조건부 전체화면 |
| `Meta + \` | `SUPER,backslash` | 플로팅 창 토글 |
| `Meta + F11` | `SUPER,f11` | 최대화 토글 |
| `Meta + Shift + F` | `SUPER+SHIFT,f` | 가짜 전체화면 토글 (타일 크기 유지) |
| `Meta + Shift + G` | `SUPER+SHIFT,g` | 모든 워크스페이스에 창 고정(Global) 토글 |
| `Meta + Z` | `SUPER,z` | 스크래치패드(임시 숨김 주머니) 토글 |
| `Meta + Ctrl + O` | `SUPER+CTRL,o` | 최상단 오버레이 토글 |

## 4. 레이아웃 전환

| 물리 입력 (Corne v4) | 논리 신호 (Wire) | 동작 |
| :--- | :--- | :--- |
| `Meta + N (오른손 중지 홈로우)` | `SUPER,n` | 레이아웃 즉시 선택 키모드 진입 (LED 표시) |
| `Meta + Ctrl + N` | `SUPER+CTRL,n` | 현재 레이아웃 수평 ↔ 수직 대칭 전환 |

## 5. 앱 · 셸 실행

| 물리 입력 (Corne v4) | 논리 신호 (Wire) | 동작 |
| :--- | :--- | :--- |
| `RGUI + Enter / 양메타 (F18 = XF86Launch7)` | `NONE,XF86Launch7` | rice-shell AI/번역/앱 드로어 토글 |
| `LGUI 더블탭 (F15 = XF86Launch6)` | `NONE,XF86Launch6` | 선택 텍스트 커서 옆 미니 번역 팝업 |
| `Meta + T (왼손 검지 홈로우)` | `SUPER,t` | Kitty 터미널 실행 (비센터 배치) |
| `Meta + G (왼손 검지 안쪽)` | `SUPER,g` | Chromium 웹 브라우저 실행 |
| `Meta + F19` | `SUPER,f19` | Firefox Developer Edition 실행 |

## 6. OS / WM 시스템 제어

| 물리 입력 (Corne v4) | 논리 신호 (Wire) | 동작 |
| :--- | :--- | :--- |
| `Meta + Q` | `SUPER,q` | 현재 드로어/팝업/타일 스마트 닫기 |
| `Alt + F4` | `ALT,F4` | 현재 창 강제 닫기 |
| `Meta + R` | `SUPER,r` | MangoWC 설정 즉시 리로드 |
| `Meta + Shift + Esc` | `SUPER+SHIFT,Escape` | Wayland 세션 종료 |
| `Meta + Ctrl + Shift + R` | `SUPER+CTRL+SHIFT,r` | NVIDIA 디스플레이/세션 복구 |
| `Meta + Shift + W` | `SUPER+SHIFT,w` | 배경화면 선택 (Fuzzel) |
| `Meta + =` | `SUPER,equal` | 화면 돋보기/줌 |
| `Meta + Ctrl + Shift + V` | `SUPER+SHIFT+CTRL,v` | 음성 받아쓰기(STT) 토글 |
| `Meta + ?` | `SUPER+SHIFT,slash` | 단축키 & QMK 치트시트 배너 |

## 7. 미디어 · 볼륨 · 스크린샷

| 물리 입력 (Corne v4) | 논리 신호 (Wire) | 동작 |
| :--- | :--- | :--- |
| `_NUM + VolUp` | `NONE,XF86AudioRaiseVolume` | 볼륨 증가 |
| `_NUM + VolDown` | `NONE,XF86AudioLowerVolume` | 볼륨 감소 |
| `Audio Mute` | `NONE,XF86AudioMute` | 출력 음소거 토글 |
| `Mic Mute` | `NONE,XF86AudioMicMute` | 마이크 음소거 토글 |
| `_NUM + PrintScreen` | `NONE,Print` | 영역 선택 스크린샷 |
| `Ctrl + PrintScreen` | `CTRL,Print` | 전체 화면 스크린샷 |

## 레이아웃 즉시 선택 (`Meta + N` → 1키)

| 키 | 레이아웃 | 설명 |
| :---: | :--- | :--- |
| `c` | `center_tile` | 초광폭 메인 중앙 + 양옆 대칭 (기본값) |
| `t` | `tile` | 좌측 메인 + 우측 세로 스택 |
| `r` | `right_tile` | 우측 메인 + 좌측 세로 스택 |
| `s` | `scroller` | 무한 가로 스크롤 스트립 |
| `g` | `grid` | 균등 바둑판 격자 |
| `m` | `monocle` | 단일 창 최대 영역(Monocle) |
| `k` | `deck` | 좌측 메인 + 우측 카드 덱 |
| `d` | `dwindle` | 이진 분할(BSP) |
| `f` | `fair` | 균등 면적 자동 분할 |
