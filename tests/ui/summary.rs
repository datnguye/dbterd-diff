use crate::common::{big_erd, erd, link, table};
use dbterd_diff::data::Erd;
use dbterd_diff::rules::compare::compare;
use dbterd_diff::ui::summary::{MAX_LENGTH, summarize};

#[test]
fn lists_the_riskiest_changes_first() {
    let base = erd(
        vec![table("dim", &[("id", "int")]), table("fct", &[("dim_id", "int"), ("old", "int")])],
        vec![link(("fct", "dim_id"), ("dim", "id"))],
    );
    let head = erd(
        vec![
            table("dim", &[("id", "int")]),
            table("fct", &[("dim_id", "array<int>"), ("a|b", "int")]),
            table("new", &[("id", "int")]),
        ],
        vec![],
    );
    let expected = "### ERD changes

Tables: 1 changed, 1 added · Relationships: 1 removed

| Change | What | Details |
|---|---|---|
| removed | `fct` → `dim` | on `dim_id` |
| changed | `fct` | changed `dim_id` (`int → array<int>`), removed `old`, added `a\\|b` |
| added | `new` | 1 column |
";
    assert_eq!(summarize(&compare(&base, &head)), expected);
}

#[test]
fn says_when_nothing_changed() {
    assert_eq!(summarize(&Erd::default()), "### ERD changes\n\nNone.\n");
}

#[test]
fn fits_in_a_pull_request_comment() {
    let summary = summarize(&compare(&Erd::default(), &big_erd(5000)));
    assert!(summary.len() <= MAX_LENGTH);
    assert!(summary.ends_with("more, see the full diagram.\n"));
}

#[test]
fn keeps_each_row_on_1_short_line() {
    let names: Vec<String> = (0..4000).map(|index| format!("column_{index}")).collect();
    let mut columns: Vec<(&str, &str)> = vec![("id", "int")];
    let base = erd(vec![table("a", &columns)], vec![]);
    columns[0].1 = "struct<\n  a int\n>";
    columns.extend(names.iter().map(|name| (name.as_str(), "int")));
    let summary = summarize(&compare(&base, &erd(vec![table("a", &columns)], vec![])));
    assert!(summary.contains("changed `id` (`int → struct< a int >`), added `column_0`"));
    assert!(summary.ends_with("added `column_18`, and 3981 more |\n"));
}
