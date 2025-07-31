# Track 10 — Real-World Rust Systems Capstones

Five production-inspired systems projects built 100% from scratch with the Rust standard library to synthesize ownership, I/O, networking, concurrency, protocols, and compiler design.

| Capstone | Architecture & Concepts | Run Tests |
| --- | --- | --- |
| [`minigrep-cli/`](minigrep-cli/) | Streaming `BufRead` search, CLI flag parser (`-i`, `-v`, `-n`, `-c`), exit codes | `cargo test -p minigrep-cli` |
| [`kv-lsm-store/`](kv-lsm-store/) | Bitcask-style append-only WAL, in-memory byte-offset index, crash replay, atomic log compaction | `cargo test -p kv-lsm-store` |
| [`multithreaded-http/`](multithreaded-http/) | `TcpListener` HTTP/1.1 parser, method/path router, worker pool, `AtomicBool` graceful shutdown | `cargo test -p multithreaded-http` |
| [`mini-redis/`](mini-redis/) | RESP2 wire codec, concurrent `Arc<RwLock<HashMap>>`, `PING`/`SET`/`GET`/`DEL`/`INCR`/`EXISTS`, lazy `EX`/`PX` TTL | `cargo test -p mini-redis` |
| [`bytecode-vm/`](bytecode-vm/) | Lexer -> Pratt precedence parser -> AST -> RPN Bytecode Compiler -> Stack Virtual Machine | `cargo test -p bytecode-vm` |
