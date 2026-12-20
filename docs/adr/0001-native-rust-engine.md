# ADR 0001: Native Rust engine with no SQL backend

- Status: Accepted (hard requirement set by the maintainer at bootstrap, 2026-12-20)

## Context

Gel implements EdgeQL by compiling it to PostgreSQL SQL. This project aims to explore a database whose own engine understands objects and links natively, from compilation down to storage.

## Decision

- All first-party components are written in Rust and live in one Cargo workspace.
- EdgeQL compiles to typed IR and then to in-memory plans, which native Rust operators execute against the project's own storage and transaction layer.
- PostgreSQL, SQLite, RocksDB and other database engines are never runtime backends, and the engine never generates SQL. Gel may be used only as an isolated development conformance oracle.
- EdgeQL semantics are the compatibility target, with Gel v7.1 as the initial reference baseline (still a proposal, see [roadmap](../roadmap.md#open-maintainer-decisions)).

## Consequences

The project must build the parser, compiler, executor, storage, MVCC, WAL and recovery itself. Compatibility has to be earned and documented feature by feature. Third-party crates are limited to justified pure-Rust utilities.
