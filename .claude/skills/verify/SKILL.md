---
name: verify
description: Run every check (format, lint, tests with 100% coverage, hooks, proposal names, retired terms, spec guard) and fix failures until all pass. Use before declaring any change done.
---

# Verify

Run these in order and stop at the first failure:

1. `node .claude/hooks/check.mjs` and `node --test 'tests/hooks/*.test.mjs'`
2. `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`
3. `cargo llvm-cov --fail-under-lines 100`
4. If the page changed: open it and walk `docs/agentic/practices/ui.md`.
5. `node .claude/hooks/spec-guard.mjs`

When something fails, fix the cause; change a test only when the test is wrong; never lower the coverage bar. For a coverage gap, first ask whether the branch can happen: delete code that can't.

Report the results in one short block.
