# 0004. Write one static page

- Status: Accepted
- Date: 2026-12-03

## Context

GitHub strips styles and SVG from comments, so the comment links to the page instead. `actions/upload-artifact@v7` with `archive: false` uploads a single HTML file that opens in the browser, if it has no links to other CSS or JS files (GitHub changelog, 2026-02-26, seen 2026-12-03).

## Decision

The page is a single HTML file with inline CSS and SVG: no scripts, no fonts, no network requests.

## Consequences

It opens from a CI artifact, an email or a disk. Interactions are limited to what HTML and CSS can do.

## Revisit when

Reviewers need something CSS cannot do, such as searching or filtering a very large diagram.
