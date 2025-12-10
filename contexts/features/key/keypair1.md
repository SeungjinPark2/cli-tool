# `keypair new` 명령어 구현 계획

## 1단계: 콘솔 출력

### 목표

`keypair new` 명령어를 실행하면 새로운 키페어(개인키, 주소)를 생성하고, 그 결과를 콘솔에 출력한다. 파일 저장은 이 단계에서 구현하지 않는다.

### 작업 순서

1.  **의존성 추가 (`Cargo.toml`)**

    - `alloy`: 이더리움 키페어 생성 및 주소 파생을 위해 사용한다.
    - `clap`: `keypair new`와 같은 CLI 명령어를 파싱하기 위해 `derive` feature와 함께 사용한다.
    - `tokio`: `main` 함수를 비동기로 실행하기 위해 `full` feature와 함께 사용한다.
    - `anyhow`: 간결한 오류 처리를 위해 사용한다.

2.  **CLI 명령어 구조 정의 (`src/main.rs`)**

    - `clap`의 `derive` 매크로를 사용하여 최상위 `Cli` 구조체와 하위 명령어를 처리할 `Commands` 열거형(enum)을 정의한다.
    - `Commands` 열거형에는 `Keypair { command: KeypairSubcommand }` 와 같은 형태로 `keypair` 명령어를 추가한다.
    - `KeypairSubcommand` 열거형을 만들어 `New` 와 같은 하위 명령어를 정의한다.

3-1. **모듈화 (`src/cli/keypair.rs`)** - `keypair` 명령어 관련 로직을 `src/cli/keypair.rs` 파일로 분리한다. - `KeypairCommand` 구조체와 `KeypairSubcommand` 열거형을 해당 파일로 옮기고 `pub` 키워드를 붙인다. - `handle_keypair_command` 함수를 정의하여 `keypair` 하위 명령어를 처리하도록 한다. - `src/main.rs`에서는 `cli` 모듈을 선언하고, `handle_keypair_command` 함수를 호출하도록 변경한다.

3.  **키페어 생성 로직 구현 (`src/cli/keypair.rs`)**

    - `main` 함수를 `#[tokio::main]` 어트리뷰트를 붙여 비동기 함수로 변경한다.
    - `clap`으로 파싱된 명령어 중 `keypair new` 가 일치하는 경우를 처리하는 로직을 작성한다.
    - `alloy` 라이브러리의 `LocalWallet::new(&mut rand::thread_rng())` 를 사용하여 새로운 월렛 인스턴스를 생성한다.

4.  **콘솔 출력**
    - 생성된 월렛 인스턴스에서 개인키와 주소를 각각의 메서드로 추출한다.
    - `println!` 매크로를 사용하여 "Private Key: ..." 와 "Address: ..." 형식으로 콘솔에 명확하게 출력한다.
