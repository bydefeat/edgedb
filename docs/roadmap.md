# Roadmap

Every milestone must build and pass its tests. Do not implement all subsystems at once. Lines of code are never an acceptance criterion.

| # | Milestone | Depends on | Exit criteria | Status |
| --- | --- | --- | --- | --- |
| 1 | **Bootstrap** | none | Workspace builds; design docs cover the data model, compatibility baseline and dependency boundaries; reproducible tests and CI; scalar `select` runs end to end natively | **Done 2026-12-20** (local checks pass; CI runs on GitHub) |
| 2 | **Language core** | 1 | Lexer, parser and AST with spans; SDL subset; invalid-input diagnostics; parser and grammar fixtures pass | Started (scalar expressions only) |
| 3 | **Semantic core** | 2 | Typed catalog, name resolution, scoped and correlated IR, cardinality checks; positive and negative conformance tests | Started (scalar types and cardinality only) |
| 4 | **First vertical slice** | 3 | In-memory engine supports schema, `insert`, `select`/`filter`, basic object/link traversal and nested shapes; CLI or library demo runs end to end, with no mocked paths | Next |
| 5 | **Persistence** | 4 | Validated disk format; persistent object, link and index access; a clean restart preserves data. A single-writer transactional baseline may come before concurrent MVCC | Planned |
| 6 | **Transactions and failure handling** | 5 | Atomic mutations, constraints, isolation, rollback, durable commit, WAL and recovery, corruption checks, concurrency and deterministic crash tests. No feature flags that silently weaken guarantees | Planned |
| 7 | **Planner and optimizer** | 4 (6 for cost on disk) | Semantics-preserving rewrites, statistics, index selection, plan caching, a benchmark suite; the reference executor stays the oracle | Planned |
| 8 | **Expand language** | 3, 4 | Functions, casts, inheritance, link properties, scope/correlation edge cases, grouping, migrations, access policies, tracked in an upstream-behavior matrix | Planned |
| 9 | **Service layer** | 6 | Network protocol, authentication, sessions, Rust SDK, CLI, wire descriptors, safe defaults, limits, observability. Insecure services are never bound publicly | Planned |
| 10 | **Release hardening** | all | Fuzzing, model-based transaction tests, crash recovery, backup and restore, compatibility and performance evidence, docs, release artifacts | Planned |

## Next concrete task (milestone 4)

Build an in-memory schema plus object/link slice for the README example:

1. A minimal SDL subset (`module default { type T { required p: str; multi l: U; } }`) parsed into the AST.
2. An immutable catalog snapshot that the compiler consumes, with object types, scalar properties and links.
3. Paths (`User.name`, `.name` inside `filter`), shapes `{ name, posts: { title } }`, `insert`, and `filter`, all with path-scope and cardinality inference that follows the [evaluation algorithm](https://docs.geldata.com/reference/reference/edgeql/eval).
4. A `storage-api` trait with an in-memory implementation (object IDs independent of location, forward link index), and an executor that produces nested typed results.
5. Acceptance: the README query returns nested results in one `edgedb_engine::run` call, with tests for empty links, duplicate links, missing types and wrong-cardinality `required` properties.

## Known gaps

- No schema, objects, links, shapes, DML, functions, parameters or general casts.
- `str` ordering comparisons and the bare `{}` empty set are not supported (see [compatibility](compatibility.md)).
- No parser fuzzing or property tests yet; no differential runs against Gel.
- No storage, transactions, durability, server, protocol or benchmarks.

## Open maintainer decisions

- **Project name.** Decided 2026-12-20: EdgeDB, with packages `edgedb-common`, `edgeql`, `edgedb-compiler`, `edgedb-engine` and `edgedb-cli` (binary `edgedb`). The maintainer chose this knowing the trademark risk recorded in [ADR 0004](adr/0004-project-name.md). Keep `publish = false`, and get legal advice before creating a public repository, publishing crates or applying for funding.
- **License.** Decided 2026-12-20: Apache-2.0 (`LICENSE`, `license = "Apache-2.0"` in every crate). No `NOTICE` file yet, because no third-party source has been copied. Add one if upstream code is ever adapted.
- **Version control.** Decided 2026-12-20: git, public repository <https://github.com/bydefeat/edgedb>, default branch `main`.
- **Baseline.** Confirm Gel v7.1 (`e0ef1b92dec1910bb40585c7a818944c4717ec29`) or choose another.
- Proposals that still need RFCs: the exact crate split, page-based B+tree/WAL versus copy-on-write, the MVP isolation level, the on-disk format, the wire protocol, and low-level optimizations.

## Evidence ledger

| Date | Commit/tag | Milestone | Evidence |
| --- | --- | --- | --- |
| 2026-12-20 | initial commit | 1 | `cargo fmt --check`, `check`, `clippy -D warnings` and `test --workspace` (23 tests) pass locally with Rust 1.97.1 on aarch64-apple-darwin; `cargo run -p cli -- "select 1 + 2;"` prints `{3}` (now `cargo run --bin edgedb`) |
