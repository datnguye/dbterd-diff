# 0006. Keep the tool separate from dbterd

- Status: Accepted
- Date: 2026-12-03

## Context

0002 planned a `diff` command and a `diff` extra in dbterd. Neither was released. Checked on jaffle-shop with dbt v2 and DuckDB: `dbterd run -t json` on each side, then `dbterd-diff`, writes the same files as the prototype of that command.

## Decision

- The tool is written in Rust and published to PyPI as `dbterd-diff`, as wheels built by maturin (`bindings = "bin"`).
- Users install it themselves and run it on 2 dbterd JSON files. dbterd has no `diff` command or extra.
- Users build both files the same way. 0003 left that to dbterd; the rest of 0003 stands.

## Consequences

The two packages release independently. Users run 3 commands instead of 1, and a catalog on one side only shows up as false changes.

## Revisit when

Users ask for a single command, or keep reporting false changes.
