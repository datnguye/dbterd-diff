# Ontology

One set of words for the spec, the code and the page. The page uses the Term, code uses the Identifier.

| Term | Identifier | Definition |
|---|---|---|
| ERD | `Erd` | The tables and relationships of a dbt project, as dbterd sees them. |
| Base | `base` | The ERD to compare against, usually the main branch. |
| Head | `head` | The ERD with the change, usually the pull request. |
| Table | `Table` | A dbt model or source in an ERD. |
| Column | `Column` | A column of a table, with its type. |
| Relationship | `Relationship` | A link from the columns of one table to the columns of the table it references. |
| Status | `Status` | Removed, changed, added, or unchanged. |
| Context table | — | An unchanged table, shown because an added, removed or changed relationship touches it. |
| Page | `erd-diff.html` | The HTML file with the diagram. |
| Index | — | The list of changes beside the diagram. |
| Summary | `erd-diff.md` | The markdown text for a pull request comment. |

## Retired terms

| Retired term | Use instead |
|---|---|
