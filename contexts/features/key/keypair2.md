# `keypair new` 명령어 구현 계획 (2단계)

## 목표

`keypair new` 명령어를 실행했을 때, 생성된 키페어를 콘솔에 출력하는 대신 지정된 디렉터리에 `.json` 파일로 저장한다. 이 경로는 최상위 `--home` 옵션의 영향을 받는다.

## 작업 순서

1.  **의존성 추가 (`Cargo.toml`)**
    *   `serde_json`: 키페어 데이터를 JSON 형식으로 직렬화(serialize)하기 위해 사용한다.
    *   `dirs`: 홈 디렉터리 경로를 안정적으로 가져오기 위해 사용한다.

2.  **키페어 저장 구조체 정의 (`src/cli/keypair.rs`)**
    *   `serde::{Serialize, Deserialize}`를 `derive`하는 `KeypairFile` 구조체를 정의한다.
    *   구조체에는 개인키(private key)와 주소(address)를 문자열 형태로 저장할 필드를 포함한다.

3.  **홈 디렉터리 경로 전달 및 파일 저장 로직 수정 (`src/main.rs` -> `src/cli/keypair.rs`)**
    *   `main` 함수에서 파싱된 `Cli` 구조체로부터 `--home` 옵션으로 지정된 경로 값을 추출한다.
    *   `handle_keypair_command` 함수를 호출할 때, 이 `home` 경로를 인자로 추가하여 전달한다. (`handle_keypair_command(keypair_command, home_path).await?;`)
    *   `handle_keypair_command` 함수의 시그니처를 변경하여 `home_path: PathBuf` 인자를 받도록 한다.
    *   파일 저장 경로를 결정하는 로직을, 인자로 전달받은 `home_path`를 사용하여 구성하도록 수정한다. 구체적으로는 `home_path`에 `.my-cli-tool` 디렉토리를 추가하고 `keypair.json` 파일을 생성한다. (기존 `dirs::home_dir()` 호출 및 `--path` 옵션 관련 로직을 대체)

4.  **콘솔 출력 변경**
    *   기존의 개인키와 주소를 직접 출력하는 코드를 제거한다.
    *   대신 파일이 성공적으로 저장되었다는 확인 메시지를 출력한다. (예: "Keypair saved to ...")
