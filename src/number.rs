use crate::Source;
use crate::play::{Game, spread, whole};
use deckly_sdk::prelude::*;
use serde_json::Value;

/// Five digits stay readable on a key.
const LIMITS: std::ops::RangeInclusive<i64> = -99_999..=99_999;

#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    min: Value,
    max: Value,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            min: 1.into(),
            max: 100.into(),
        }
    }
}

/// Its outcome is the number itself.
pub struct Number {
    min: i64,
    max: i64,
}

impl Number {
    fn span(&self) -> i64 {
        self.max - self.min + 1
    }
}

impl Game for Number {
    const ID: &'static str = "number";
    const NAME: &'static str = "Random Number";
    const TOOLTIP: &'static str = "Pick a whole number offline, both ends included.";
    const ICON: &'static str = "assets/number.svg";
    const BUSY: &'static str = "Picking…";
    type Settings = Settings;

    fn form(form: &mut Form) {
        form.number("min", "Minimum").range(LIMITS).default(1);
        form.number("max", "Maximum")
            .range(LIMITS)
            .default(100)
            .help("Both ends can come up. Must not be below the minimum.");
    }

    fn new(settings: &Settings) -> Result<Self, &'static str> {
        let min = whole(&settings.min, &LIMITS).ok_or("Minimum")?;
        let max = whole(&settings.max, &LIMITS).ok_or("Maximum")?;
        if min > max {
            return Err("Min > Max");
        }
        Ok(Self { min, max })
    }

    fn label(&self) -> String {
        format!("{} to {}", self.min, self.max)
    }

    fn play(&self, source: &mut impl Source) -> i64 {
        self.min - 1 + source.draw(self.span())
    }

    fn decoy(&self, frame: i64) -> i64 {
        self.min + spread(frame, self.span())
    }

    fn value(&self, number: i64) -> String {
        number.to_string()
    }

    fn picture(&self, number: Option<i64>) -> Option<&'static str> {
        number
            .is_none()
            .then_some(include_str!("../assets/number.svg"))
    }

    fn mark(&self, _: i64) -> Option<(&'static str, &'static str)> {
        None
    }
}
