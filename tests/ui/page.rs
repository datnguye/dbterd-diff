use crate::common::{big_erd, erd, link, table};
use dbterd_diff::data::Erd;
use dbterd_diff::rules::compare::compare;
use dbterd_diff::ui::page::render;

#[test]
fn marks_changes_and_escapes_names() {
    let mut base = erd(vec![table("dim", &[("id", "int"), ("old", "int")])], vec![]);
    base.tables[0].columns[0].is_primary_key = true;
    let mut head = erd(
        vec![table("dim", &[("id", "text")]), table("<script>", &[("dim_id", "unknown")])],
        vec![
            link(("<script>", "dim_id"), ("dim", "id")),
            link(("<script>", "gone"), ("dim", "id")),
        ],
    );
    head.tables[0].columns[0].is_primary_key = true;
    head.tables[1].columns[0].is_foreign_key = true;
    for (item, cardinality) in head.relationships.iter_mut().zip(["0n", "1n"]) {
        item.cardinality = cardinality.to_string();
    }
    let page = render(&compare(&base, &head));

    for expected in [
        "<g id=\"t-dim\" class=\"changed\"",
        "<g id=\"t--script-\" class=\"added\"",
        "<g id=\"r--script--dim_id-dim\" class=\"added\"",
        "int → text",
        "# id",
        "→ dim_id",
        ">0..N</text>",
        "href=\"#r--script--dim_id-dim\">&lt;script&gt; → dim</a>",
    ] {
        assert!(page.contains(expected), "missing {expected}");
    }
    assert!(!page.contains("<script"));
    assert!(!page.contains("unknown<"));
}

#[test]
fn every_cardinality_has_2_ends() {
    for (cardinality, ends) in [("01", ["1", "0..N"]), ("11", ["1", "1"]), ("nn", ["N", "N"])] {
        let mut changed = link(("a", "id"), ("a", "id"));
        changed.cardinality = cardinality.to_string();
        let page = render(&erd(vec![table("a", &[("id", "int")])], vec![changed]));
        let found: Vec<&str> = page
            .split("class=\"end\"")
            .skip(1)
            .filter_map(|part| part.split(['>', '<']).nth(1))
            .collect();
        assert_eq!(found, ends);
    }
}

#[test]
fn says_when_nothing_changed() {
    assert!(render(&Erd::default()).contains("No changes."));
}

#[test]
fn cuts_long_types_and_keeps_them_on_hover() {
    let long = "struct<street:string,city:string,country:string>";
    let page = render(&erd(vec![table("a", &[("address", long)])], vec![]));
    assert!(page.contains("struct&lt;street:string,city:string,cou…<title>struct&lt;street"));
}

#[test]
fn picking_lights_up_what_is_connected() {
    let tables = vec![
        table("dim", &[("id", "int"), ("name", "int")]),
        table("fct", &[("other", "int"), ("dim_id", "int")]),
        table("alone", &[("id", "int")]),
    ];
    let page = render(&erd(tables, vec![link(("fct", "dim_id"), ("dim", "id"))]));
    for expected in [
        "body:has(#c-dim-id:focus) { #c-fct-dim_id, #r-fct-dim_id-dim { --lit: 1; } #t-dim, #t-fct { --near: 1; } }",
        "body:has(#c-fct-dim_id:focus) { #c-dim-id, #r-fct-dim_id-dim { --lit: 1; }",
        "body:has(#r-fct-dim_id-dim:focus) { #c-dim-id, #c-fct-dim_id, #i-r-fct-dim_id-dim {",
        "body:has(#t-dim:focus) { #c-fct-dim_id, #i-t-dim, #r-fct-dim_id-dim {",
        "body:has(#t-alone:focus) { #i-t-alone { --lit: 1; } }",
        "<details id=\"unchanged\">\n<summary class=\"\"><h2>Connected, unchanged ",
        "<g id=\"c-dim-id\" class=\"\" tabindex=\"0\"",
        "<g id=\"c-dim-name\" class=\"\" tabindex=\"-1\"",
    ] {
        assert!(page.contains(expected), "missing {expected}");
    }
}

#[test]
fn counts_the_changes() {
    let base = erd(vec![table("a", &[("id", "int"), ("old", "int")]), table("gone", &[])], vec![]);
    let head = erd(vec![table("a", &[("id", "text"), ("x", "int"), ("y", "int")])], vec![]);
    let page = render(&compare(&base, &head));
    for expected in [
        "Tables</th><td class=\"removed\">1</td><td class=\"changed\">1</td><td class=\"\">0</td>",
        "Columns</th><td class=\"removed\">1</td><td class=\"changed\">1</td><td class=\"added\">2</td>",
        "<b class=\"removed\">−1</b> <b class=\"changed\">~1</b> <b class=\"added\">+2</b>",
        "<details id=\"changed\" open>\n<summary class=\"changed\"><h2>~ Changed ",
    ] {
        assert!(page.contains(expected), "missing {expected}");
    }
}

#[test]
fn every_link_has_one_target() {
    let columns = [("a.b", "int"), ("a-b", "int")];
    let tables = vec![table("dim", &columns), table("fct", &columns)];
    let page = render(&erd(tables, vec![link(("fct", "a.b"), ("dim", "a.b"))]));
    for part in page.split("href=\"#").skip(1) {
        let id = part.split('"').next().unwrap();
        assert_eq!(page.matches(&format!(" id=\"{id}\"")).count(), 1, "{id}");
    }
    assert!(page.contains("id=\"c-dim-a-b-2\""));
}

#[test]
fn a_changed_type_shows_both_types() {
    let base = erd(vec![table("a", &[("at", "timestamp without time zone")])], vec![]);
    let head = erd(vec![table("a", &[("at", "timestamp with time zone")])], vec![]);
    let page = render(&compare(&base, &head));
    assert!(page.contains(">timestamp without time zone → timestamp with time zone</text>"));
}

#[test]
fn a_huge_page_says_it_cannot_highlight_connections() {
    let page = render(&big_erd(2000));
    assert!(page.contains("This diff is too big to highlight connections."));
    assert!(!page.contains("body:has(#t-"));
}
