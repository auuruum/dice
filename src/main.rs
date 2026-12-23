mod coin;
mod number;
mod play;
mod roll;

use deckly_sdk::prelude::*;
use play::Play;

/// Where results come from. Each key has its own.
trait Source: Default + Send + 'static {
    /// A whole number from 1 to `sides`, all equally likely.
    fn draw(&mut self, sides: i64) -> i64;
}

#[derive(Default)]
struct Random;

impl Source for Random {
    fn draw(&mut self, sides: i64) -> i64 {
        rand::random_range(1..=sides)
    }
}

fn plugin<S: Source>() -> Plugin {
    Plugin::new("com.auuruum.dice", "Dice")
        .version(env!("CARGO_PKG_VERSION"))
        .author(env!("CARGO_PKG_AUTHORS"))
        .license(env!("CARGO_PKG_LICENSE"))
        .description(env!("CARGO_PKG_DESCRIPTION"))
        .category("Fun")
        .icon("assets/plugin.svg")
        .action::<Play<roll::Roll, S>>()
        .action::<Play<coin::Coin, S>>()
        .action::<Play<number::Number, S>>()
}

fn main() {
    plugin::<Random>().run_or_exit()
}

#[cfg(test)]
mod preview;
#[cfg(test)]
mod tests;
