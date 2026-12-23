use super::*;
use deckly_sdk::testing::Harness;
use serde_json::Value;
use serde_json::json;
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(2);
/// Several animation frames: enough for a timer that still runs to show.
const QUIET: Duration = Duration::from_millis(200);

/// The next result on a key, past any animation frames.
fn result(deck: &Harness, key: &str) -> Face {
    loop {
        let face = deck.face(key, WAIT).unwrap();
        if !face.detail.as_deref().is_some_and(|d| d.ends_with('…')) {
            return face;
        }
    }
}

fn value(deck: &Harness, key: &str) -> String {
    result(deck, key).value.unwrap()
}

#[test]
fn offline_default_roll() {
    let mut deck = Harness::start(plugin::<Random>());
    deck.appear("k", "roll", json!({}));
    deck.press("k");
    let ready = deck.face("k", WAIT).unwrap();
    assert_eq!(ready.label.as_deref(), Some("1D20"));
    let total = value(&deck, "k").parse::<i32>().unwrap();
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
    let total = value(&deck, "k").parse::<i32>().unwrap();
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
        let face = result(&deck, "k");
        assert_eq!(face.value.as_deref(), Some(total));
        assert_eq!(face.detail.as_deref(), Some(detail));
    }
    deck.change_settings("k", json!({"count":2}));
    assert_eq!(deck.face("k", WAIT).unwrap().value.as_deref(), Some("Roll"));
    deck.press("k");
    let pair = result(&deck, "k");
    assert_eq!(pair.value.as_deref(), Some("20"));
    assert_eq!(pair.detail.as_deref(), Some("Total"));
    deck.appear("other", "roll", json!({"die":"D100"}));
    deck.face("other", WAIT).unwrap();
    deck.press("other");
    assert_eq!(result(&deck, "other").detail.as_deref(), Some("Total"));
    deck.finish().unwrap();
}

#[test]
fn preset_and_custom_limits_show_signed_totals_and_explain_excess() {
    let mut deck = Harness::start(plugin::<Maximum>());
    deck.appear("k", "roll", json!({}));
    deck.face("k", WAIT).unwrap();
    for (mut settings, expected) in [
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
        settings["animate"] = false.into();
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

/// Draws from known places in whatever range is asked for.
#[derive(Default)]
struct Script(usize);
impl Source for Script {
    fn draw(&mut self, sides: i64) -> i64 {
        let percent = [0, 99, 50, 25, 75][self.0 % 5];
        self.0 += 1;
        1 + sides * percent / 100
    }
}

/// Checks the first five results of a key in instant mode, then that an
/// animated key ends on the same ones, also after an interrupted animation.
fn same_results(action: &str, settings: Value, expected: [&str; 5]) {
    let with = |key: &str, value: Value| {
        let mut settings = settings.clone();
        settings[key] = value;
        settings
    };
    let mut deck = Harness::start(plugin::<Script>());
    deck.appear("instant", action, with("animate", false.into()));
    deck.face("instant", WAIT).unwrap();
    let mut shown = "";
    for expected in expected {
        deck.press("instant");
        if expected == shown {
            // The SDK does not send a face equal to the one shown.
            assert!(deck.recv(QUIET).is_none());
            continue;
        }
        let face = deck.face("instant", WAIT).unwrap();
        assert_eq!(face.value.as_deref(), Some(expected));
        shown = expected;
    }
    deck.appear("animated", action, with("animation_ms", 200.into()));
    deck.face("animated", WAIT).unwrap();
    for expected in &expected[..2] {
        deck.press("animated");
        let first = deck.face("animated", WAIT).unwrap();
        assert!(first.detail.unwrap().ends_with('…'));
        assert_eq!(value(&deck, "animated"), *expected);
    }
    deck.press("animated"); // Draws the third result, which is never shown.
    deck.press("animated");
    assert_eq!(value(&deck, "animated"), expected[3]);
    deck.press("animated");
    assert_eq!(value(&deck, "animated"), expected[4]);
    deck.finish().unwrap();
}

#[test]
fn animation_does_not_change_this_or_later_rolls() {
    same_results("roll", json!({}), ["1", "20", "11", "6", "16"]);
    same_results(
        "roll",
        json!({"die":"D6","count":2,"modifier":3}),
        ["10", "9", "9", "13", "10"],
    );
}

#[test]
fn coin_flip_shows_heads_or_tails_the_same_with_animation() {
    same_results(
        "coin",
        json!({}),
        ["Heads", "Tails", "Tails", "Heads", "Tails"],
    );
    let mut deck = Harness::start(plugin::<Random>());
    deck.appear("k", "coin", json!({}));
    assert_eq!(deck.face("k", WAIT).unwrap().value.as_deref(), Some("Flip"));
    deck.press("k");
    assert!(["Heads", "Tails"].contains(&value(&deck, "k").as_str()));
    deck.finish().unwrap();
}

#[test]
fn random_number_covers_its_range_the_same_with_animation() {
    same_results("number", json!({}), ["1", "100", "51", "26", "76"]);
    same_results(
        "number",
        json!({"min":-5,"max":5}),
        ["-5", "5", "0", "-3", "3"],
    );
    let widest = json!({"min":-99999,"max":99999});
    same_results(
        "number",
        widest,
        ["-99999", "98000", "0", "-50000", "50000"],
    );
}

#[test]
fn the_highest_number_can_come_up_and_equal_ends_are_a_range() {
    let mut deck = Harness::start(plugin::<Maximum>());
    deck.appear(
        "k",
        "number",
        json!({"min":-99999,"max":99999,"animate":false}),
    );
    let ready = deck.face("k", WAIT).unwrap();
    assert_eq!(ready.label.as_deref(), Some("-99999 to 99999"));
    assert_eq!(ready.value.as_deref(), Some("Pick"));
    deck.press("k");
    assert_eq!(value(&deck, "k"), "99999");
    deck.change_settings("k", json!({"min":7,"max":7}));
    deck.face("k", WAIT).unwrap();
    deck.press("k");
    assert_eq!(value(&deck, "k"), "7");
    deck.finish().unwrap();
}

#[test]
fn invalid_ranges_and_animations_alert_without_drawing() {
    use deckly_sdk::protocol::PluginMessage;
    let mut deck = Harness::start(plugin::<NeverRoll>());
    for (i, (action, bad, reason)) in [
        ("number", json!({"min":2,"max":1}), "Min > Max"),
        ("number", json!({"min":-100000}), "Minimum"),
        ("number", json!({"min":i64::MIN,"max":i64::MAX}), "Minimum"),
        ("number", json!({"min":null}), "Minimum"),
        ("number", json!({"max":100000}), "Maximum"),
        ("number", json!({"max":u64::MAX}), "Maximum"),
        ("number", json!({"max":"9"}), "Maximum"),
        ("number", json!({"max":1.5}), "Maximum"),
        ("number", json!({"animation_ms":99}), "Duration"),
        ("roll", json!({"animation_ms":2001}), "Duration"),
        ("coin", json!({"animation_ms":-500}), "Duration"),
        ("coin", json!({"animation_ms":"500"}), "Duration"),
        ("coin", json!({"animate":"no"}), "Animation"),
    ]
    .into_iter()
    .enumerate()
    {
        let k = i.to_string();
        deck.appear(&k, action, bad);
        deck.press(&k);
        let face = deck.face(&k, WAIT).unwrap();
        assert_eq!(face.value.as_deref(), Some("Fix"));
        assert_eq!(face.detail.as_deref(), Some(reason));
        assert!(
            matches!(deck.recv(WAIT).unwrap().message, PluginMessage::ShowAlert { context } if context == k)
        );
    }
    assert!(deck.recv(QUIET).is_none());
    deck.finish().unwrap();
}

#[test]
fn a_press_during_an_animation_starts_it_again_and_leaves_no_timer() {
    let mut deck = Harness::start(plugin::<Script>());
    deck.appear("k", "number", json!({"animation_ms":300}));
    deck.face("k", WAIT).unwrap();
    deck.press("k");
    for _ in 0..2 {
        let frame = deck.face("k", WAIT).unwrap();
        assert_eq!(frame.detail.as_deref(), Some("Picking…"));
    }
    let pressed = Instant::now();
    deck.press("k");
    assert_eq!(value(&deck, "k"), "100");
    assert!(pressed.elapsed() >= Duration::from_millis(300));
    assert!(deck.recv(QUIET).is_none());
    deck.finish().unwrap();
}

#[test]
fn a_key_that_disappears_or_is_edited_stops_its_animation() {
    let mut deck = Harness::start(plugin::<Script>());
    for action in ["roll", "coin", "number"] {
        // Another key takes its place, or the same one comes back.
        for next in ["other", "k"] {
            deck.appear("k", action, json!({}));
            let ready = deck.face("k", WAIT).unwrap();
            assert_eq!(ready.detail, None);
            deck.press("k");
            deck.face("k", WAIT).unwrap();
            deck.disappear("k");
            deck.appear(next, action, json!({}));
            while deck.face(next, WAIT).unwrap() != ready {}
            assert!(deck.recv(QUIET).is_none());

            deck.press(next);
            deck.face(next, WAIT).unwrap();
            deck.change_settings(next, json!({"animation_ms":100}));
            while deck.face(next, WAIT).unwrap() != ready {}
            assert!(deck.recv(QUIET).is_none());
        }
    }
    deck.finish().unwrap();
}

#[test]
fn animations_take_half_a_second_unless_changed_and_do_not_mix_keys() {
    let mut deck = Harness::start(plugin::<Script>());
    deck.appear("slow", "number", json!({}));
    deck.appear("quick", "coin", json!({"animation_ms":100}));
    deck.appear("instant", "roll", json!({"animate":false}));
    deck.face("instant", WAIT).unwrap();
    let pressed = Instant::now();
    for key in ["slow", "quick", "instant"] {
        deck.press(key);
    }
    assert_eq!(value(&deck, "instant"), "1");
    assert_eq!(value(&deck, "quick"), "Heads");
    assert_eq!(value(&deck, "slow"), "1");
    let took = pressed.elapsed();
    assert!((500..1500).contains(&took.as_millis()), "{took:?}");
    for action in ["roll", "coin", "number"] {
        let form = serde_json::to_value(deck.form(action).unwrap()).unwrap();
        let fields = form["fields"].as_array().unwrap();
        let field = |key: &str| fields.iter().find(|f| f["key"] == key).unwrap();
        assert_eq!(field("animate")["default"], true);
        assert_eq!(field("animation_ms")["default"], 500);
    }
    deck.finish().unwrap();
}

/// Not a check: draws faces for a person to look at. See the README.
#[test]
#[ignore = "writes target/preview.png"]
fn preview() {
    /// The face after some presses: the last result, or a frame before it.
    fn shot<S: Source>(action: &str, settings: Value, presses: usize, frame: bool) -> Face {
        let mut deck = Harness::start(plugin::<S>());
        deck.appear("k", action, settings);
        let mut face = deck.face("k", WAIT).unwrap();
        for _ in 0..presses {
            deck.press("k");
            face = if frame {
                deck.face("k", WAIT).unwrap();
                deck.face("k", WAIT).unwrap()
            } else {
                result(&deck, "k")
            };
        }
        face
    }
    let widest = json!({"min":-99999,"max":99999});
    preview::write(&[
        vec![
            shot::<Script>("roll", json!({}), 0, false),
            shot::<Script>("roll", json!({}), 1, true),
            shot::<Script>("roll", json!({"die":"D6","count":2,"modifier":3}), 1, false),
            shot::<Script>("roll", json!({}), 2, false),
            shot::<Script>("roll", json!({}), 1, false),
            shot::<Maximum>(
                "roll",
                json!({"die":"D100","count":100,"modifier":-1}),
                1,
                false,
            ),
        ],
        vec![
            shot::<Script>("coin", json!({}), 0, false),
            shot::<Script>("coin", json!({}), 1, true),
            shot::<Script>("coin", json!({}), 1, false),
            shot::<Script>("coin", json!({}), 2, false),
            shot::<Script>("coin", json!({"animate":"no"}), 0, false),
            shot::<Script>("coin", json!({"animation_ms":0}), 0, false),
        ],
        vec![
            shot::<Script>("number", json!({}), 0, false),
            shot::<Script>("number", json!({}), 1, true),
            shot::<Script>("number", json!({}), 3, false),
            shot::<Script>("number", widest.clone(), 1, true),
            shot::<Script>("number", widest, 1, false),
            shot::<Script>("number", json!({"min":2,"max":1}), 0, false),
        ],
    ]);
}
