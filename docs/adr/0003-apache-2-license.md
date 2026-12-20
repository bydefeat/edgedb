# ADR 0003: License the project under Apache-2.0

- Status: Accepted (maintainer decision, 2026-12-20)

## Context

The project studies Gel, which is licensed under Apache-2.0, and may adapt parts of its source in the future. A database engine also benefits from an explicit patent grant. The open-source funding programs in [funding.md](../funding.md) expect an OSI-approved license.

## Decision

All first-party code is licensed under the Apache License, Version 2.0 (`LICENSE`). Every crate inherits `license = "Apache-2.0"` from the workspace. Contributions are accepted under section 5 of the license, with no additional terms.

## Alternatives considered

- MIT OR Apache-2.0 (the Rust ecosystem default): rejected because files adapted from Gel could not be offered under MIT.
- MIT: rejected for its lack of a patent grant and the same Gel-compatibility problem.
- MPL-2.0, AGPL-3.0: more restrictive, which makes adoption and embedding harder at this stage.
- BSL, SSPL: not OSI-approved.

## Consequences

- Any source adapted from Gel must keep its copyright and license notices, and modified files must be marked. A `NOTICE` file is added when the first such file lands. None is needed today.
- Third-party dependencies must use Apache-2.0-compatible licenses.
