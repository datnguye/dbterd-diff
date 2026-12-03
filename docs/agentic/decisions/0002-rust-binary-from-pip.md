# 0002. Ship a Rust binary that pip installs

- Status: Replaced by 0006
- Date: 2026-12-03

## Context

`dbterd diff` must be opt-in: `pip install dbterd` leaves it out and `pip install "dbterd[diff]"` adds it. A pip extra can only add dependencies, so the code has to live in its own package. dbterd users already have pip, not Cargo.

## Decision

- The tool is written in Rust and published to PyPI as `dbterd-diff`, as wheels built by maturin (`bindings = "bin"`).
- dbterd lists it in its `diff` extra and runs the `dbterd-diff` binary. Neither package imports the other.

## Consequences

Users need no Rust toolchain on platforms with a wheel. Releases build one wheel per platform, and the first one must be on PyPI before dbterd can add the extra.

## Revisit when

dbterd can load optional commands without a separate package.
