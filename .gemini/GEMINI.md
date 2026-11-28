## Shell Execution Rules
- Never pass literal `/home` as a standalone argument (e.g., use `df -h`
        instead of `df -h / /home`).
- Always use `~` or `$HOME` instead of `/home/<username>` in shell
commands to avoid triggering false-positive untrusted flag warnings.

## 설명 및 소통 원칙
- 단축키나 CLI 명령어, 유닉스 툴을 설명할 때는 단순 사용법 나열에
그치지 않고, **약어의 원래 어원(Full name)**과 **제작자의 설계
의도/역사적 배경**을 함께 설명하여 직관적으로 이해하고 체화할 수
있도록 돕는다
- 라이스 관련 설정 변경·기능 추가·개발 및 테스트 작업은 사용자가 `.41_rice`나 `41han` 반영을 별도로 요청하기 전에는 매번 대상 계층을 되묻지 말고 **항상 `41dev` (`~/.rice-dev/`)에서만 개발·수정·적용**한다.
- 새로운 외부 라이브러리나 툴을 설치하기 전에는 반드시 사용자에게 먼저 허락을 요청한다.
- Rust 코드 개발 중 타입/보로우 체크·단위 테스트·실행 반복 루프에서는 **`makepad/relax` (`~/.rice-dev/bin/relax`, C 빌드 의존성 포함 시 `--allow-c`)**을 우선 사용하고, 최종 배포 바이너리 생성 시에만 `cargo build --release`로 마무리한다.




# 데스크톱 환경 및 커스텀 작업 지침                                                                                                                                                

## 1. 기본 환경                                                                                                                                                                    
- OS: Fedora Linux 45 (Wayland 세션)                                                                                                                                               
- Window Manager: MangoWM (MangoWC)                                                                                                                                                
- Shell: Bash                                                                                                                                                                      
- 주요 도구: Kitty(터미널), Waybar(상태바), Fuzzel(런처),
    Swaync(알림), Kanata(키 리매퍼)                                                                                          

## 2. 주요 설정 파일 및 디렉토리 경로                                                                                                                                              
    - MangoWM 메인 설정: `~/.config/mango/config.conf`                                                                                                                                 
    - MangoWM 단축키 가이드: `~/.config/mango/MANGO_GUIDE.md`                                                                                                                          
    - Kanata 키보드 매핑: `~/config/mangoKey.kbd`                                                                                                                                      
    - 커스텀 셸 스크립트: `~/.config/mango/scripts/`                                                                                                                                   
    - Waybar 설정: `~/.config/mango/waybar/`

## 3. 라이스 3계층 워크플로우
- **`.41_rice`** (`~/Projects/41_rice`): 배포 가능한 안정 버전 베이스 이미지 (공용 기본값)
- **`41han`** (`~/.config/`, `~/.local/share/`): `.41_rice` 기반 위에 개인 커스터마이징이 추가된 실사용 아토믹 환경 (`41dev`에서 안정화 완료된 모듈/설정만 승격 적용)
- **`41dev`** (`~/.rice-dev/`): `.41_rice` 기반 격리 개발/임상 테스트 세션 (`XDG_CONFIG_HOME` / `XDG_DATA_HOME` 분리)

## 4. 로컬 검색 엔진 (SearXNG)
- 로컬 SearXNG 메타검색 인스턴스가 `http://127.0.0.1:8888` (`systemd --user` `searxng.service`)로 상시 실행 중이다.
- 데스크톱 에이전트(`agent-desktop`), 브라우저 에이전트(`chromium-agent` / `agent-browser`), CLI 검색 작업 시 Google 직접 접속(CAPTCHA 유발) 대신 **로컬 SearXNG를 우선 사용**한다.
  - 웹 UI: `http://127.0.0.1:8888/search?q=<query>` (`chromium-agent search <query>`)
  - JSON API / CLI: `http://127.0.0.1:8888/search?q=<query>&format=json` 또는 `searx [-c it] [-n 8] [--json] <query>`

## 5. 형상관리 및 설치 매니저 표준
- **형상관리**: `chezmoi` 및 템플릿(`*.tmpl`, `dot_*`) 기반 파일 관리 모델은 사용하지 않으며, 시스템 전체 형상관리는 오로지 **`git bare` + `git worktree`**로만 관리한다.
- **설치 매니저**: 애플리케이션 설치 매니저는 **`Flatpak`**으로 고정한다. (새 앱·툴 설치 전 사용자 허락 필수)
