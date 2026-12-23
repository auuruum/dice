use crate::Source;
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
    const READY: &'static str = "Flip";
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

    fn finish(&self, face: Face, side: i64) -> Face {
        let face = face.detail("Result");
        if side == 1 {
            // Light text: Deckly's black outline smears dark small print.
            face.background(Color::rgb(116, 78, 12))
                .color(Color::rgb(255, 226, 140))
        } else {
            face
        }
    }
}
