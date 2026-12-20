# Native engine design (proposal)

Status: **proposed design**. None of it is implemented yet, except the reference expression evaluator in `crates/engine`. Consequential choices, such as the disk format, isolation level and protocol, need an ADR and maintainer approval before implementation.

## Query compilation and execution

- Use arenas or stable IDs for AST and IR where they help. Errors are structured and carry spans. Tests cover name resolution, paths, scopes, and type, cardinality, multiplicity and volatility inference.
- Correlation is explicit in the logical plan. Optimization must preserve object identity, multiplicity, ordering (only where guaranteed), empty sets and nested shape semantics.
- Initial operators: scan, filter, projection, traversal, shape, insert/update/delete, limit/sort, aggregate. Add joins and grouping when required. Index scans are used only when a suitable index exists and cost and semantics allow it.
- Start with a simple, correct executor and keep it as the **reference oracle**. Introduce batch, vectorized or parallel operators only after benchmarks justify them. Avoid eager materialization of all intermediates, uncontrolled Cartesian products and per-object N+1 I/O.
- Cache prepared plans keyed on the normalized query, parameter types, schema/catalog version and the relevant session/policy context. Invalidate safely on schema change. Permissions are enforced at execution time as well.
- Plans must be explainable (EXPLAIN now, ANALYZE-style instrumentation later).

## Object and link storage

- Logical object identity is stable and independent of physical location. The model covers objects, scalar properties, link records and optional link properties, with directional link indexes and reverse traversal.
- Initial candidate: versioned, page-based storage with heap/slotted pages, B+tree indexes, a buffer manager and a WAL. Before the durable format is fixed, an RFC must compare it against copy-on-write designs (e.g. [redb](https://github.com/cberner/redb)).
- Binary formats are explicit: version, byte order, sizes, checksums, page identifiers and corruption handling. **Never persist Rust's native struct layout by accident.**

## Transactions, durability and recovery

- Define MVCC visibility, the isolation level and conflict semantics before implementing concurrent writers. Snapshot isolation alone does not guarantee serializability.
- Invariants: the WAL is written before the data; a commit is acknowledged only once durable; checkpoints are ordered; recovery is idempotent; catalog, index and object changes are atomic; rollback works. Specify fsync/flush assumptions and test every crash point. Never silently trade acknowledged durability for speed.
- Uniqueness, referential integrity and link-deletion semantics hold across concurrent transactions. Obsolete versions are reclaimed only when no active snapshot needs them.
- Memory is bounded. The engine supports cancellation, has a spill/backpressure strategy and resource limits, and reports disk-full and corruption as structured errors. **Untrusted input must never panic the server.** The bootstrap already enforces this for parsing (a nesting-depth limit) and evaluation (`MAX_SET_LEN`).
- No production durability claims until fault-injection and recovery tests pass. Backups and format upgrades must be designed and exercised before any production use.

## Performance

- Focus first on OLTP: nested typed reads, link traversals, mixed reads and writes, bulk operations. Do not optimize for arbitrary analytics at the expense of the core model.
- Measure throughput, p50/p95/p99 latency, CPU, peak RSS, I/O amplification, compile time, and cold- versus warm-cache behavior. Every report states the hardware, toolchain, dataset, concurrency, durability and isolation settings.
- Profile before tuning: memory layout, allocations, batching, SIMD where justified, index locality, group commit, bounded concurrency. Write safe Rust first. Any `unsafe` (currently `forbid`den workspace-wide) is isolated, documents its exact safety invariants and has tests.
- Never claim that the choice of language, or a benchmark with mismatched durability or semantics, proves a general performance win. Where possible, use comparable Gel/PostgreSQL workloads as baselines. Those instances are test infrastructure only.

## Secondary references (study only, not dependencies)

[PostgreSQL](https://github.com/postgres/postgres) (visibility, WAL, recovery, locking, indexes), [redb](https://github.com/cberner/redb) (copy-on-write B+trees), [DataFusion](https://github.com/apache/datafusion) (logical and physical plans), [DuckDB](https://github.com/duckdb/duckdb) (vectorized operators), [TigerBeetle](https://github.com/tigerbeetle/tigerbeetle) (deterministic simulation), [ClickHouse](https://github.com/ClickHouse/ClickHouse) (batch execution), [Rust reference](https://doc.rust-lang.org/reference/), [Rustonomicon](https://doc.rust-lang.org/nomicon/).
