use crate::Source;
use crate::play::{Game, spread, whole};
use deckly_sdk::prelude::*;
use serde_json::Value;

const DICE: [(&str, i64); 7] = [
    ("D4", 4),
    ("D6", 6),
    ("D8", 8),
    ("D10", 10),
    ("D12", 12),
    ("D20", 20),
    ("D100", 100),
];

#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    die: Value,
    sides: Value,
    count: Value,
    modifier: Value,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            die: "D20".into(),
            sides: 6.into(),
            count: 1.into(),
            modifier: 0.into(),
        }
    }
}

/// Its outcome is the sum of the dice, before the modifier.
pub struct Roll {
    count: i64,
    sides: i64,
    modifier: i64,
}

const COUNT: std::ops::RangeInclusive<i64> = 1..=100;
const SIDES: std::ops::RangeInclusive<i64> = 2..=1000;
const MODIFIER: std::ops::RangeInclusive<i64> = -999..=999;

impl Game for Roll {
    const ID: &'static str = "roll";
    const NAME: &'static str = "Roll Dice";
    const TOOLTIP: &'static str = "Roll offline and show the total, including the modifier.";
    const ICON: &'static str = "assets/roll.svg";
    const READY: &'static str = "Roll";
    const BUSY: &'static str = "Rolling…";
    type Settings = Settings;

    fn form(form: &mut Form) {
        let mut die = form.choice("die", "Die");
        for (name, _) in DICE {
            die = die.option(name, name);
        }
        die.option("custom", "Custom").default("D20");
        form.number("sides", "Custom sides")
            .range(SIDES)
            .default(6)
            .visible_when("die", "custom");
        form.number("count", "Dice").range(COUNT).default(1);
        form.number("modifier", "Modifier")
            .range(MODIFIER)
            .default(0)
            .help("Added once. Maximum possible total: 9999.");
    }

    fn new(settings: &Settings) -> Result<Self, &'static str> {
        let count = whole(&settings.count, &COUNT).ok_or("Count")?;
        let modifier = whole(&settings.modifier, &MODIFIER).ok_or("Modifier")?;
        let custom = whole(&settings.sides, &SIDES).ok_or("Sides")?;
        let sides = match settings.die.as_str().ok_or("Die")? {
            "custom" => custom,
            name => {
                DICE.iter()
                    .find(|(label, _)| *label == name)
                    .ok_or("Die")?
                    .1
            }
        };
        // The minimum is at least -998. Keep every possible result to four characters.
        if count * sides + modifier > 9999 {
            return Err("Max 9999");
        }
        Ok(Self {
            count,
            sides,
            modifier,
        })
    }

    fn label(&self) -> String {
        let mut label = format!("{}D{}", self.count, self.sides);
        if self.modifier != 0 {
            label.push_str(&format!("{:+}", self.modifier));
        }
        label
    }

    fn play(&self, source: &mut impl Source) -> i64 {
        (0..self.count).map(|_| source.draw(self.sides)).sum()
    }

    fn decoy(&self, frame: i64) -> i64 {
        self.count + spread(frame, self.count * (self.sides - 1) + 1)
    }

    fn value(&self, raw: i64) -> String {
        (raw + self.modifier).to_string()
    }

    fn finish(&self, face: Face, raw: i64) -> Face {
        match (self.count, self.sides, raw) {
            (1, 20, 20) => face
                .detail("NAT 20")
                // Light text: Deckly's black outline smears dark small print.
                .background(Color::rgb(98, 50, 0))
                .color(Color::rgb(255, 232, 110)),
            (1, 20, 1) => face
                .detail("NAT 1")
                .background(Color::rgb(140, 25, 55))
                .color(Color::rgb(255, 255, 255)),
            _ => face.detail("Total"),
        }
    }
}
