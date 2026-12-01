# rice-shell 아키텍처 가이드 (가안)

> 목표: “일관된 계약, 명확한 경계, 교체 가능한 구현, 도메인 간 느슨한 결합”.
> 참고: 내부는 **모듈러 모놀리스 + app(orchestration) + domain + port/adapter** 관점으로 정리한다.

## 0. 한 줄 요약

- UI와 IO는 분리하고, **상태 전이의 중심은 `app/reducer`(순수)** 이다.
- IO는 `app/effects` 또는 `adapters`에서만 수행한다.
- 도메인 모듈은 **IO/외부 환경 접근 금지**를 원칙으로 한다(이 문서의 규칙 1~7 참조).

## 1. 레이어/모듈 역할

현재(현 상태 기준) 주요 디렉터리:

- `src/app/`: 오케스트레이션. `AppCommand`, `SideEffect`, reducer, effects, IPC dispatch.
- `src/state/`: 도메인 상태 모델과 일부 전이(현재는 IO/시스템 호출이 일부 섞여 있음. 점진 정리 대상).
- `src/ui/`: 렌더링 + `ClickAction` 생성(뷰/레이아웃 중심).
- `src/services/`: 외부 프로세스/환경/외부 시스템 연동 어댑터 성격 코드가 혼재(정리 대상).
- `src/apps.rs`: 앱 목록/파싱/아이콘 탐색/실행/frecency 저장 등 혼재(정리 대상).
- `src/ipc.rs`: 유닉스 소켓 IPC 프로토콜/서버.
- `src/wayland.rs`: Wayland 이벤트 처리 및 입력 → 명령 변환(현재 일부 직접 상태 변경 존재. 점진 정리 대상).
- `src/main.rs`: composition root(조립 지점).

권장(목표) 구조(점진 이동):

- `src/app/` (유지/확장): command/effect/reducer/ipc dispatch
- `src/domain/*` (또는 `src/state/*` 유지하되 규칙 강제): IO 금지
- `src/ports/*`: 트레이트 경계(필요할 때만)
- `src/adapters/*`: 리눅스/XDG/프로세스/파일 구현
- `src/config/*`: 설정 스키마/마이그레이션
- `src/platform/wayland/*`(선택): Wayland 이벤트 → `AppCommand` 변환

## 2. 계층 규칙 (반드시 지킬 것)

1. `domain/state`는 `std::fs`, `std::process`, `std::env`, `SystemTime::now()`를 사용하지 않는다.  
   - 시간은 인자(`now: u64`) 또는 주입된 `Clock`로 받는다(필요 시).
2. `domain/state`는 `crate::ui`, `crate::wayland`를 import 하지 않는다.
3. `adapters`는 `domain` 모델을 알 수 있지만, `ui`/`app`은 `adapters` 구현 세부를 직접 알지 않도록 한다(가능한 한 포트로 역전).
4. IO는 `app/effects` 또는 `adapters`에서만 발생한다.
5. 도메인 간 직접 호출/직접 상태 참조로 크로스 저장은 금지한다.  
   - 예: drawer가 theme/apps를 읽어 저장하지 말고, `app` 계층이 스냅샷을 만들어 저장한다.
6. `ui`는 즉시모드 GUI 특성상 뷰 전용 임시 필드(스크롤, 캐시, 레이아웃 측정 결과)를 가질 수 있다. 단, IO와 비즈니스 규칙은 금지.
7. `main.rs`만 조립(composition root) 책임을 가진다.

> 참고: Rust에서는 폴더보다 `pub(crate)` 가시성과 import 규칙, 조립 지점이 경계를 더 강하게 만든다.

## 3. 데이터/설정 분류 (config / state / data)

| 분류 | 의미 | 소유자(권장) | 예시(현재/목표) |
|---|---|---|---|
| config | 사용자가 의도한 설정. 손편집 가능. 스키마/마이그레이션 고려 | `config/*` + 어댑터 | `config.json`, `ui.json`(점진 통합) |
| state | 기계 관리 런타임 상태. 잃어도 복구 가능 | 도메인 + `adapters` | `drawer.state` 등 |
| data | 사용자 콘텐츠/기록. 의미 손실 위험 | 도메인 + `adapters` | `app_frecency.json`, `translate_history.json`, `glossary.json` |

원칙:
- “사용자 선호(예: apps view mode)”는 config 쪽으로 정리하는 것이 바람직하다(현재는 실용적으로 `drawer.state`에 존재할 수 있음).
- 스키마 변경은 `schema_version` + 읽기 호환 유지 + 점진 마이그레이션.

## 4. 도메인 명세 템플릿 (권장)

각 도메인은 아래 8칸을 문서/코드로 맞춘다.

1. Model: 순수 데이터(serde 가능)
2. Rules: 순수 계산/검증(IO 금지). 시간은 인자 주입
3. State: 도메인 상태(뷰 전용 필드 예외)
4. Ports: 필요한 트레이트만 정의
5. Adapters: XDG/리눅스/프로세스/파일 구현
6. Commands: UI가 발행하는 의도 단위
7. Effects: IO 실행 단위
8. Tests: rules 단위 테스트 + adapter 임시 디렉터리 테스트

## 5. 도메인 간 통신 규칙

1. 도메인 상태끼리 직접 호출/직접 저장 금지.
2. 읽기는 스냅샷 전달, 쓰기는 커맨드/효과로 표현.
3. 팬아웃이 실제로 필요할 때만 이벤트 성격을 도입(과설계 금지).
4. 순환 의존 금지.
5. 시간은 인자 주입 우선. 여러 곳에서 가짜 시간이 필요할 때만 `Clock` 포트 도입.

## 6. 외부 통신(경계)

- Wayland 입력: `platform/wayland`(또는 `wayland.rs`)는 `AppCommand`만 발행하도록 수렴.
- IPC: 라인 프로토콜을 리소스 지향으로 점진 정리 가능(예: `drawer/state`, `apps/search?q=`).
- subprocess: `adapters/*`로 격리.
- 파일 저장: `StateStore/ConfigStore/DataStore` 포트로 수렴(필요 시).
- 환경 변수: composition root에서 수집/주입.

## 7. 점진 마이그레이션 순서(권장)

1. 문서 + 아키텍처 검사 스크립트(현재 단계)
2. apps 도메인: 포트/어댑터 추출 + 식별자/파서/IO 정리
3. config 통합(`schema_version`, 호환 유지)
4. 크로스 도메인 정리(저장 스냅샷화, wayland 직접 변경 제거)
5. IPC 리소스화(선택)
6. 나머지 도메인(ai/translate/kbd/theme) 순차 적용

## 8. 하지 말 것(안티패턴)

- 도메인마다 무조건 트레이트 만들기(구현 1개면 과함)
- DI 컨테이너/매크로 등록 남발
- DTO/매퍼 계층의 기계적 생성
- JSON 파일마다 Repository 계층 남발
- calloop 단일 루프와 충돌하는 async/tokio 도입
- 전면 재작성 빅뱅

## 9. 체크 스크립트

- 스크립트: `scripts/check-architecture.sh`
- 목적: “지금 당장 깨지기 쉬운 규칙”을 빠르게 탐지
- 주의: **기존 코드베이스 상태에 따라 실패할 수 있음**. 실패는 “리팩토링 해야 할 지점 목록”으로 해석한다.