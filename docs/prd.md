# PRD: Rust 고성능 Redis 클론

## 1) 배경 및 목적
- Rust로 시스템 프로그래밍을 학습하면서 Redis 핵심 기능을 단계적으로 구현한다.
- 성능/완전 호환보다 원리 이해와 코드 가독성을 우선한다.
- 네트워크 I/O, 이벤트 루프, 동시성, 메모리 관리, 영속화 같은 주제를 작은 단계로 익힌다.

## 2) 목표 (Goals)
- Redis RESP 프로토콜 호환 서버 구현 (TCP 기반).
- 핵심 명령어부터 시작해 점진적으로 확장.
- 멀티스레드 처리와 성능 최적화는 후반 단계에서 적용.
- 학습 목적에 맞는 코드 구조화 및 모듈화.

## 3) 비목표 (Non-Goals)
- Redis Cluster, Sentinel, Lua 스크립팅, 모듈 시스템은 초기 범위에서 제외.
- Redis의 모든 명령어/옵션 완전 호환은 목표가 아님.
- 고성능 튜닝은 초기에는 목표가 아님.
- 보안(ACL/TLS) 기능은 후순위로 둠.

## 4) 대상 사용자
- Rust로 시스템 프로그래밍을 학습하려는 개발자.
- Redis 내부 동작을 이해하고 싶은 개발자.

## 5) 성공 지표 (Success Metrics)
- `PING`, `GET/SET`, `DEL`, `EXISTS`, `INCR` 정상 동작.
- TTL/만료 동작 검증 (테스트 통과).
- AOF 복구 시 데이터 정합성 유지.
- AOF 복구 시 데이터 정합성 유지.
- 멀티스레드 전환 시 기능 회귀 없는 상태 유지.

## 6) 범위 (Scope)
### 6.1 필수 기능
- RESP 파서 및 인코더 구현.
- TCP 서버/클라이언트 연결 관리.
- 키-값 저장소(String)와 기본 명령어.
- 만료(Expiration) 기본 동작.
- 영속화: AOF 기본 기능.

### 6.2 선택 기능
- 추가 자료구조(Hash/List/Set/ZSet).
- RDB 스냅샷.
- 파이프라이닝 지원.
- pub/sub 기본 기능.
- 간단한 트랜잭션 (MULTI/EXEC).
- 복제: master-replica 기본 흐름.

## 7) 기능 요구사항 (Functional Requirements)
### 7.1 프로토콜 및 네트워크
- RESP2 기본 타입 지원: Simple String, Error, Integer, Bulk String, Array.
- 파이프라이닝 요청 처리.
- 연결당 읽기 버퍼/쓰기 버퍼 관리.
- 최대 연결 수 제한 및 idle timeout.

### 7.2 데이터 타입 및 명령어
- Phase 1 (필수):
  - String: `GET`, `SET`, `DEL`, `EXISTS`, `INCR`
  - Key 관리: `EXPIRE`, `TTL`, `PERSIST`, `TYPE`
- Phase 2 (선택):
  - Hash: `HSET`, `HGET`, `HDEL`, `HGETALL`
  - List: `LPUSH`, `RPUSH`, `LPOP`, `RPOP`, `LLEN`
  - Set: `SADD`, `SREM`, `SMEMBERS`, `SISMEMBER`
  - ZSet: `ZADD`, `ZRANGE`, `ZREM`, `ZSCORE`

### 7.3 만료 및 삭제
- TTL 기반 만료 처리 (lazy 우선).
- Eviction 정책은 후반 단계에서 도입.

### 7.4 영속화
- AOF: append-only 기록 (rewrite는 후반 단계).
- AOF fsync 정책 기본값: `everysec` 권장 (옵션: `always`, `no`).
- 부팅 시 AOF 로드 우선.

### 7.5 복제
- 후반 단계에서 구현.

### 7.6 모니터링/관리
- `INFO`, `DBSIZE`, `PING`, `ECHO` 지원.
- 간단한 통계(connected_clients, ops/sec, memory_usage).

## 8) 비기능 요구사항 (Non-Functional Requirements)
### 8.1 성능
- 초기에는 단순하고 이해하기 쉬운 구조를 우선.
- 멀티스레드와 최적화는 후반 단계에서 적용.

### 8.2 안정성
- 크래시 복구 시 데이터 손실 최소화 (AOF fsync 정책 선택 가능).
- 잘못된 프로토콜 입력에 대한 안전한 에러 처리.

### 8.3 확장성
- 모듈별 분리로 기능 추가 용이.
- 데이터 타입 추가가 쉬운 명령 디스패치 구조.

### 8.4 이식성
- Linux/macOS 우선 지원.
- Windows는 best-effort.

## 9) 아키텍처 개요
### 9.1 시스템 구성
- Network Layer: TCP listener, connection manager.
- Protocol Layer: RESP parser/encoder.
- Command Layer: command dispatch + execution.
- Storage Engine: in-memory 구조 + eviction + expiration.
- Persistence Layer: RDB/AOF.
- Replication Layer: master/replica sync.

### 9.2 동시성 모델
- 1단계: 단일 스레드 이벤트 루프 + 비동기 I/O로 동작.
- 2단계: sharded 구조로 멀티스레드 처리 (샤드별 락 또는 actor 모델).

### 9.3 데이터 구조
- String: Bytes/Vec<u8> 기반.
- Hash/Set: HashMap/HashSet.
- List: VecDeque.
- ZSet: BTree 기반.
- Eviction: LRU/LFU metadata 유지.

## 10) 기술 선택
- Rust stable 최신 버전.
- Async runtime: Tokio 우선, 필요 시 Mio 전환 가능.
- Serialization: 자체 RESP 구현.
- 벤치마크: `redis-benchmark` 호환.

## 11) 데이터 저장 형식
- RDB: 간단한 바이너리 포맷 정의 (버전, key/value, expiry).
- AOF: RESP 명령 기록 (리플레이 가능).

## 12) 테스트 전략
- TDD 적용: 테스트 우선(RED-GREEN-REFACTOR)으로 기능 추가.
- 단위 테스트: parser, command, data structure.
- 통합 테스트: 서버 실행 후 redis-cli 호환 테스트.
- 부하 테스트: `redis-benchmark`로 throughput/latency 측정.
- 복구 테스트: 장애 후 AOF/RDB 복구 시나리오.

## 13) 마일스톤
1. RESP 파서/인코더 + 단위 테스트 완료.
2. 인메모리 String 저장소 + 기본 명령어 + 단위 테스트.
3. TCP 서버 MVP + 통합 테스트 (PING/GET/SET).
4. TTL/만료 기능 + 테스트.
5. AOF 영속화 + 복구 테스트.
6. (선택) 자료구조 확장 + (선택) 멀티스레드 샤딩.

## 14) 리스크 및 대응
- 초기 범위 확장으로 인한 복잡도 증가: 단계별 기능 추가로 제어.
- 데이터 정합성: 복구 테스트 자동화.
- 멀티스레드 전환 시 버그: 샤딩 단위 테스트 강화.

## 15) 오픈 질문
- 멀티스레드 전환 시점은 언제가 적절한가?
- 샤드 수/파티셔닝 전략은 어떻게 결정할까?
