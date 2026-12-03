# 0003. Read dbterd JSON, never dbt artifacts

- Status: Accepted
- Date: 2026-12-03

## Context

dbterd already handles every manifest version, relationship algorithm and selection rule. Its `json` target writes the result in a published, schema-validated shape. Checked on the jaffle-shop sample: nodes have `id`, `name` and `columns` (`name`, `data_type`, `is_primary_key`, `is_foreign_key`); edges have `from_id`, `to_id`, `from_columns`, `to_columns` and `cardinality`.

## Decision

The only input is 2 of those payloads. dbterd makes sure both sides were built the same way: the same options, and warehouse catalogs on both sides or neither.

## Consequences

No dbt parsing in Rust, and any dbterd algorithm works. A breaking change to the JSON payload breaks this tool.

## Revisit when

The comparison needs something the payload lacks.
