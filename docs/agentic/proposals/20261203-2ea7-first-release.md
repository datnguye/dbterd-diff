# 20261203-2ea7. First release

- Status: Accepted
- Author: Dat Nguyen
- Spec sections touched: all

## Problem

Pull requests now change many dbt models at once, often written by AI. Reviewers can't see from the SQL what happened to the data model.

## Verified facts

- A Python prototype in the dbterd repo produced `docs/mockup/erd-diff.html` and `erd-diff.md` from the jaffle-shop sample with made-up changes.
- The other facts are in decisions 0002 to 0004.

## Proposal

Build everything in `docs/agentic/spec.md`, in this order:

1. Read both ERDs and compare them.
2. Write the summary.
3. Lay out the diagram and write the page.
4. Add CI (the checks in `CLAUDE.md`) and a release workflow that publishes wheels to PyPI on a tag.

Then, in the dbterd repo: add the `diff` command and the `diff` extra. The extra has to wait for the first PyPI release, because dbterd's lock file can't resolve a package that doesn't exist.

## Spec change

The whole of `docs/agentic/spec.md`.

## Tests

- Comparison: one case per rule in the spec, including a renamed column and a type known on one side only.
- Summary: order, counts, and the 60,000 character limit with 5,000 tables.
- Page: valid SVG, escaped names, no overlapping cards with 500 tables, no changes.
- Command: the 3 exit codes.

## Out of scope

- Detecting renames.
- Comparing descriptions, SQL or keys.
- Posting the comment: the CI workflow does that.

## Open questions

None.
