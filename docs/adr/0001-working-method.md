# 0001: Working method

Status: accepted (2026-12-05)

## Decision

- The repository carries its own memory: `CLAUDE.md`, `agent/`, `docs/adr/`.
- `main` and `dev`, one branch per change from `dev`, small conventional commits.
- Git hooks enforce commit size, message format, `.md` length and the immutable prompt.
- One ADR per real decision, written in the branch that makes it.

## Reason

A new Claude session has no memory of earlier ones. The user wants to hand over
broad tasks without explaining context again.

## Rejected

- Chat history or assistant memory only: not versioned, not visible to the user.
- One large notes file: breaks the 250 line limit and goes stale.
- Rules without hooks: drift unnoticed.
