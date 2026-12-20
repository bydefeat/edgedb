# ADR 0004: Project name "EdgeDB"

- Status: Accepted (maintainer decision, 2026-12-20), with known risks

## Decision

The project is named **EdgeDB**. Packages are `edgedb-common`, `edgedb-compiler`, `edgedb-engine` and `edgedb-cli` (binary `edgedb`). The frontend crate keeps the name `edgeql`, after the language it implements.

## Risks, raised before the decision and accepted by the maintainer

- "EdgeDB" is the former product name of Gel and is associated with Gel Data Inc. (formerly EdgeDB Inc.). Apache-2.0, section 6, grants no trademark rights. Using the name for an independent project may confuse users or prompt a takedown or rename request.
- Official `edgedb-*` crates exist in the Gel ecosystem, and the official CLI is also named `edgedb`. Installing both binaries on one `PATH` will conflict.
- Funding reviewers may read the name as a copy rather than an independent contribution (see [funding.md](../funding.md)).

## Mitigations (required)

- Every public surface (README, repository description, crate metadata, funding applications) states that the project is independent and not affiliated with or endorsed by Gel.
- Every crate keeps `publish = false`. Before publishing crates, creating a public repository or submitting funding applications, get legal advice or permission from the trademark holder.
- Do not use Gel or EdgeDB logos or branding.
- If the trademark holder objects, rename promptly. Package names are confined to Cargo manifests and `use` paths, so a rename is mechanical.
