# Playbook

## Working with the user

- The user gives broad tasks. Take initiative.
- Work in small verified steps. Run the checks before every merge.
- Report honestly: what works, what was not run, what failed.
- Put open decisions in [QUESTIONS.md](QUESTIONS.md) and keep going with a stated default.

## Git flow

- `main` is released work. `dev` is integration. Merging to `main` is the user's call.
- Branch from an up to date `dev`: `type/short-slug`
  (`feat fix docs chore refactor perf test`).
- Commits: `type: present tense verb ...`. One logical change. At most 120 changed
  lines. Lockfiles, generated files and file deletions do not count.
- No remote yet. A "PR" is the branch, merged locally with `git merge --no-ff`.
- Once a remote exists, open real PRs against `dev`.
- Never skip hooks with `--no-verify`.
- `vendor/` holds unmodified third party source the project depends on (see
  ADR 0014). Import it in its own commit, patches in a separate one on top.
  Its size and its own `.md` files are exempt from the usual commit and
  length limits (`.githooks/pre-commit`), the same way `Cargo.lock` is.
- Chain checks with `&&` and no pipe: `clippy | head` hides a failure.

## Docs

- Update docs in the same branch as the code they describe.
- A real decision gets an ADR in `docs/adr/NNNN-short-title.md`.
- Before stopping, add an entry at the top of [STATE.md](STATE.md) and keep
  [NEXT.md](NEXT.md) true: move what you proved or fixed out of its lists.
- Short factual sentences. At most 250 lines per file. Split by topic and link.

## Code

- Names explain the code. Comment only a non-obvious why.
- No platform `cfg` unless unavoidable (ADR 0003), so every target builds the same code.
- Parsers are pure functions over text, tested with fixtures.
- A failing collector or source becomes a warning in the report, never a silent gap.
