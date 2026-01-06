# Redis Clone in Rust (Learning-First)

A small, learning-focused Redis clone written in Rust. The goal is to build core concepts step-by-step and keep the code easy to understand.

## Status / TODO
- [x] RESP frame parser + encoder with unit tests (`src/resp.rs`)
- [ ] In-memory String store + basic commands: `PING`, `GET`, `SET`, `DEL`, `EXISTS`, `INCR`
- [ ] TCP server MVP: accept connections, parse RESP, return responses
- [ ] TTL/expiration (lazy) + tests
- [ ] AOF persistence (append + replay) + tests
- [ ] (Optional) Extra data types: Hash/List/Set/ZSet (ZSet uses BTree)
- [ ] (Optional) Multi-threaded sharding
- [ ] (Optional) RDB snapshot + basic replication

## How to Run Tests
```bash
cargo test
```

## Docs
- Product requirements: `prd.md`
- Code walkthrough: `desc.md`
