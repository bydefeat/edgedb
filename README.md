# EdgeDB (independent Rust implementation)

**An independent, Rust-native database engine for strongly typed, connected application data, inspired by EdgeDB (Gel) and EdgeQL.**

> **Not the official EdgeDB/Gel.** This is an independent project, not affiliated with or endorsed by Gel Data Inc. (formerly EdgeDB Inc.), which owns the EdgeDB name. For the official database, see [geldata/gel](https://github.com/geldata/gel). The naming decision and its risks are recorded in [ADR 0004](docs/adr/0004-project-name.md).

## The problem

Applications work with typed objects and the relationships between them. Relational interfaces give them tables, foreign keys, joins and flat result rows instead. Each application then has to rebuild its object graph from those rows, by hand or through an ORM, and that adds another layer with its own semantics and performance traps.

[EdgeDB/Gel](https://github.com/geldata/gel) showed a better interface: a graph-relational data model and [EdgeQL](https://docs.geldata.com/reference/edgeql), a composable, strongly typed query language that returns nested objects. Gel compiles EdgeQL into PostgreSQL SQL and runs it on PostgreSQL.

## How this project differs from Gel

- **Native engine, no PostgreSQL.** Queries compile to in-memory Rust plans that run directly against the engine's own storage and transaction layer. No SQL is generated, and no external database runs underneath.
- **Rust from end to end.** The compiler, executor, storage, transactions, CLI and tooling are all written in Rust.
- **Independent reimplementation.** EdgeQL semantics are the reference. Gel's source is studied for behavior, not translated line by line. This is not a fork, an ORM or a SQL transpiler.
- **Compatibility is earned.** It is claimed one feature at a time, backed by conformance tests (see [docs/compatibility.md](docs/compatibility.md)).

## Status (verified 2026-12-20)

This is a **bootstrap prototype**. It is not suitable for storing data.

What works now: a small scalar EdgeQL subset runs end to end. Text is parsed into an AST with source spans, the compiler checks types and infers cardinality to produce a typed IR, and a native Rust executor evaluates the IR into typed result sets. Supported today: `int64`, `float64`, `str` and `bool` literals; arithmetic, `++`, comparison and boolean operators with Gel's precedence; set literals with Cartesian element-wise semantics; typed empty sets (`<int64>{}`); and structured errors with locations.

Not built yet: schemas, object types, links, shapes, `insert`/`filter`, persistence, transactions, a server or protocol. The schema-and-object example below is the **goal** of the next milestone. It does not run today:

```edgeql
select User { name, posts: { title } } filter .name = 'Bao';
```

## Quickstart

You need [rustup](https://rustup.rs). The pinned toolchain in `rust-toolchain.toml` is installed automatically.

```bash
cargo run --bin edgedb -- "select 1 + 2;"
```

```text
{3}
```

```bash
cargo run --bin edgedb -- "select {1, 2} + {10, 20}; select 7 // 2; select 1 / 2;"
```

```text
{11, 21, 12, 22}
{3}
{0.5}
```

Errors are typed and point at the source:

```bash
cargo run --bin edgedb -- "select 1 + 'a';"
```

```text
InvalidTypeError: operator '+' cannot be applied to operands of type 'std::int64' and 'std::str'
  --> 1:8
   | select 1 + 'a';
   |        ^^^^^^^
```

As a library (see [`crates/engine/examples/quickstart.rs`](crates/engine/examples/quickstart.rs)):

```rust
let results = edgedb_engine::run("select 1 + 2;")?;
assert_eq!(results[0].to_string(), "{3}");
```

```bash
cargo run -p edgedb-engine --example quickstart
cargo test --workspace
```

## Architecture

```text
query text -> edgeql (lexer, parser, AST) -> compiler (names, types, cardinality -> typed IR)
           -> engine (native executor) -> typed result sets
```

| Crate | Role |
| --- | --- |
| `crates/common` (`edgedb-common`) | Spans, diagnostics, scalar types, values, cardinality |
| `crates/edgeql` (`edgeql`) | Lexer, AST and parser for the supported subset |
| `crates/compiler` (`edgedb-compiler`) | Semantic compiler and typed IR |
| `crates/engine` (`edgedb-engine`) | Native executor and `run` facade |
| `crates/cli` (`edgedb-cli`, binary `edgedb`) | Command-line runner |

The target pipeline adds a planner, an optimizer, storage, MVCC, WAL and recovery. See [docs/architecture/overview.md](docs/architecture/overview.md), [EdgeQL semantics](docs/architecture/edgeql.md) and the [engine design](docs/architecture/engine.md).

## Roadmap

Milestones run from bootstrap (done) through the language core, semantic core, the first object/link vertical slice, persistence, transactions, the optimizer and the service layer. Each has its own exit criteria. See [docs/roadmap.md](docs/roadmap.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md), [docs/development.md](docs/development.md) (engineering rules, commands) and [SECURITY.md](SECURITY.md). Funding rationale: [docs/funding.md](docs/funding.md).

## Acknowledgments

This project draws on the public design and engineering work of EdgeDB/Gel ([source](https://github.com/geldata/gel), [EdgeQL reference](https://docs.geldata.com/reference/reference/edgeql)) and of the wider database community. It is not affiliated with or endorsed by Gel.

## License

Licensed under the [Apache License, Version 2.0](LICENSE). Unless you explicitly state otherwise, any contribution you intentionally submit for inclusion is licensed as above, without additional terms or conditions (Apache-2.0, section 5).
