# Development guide

This is the durable guide for human contributors and coding agents. Read it together with [README](../README.md), the [architecture docs](architecture/overview.md), the [ADRs](adr/) and the tests.

## Toolchain and commands

- Rust is pinned in `rust-toolchain.toml` (`1.97.1`, with rustfmt and clippy) and rustup installs it automatically. The workspace uses edition 2024 and resolver 3. No separate MSRV is declared: the pinned toolchain is the only supported compiler until the maintainer decides otherwise.
- Every crate is licensed `Apache-2.0` (workspace `license` field) and has `publish = false` until a project name is approved.
- Workspace lints: `unsafe_code = "forbid"`, `missing_debug_implementations = "warn"`, clippy `all`. CI turns every warning into an error.

Run these before finishing any change. CI (`.github/workflows/ci.yml`) runs the first four with `--locked`.

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo tree --workspace -e normal,build
```

The last command audits dependencies. It currently lists only workspace crates. Also run any feature-, platform-, conformance- or benchmark-specific tests your change affects.

## Non-negotiable constraints

- All first-party code is Rust in this Cargo workspace: compiler, server, execution, storage, index, transactions, recovery, CLI, SDK and tooling. Project automation goes in a Rust `xtask` when it is needed.
- PostgreSQL, SQLite, RocksDB, any other external database engine, SQL generation and database services are all excluded as runtime backends. So are Python, Cython, C, C++ and Zig components, and mandatory native third-party libraries. OS and system ABI calls and the Rust toolchain itself are fine.
- A third-party pure-Rust utility may be added only with a written justification and an Apache-2.0-compatible license (e.g. MIT, BSD, Apache-2.0), recorded in the PR and visible in `cargo tree`. The core engine is never outsourced to another database or query engine. Prefer the standard library.
- Configuration, Markdown, declarative schemas, EdgeQL fixtures and CI config are not counted as implementation code.
- Start with a single node and a single catalog (see [overview](architecture/overview.md#scope)).
- Semantic correctness, durability, security and reproducible performance come before feature count, lines of code or impressive demos.
- Never claim full EdgeQL compatibility, ACID, production readiness or superiority without evidence.

## Workflow

At the start of a task:

- Read this file, the relevant architecture doc, the ADRs and the tests. Check `git status` and preserve the user's changes.
- Identify the milestone ([roadmap](roadmap.md)), the actual scope, the invariants and the reference behavior. For any semantics change, cite the upstream docs, source or tests you checked (see [edgeql.md](architecture/edgeql.md#upstream-inspection-workflow)). If upstream is unreachable, say what could not be verified. Never invent sources or compatibility.
- Choose the smallest coherent change that has a testable acceptance criterion. **Ask the maintainer first** before irreversible format or protocol choices, broad refactors, new licensing constraints or changes to public language semantics.

While working:

- Implement real behavior. No fake success, hardcoded demo results, unnecessary stubs, silent fallbacks, blanket `allow` attributes or ignored failing tests.
- Keep language semantics, query optimization and physical storage separate. Prefer explicit types, small APIs, typed error propagation, clear ownership and deterministic behavior.
- Avoid needless dependencies and repo-wide formatting churn. Never commit secrets or send private source to external services without authorization. Do not install unrelated software, publish releases, push commits or change repository settings unless asked.
- Tests are evidence, not targets to weaken. Every fixed bug gets a regression test, and every invalid operation gets a negative test.
- Record consequential assumptions in focused ADRs, especially for the persistent format, transaction isolation, compiler IR and public protocol.
- Comments state invariants and reasons, not what the code already says. Diagnostics must be actionable and keep their source spans.
- Use `// shortcut: <limit>, <when to upgrade>` for any deliberate simplification.

When you report a finished task, list: what you implemented and the files changed; the references you consulted and any divergences; the commands you ran with their results; and the known limitations, any safety or durability implications, and the next step. Never report tests you did not run as passing. If a check is blocked, give the exact command you tried and the reason.

## Testing contract

| Area | Required coverage |
| --- | --- |
| Parser | Snapshots and error spans, malformed input, precedence, fuzzing |
| Compiler | Type errors, empty sets, scope and correlation, overloads, cardinality, multiplicity, nested shapes, mutation validation |
| Differential | Against pinned Gel for supported features. Distinguish unordered sets, scalar duplicates, ordered results and object identity; never compare serialized JSON order blindly |
| Storage | Property and model-based tests (B+tree, object/link operations, checksums, restart) |
| Transactions | Isolation histories, write conflicts, rollback, concurrent constraint enforcement |
| Recovery | Fault injection at write, flush, commit and checkpoint boundaries; replay with deterministic seeds |
| Service | Resource exhaustion, malformed protocol, authorization, cancellation, fuzzing, performance regressions |

Current tests: unit tests in each crate, `crates/engine/tests/smoke.rs` (end to end), and `crates/cli/tests/cli.rs` (binary).

## Decision status

- **Hard requirements:** an independent native engine, written in Rust, with a graph-relational model; EdgeQL-compatible semantics as the target; no PostgreSQL and no SQL translation.
- **Proposals needing validation (RFC plus maintainer approval):** the v7.1 conformance baseline, the exact crate split, page-based B+tree/WAL, the MVP isolation level, the on-disk format, the wire protocol and low-level performance work. (License decided: Apache-2.0.)
- Open maintainer decisions are tracked in [roadmap.md](roadmap.md#open-maintainer-decisions).

## AI assistance

AI tools may help with development, but the runtime must never depend on a proprietary AI service. Every change gets human review and passes the same quality gates. Use cheaper models or local tools for routine work, cap costs, and avoid unbounded agent loops or paid overages. Onboarding and builds must stay reproducible without AI credits.
