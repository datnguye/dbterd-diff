<p align="center"><img src="https://raw.githubusercontent.com/datnguye/dbterd-diff/main/docs/assets/logo.svg" alt="dbterd-diff logo" width="96"></p>

# dbterd-diff

See what a pull request does to your ERD: added, removed and changed tables, columns and relationships, as one HTML page and a summary for the PR comment. It compares two ERDs exported by [dbterd](https://github.com/datnguye/dbterd) and it's written in Rust, so your reviewers are now the slow part.

[![Watch the video: The Case of the Missing Table](https://img.youtube.com/vi/i57FYF1hs9o/maxresdefault.jpg)](https://youtu.be/i57FYF1hs9o)

```bash
pip install dbterd dbterd-diff
dbterd run -ad path/to/main/target -t json -enf table -o . -ofn base.json
dbterd run -ad target -t json -enf table -o . -ofn head.json
dbterd-diff base.json head.json
```

Use the same options on both sides, and have a `catalog.json` on both or neither, or you'll review changes nobody made. With dbt v2, `dbt build --write-catalog` writes it.

To comment on pull requests, start from the [sample workflow](https://github.com/datnguye/dbterd-diff/blob/main/.github/workflows/sample.yml), or follow the [dbterd guide](https://dbterd.datnguye.me/latest/nav/guide/targets/generate-json.html#6-optional-diff-it-in-a-pull-request).

[Example page](https://github.com/datnguye/dbterd-diff/blob/main/docs/mockup/erd-diff.html) | [Spec](https://github.com/datnguye/dbterd-diff/blob/main/docs/agentic/spec.md) | [Contributing](https://github.com/datnguye/dbterd-diff/blob/main/CONTRIBUTING.md) | [MIT License](https://github.com/datnguye/dbterd-diff/blob/main/LICENSE)

[![buy me a coffee](https://img.shields.io/badge/buy%20me%20a%20coffee-donate-yellow.svg?logo=buy-me-a-coffee&logoColor=white&labelColor=ff813f&style=for-the-badge)](https://www.buymeacoffee.com/datnguye)
