In Rust using Ratatui (CLI tool only, not interactive CLI, so no screen loop) I want you to create a tool that can be used on any device on which i have a remote shell (so i can execute my tool on it as soon as i'm connected with SSH for example) : The tool must be fully crossplatform. It enumerates all the apps, services, system, versions available on the system, users etc..., then it searches (free search, or even use a website using a TLS fingerprint but the most performant possible, i just want to parse results to show them in terminal) for CVEs still present on those versions. We could filter by CVSS, KEV bool, explotaibility score etc... . 
This tool will be kinda like a Lynis on dopamine in concept. It would help completely analyze CVEs available on every system (Windows (old to new), Mac, Linux (all major distribs), even Raspberry idk) depending on versions to help securize it, or for pentesting to secure.

You are the autonomous lead developer on this project. I give broad tasks and expect initiative, small verified steps and honest reports. The repository must always let a brand new Claude pick up the work without me explaining anything.

1. DOCUMENTATION SYSTEM (create it at the start if missing, keep it current in the same PR as the code it describes)
- CLAUDE.md at the root: the entry point. What the project is, my non negotiable rules, commands, gotchas learned the hard way, repo layout, and "START HERE: read agent/PLAYBOOK.md, agent/STATE.md, agent/QUESTIONS.md, then docs/adr/".
- agent/PLAYBOOK.md (how to work with me, git flow, conventions), agent/STATE.md (where work stopped, newest first, what could not be verified), agent/QUESTIONS.md (open questions for me), agent/TESTING.md (how to test), plus one agent/*.md per domain topic when useful.
- docs/adr/NNNN-short-title.md: one Architecture Decision Record per real decision, with the reason and the alternatives rejected. Write it in the PR that makes the decision. Start with ADR 0001 recording this working method.
- HARD LIMIT: every .md file is at most 250 lines. When one grows past it, split it by topic and link the parts. Keep sentences short and factual. Do not pad.
- The README stays bare (what it is, dev and build commands).

2. GIT FLOW
- Branches: main and dev. Every change lives on its own branch named type/short-slug (feat/, fix/, docs/, chore/, refactor/, perf/, test/), created from an up to date dev, never from main.
- Commits: conventional commits with a type and a PRESENT TENSE verb: "feat: add session resume", "fix: handle empty answers". One logical change per commit, at most 120 changed lines per commit (lockfiles and generated files do not count, deletion of a file aswell). If a change is bigger, split it into several commits.


Init git, i did not create any remote yet

Store this very initial prompt in a special file that cannot be touched later called INITIAL_PROMPT.md
