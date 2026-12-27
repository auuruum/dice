use crate::Source;
use crate::draw;
use crate::play::Game;
use deckly_sdk::prelude::*;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Settings {}

/// Its outcome is 1 for heads and 2 for tails.
pub struct Coin;

impl Game for Coin {
    const ID: &'static str = "coin";
    const NAME: &'static str = "Coin Flip";
    const TOOLTIP: &'static str = "Flip a coin offline: heads or tails.";
    const ICON: &'static str = "assets/coin.svg";
    const BUSY: &'static str = "Flipping…";
    type Settings = Settings;

    fn form(_: &mut Form) {}

    fn new(_: &Settings) -> Result<Self, &'static str> {
        Ok(Self)
    }

    fn label(&self) -> String {
        "Coin".into()
    }

    fn play(&self, source: &mut impl Source) -> i64 {
        source.draw(2)
    }

    fn decoy(&self, frame: i64) -> i64 {
        1 + frame.rem_euclid(2)
    }

    fn value(&self, side: i64) -> String {
        if side == 1 { "Heads" } else { "Tails" }.into()
    }

    fn picture(&self, side: Option<i64>) -> Option<&'static str> {
        Some(if side == Some(2) {
            include_str!("../assets/tails.svg")
        } else {
            include_str!("../assets/coin.svg")
        })
    }

    fn mark(&self, side: i64) -> Option<(&'static str, &'static str)> {
        Some((if side == 1 { "Heads" } else { "Tails" }, draw::WHITE))
    }
}
