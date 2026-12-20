# Contributing

Thank you for your interest. This project is at an early stage with a single maintainer, so set your expectations accordingly: review may be slow, and no response time is promised.

**License:** the project is licensed under [Apache-2.0](LICENSE). By submitting a contribution you agree that it is licensed under Apache-2.0 (section 5 of the license), with no additional terms. Only submit work you have the right to license this way. Code adapted from Gel (also Apache-2.0) must keep its notices and attribution, and the derived files must be marked as modified (see [edgeql.md](docs/architecture/edgeql.md#upstream-inspection-workflow)).

## Good first contributions

- Reproducible bug reports: the query, expected output with an upstream Gel reference if possible, actual output, and your toolchain.
- Review of the semantics in [docs/architecture/edgeql.md](docs/architecture/edgeql.md) against Gel behavior.
- Additional negative tests for the supported subset.

## Making a change

1. Read [docs/development.md](docs/development.md). It covers the Rust-only rules, the test contract and the required commands.
2. Keep each change small and coherent, with a testable acceptance criterion. Discuss broad refactors, format or protocol decisions and changes to language semantics before writing code.
3. For any semantics change, cite the upstream Gel docs, source or tests you checked.
4. Before opening a PR, make sure `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` all pass.
5. AI-assisted contributions are welcome, provided you have reviewed and understood the change and the tests are real.

## Conduct

Be respectful and assume good faith. A formal code of conduct has not been adopted yet.
