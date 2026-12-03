# 0002. Ship a Rust binary that pip installs

- Status: Accepted
- Date: 2026-12-03

## Context

dbterd users already have pip, not Cargo. Most of them don't need to compare ERDs, so `pip install dbterd` leaves this tool out.

## Decision

- The tool is written in Rust and published to PyPI as `dbterd-diff`, as wheels built by maturin (`bindings = "bin"`).
- It's separate from dbterd: neither package depends on, imports or runs the other. They only share the JSON files ([0003](0003-read-dbterd-json.md)).

## Consequences

Users need no Rust toolchain on platforms with a wheel. Each package releases on its own. Users run dbterd once per side, then `dbterd-diff`.

## Revisit when

Users ask for a single command.
