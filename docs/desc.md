# 코드 설명 (desc.md)

이 문서는 현재 프로젝트에 들어있는 코드의 구조와 동작을 자세히 설명한다.

## 1) 전체 구조
- `src/main.rs`: 현재는 `"Hello, world!"`만 출력하는 기본 엔트리 포인트.
- `src/lib.rs`: 라이브러리 엔트리 포인트로 `resp` 모듈을 공개한다.
- `src/resp.rs`: RESP( Redis Serialization Protocol ) 파서/인코더와 테스트가 들어있다.

## 2) RESP 모듈 개요 (`src/resp.rs`)
RESP는 Redis가 사용하는 텍스트 기반 프로토콜이다. 이 모듈은
1) 바이트 입력을 RESP 프레임으로 파싱하고,
2) RESP 값을 바이트로 인코딩한다.

### 2.1 핵심 타입
#### `RespValue`
RESP 값의 표현형이다.
- `SimpleString(String)` : `+OK\r\n` 형태.
- `Error(String)` : `-ERR ...\r\n` 형태.
- `Integer(i64)` : `:123\r\n` 형태.
- `BulkString(Option<Vec<u8>>)` : `$<len>\r\n<data>\r\n` 형태. `None`은 NULL bulk string(`$-1\r\n`).
- `Array(Option<Vec<RespValue>>)` : `*<len>\r\n` 뒤에 프레임들이 이어진다. `None`은 NULL array(`*-1\r\n`).

#### `RespError`
파싱 실패를 표현한다.
- `Incomplete` : 입력이 끝까지 오지 않아서 파싱 불가한 상태.
- `Invalid(String)` : 형식 오류나 잘못된 값으로 파싱 불가.

### 2.2 외부에서 사용하는 함수
#### `parse_frame(input: &[u8]) -> Result<(RespValue, usize), RespError>`
입력 바이트에서 RESP 프레임 하나를 파싱한다.
- 반환값은 `(값, 소비한 바이트 수)`이다.
- 완전한 프레임이 없으면 `RespError::Incomplete`.
- 형식 오류면 `RespError::Invalid`.
- `input[0]`의 타입 바이트(`+`, `-`, `:`, `$`, `*`)를 기준으로 분기한다.

#### `encode_frame(value: &RespValue) -> Vec<u8>`
RESP 값을 바이트로 인코딩한다.
- 내부적으로 `write_frame`를 통해 바이트를 누적한다.

### 2.3 내부 파서 흐름
#### `parse_simple_string` / `parse_error`
- `parse_line`으로 `\r\n`까지의 텍스트를 읽고 UTF-8로 변환한다.
- 각각 `SimpleString`, `Error`로 만든다.

#### `parse_integer`
- `parse_int_line`으로 숫자 문자열을 읽고 `i64`로 파싱한다.

#### `parse_bulk_string`
- 먼저 길이를 읽는다.
- 길이가 `-1`이면 NULL bulk string.
- 길이가 0 이상이면 그 길이만큼 데이터 + `\r\n`을 읽는다.
- 끝에 `\r\n`이 없으면 `Invalid`.
- 데이터가 모자라면 `Incomplete`.

#### `parse_array`
- 먼저 배열 길이를 읽는다.
- 길이가 `-1`이면 NULL array.
- 그렇지 않으면 그 개수만큼 `parse_frame`을 연속으로 호출한다.
- 하위 프레임이 `Incomplete`이면 전체도 `Incomplete`로 처리된다.

#### `parse_line`
- `start`부터 `\r\n`을 찾는다.
- 찾으면 그 구간 슬라이스와 다음 인덱스를 반환한다.
- 끝까지 못 찾으면 `Incomplete`.

#### `parse_int_line`
- `parse_line` 결과를 UTF-8로 변환 후 `i64`로 파싱한다.

#### `to_utf8`
- RESP 텍스트 영역은 UTF-8로 가정한다.
- 변환 실패 시 `Invalid`.

### 2.4 인코딩 흐름 (`write_frame`)
`RespValue` 타입에 따라 아래 규칙대로 바이트를 작성한다.
- `SimpleString`: `+` + string + `\r\n`
- `Error`: `-` + string + `\r\n`
- `Integer`: `:` + 숫자 문자열 + `\r\n`
- `BulkString(Some)`: `$<len>\r\n` + data + `\r\n`
- `BulkString(None)`: `$-1\r\n`
- `Array(Some)`: `*<len>\r\n` + 각 요소의 인코딩
- `Array(None)`: `*-1\r\n`

## 3) 테스트 구성 (TDD 스타일)
테스트는 `src/resp.rs` 파일 하단의 `#[cfg(test)] mod tests`에 있다.
이 패턴은 Rust에서 일반적인 유닛 테스트 방식이다.

### 3.1 주요 테스트 항목
- Simple String 파싱 (`+OK\r\n`)
- Integer 파싱 (`:42\r\n`)
- Bulk String 파싱 (`$6\r\nfoobar\r\n`)
- Null Bulk String 파싱 (`$-1\r\n`)
- Array 파싱 (Bulk String 2개)
- Incomplete 입력 처리
- Simple String 인코딩
- Array 인코딩

이 테스트들을 기반으로 RESP 파서/인코더의 핵심 동작을 검증한다.

## 4) 다음 단계 확장 아이디어
- 명령 디스패치(예: `PING`, `GET`, `SET`)와 데이터 저장소 연결.
- 네트워크 서버(TCP)에서 `parse_frame`으로 요청 처리.
- 통합 테스트에서 실제 `redis-cli` 요청 검증.
