# EdgeQL semantics and frontend

Compatibility with EdgeQL is a matter of **semantics, not only syntax**. The project starts with a documented subset and adds capabilities one at a time, each with conformance tests, tracking differences in [compatibility.md](../compatibility.md). New syntax must never be invented silently. A public language compatibility policy must exist before any compatibility is advertised.

## Reference baseline

- **Baseline:** Gel `v7.1`, tag object `2b0cc5bbc49f22613fc6240fd902f7490934980b`, commit **`e0ef1b92dec1910bb40585c7a818944c4717ec29`** (verified with `git ls-remote` on 2026-12-20). This is a reproducible reference point, not a promise to implement every v7.1 feature. The maintainer may approve a different baseline later.
- Every compatibility report records the baseline commit it was checked against.

Primary sources:

- [Gel repository](https://github.com/geldata/gel) (formerly `edgedb/edgedb`), [v7.1 source](https://github.com/geldata/gel/tree/v7.1)
- [EdgeQL overview](https://docs.geldata.com/reference/edgeql), [language reference](https://docs.geldata.com/reference/reference/edgeql)
- [Evaluation algorithm](https://docs.geldata.com/reference/reference/edgeql/eval): the normative starting point for path correlation and nested evaluation
- [Cardinality](https://docs.geldata.com/reference/reference/edgeql/cardinality), [Sets](https://docs.geldata.com/reference/edgeql/sets), [Schema and reference index](https://docs.geldata.com/reference)
- [Gel 1.0: rationale and architecture](https://www.geldata.com/blog/edgedb-1-0), [Compiling EdgeQL (slides)](https://www.slideshare.net/slideshow/compiling-edgeql-251317892/251317892), [Graph-relational model (CMU seminar)](https://www.cs.cmu.edu/calendar/182571298)
- [gel-rust](https://github.com/geldata/gel-rust): client and protocol reference, consulted only for protocol compatibility work

## Upstream study guide

Verify these paths in the pinned checkout before relying on them.

| Upstream path | What to study | What we build instead |
| --- | --- | --- |
| `edb/edgeql-parser/` | Rust tokenizer and parser machinery | A native Rust frontend with no Python bindings |
| `edb/edgeql/` | AST, grammar, query/DDL/SDL constructs | A Rust AST and grammar |
| `edb/edgeql/compiler/` | Context, name resolution, set/view generation, type inference | A typed, scoped Rust compiler |
| `edb/edgeql/compiler/inference/` | Cardinality, multiplicity, volatility | The same semantic invariants |
| `edb/ir/` | Set IR, path identity, scope, statement metadata | A backend-independent typed IR |
| `edb/schema/` | Objects, links, scalars, inheritance, constraints, deltas | A native catalog and schema |
| `edb/lib/` | System schema and built-in functions | Standard library declarations and implementations in Rust |
| `edb/pgsql/` | Lowering to SQL and the backend's assumptions | Observable behavior only; replaced entirely |
| `edb/server/` | Sessions, query lifecycle, compile cache, permissions | A Rust server coordinating the native engine |
| `edb/protocol/`, `edb/server/protocol/` | Wire behavior, descriptors, errors | An independent protocol, compatible only through an explicit milestone |
| `tests/` | Accepted/rejected syntax, results, errors | Rust conformance tests and differential fixtures |
| `postgres/` | Dependency boundary | Never linked or invoked |

## Upstream inspection workflow

1. Before implementing a language feature, inspect the pinned source, docs and tests. Search for specific symbols, their callers and the test expectations, not just file names.
2. Record the upstream paths, symbols, version, expected behavior and anything deliberately unsupported, in the PR or in a nearby design note.
3. Implement in terms of native Rust invariants. Do not translate upstream code line by line.
4. Adapting actual upstream source requires following Apache-2.0 and any component-specific terms: keep the required notices and attribution, and mark modified derived files. A new project license does not override third-party obligations. **So far no upstream source has been copied.** The bootstrap only consulted semantics (see below), so no NOTICE file is required yet.
5. Upstream Gel may be run in isolation as a development conformance oracle. Prefer portable, checked-in expected results that were obtained lawfully.

## Language principles to preserve

- Typed objects with identity, scalar properties, and directed, typed links. Link properties, forward and reverse traversal, inheritance and constraints are modeled explicitly.
- Strong static type inference; name and overload resolution; implicit and explicit casts; schema-aware diagnostics; parameter binding.
- **Set-valued expressions.** Absence is a typed empty set, never SQL `NULL`. There are singleton and multi-valued expressions, and operations are either element-wise or aggregate. EdgeQL sets are *not* deduplicated mathematical sets: scalar duplicates are meaningful, and object identity and path semantics matter.
- **Cardinality ranges:** `Empty`, `One`, `AtMostOne`, `AtLeastOne`, `Many`. Multiplicity (duplicate guarantees) and volatility are tracked separately when needed. Cardinality is never inferred from storage row counts.
- Path IDs, scoping, correlation, implicit subqueries and shape evaluation. Read the upstream evaluation algorithm before rewriting correlated expressions.
- Nested object shapes and computed fields. Queries compose as expressions without flattening away relationships.
- Declarative schemas and migration planning; schema changes are validated and applied transactionally. Constraints and access policies are enforced, not only documented.
- DDL, DML and queries share one type and catalog contract. Results carry type and cardinality metadata.

Target schema and query (goal for the first vertical slice):

```edgeql
module default {
    type User {
        required name: str;
        multi posts: Post;
    }
    type Post {
        required title: str;
    }
}
```

```edgeql
select User { name, posts: { title } } filter .name = 'Bao';
```

This query must return nested, typed results in a single database request, without generating SQL, calling an external DBMS, or running an uncontrolled per-object loop on the client.

## Implemented subset (bootstrap)

Grammar: `script := (stmt (';' stmt)*)? ';'?`, `stmt := 'select' expr`.

| Construct | Semantics | Upstream reference |
| --- | --- | --- |
| Literals `1`, `1.5`, `1e3`, `'s'`, `"s"`, `true`/`false` | `int64`, `float64`, `str`, `bool`; leading zeros rejected; out-of-range literals rejected | Gel lexer behavior |
| Keywords | Case-insensitive (`SELECT`) | Gel grammar |
| Precedence | `or` < `and` < `not` < comparisons (non-associative) < `+ - ++` < `* / // %` < unary `-` < cast | `edb/edgeql/parser/grammar/precedence.py` @ v7.1 |
| `+ - *` | `int64 × int64 → int64` (overflow raises), otherwise `float64` | `edb/lib/std/25-numoperators.edgeql` |
| `/` | Always `float64` (`1 / 2 = 0.5`) | same, `std::/(int64, int64) -> float64` |
| `//`, `%` | Floor division, and floor modulo with the divisor's sign (`-7 % 3 = 2`) | same, `floordiv` / `mod` SQL bodies |
| Division by zero | `DivisionByZeroError`; float overflow raises `NumericOutOfRangeError` | PostgreSQL-backed Gel behavior |
| `= !=` | Same type, or `int64`/`float64` mixed | numoperators |
| `< > <= >=` | Numeric and `bool`. `str` ordering is **not yet supported** (collation not pinned) | divergence |
| `and or not`, `++` | `bool`, `str` | std operators |
| `{a, b}` | Union; types must unify (`int64` is promoted to `float64`) | Sets docs |
| `<T>{}` | Typed empty set. Bare `{}` is **not yet supported** | divergence |
| `<T>e` | Identity and `int64 → float64` only | divergence (other casts later) |
| Element-wise ops | Evaluated over the Cartesian product of the operand sets; an empty operand gives an empty result | Sets / evaluation docs |
| Bare names | `InvalidReferenceError` (no schema yet) | compiler behavior |

Typed IR (`crates/compiler/src/ir.rs`): every node carries its `ScalarType`, `Cardinality` and source `Span`. The operands of a binary node already share a type, because implicit casts are explicit `IntToFloat` nodes. Element order in results is deterministic but **not guaranteed**: tests compare unordered sets as sorted multisets.

Cardinality algebra (`edgedb_common::Cardinality`): a set union adds the bounds and a Cartesian product multiplies them. Debug builds assert at execution time that every result size falls within the inferred range.
