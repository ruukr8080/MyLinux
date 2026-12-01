# rice-shell

Rust + smithay-client-toolkit + wgpu로 만든 가벼운 **Wayland 데스크톱 셸**. "Liquid Glass" 테마의 서랍(drawer) 형태 사이드 패널 하나에 AI 채팅, 번역, 앱 런처, 터미널 프리셋을 모아 둔 개인 리싱(rice) 프로젝트다.

> 이 문서는 사람과 개발 에이전트 모두를 위한 것이다.
> `TODO(user)`로 표시된 곳은 코드만으로는 알 수 없어서 작성자가 채워야 하는 부분이다.

---

## 1. 프로젝트 개요

### 목적과 대상
- 단일 사용자(작성자)의 개인 리싱용 셸이다. 대상 컴포지터는 **mango**(wlroots 계열, `mmsg` CLI 제공)다.
- 웹 구조(프론트/백엔드)가 아니라 **러스트 단일 바이너리**다. 한 프로세스가 Wayland 클라이언트이면서 GPU 렌더러다.
- 형제 프로젝트와 함께 쓴다. `rice-input`(공용 텍스트 입력 버퍼), `rice-keymap`, `fcitx5-colemak-hangul`, `crkbd_QMK`, `mango` 설정 등이 있다.

### 기능 상태
기능 상태는 코드에서 추정한 값이다. 실제 상태와 다르면 고쳐 주세요. `TODO(user)`

| 기능 | 설명 | 코드 위치 | 상태 |
|---|---|---|---|
| 서랍 UI | wlr-layer-shell 기반 좌/우 패널. 폭 440px, 와이드 토글 | `state/drawer.rs`, `ui/layout.rs` | 동작 |
| AI 채팅 탭 | gemini / agy / claude / codex CLI를 서브프로세스로 호출 | `services/ai_backend.rs`, `ui/ai_tab.rs` | 동작 |
| 번역 탭 | papago(node), `trans`, AI 모드. 용어집과 히스토리 | `translate_service.rs`, `services/translate_provider.rs` | 동작 |
| 커서 번역 팝업 | 커서 주변 화면을 `grim`으로 캡처해 OCR 후 번역 | `tr_popup.rs`, `services/cursor_ocr.rs` | 동작 (OCR 모델 필요) |
| 앱 탭 | `.desktop` 파싱, frecency 정렬, 실행 | `apps.rs`, `ui/apps_tab.rs` | 동작 |
| 터미널 탭 | 프리셋 8개(btop, nvtop, lazygit 등) 실행 | `main.rs`의 `TERM_PRESETS`, `ui/term.rs` | 동작 |
| 치트시트 | mango 키바인드 표시 | `cheatsheet.rs`, `ui/cheatsheet.rs` | 동작 |
| QMK 키맵 뷰 | Corne(crkbd) 키맵을 표시 | `services/qmk_service.rs`, `state/kbd_state.rs` | 동작 |
| 줌 | 화면 확대 모드 (`rice-shell zoom`) | `zoom.rs`, `shader/zoom.wgsl` | 동작 |
| OSD | 볼륨/마이크 토스트 | `osd.rs` | 동작 |
| 스마트 창 제어 | mango 창 포커스, 닫기, 폭 조절 | `services/wm_adapter.rs` | 동작 |
| 테마 | default/dark/light 전환, 핫리로드 | `theme.rs`, `state/theme_state.rs` | 동작 |

### 비목표
- mango 외 컴포지터 지원은 목표가 아니다. `WmAdapter` trait이 있어서 이론상 확장은 가능하다.
- X11은 지원하지 않는다.

---

## 2. 개발환경

### 툴체인
- Rust **edition 2024**라서 **1.85 이상**이 필요하다. wgpu 30을 쓰므로 실제로는 최신 stable을 권장한다.
- `rust-toolchain.toml`이 있다. `stable` + `rustfmt`, `clippy` 컴포넌트를 고정한다.
- 로컬 검증: `cargo check --all-targets`, `cargo test --all-targets`, `cargo fmt --check`

### OS와 시스템 패키지
- 개발 머신은 Linux(Fedora 45)이고 Wayland 세션에서 mango를 쓴다.
- 빌드에 필요한 것:
  - wayland 개발 헤더(`wayland-client`의 `system` feature를 쓰므로 `libwayland-client`가 필요)
  - `libxkbcommon`, `pkg-config`
  - Vulkan 로더와 GPU 드라이버(Mesa 또는 NVIDIA)
  - `fontconfig`(glyphon)와 한글 지원 폰트


### GPU
- wgpu가 자동으로 백엔드를 고른다(보통 Vulkan). 알파 블렌딩 레이어 서피스를 쓴다. `TODO(user)` 개발 GPU와 드라이버

### 런타임 의존성
모두 PATH에서 찾으며, 없으면 해당 기능만 동작하지 않는 방식으로 보인다.

| 도구 | 용도 |
|---|---|
| `mango` 컴포지터, `mmsg` | 태그/레이아웃 상태, 창 제어, 모니터 정보 |
| `wpctl`(PipeWire) | 볼륨, 마이크 |
| `wl-copy`, `wl-paste` | 클립보드 |
| `grim` | 커서 OCR용 스크린샷 |
| `kitty` | 터미널 탭 프리셋 실행 |
| `gsettings` | GTK 테마 연동 |
| `fcitx5-remote` | 입력기 상태 |
| `kdialog`, `xdg-open` | 파일 선택, 링크 열기 |
| `gemini` / `agy` / `claude` / `codex` | AI 백엔드 CLI. 하나 이상 필요 |
| `node` | papago 번역 |
| `trans`(translate-shell) | 번역 대체 경로 |


### 프로젝트 포함된 기능
```
~/.local/share/proj/
rice-shell/  rice-input/  rice-keymap/  blind-it/  fcitx5-colemak-hangul/  fcitx5-toast/
```
- `rice-input`은 외부 의존성이 없는 순수 러스트 크레이트다. 텍스트 입력, 선택, undo/redo, IME preedit 버퍼를 제공한다.
- rice-shell 작업 중 입력 버퍼 동작을 바꿔야 하면 `rice-input`을 수정한다. 이때는 두 프로젝트를 함께 빌드해서 확인한다.

### 에이전트 샌드박스
- 에이전트 샌드박스에서는 보통 **빌드와 단위 테스트만** 가능하다고 가정한다. Wayland 세션, GPU, mango에는 접근하지 못할 수 있다.
- GUI 실행 검증은 사용자가 직접 한다. 에이전트는 빌드, 테스트, clippy 통과까지 확인하고 수동 확인 항목을 보고한다. `TODO(user)` 에이전트에게 실행 권한을 줄지 결정

---

## 3. 명령어

```bash
cargo build                      # 디버그 빌드
cargo build --release            # 릴리즈 (opt 3, thin LTO, strip)
cargo run                        # 데몬 실행
cargo run -- --replace           # 이미 떠 있는 인스턴스를 종료하고 교체
cargo test                       # 단위 테스트 (약 20개 모듈에 있음)
cargo clippy --all-targets       # 린트
cargo fmt                        # 포맷
```

### 실행 모드
`main.rs`는 첫 인자로 모드를 정한다.

| 호출 | 동작 |
|---|---|
| `rice-shell` | 데몬 실행. 이미 떠 있으면 종료 코드 0으로 끝난다 |
| `rice-shell --replace` | 기존 데몬에 `quit`을 보내고 새로 실행 |
| `rice-shell ipc <명령...>` | 실행 중인 데몬에 IPC 명령 전송 (CLI 클라이언트) |
| `rice-shell zoom` | 줌 모드 단독 실행 |

### 로그와 개발 방법
- 로깅 프레임워크는 없다. `eprintln!`으로 stderr에 출력한다(예: `Render error`). 터미널에서 직접 실행해서 확인한다.
- 중첩 Wayland 세션 사용 여부는 `TODO(user)`. layer-shell을 쓰기 때문에 중첩 컴포지터가 wlr-layer-shell을 지원해야 한다.


### 배포와 설치
- 릴리즈 바이너리는 `target/release/rice-shell`이다.
- mango 설정에서 `rice-shell --replace`로 자동 시작하고, 키바인드에서 `rice-shell ipc ...`를 호출하는 방식을 쓴다. `TODO(user)` 실제 설치 위치(`~/.local/bin` 등)와 스크립트

---

## 4. 아키텍처

### 4.1 단방향 데이터 흐름
Elm/Redux와 비슷한 구조다.

```
 입력(Wayland 이벤트 / IPC / 서브프로세스 이벤트)
        │  AppCommand / IpcCommand / AiEvent
        ▼
   app/reducer.rs ──► state/*  (DomainState 변경)
        │
        ▼
   app/effects.rs  (부수효과: 프로세스 실행, 파일 저장, WM 호출)
        │
        ▼
   ui/*  ──► renderer.rs (wgpu) ──► Wayland surface
```

### 4.2 디렉터리 맵
| 경로 | 역할 |
|---|---|
| `main.rs` | 진입점, `AppState`, calloop 이벤트 루프 구성, 모드 분기 |
| `wayland.rs` | Wayland 핸들(layer-shell, seat, text-input v3, cursor-shape) |
| `renderer.rs`, `shader/*.wgsl` | wgpu 렌더러, liquid_glass와 zoom 셰이더 |
| `theme.rs`, `state/theme_state.rs` | 색상 토큰, 테마 전환, 핫리로드 |
| `app/reducer.rs` | 상태 전이 |
| `app/effects.rs` | 부수효과 실행 |
| `app/ipc_dispatch.rs` | `IpcCommand`를 상태 변경과 효과로 변환 |
| `state/` | `ai`, `apps`, `drawer`, `kbd`, `theme`, `translate` 상태 |
| `ui/` | 탭(`ai_tab`, `apps_tab`, `translate_tab`, `term`), `layout`, `markdown`, `modals`, `popover`, `lucide`(SVG 아이콘), `cheatsheet` |
| `services/` | 외부 연동. `ai_backend`, `translate_provider`, `cursor_ocr`, `qmk_service`, `wm_adapter`, `process` |
| `ipc.rs` | Unix 소켓 서버와 클라이언트, 명령 파서 |
| `mango_ipc.rs` | `mmsg`를 구독해서 태그/레이아웃/포커스 제목 수집 |
| `apps.rs`, `cheatsheet.rs`, `translate_service.rs` | 데이터 로딩(앱 목록, 키바인드, 용어집/히스토리) |
| `osd.rs`, `tr_popup.rs`, `zoom.rs` | 별도 layer surface 기능 |
| `input_edit.rs` | `rice-input` 래핑 |
| `paths.rs` | 모든 파일 경로의 단일 출처 |
| `assets/icons/lucide/` | Lucide SVG. resvg로 렌더링 |

### 4.3 새 기능 추가 절차
1. `state/`에 상태 구조체나 필드를 추가한다.
2. `AppCommand` 또는 `IpcCommand` 이벤트를 정의하고 `app/reducer.rs`에서 처리한다.
3. 부수효과(프로세스, 파일, 네트워크)는 `app/effects.rs` 또는 `services/`에 둔다.
4. `ui/`에서 상태를 읽어 그린다.
5. 외부에서 제어해야 하면 `ipc.rs`의 파서(`parse_ipc_line`)와 `app/ipc_dispatch.rs`에 명령을 추가하고 테스트를 넣는다.
6. 새 파일 경로는 `paths.rs`에 함수를 추가해서 쓴다.

### 4.4 규칙
- UI 코드에서 직접 부수효과를 실행하지 않는다.
- 외부 도구 호출은 `services/`에 모으고, 인자 구성은 `CommandSpec`으로 만들어서 **프로세스를 띄우지 않고 단위 테스트**할 수 있게 한다.
- 이벤트 루프는 calloop 하나다. 블로킹 작업(프로세스 대기, 네트워크, OCR)은 스레드에서 실행하고 `calloop::channel`로 결과를 돌려보낸다. 메인 루프에서 블로킹하지 않는다.
- `AppState` 필드 선언 순서는 중요하다. **GPU 서피스/렌더러가 `WaylandHandles`보다 먼저 drop 되어야** 한다. 순서를 바꾸지 않는다.
- JSON 저장은 `paths::atomic_write_json`(tmp 파일 후 rename)을 쓴다.

### 4.5 IPC 프로토콜
- 소켓: `$XDG_RUNTIME_DIR/rice-shell.sock` → `/run/user/<uid>` → `/tmp` 순서. `RICE_SHELL_SOCK`으로 덮어쓸 수 있다.
- 보안: 소켓은 `0600`이고 소유자 UID만 연결할 수 있다. 한 줄은 4096바이트로 제한한다.
- 형식: 줄 단위 텍스트, 대소문자 무시. 조회 명령과 `quit`은 응답을 한 줄로 돌려준다.
- 사용: `rice-shell ipc drawer toggle`, 또는 `echo "drawer toggle" | socat - UNIX-CONNECT:$XDG_RUNTIME_DIR/rice-shell.sock`

| 명령 (별칭) | 동작 |
|---|---|
| `drawer toggle` (`toggle`) | 서랍 토글 |
| `drawer smart-toggle` | 상태에 따른 스마트 토글 |
| `drawer open` / `close` / `focus` / `unfocus` | 열기, 닫기, 포커스 |
| `drawer toggle-side`, `drawer side left\|right` | 좌우 이동 |
| `drawer state`, `drawer side` | 상태 조회(응답 반환) |
| `tab ai\|translate\|apps\|term` | 탭 열기 (인덱스 0~3) |
| `translate popup`, `translate popup-close` | 커서 번역 팝업 |
| `cheatsheet [toggle]` | 치트시트 |
| `zoom in\|out\|reset` | 줌 |
| `wide toggle` | 와이드 모드 |
| `theme toggle\|default\|dark\|light` | 테마 |
| `volume up\|down\|mute\|mic-mute\|show` | 볼륨 OSD |
| `toast <메시지>` | 토스트 표시 |
| `smart-focus left\|right`, `smart-close` | mango 창 스마트 제어(조회 응답) |
| `smart-width-cycle`, `smart-width-adjust <delta>` | 창 폭 조절(조회 응답) |
| `quit` | 종료 |

명령을 추가하면 이 표와 `ipc.rs`의 테스트를 함께 갱신한다.

### 4.6 설정과 데이터 경로
모두 `paths.rs`를 통해 해석한다. XDG 변수는 절대경로일 때만 사용하고, 없으면 `$HOME` 기준 기본값을 쓴다. `.config/user-dirs.dirs`/`user-dirs.locale`는 제거했고 `user-dirs.conf`의 `enabled=False`만 남겨 자동 재생성을 막는다(git worktree 구조와 충돌).

| 종류 | 경로 | 내용 |
|---|---|---|
| 설정 | `$XDG_CONFIG_HOME/rice-shell/config.json` | `schema_version` v2 (`ai.backend`, `ai.agy_model`, `apps.view_mode`; legacy `cliBackend`/`agyModel` 호환) |
| 설정 | `.../rice-shell/secrets.env` | AI/번역 CLI에 주입할 환경변수(`KEY=VALUE`) |
| 설정 | `.../rice-shell/ui.json`, `translate_popup.json` | UI 설정 (`ui.json`은 `schema_version` 포함) |
| 데이터 | `$XDG_DATA_HOME/rice-shell/app_frecency.json` | 앱 사용 빈도 |
| 데이터 | `.../glossary.json`, `translate_history.json` | 번역 용어집, 기록 |
| 데이터 | `.../rusto-models/` | OCR 모델(det, rec, dict) |
| 데이터 | `.../agy-home/`, `.../papago/` | agy 격리 홈, papago node 스크립트 |
| 상태 | `$XDG_STATE_HOME/rice-shell/drawer.state` | 서랍 좌우, 폭, 폰트, 테마 |
| 런타임 | `$XDG_RUNTIME_DIR/rice-shell.sock` | IPC 소켓 |
| 외부 | `$XDG_CONFIG_HOME/mango/`, `.../KBD/crkbd/keymap.c` | mango 설정과 QMK 키맵 (읽기 전용) |
| 워크스페이스 | `$HOME/.local/bin/`, `$XDG_CONFIG_HOME/mango/scripts/` | 헬퍼 스크립트(`smart-fullscreen-or-center`, `smart_window_adjust.sh`, `generate_adaptive_theme.sh`) |

앱 탭은 `.desktop` 파일을 아래 순서로 읽는다. 앞쪽이 우선하며, 같은 표시 이름은 먼저 읽은 항목이 이긴다.

1. `$XDG_DATA_HOME/applications` (기본 `~/.local/share/applications`)
2. `~/.local/share/flatpak/exports/share/applications`
3. `/var/lib/flatpak/exports/share/applications`
4. `/usr/share/applications`

---

## 5. UI와 렌더링

### Liquid Glass 테마
- `shader/liquid_glass.wgsl`이 유리 효과(블러, 굴절, 하이라이트)를 그린다. 컴포지터 뒤 배경과 알파 합성을 쓴다.
- 색상과 반경 등 디자인 토큰은 `theme.rs`에 있다. 값을 하드코딩하지 않고 토큰을 거친다.
- default / dark / light 세 모드가 있다. `generate_adaptive_theme.sh`로 배경에 맞춘 적응형 테마를 만들 수 있다.
- 서랍 폭은 440px, 치트시트는 1360×780이다(`state/drawer.rs`).
- 아이콘은 Lucide SVG를 쓴다. `assets/icons/lucide/`에 추가하고 `ui/lucide.rs`에 등록한다.
- 디자인 레퍼런스 스크린샷은 아직 없다. `TODO(user)` `docs/screenshots/`에 추가

### 셰이더 수정 규칙
- WGSL 변경 후에는 `cargo build`가 통과해야 한다. 셰이더 컴파일 오류는 런타임에 드러나므로 **반드시 실제 실행으로 확인**해야 한다.
- 유니폼 구조체를 바꾸면 Rust 쪽 `bytemuck` 구조체와 정렬(padding)을 같이 맞춘다.

### 텍스트와 한글 입력
- 글자 렌더링은 glyphon(cosmic-text)이다. 한글 폰트가 시스템에 있어야 한다. `TODO(user)` 지정 폰트
- 입력은 Wayland `text-input-v3`로 받는다(fcitx5 연동). 편집 버퍼는 `rice-input` 크레이트가 담당한다. preedit(조합 중 글자) 처리를 건드릴 때는 한글 조합, 커서 이동, undo를 모두 확인한다.

---

## 6. 코드 규칙

- **스타일**: `cargo fmt` 기본 설정. edition 2024의 let-chain(`if let ... && let ...`)을 쓴다.
- **에러 처리**: 서비스 계층은 `Option`/`Result`로 반환하고, 실패해도 셸이 죽지 않게 한다(기능만 비활성). 사용자에게 보여야 하는 실패는 토스트나 상태로 표시한다.
- **로깅**: 현재는 `eprintln!`뿐이다. 로깅 크레이트 도입은 의존성 정책에 따라 결정한다.
- **의존성 정책**: "lightweight"가 목표다. 새 크레이트는 꼭 필요할 때만 추가하고 `default-features = false`를 우선 검토한다(chrono, smithay-client-toolkit 참고). 비동기 런타임(tokio 등)은 쓰지 않고 calloop + 스레드를 쓴다.
- **성능 목표**: 서랍이 닫혀 있을 때는 CPU 0%에 가깝게 유휴 상태여야 한다. 상태가 바뀌었을 때(`dirty`)만 다시 그린다. `TODO(user)` 메모리 상한
- **unsafe**: 현재 정책이 명시되어 있지 않다. 원칙은 새 `unsafe` 금지, 필요하면 이유를 주석으로 남기는 것이다. `TODO(user)`
- **주석/문서**: 공개 함수에는 `///` 문서 주석을 쓴다. 순수 함수(파서, 경로 해석)로 분리해서 테스트한다.
- **네이밍**: 기능은 한 단어 탭 이름(`ai`, `translate`, `apps`, `term`)을 쓴다.

---

## 7. 검증 기준

완료로 보려면 아래를 모두 만족해야 한다.

- [ ] `cargo build` 경고 없이 통과
- [ ] `cargo clippy --all-targets -- -D warnings` 통과 (`TODO(user)` 현재 통과하는지 확인)
- [ ] `cargo fmt --check` 통과
- [ ] `cargo test` 통과. 새 로직에는 순수 함수 단위 테스트 추가
- [ ] IPC 명령을 추가했다면 `parse_ipc_line` 테스트와 4.5절 표를 갱신
- [ ] 외부 경로를 추가했다면 `paths.rs`를 거쳤고 4.6절 표를 갱신

### GUI 변경 수동 체크리스트
자동화가 어려우므로 사용자가 실행해서 확인한다.
- [ ] `rice-shell --replace`로 정상 기동, 서랍 열고 닫기
- [ ] 좌/우 이동, 와이드 토글, 재시작 후 상태 유지
- [ ] 4개 탭 전환(`rice-shell ipc tab ...`)
- [ ] dark/light/default 테마에서 글자 대비와 유리 효과
- [ ] 한글 입력(조합, 백스페이스, 커서 이동, undo)
- [ ] 서랍을 닫고 유휴 상태일 때 CPU 사용률이 0%에 가까운지 (`top`)
- [ ] AI/번역 요청이 스트리밍으로 표시되고, CLI가 없을 때 앱이 죽지 않음
- [ ] 변경 전후 스크린샷을 PR이나 커밋 설명에 첨부

---

## 8. 하지 말 것과 주의점

- `target/`은 커밋하지 않는다. `.gitignore`에 `target/`와 `*.env`가 있다.
- `secrets.env`와 API 키는 저장소에 넣지 않고 로그에도 출력하지 않는다. 
- `../rice-input`을 이동하거나 이름을 바꾸지 않는다. 빌드가 깨진다.
- `$XDG_CONFIG_HOME/mango/`, `KBD/` 안의 파일은 읽기 전용으로 취급한다. 쓰지 않는다.
- 사용자 설정/데이터 경로를 임의로 바꾸지 않는다. 기존 사용자 데이터(frecency, 번역 기록)가 사라진다.
- `AppState` 필드 drop 순서를 바꾸지 않는다(4.4절).
- AI 백엔드 CLI는 `agy` 격리 홈(`.../rice-shell/agy-home`)을 쓴다. 사용자의 실제 홈 설정을 건드리지 않게 유지한다.
- 에이전트는 사용자의 실행 중인 데몬에 `rice-shell ipc quit`을 보내거나 `--replace`로 재시작하지 않는다. 사용자 확인 후에만 한다.

### 알려진 이슈와 기술 부채
- CI는 아직 없다. `rust-toolchain.toml`, `.gitignore`, README, `AGENTS.md`는 있다.
- 테스트는 파서, 경로 해석, 커맨드 빌더 같은 순수 로직에만 있고 렌더링과 Wayland 통합은 자동 검증이 없다. 현재 컨테이너에는 링커 `cc`가 없어 `cargo test` 실행도 불가능하다.
- `TERM_PRESETS`에 개인 경로가 하드코딩되어 있다. (`~/.config/...` 형태로 정리 필요)
- `rusto-rs`(OCR용으로 추정)는 모델 파일을 별도로 `rusto-models/`에 두어야 한다. 설치 방법 문서가 없다. `TODO(user)`
- git 이력은 백업 커밋 상태다.

### 진행 중인 작업
- 관점 기반 리팩터링(IPC 보안/종료 계약, PID 재사용 방지, 블로킹 I/O 오프로드, 상태/이펙트 경계, XDG·스키마·문서 정리)은 코드 반영 완료, 사용자 검토 및 커밋 승인 대기 중.
- UI/UX 리뷰에서 제안된 440px 가독성/글라스 대비/진행·에러 상태 개선은 아직 미반영.

---

## 부록: 에이전트 작업 요약

1. 먼저 `cargo build`와 `cargo test`로 현재 상태를 확인한다.
2. 새 기능은 4.3절 순서(state → reducer → effects/services → ui → ipc)로 추가한다.
3. 외부 프로세스 호출은 `CommandSpec`으로 만들고 단위 테스트한다.
4. 7절 체크리스트의 자동 항목을 실행하고, GUI 확인이 필요한 항목은 사용자에게 보고한다.
5. 모호하면 코드를 추측하지 말고 `TODO(user)` 항목을 사용자에게 질문한다.
