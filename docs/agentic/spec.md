# dbterd-diff: product spec

dbterd-diff compares two **ERDs** of the same dbt project, the **base** and the **head**, and writes what changed for a reviewer to read. It's a standalone tool: dbterd exports the ERDs, dbterd-diff compares them ([0002](decisions/0002-rust-binary-from-pip.md)).

## Command

```
dbterd run -ad path/to/main/target -t json -enf table -o . -ofn base.json
dbterd run -ad target -t json -enf table -o . -ofn head.json
dbterd-diff <base.json> <head.json> [output-dir]
```

- `base.json` and `head.json` are ERD payloads, as written by `dbterd run -t json` ([0003](decisions/0003-read-dbterd-json.md)).
- Both must be exported the same way: the same options, and warehouse catalogs on both sides or neither. dbterd-diff can't tell, so a mismatch shows up as changes.
- `output-dir` defaults to the current directory and must exist. The command writes `erd-diff.html` and `erd-diff.md` there, replacing earlier ones.
- Exit code 0 when both files are written, whether or not anything changed; 1 when a file can't be read, parsed or written, naming that file; 2 when the arguments are wrong, with the usage line.

## Comparison

- **Tables** match by `id`, so a different entity name format is not a change.
- **Columns** match by name within their table. dbterd's placeholder column `unknown` is ignored.
- **Relationships** match by the tables and columns they join; the test name doesn't matter. A relationship is changed when its cardinality differs.
- Each gets a **status**: *added* (head only), *removed* (base only), *changed*, or unchanged. A column is changed when its type differs and both types are known. A table is changed when any of its columns has a status.
- A renamed table or column is one removal and one addition.
- Descriptions, SQL and keys are not compared.

The result keeps only:

- tables with a status, and unchanged tables at either end of an added, removed or changed relationship (**context tables**)
- relationships whose tables are both kept
- columns with a status, and columns a kept relationship joins

## Page

`erd-diff.html` is one static file with no scripts and no network requests ([0004](decisions/0004-static-page.md)). It looks like `docs/mockup/erd-diff.html`.

- **Diagram:** each table is a card with its column names and types. `#` marks a primary key and `→` a foreign key. Referenced tables sit left of the tables that reference them, unless they form a loop. Cards never overlap. A line joins the 2 columns of each relationship, with its cardinality at each end. Lines run between cards, never behind them, unless the relationship closes a loop. Pointing at a line thickens it and names its columns.
- **Picking** a table, column or line lights up what it connects to: the lines, the columns at both ends, and its entry in the index. Everything else fades. Picking works by clicking in the diagram, clicking an index entry, or Tab. Clicking an empty spot clears it. On very large diffs, over about 100 new tables with 20 columns each, only the picked item is highlighted, and the page says so.
- **Links:** pointing at a table, column, line or index group shows a `¶` link to it. Links are made of names (`#t-dim_customer`), so they still work on the page of a later run. Opening one picks its target.
- **Long types** are cut at 36 characters; pointing at one shows all of it.
- **Tables without relationships** sit together below the rest.
- **Status:** added is green with `+`, removed is red with `−` and struck through, changed is amber with `~` and shows both types (`text → bigint`). Removed relationships are dashed. Colour is never the only sign.
- **Statistics:** how many tables, columns and relationships are removed, changed and added. Columns of added and removed tables count too.
- **Index:** lists every removed, changed, then added table and relationship, then context tables. Each entry links to its place in the diagram, each group shows its size and can be collapsed (context tables start collapsed), and each changed table shows its column changes (`−1 +4`).
- **Fit diagram to window** scales the whole diagram to the window.
- All text is in the reader's monospace font.
- The page follows the reader's light or dark mode.
- Names and types are always escaped.
- With no changes, the page says *No changes.*

## Summary

`erd-diff.md` is the text for a pull request comment:

- a count of tables and relationships per status
- one row per table and relationship with a status, removed first, then changed, then added. A changed table lists up to 20 column changes; an added or removed table shows only its column count.
- at most 60,000 characters, because GitHub rejects comments over 65,536. Rows that don't fit are replaced by how many are left out.
- with no changes, *None.*
