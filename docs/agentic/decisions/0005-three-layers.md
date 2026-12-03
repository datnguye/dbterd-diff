# 0005. Split the code into 3 layers

- Status: Accepted
- Date: 2026-12-03

## Context

The first version kept each step in one flat file, and the page and layout files each did several jobs. `lms-driver` already uses 3 layers.

## Decision

- `src/ui/` (page, summary, diagram layout) uses `src/rules/` (what counts as a change), which uses `src/data/` (ERDs and files). Never the other way. `ui` may use the ERD types from `data`.
- Only `data/files.rs` touches files, and only `main.rs` reads arguments and connects the layers.
- `tests/` mirrors `src/`.

## Consequences

A change to the look stays in `ui`, and a change to the rules stays in `rules`. Each is tested without files.

## Revisit when

A change regularly touches every layer.
