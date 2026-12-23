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

// Preserve mistyped fields: the SDK would replace them with defaults
// before the action could reject the roll if these were typed numbers.
#[derive(Clone, Serialize, Deserialize)]
struct Settings {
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

struct Pool {
    count: i64,
    sides: i64,
    modifier: i64,
}

const COUNT: std::ops::RangeInclusive<i64> = 1..=100;
const SIDES: std::ops::RangeInclusive<i64> = 2..=1000;
const MODIFIER: std::ops::RangeInclusive<i64> = -999..=999;

impl Settings {
    fn pool(&self) -> Result<Pool, &'static str> {
        let count = self
            .count
            .as_i64()
            .filter(|n| COUNT.contains(n))
            .ok_or("Count")?;
        let modifier = self
            .modifier
            .as_i64()
            .filter(|n| MODIFIER.contains(n))
            .ok_or("Modifier")?;
        let custom = self
            .sides
            .as_i64()
            .filter(|n| SIDES.contains(n))
            .ok_or("Sides")?;
        let sides = match self.die.as_str().ok_or("Die")? {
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
        Ok(Pool {
            count,
            sides,
            modifier,
        })
    }
}

trait Source: Default + Send + 'static {
    fn draw(&mut self, sides: i64) -> i64;
}

#[derive(Default)]
struct Random;

impl Source for Random {
    fn draw(&mut self, sides: i64) -> i64 {
        rand::random_range(1..=sides)
    }
}

#[derive(Default)]
struct Roll<S> {
    source: S,
    raw: Option<i64>,
}

impl<S: Source> Action for Roll<S> {
    const ID: &'static str = "roll";
    const NAME: &'static str = "Roll Dice";
    const TOOLTIP: &'static str = "Roll offline and show the total, including the modifier.";
    const ICON: &'static str = "assets/roll.svg";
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

    fn key_down(&mut self, key: &Key<Self>) {
        if let Ok(pool) = key.settings().pool() {
            self.raw = Some((0..pool.count).map(|_| self.source.draw(pool.sides)).sum());
        } else {
            eprintln!("Roll Dice: invalid settings or maximum total over 9999");
            key.show_alert();
        }
    }

    fn settings_changed(&mut self, _: &Key<Self>) {
        self.raw = None;
    }

    fn face(&self, key: &Key<Self>) -> Option<Face> {
        let pool = match key.settings().pool() {
            Ok(pool) => pool,
            Err(reason) => {
                return Some(
                    Face::new()
                        .value("Fix")
                        .detail(reason)
                        .background(Color::rgb(120, 32, 55))
                        .color(Color::rgb(255, 255, 255)),
                );
            }
        };
        let mut label = format!("{}D{}", pool.count, pool.sides);
        if pool.modifier != 0 {
            label.push_str(&format!("{:+}", pool.modifier));
        }
        let base = Face::new()
            .label(label)
            .background(Color::rgb(18, 48, 70))
            .color(Color::rgb(102, 234, 214));
        let Some(raw) = self.raw else {
            return Some(base.value("Roll"));
        };
        let highlighted = match (pool.count, pool.sides, raw) {
            (1, 20, 20) => base
                .detail("NAT 20")
                .background(Color::rgb(255, 215, 100))
                .color(Color::rgb(45, 28, 5)),
            (1, 20, 1) => base
                .detail("NAT 1")
                .background(Color::rgb(140, 25, 55))
                .color(Color::rgb(255, 255, 255)),
            _ => base.detail("Total"),
        };
        Some(highlighted.value((raw + pool.modifier).to_string()))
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
        .action::<Roll<S>>()
}

fn main() {
    plugin::<Random>().run_or_exit()
}

#[cfg(test)]
mod tests;
