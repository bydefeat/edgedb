# EdgeQL compatibility matrix

Baseline: Gel `v7.1` @ `e0ef1b92dec1910bb40585c7a818944c4717ec29`. "Supported" means the feature is implemented **and** covered by tests in this repository, within the limits listed. It is not a claim of full upstream parity. No differential runs against Gel have been made yet. Every entry below was checked against upstream source and docs only.

**Status key:** Supported · Experimental (partial behavior, may change) · Planned · Unsupported (no plan yet)

| Feature | Status | Notes | Tests | Upstream reference |
| --- | --- | --- | --- | --- |
| `select <expr>` statements, `;`-separated scripts | Supported | | `edgeql` parser tests, `engine/tests/smoke.rs` | `edb/edgeql/parser/grammar/` |
| `int64`, `float64`, `str`, `bool` literals | Supported | String escapes `\\ \' \" \n \r \t` only; no raw strings, `\x`/`\u`, or `n`-suffixed bigint/decimal | lexer tests | `edb/edgeql-parser/` |
| Operator precedence and non-associative comparisons | Supported | | `precedence_and_grouping` | `precedence.py` |
| `+ - * / // %` and unary `-` on `int64`/`float64` | Supported | Overflow and division-by-zero errors | smoke tests | `edb/lib/std/25-numoperators.edgeql` |
| `= !=` | Supported | | smoke tests | numoperators |
| `< > <= >=` | Experimental | Numeric and `bool` only; `str` ordering unsupported | compiler tests | |
| `and or not` | Experimental | Element-wise; both operands are always evaluated | smoke tests | std bool operators |
| `++` on `str` | Supported | Not yet on arrays or bytes | smoke tests | `30-strfuncs.edgeql` |
| Set literals and element-wise Cartesian semantics | Supported | | smoke tests | [Sets](https://docs.geldata.com/reference/edgeql/sets) |
| Typed empty set `<T>{}` | Supported | | smoke and compiler tests | |
| Bare `{}` | Unsupported | Rejected with a hint to cast | compiler tests | |
| Casts `<T>e` | Experimental | Identity and `int64 → float64` only | compiler tests | `edb/lib/std/*` casts |
| Static cardinality inference | Experimental | Literals, unions and products only | `common`, compiler tests | [Cardinality](https://docs.geldata.com/reference/reference/edgeql/cardinality) |
| Tuples, arrays, functions, `std` library | Planned | Rejected with `UnsupportedFeatureError` | parser tests | |
| SDL, object types, links, paths, shapes, `filter`, `order by` | Planned (milestone 4) | | | `edb/schema/`, `edb/edgeql/compiler/` |
| `insert`, `update`, `delete`, `for`, `with`, `group` | Planned | | | |
| Inheritance, constraints, access policies, migrations | Planned | | | |
| Parameters, globals, transactions statements | Planned | | | |
| Gel binary protocol | Unsupported | An independent protocol is planned first; compatibility needs an explicit milestone | | `edb/protocol/` |
| SQL and GraphQL adapters | Unsupported | Out of scope until an RFC | | |

Error classes use Gel's names (`EdgeQLSyntaxError`, `InvalidTypeError`, `InvalidReferenceError`, `UnsupportedFeatureError`, `DivisionByZeroError`, `NumericOutOfRangeError`), so differential tests can compare error categories. `ResourceLimitError` is specific to this project. Message text is not part of the contract.
