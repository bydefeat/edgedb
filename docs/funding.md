# Open-source funding

The maintainer is an independent developer with limited funds for AI-assisted engineering. This page explains, publicly, what support would be used for and what evidence backs each request. It claims **no** sponsorship, award, endorsement or adoption. No application has been submitted.

## Positioning

The project is named EdgeDB, but it is an independent, Rust-native graph-relational database engine for typed application data, not affiliated with Gel Data Inc. Applications must say so explicitly, and should not go out until the naming risk in [ADR 0004](adr/0004-project-name.md) has been reviewed. It is not a clone, an ORM, or an existing proven product. Gel (formerly EdgeDB) is acknowledged as its inspiration. Intended audiences include application developers, researchers, students and database engineers. None of these are existing users unless verified evidence shows otherwise.

## Programs

Last checked **2026-12-20**. Check terms, availability, eligibility, account, country, renewal and overage rules again before applying. All benefits are conditional and discretionary; none is guaranteed.

| Program | Official links | Potential support |
| --- | --- | --- |
| OpenAI Codex Open Source Fund | <https://openai.com/form/codex-open-source-fund/> | Up to USD 25,000 in API credits for qualifying projects |
| OpenAI Codex for Open Source | <https://developers.openai.com/community/codex-for-oss>, <https://openai.com/form/codex-for-oss/> | Six months of ChatGPT Pro with Codex, possible API credits, Codex Security (conditional) |
| Anthropic Claude for Open Source | <https://claude.com/open-source-max>, <https://claude.com/contact-sales/claude-for-oss> | Six months of complimentary Claude Ultra for qualifying maintainers and contributors. Not a cash or API grant |

- The two OpenAI forms belong to the same initiative. Do not count their benefits twice.
- OpenAI weighs ecosystem importance, usage and maintenance. Anthropic weighs adoption, upstream contributions, external contributors, criticality and other evidence of ecosystem impact. A new project like this one has a weaker case until real evidence accumulates.
- **Do not apply, or accept terms, without the maintainer's explicit decision.** The project is licensed under Apache-2.0 (OSI-approved).

## What credits would fund

Priorities, in order:

1. Compiler semantics and conformance coverage (milestones 2–4, 8).
2. Native engine development: object/link storage, persistence, transactions (milestones 4–6).
3. Property tests and deterministic crash and recovery tests.
4. Security and code review of storage, transaction and memory-safety invariants.
5. Documentation and reproducible profiling and benchmarks.

Keep the two kinds of need separate:

- **OpenAI API credits:** agent automation, implementation tasks, test, review and release workflows.
- **Anthropic subscription:** the human maintainer's own Claude Code development and review sessions.

Cost controls: estimate from actual measured usage at current rates; use cheaper models or local tools for routine work; set hard caps; no unbounded loops; no paid overages. Every change is reviewed by a human and passes CI. The database never needs a proprietary AI service to build or run, and development must be able to continue after credits expire.

## Deliverables (bounded, milestone-based)

Outcomes, not lines of code. See [roadmap.md](roadmap.md) for the exit criteria.

| Deliverable | Evidence of completion |
| --- | --- |
| In-memory object/link vertical slice (milestone 4) | README nested-shape query runs in one request; conformance tests |
| Persistent single-writer engine (milestone 5) | Versioned, checksummed format ADR; restart tests |
| Transactions and recovery (milestone 6) | Crash and fault-injection suite with deterministic seeds |
| Compatibility evidence | Matrix in [compatibility.md](compatibility.md) with differential results tied to the baseline commit |

## Evidence ledger

The live ledger is in [roadmap.md](roadmap.md#evidence-ledger). Record contributors, dependents, downloads, issues and releases only when they can be verified. Never manufacture activity, benchmark results, endorsements or badges.

## Draft application text (for maintainer editing)

Fill in the bracketed fields. Keep private details (account, billing, contact) out of this public repository.

> **Project:** EdgeDB (independent Rust implementation, not affiliated with Gel), [repository URL], license Apache-2.0. **Role:** [maintainer role].
>
> We are developing an independent, open-source graph-relational database in Rust, inspired by EdgeDB and EdgeQL. Our goal is to provide expressive typed queries and nested object relationships through a native execution, storage and transaction engine without PostgreSQL. Today, a documented scalar EdgeQL subset parses, type-checks with cardinality inference, and executes natively, with CI and [N] tests ([commit]). AI-assisted engineering would help develop the compiler, expand conformance coverage, review safety-critical code, and deliver reproducible performance and recovery tests. Planned and implemented capabilities are tracked separately ([roadmap], [compatibility matrix]), and evidence is published as it becomes available.
>
> **Requested:** [measured budget], allocated to [deliverables above]. **Sustainability:** reproducible builds, contributor docs, no AI runtime dependency.
