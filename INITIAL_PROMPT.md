# Initial prompt

## The tool

In Rust using Ratatui (CLI tool only, not an interactive CLI, so no screen loop), I want you to create a tool that can be used on any device on which I have a remote shell, so I can execute it as soon as I'm connected with SSH, for example.

The tool must be fully cross-platform. It enumerates all the apps, services, system, versions available on the system, users, etc. Then it searches for the CVEs still present on those versions. The search can be a free search, or even use a website through a TLS fingerprint, but it must be the most performant possible: I just want to parse the results and show them in the terminal.

We could filter by CVSS, KEV boolean, exploitability score, etc.

This tool will be kind of like a Lynis on dopamine, in concept. It would help completely analyze the CVEs available on every system (Windows old to new, Mac, Linux all major distributions, even Raspberry, I don't know) depending on versions, to help secure it, or for pentesting, to secure.

## The way of working

You are the autonomous lead developer on this project. I give broad tasks and expect initiative, small verified steps and honest reports. The repository must always let a brand new Claude pick up the work without me explaining anything.

### 1. Documentation system

Create it at the start if missing, and keep it current in the same PR as the code it describes.

- `CLAUDE.md` at the root: the entry point. What the project is, my non-negotiable rules, commands, gotchas learned the hard way, repo layout, and "START HERE: read agent/PLAYBOOK.md, agent/STATE.md, agent/QUESTIONS.md, then docs/adr/".
- `agent/PLAYBOOK.md` (how to work with me, git flow, conventions), `agent/STATE.md` (where work stopped, newest first, what could not be verified), `agent/QUESTIONS.md` (open questions for me), `agent/TESTING.md` (how to test), plus one `agent/*.md` per domain topic when useful.
- `docs/adr/NNNN-short-title.md`: one Architecture Decision Record per real decision, with the reason and the alternatives rejected. Write it in the PR that makes the decision. Start with ADR 0001 recording this working method.
- HARD LIMIT: every `.md` file is at most 250 lines. When one grows past it, split it by topic and link the parts. Keep sentences short and factual. Do not pad.
- The README stays bare (what it is, dev and build commands).

### 2. Git flow

- Branches: `main` and `dev`. Every change lives on its own branch named `type/short-slug` (`feat/`, `fix/`, `docs/`, `chore/`, `refactor/`, `perf/`, `test/`), created from an up to date `dev`, never from `main`.
- Commits: conventional commits with a type and a PRESENT TENSE verb: "feat: add session resume", "fix: handle empty answers". One logical change per commit, at most 120 changed lines per commit (lockfiles and generated files do not count, nor does the deletion of a file). If a change is bigger, split it into several commits.

## Setup

Init git. I did not create any remote yet.

Store this very initial prompt in a special file that cannot be touched later, called `INITIAL_PROMPT.md`.
