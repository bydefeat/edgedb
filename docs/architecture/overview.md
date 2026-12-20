# Architecture overview

The **database frontend** understands queries: protocol handling, parsing and semantic compilation. The **database backend** executes them natively and handles transactions and physical persistence. Planning and optimization connect the two. These are internal subsystems of one database, not a web frontend and backend.

## Target pipeline

```text
Client / CLI / SDK
    -> Server / Session / Protocol
    -> Parse -> AST -> Semantic compilation -> Typed IR
    -> Logical plan -> Rewrite / cost optimizer -> Physical plan
    -> Native executor -> Transaction-aware object/link access
    -> MVCC / indexes / buffer pool / WAL / recovery
    -> Durable on-disk pages

Catalog / schema / types feed compilation, planning and execution.
Typed results and structured errors return in the opposite direction.
```

Queries compile to in-memory Rust plans that native operators execute. The engine never generates per-query Rust source, executables or SQL. A VM or JIT would require an RFC backed by benchmarks.

**Hard boundary:** PostgreSQL, SQLite, RocksDB and every other external database engine are excluded as runtime backends, and so is SQL generation. Gel may serve as an optional, isolated conformance oracle during development (see [edgeql.md](edgeql.md)). It is never a runtime dependency or a fallback.

## Current workspace (bootstrap)

```text
edgedb-cli ──> edgedb-engine ──> edgedb-compiler ──> edgeql ──> edgedb-common
                    │                    └──────────────────> edgedb-common
                    ├──> edgeql
                    └──> edgedb-common
```

| Crate | Contents | May depend on |
| --- | --- | --- |
| `edgedb-common` | `Span`, `Diagnostic`/`ErrorKind`, `ScalarType`, `Value`, `Cardinality` | std only |
| `edgeql` | `lexer`, `ast`, `parser` (precedence climbing, depth-limited) | `edgedb-common` |
| `edgedb-compiler` | `compile()` (name/operator resolution, implicit casts, type and cardinality inference) and `ir` | `edgedb-common`, `edgeql` |
| `edgedb-engine` | `execute()` over IR, the `run()` facade, resource limits | `edgedb-common`, `edgeql`, `edgedb-compiler` |
| `edgedb-cli` | Argument/stdin runner (binary `edgedb`) | `edgedb-engine` |

There are no third-party dependencies (`cargo tree --workspace -e normal,build` lists only workspace crates). The scalar subset needs no planner or storage yet, so the executor evaluates IR directly. A plan layer and a storage interface will be added when the object/link slice needs them. See [roadmap](../roadmap.md).

## Dependency rules

- Avoid cyclic crate dependencies. Every dependency between subsystems must point in one direction.
- AST, IR and plan representations must not depend on the server or on the disk layout.
- The compiler consumes an **immutable catalog snapshot** and returns typed IR plus result descriptors. It never sees uncommitted state. The bootstrap subset has no catalog yet.
- The planner consumes IR and statistics. The executor depends on plans and on storage *interfaces*, not on storage implementations.
- The `engine` crate composes the implementations. Catalog persistence sits below the catalog interface.
- Raw pointers never cross subsystem boundaries.
- Start with modules. Split a module into its own crate only when a real boundary is needed, and never scaffold empty crates.

## Target workspace (destination, not a mandate)

```text
crates/
  common/  types/  catalog/  schema/
  edgeql-ast/  edgeql-lexer/  edgeql-parser/  edgeql-ir/  edgeql-compiler/  edgeql-stdlib/  edgeql/
  plan/  planner/  optimizer/  executor/
  storage-api/  storage/  buffer/  index/  wal/  transaction/  recovery/  migration/
  engine/  protocol/  server/  auth/  client/  cli/
tests/    # conformance, integration, crash, concurrency
benches/  fuzz/  docs/  xtask/   # xtask: Rust-only project automation
```

## Scope

The engine starts as a single node with one authoritative catalog. Distributed consensus, sharding, replication, GraphQL/SQL adapters, a web UI and cloud services each need a later RFC. None of them is a prerequisite for the core.
