# Decisions

Why dbterd-diff is built this way. A pull request that contradicts an accepted decision adds a new record that replaces it. Copy `0000-template.md`.

| # | Decision | Status |
|---|---|---|
| [0001](0001-spec-first-quality-gates.md) | Put the contract first and every change through the gates | Accepted |
| [0002](0002-rust-binary-from-pip.md) | Ship a Rust binary that pip installs | Replaced by 0006 |
| [0003](0003-read-dbterd-json.md) | Read dbterd JSON, never dbt artifacts | Accepted |
| [0004](0004-static-page.md) | Write one static page | Accepted |
| [0005](0005-three-layers.md) | Split the code into 3 layers | Accepted |
| [0006](0006-separate-from-dbterd.md) | Keep the tool separate from dbterd | Accepted |
