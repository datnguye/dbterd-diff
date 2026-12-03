# Code practices

What a change in `src/` must get right. `code-reviewer` walks every item and cites its number.

1. **Few dependencies.** `serde` and `serde_json`; anything else needs a decision.
2. **Three layers** ([0005](../decisions/0005-three-layers.md)): `ui` → `rules` → `data`, one job per file.
3. **Pure steps.** Comparing, laying out and rendering take values and return values; only `data/files.rs` touches files.
4. **No panics on input.** Bad input is an error that names the file. No `unwrap` or `expect` outside tests.
5. **Escaped text.** Every name and type reaches HTML through the one escape function.
6. **Stable output.** The same input gives the same bytes: never iterate a `HashMap` into output.
7. **Fast on big projects.** 500 changed tables in under a second.
8. **No inline comments** except a `lazy:` marker or a real *why*. Names do the explaining.
9. **No speculative options,** traits with one implementation, or config nobody sets.
10. **Tests fail without the change,** sit at the same path under `tests/`, and share helpers instead of copying them.
