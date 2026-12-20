# Security policy

## Status

This is a pre-alpha prototype. It has no network service, no persistence and no authentication, and it must not be used to store real or sensitive data. It has not had a security audit. No versions are supported yet, so no fixes are backported.

## Reporting a vulnerability

The project has no dedicated security contact yet. Until the maintainer publishes one:

- If the repository is hosted on GitHub with private vulnerability reporting enabled, use **Security → Report a vulnerability**.
- Otherwise, open a public issue that asks for a private contact channel, **without** describing the vulnerability.

No response time or bounty is offered. Reports are handled on a best-effort basis.

## Scope of interest

These are bugs even at this stage: a panic, hang, stack overflow or unbounded memory use caused by untrusted query text, and incorrect results presented as successful.
