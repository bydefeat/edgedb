# ADR 0002: Bootstrap workspace layout and toolchain

- Status: Accepted for the bootstrap phase. Revisit at milestone 4.

## Decision

- Five crates: `common` (spans, diagnostics, types, values, cardinality), `edgeql` (lexer, AST, parser), `compiler` (semantic compiler and IR), `engine` (executor and `run` facade), and `cli`. The finer target split in [overview.md](../architecture/overview.md) is a destination. New crates are created only when a real boundary is needed.
- For now the IR lives in `edgedb_compiler::ir`, and it reuses the AST's operator enums. It will move into its own crate when the planner needs to depend on IR without depending on the compiler.
- The executor evaluates IR directly. A plan layer will be added once there are operators to plan: scans, traversal, shapes.
- The toolchain is pinned to Rust `1.97.1` (the current stable at bootstrap), using edition 2024. No separate MSRV is declared.
- Every crate has `publish = false`, and crates carry the project name (see [ADR 0004](0004-project-name.md)). The license is Apache-2.0 (see [ADR 0003](0003-apache-2-license.md)).
- There are zero third-party dependencies, and `unsafe` is forbidden workspace-wide.

## Open proposals (not decided)

The page-based B+tree/WAL design versus copy-on-write, the MVP isolation level, the on-disk format, and the wire protocol. Each needs its own RFC or ADR and maintainer approval.
