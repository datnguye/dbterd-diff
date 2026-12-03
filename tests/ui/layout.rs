use crate::common::{big_erd, erd, link, table};
use dbterd_diff::data::files::read_erd;
use dbterd_diff::rules::compare::compare;
use dbterd_diff::ui::layout::{Card, Run, lay_out};
use dbterd_diff::ui::page::render;

fn assert_no_overlap(cards: &[Card]) {
    for (index, a) in cards.iter().enumerate() {
        for b in &cards[index + 1..] {
            let apart_x = a.x + a.width <= b.x || b.x + b.width <= a.x;
            let apart_y = a.y + a.height <= b.y || b.y + b.height <= a.y;
            assert!(apart_x || apart_y, "{a:?} overlaps {b:?}");
        }
    }
}

#[test]
fn cards_never_overlap_and_references_sit_left() {
    let erd = big_erd(500);
    let cards = lay_out(&erd).cards;
    assert_no_overlap(&cards);
    for index in 10..500 {
        assert!(cards[index / 10].x < cards[index].x);
    }
}

#[test]
fn loops_do_not_push_other_tables_out_of_order() {
    let tables = ["c", "a", "b"].map(|name| table(name, &[("id", "int")])).to_vec();
    let links = vec![
        link(("a", "id"), ("b", "id")),
        link(("b", "id"), ("a", "id")),
        link(("c", "id"), ("b", "id")),
        link(("a", "id"), ("a", "id")),
    ];
    let erd = erd(tables, links);
    let cards = lay_out(&erd).cards;
    assert_no_overlap(&cards);
    assert!(cards[2].x < cards[0].x);
    assert_eq!(render(&erd).matches("class=\"line\"").count(), 4);
}

fn assert_free(cards: &[Card], from: &Run, to: &Run, (left, right): (f64, f64)) {
    let (top, bottom) = (from.y.min(to.y), from.y.max(to.y));
    for card in cards {
        let beside = card.x + card.width <= left || card.x >= right;
        let above_or_below = card.y >= bottom || card.y + card.height <= top;
        assert!(beside || above_or_below, "{from:?} to {to:?} runs behind {card:?}");
    }
}

#[test]
fn lines_never_run_behind_cards() {
    let [base, head] = ["base", "head"]
        .map(|name| read_erd(format!("tests/fixtures/{name}.json").as_ref()).unwrap());
    let layout = lay_out(&compare(&base, &head));
    assert_no_overlap(&layout.cards);
    for route in layout.routes.iter().filter(|route| !route.closes_loop) {
        for pair in route.runs.windows(2) {
            assert_free(&layout.cards, &pair[0], &pair[0], (pair[0].from, pair[0].to));
            assert_free(&layout.cards, &pair[0], &pair[1], (pair[0].to, pair[1].from));
        }
    }
}

#[test]
fn a_rank_too_tall_for_one_column_is_split() {
    let names: Vec<String> = (0..100).map(|index| format!("fct_{index}")).collect();
    let mut tables = vec![table("dim", &[("id", "int")])];
    tables.extend(names.iter().map(|name| table(name, &[("dim_id", "int")])));
    let links = names.iter().map(|name| link((name, "dim_id"), ("dim", "id"))).collect();
    let cards = lay_out(&erd(tables, links)).cards;
    assert_no_overlap(&cards);
    assert!(cards.iter().all(|card| card.y + card.height < 6000.0));
}

#[test]
fn a_very_long_chain_does_not_overflow_the_stack() {
    let names: Vec<String> = (0..50_000).map(|index| format!("model_{index}")).collect();
    let tables = names.iter().map(|name| table(name, &[("id", "int")])).collect();
    let links = names.windows(2).map(|pair| link((&pair[1], "id"), (&pair[0], "id"))).collect();
    assert_eq!(lay_out(&erd(tables, links)).cards.len(), names.len());
}
