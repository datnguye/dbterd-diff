# dbterd-diff

A Rust command-line tool that compares two dbterd ERDs and writes a static HTML page and a markdown summary of what changed. Users get it with `pip install dbterd-diff` and run it on the output of `dbterd run -t json`.

- **Contract:** `docs/agentic/spec.md` (behaviour), `docs/agentic/ontology.md` (words; retired terms are banned), `docs/agentic/decisions/` (why), `docs/agentic/proposals/` (changes on the way in), `docs/agentic/practices/` (checklists every review walks). The approved look: `docs/mockup/erd-diff.html`.
- **Spec first.** A `src/` change comes with a contract change and a test change; the Stop hook and `spec-guard` enforce it. A change a person sees updates the mockup first.

## Commands

| Command | What it does |
|---|---|
| `cargo fmt --check && cargo clippy --all-targets -- -D warnings` | Format and lint |
| `cargo llvm-cov --fail-under-lines 100` | Every Rust test, 100% line coverage (`cargo install cargo-llvm-cov` once) |
| `node --test 'tests/hooks/*.test.mjs'` | Tests of the hooks |
| `node .claude/hooks/check.mjs` | Script syntax, proposal names, retired terms |
| `node .claude/hooks/spec-guard.mjs [--base <ref>]` | `src/` changed → contract and tests must change too |

## SDLC harness

| Kind | Name | Use |
|---|---|---|
| Command | `/spec <change>` | Proposal + spec change + ontology (+ decision, + mockup), no code |
| Command | `/mockup <change>` | Change the mockup and loop `ui-reviewer` until SHIP |
| Command | `/build <proposal>` | Tests first → code → verify → reviews → commit |
| Command | `/review [--fresh] [base]` | Reviewers in parallel, sharing the ledger `temp/review-ledger.md` |
| Command | `/ship [subject]` | Verify, spec guard, conventional commit, ask before push |
| Command | `/drive <proposal>` | Loop over `deliver` with the open checklist every round |
| Skill | `/verify`, `/release` | All checks; cut a release |
| Hook | `check.mjs`, `commit-guard.mjs`, `spec-guard.mjs` | Checks after edits; one-line conventional commits; contract moves with code |

## Layout

```
src/            3 layers: ui → rules → data
  ui/           page/, layout/, summary.rs and tally.rs: what a reviewer sees
  rules/        compare.rs, keep.rs, matching.rs: what counts as a change
  data/         erd.rs, status.rs, files.rs: ERDs and files
  main.rs       arguments and exit codes; connects the layers
tests/          mirrors src/; fixtures/ is a made-up warehouse that stresses the page, also used for the mockup; hooks/ tests the hooks
docs/agentic/   the contract
docs/mockup/    erd-diff.html and erd-diff.md, the approved output
.claude/        hooks/, githooks/, agents/, commands/, skills/, settings.json
```
