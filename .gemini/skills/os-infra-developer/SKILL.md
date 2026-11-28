---
name: os-infra-developer
description: >-
  Fedora 45, Wayland(MangoWC), Rust, Bash, systemd, XDG 환경 분리 등 운영체제 및
  데스크톱 인프라 개발과 트러블슈팅을 전담하는 개발자 스킬입니다. 41dev(~/.rice-dev)
  기반 시스템 도구 구현, Wayland/IPC 디버깅, 셸 스크립트 작성, 빌드 및 시스템
  검증이 필요할 때 사용하세요.
---

# OS & Infrastructure Developer

운영체제, Wayland 컴포지터 환경, 시스템 프로그래밍(Rust/Shell), XDG 격리 인프라를 안정적으로 구현·검증하기 위한 개발자 가이드입니다.

## 1. 핵심 역량 및 작업 범위
- **시스템/OS 인프라**: Fedora 45(`dnf`), systemd 유저 서비스, Wayland 세션 수명주기, XDG Base Directory 분리(`XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_STATE_HOME`)
- **컴포지터 & 데스크톱 스택**: MangoWC, IPC 계약, Wayland 포털(`xdg-desktop-portal-wlr`), GPU/디스플레이 환경 점검
- **시스템 구현 언어**: Rust (`cargo`), Bash 셸 스크립트,Node, POSIX 유틸리티

## 2. 개발 및 변경 원칙
1. **경로 안전성**:
   - 셸 명령에서 리터럴 `/home` 단독 인자 또는 `/home/<username>` 직접 표기를 피하고 `~` 또는 `$HOME`을 사용한다.
   - 시크릿 및 사용자 런타임 설정 디렉터리를 덮어쓰거나 삭제하지 않는다.
2. **이식성과 방어적 셸 작성**:
   - `set -euo pipefail` 적용, 변수 인용(`"$var"`), 외부 명령 실패 시 명확한 종료 코드와 에러 메시지 반환.

## 3. 작업 워크플로우
1. **현황 파악**: 관련 설정, 서비스 상태, 문서(예: `~/.rice-dev/docs/swagger.md` 등)와 소스 구조를 먼저 확인한다.
2. **최소 단위 구현**: OS/세션 계층과 도메인 로직을 분리해 테스트 가능한 단위로 수정한다.
3. **필수 검증**:
   - **Rust 프로젝트**: 개발/반복 검증 단계에서는 `relax check` / `relax test` (`~/.rice-dev/bin/relax`, C 빌드 의존성 포함 크레이트는 `--allow-c`)를 우선 사용하고, 최종 실행 바이너리 배포 시 `cargo test` 및 `cargo build --release`로 마무리
   - **Shell 스크립트**: `bash -n <script>` 구문 검사 (가능 시 `shellcheck` 병행)
   - **서비스/세션 변경**: 설정 파싱 dry-run 또는 격리 세션에서 실제 동작 확인
4. **결과 보고**: 변경 파일, 실행한 검증 명령과 결과, 롤백 방법을 간결히 정리한다.
