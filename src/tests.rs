use super::*;
use deckly_sdk::testing::Harness;
use serde_json::json;
use std::time::Duration;

const WAIT: Duration = Duration::from_secs(2);

#[test]
fn offline_default_roll() {
    let mut deck = Harness::start(plugin::<Random>());
    deck.appear("k", "roll", json!({}));
    deck.press("k");
    let ready = deck.face("k", WAIT).unwrap();
    assert_eq!(ready.label.as_deref(), Some("1D20"));
    let total = deck
        .face("k", WAIT)
        .unwrap()
        .value
        .unwrap()
        .parse::<i32>()
        .unwrap();
    assert!((1..=20).contains(&total));
    deck.finish().unwrap();
}

#[derive(Default)]
struct Maximum;
impl Source for Maximum {
    fn draw(&mut self, sides: i64) -> i64 {
        sides
    }
}

#[test]
fn pools_apply_the_modifier_once() {
    let mut deck = Harness::start(plugin::<Maximum>());
    deck.appear(
        "k",
        "roll",
        json!({"die":"custom","sides":17,"count":3,"modifier":-4}),
    );
    deck.press("k");
    assert_eq!(
        deck.face("k", WAIT).unwrap().label.as_deref(),
        Some("3D17-4")
    );
    let total = deck
        .face("k", WAIT)
        .unwrap()
        .value
        .unwrap()
        .parse::<i32>()
        .unwrap();
    assert_eq!(total, 47);
    deck.finish().unwrap();
}

#[derive(Default)]
struct NeverRoll;
impl Source for NeverRoll {
    fn draw(&mut self, _: i64) -> i64 {
        panic!("invalid settings consumed randomness")
    }
}

#[test]
fn rejects_bad_fields_and_unprintable_totals_before_drawing() {
    use deckly_sdk::protocol::PluginMessage;
    let mut deck = Harness::start(plugin::<NeverRoll>());
    for (i, bad) in [
        json!({"die":"D3"}),
        json!({"die":20}),
        json!({"count":null}),
        json!({"count":"1"}),
        json!({"count":0}),
        json!({"count":101}),
        json!({"count":u64::MAX}),
        json!({"die":"custom","sides":1}),
        json!({"die":"custom","sides":1001}),
        json!({"sides":false}),
        json!({"modifier":1.5}),
        json!({"modifier":-1000}),
        json!({"modifier":1000}),
        json!({"modifier":i64::MIN}),
        json!({"count":100,"die":"D100"}),
    ]
    .into_iter()
    .enumerate()
    {
        let k = i.to_string();
        deck.appear(&k, "roll", bad);
        deck.press(&k);
        assert_eq!(deck.face(&k, WAIT).unwrap().value.as_deref(), Some("Fix"));
        assert!(
            matches!(deck.recv(WAIT).unwrap().message,PluginMessage::ShowAlert{context} if context==k)
        );
    }
    deck.finish().unwrap();
}

#[derive(Default)]
struct Sequence(usize);
impl Source for Sequence {
    fn draw(&mut self, _: i64) -> i64 {
        let n = [20, 1, 16, 1, 19][self.0];
        self.0 += 1;
        n
    }
}

#[test]
fn only_single_d20_naturals_highlight_even_when_modified() {
    let mut deck = Harness::start(plugin::<Sequence>());
    deck.appear("k", "roll", json!({"modifier":4}));
    deck.face("k", WAIT).unwrap();
    for (total, detail) in [("24", "NAT 20"), ("5", "NAT 1"), ("20", "Total")] {
        deck.press("k");
        let face = deck.face("k", WAIT).unwrap();
        assert_eq!(face.value.as_deref(), Some(total));
        assert_eq!(face.detail.as_deref(), Some(detail));
    }
    deck.change_settings("k", json!({"count":2}));
    assert_eq!(deck.face("k", WAIT).unwrap().value.as_deref(), Some("Roll"));
    deck.press("k");
    let pair = deck.face("k", WAIT).unwrap();
    assert_eq!(pair.value.as_deref(), Some("20"));
    assert_eq!(pair.detail.as_deref(), Some("Total"));
    deck.appear("other", "roll", json!({"die":"D100"}));
    deck.face("other", WAIT).unwrap();
    deck.press("other");
    assert_eq!(
        deck.face("other", WAIT).unwrap().detail.as_deref(),
        Some("Total")
    );
    deck.finish().unwrap();
}

#[test]
fn preset_and_custom_limits_show_signed_totals_and_explain_excess() {
    let mut deck = Harness::start(plugin::<Maximum>());
    deck.appear("k", "roll", json!({}));
    deck.face("k", WAIT).unwrap();
    for (settings, expected) in [
        (json!({"die":"D4"}), "4"),
        (json!({"die":"D6"}), "6"),
        (json!({"die":"D8"}), "8"),
        (json!({"die":"D10"}), "10"),
        (json!({"die":"D12"}), "12"),
        (json!({"die":"D20"}), "20"),
        (json!({"die":"D100","count":100,"modifier":-1}), "9999"),
        (
            json!({"die":"custom","sides":1000,"count":9,"modifier":999}),
            "9999",
        ),
        (json!({"die":"custom","sides":2,"modifier":-999}), "-997"),
    ] {
        deck.change_settings("k", settings);
        deck.face("k", WAIT).unwrap();
        deck.press("k");
        assert_eq!(
            deck.face("k", WAIT).unwrap().value.as_deref(),
            Some(expected)
        );
    }
    deck.change_settings("k", json!({"count":100,"die":"D100"}));
    assert_eq!(
        deck.face("k", WAIT).unwrap().detail.as_deref(),
        Some("Max 9999")
    );
    deck.finish().unwrap();
}
