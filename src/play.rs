//! What every action shares: a press samples the result at once, then an
//! optional animation hides it for a moment.

use crate::Source;
use crate::draw::{self, Look};
use deckly_sdk::prelude::*;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::ops::RangeInclusive;
use std::time::{Duration, Instant};

/// Milliseconds.
const ANIMATION: RangeInclusive<i64> = 100..=2000;
const FRAME: Duration = Duration::from_millis(50);

/// The rules of one key, made from valid settings.
pub trait Game: Sized + 'static {
    const ID: &'static str;
    const NAME: &'static str;
    const TOOLTIP: &'static str;
    const ICON: &'static str;
    /// The line under the value while the result is hidden; ends with "…".
    const BUSY: &'static str;
    type Settings: Clone + Default + Serialize + DeserializeOwned + Send + 'static;

    fn form(form: &mut Form);
    /// `Err` names the setting to fix, short enough for the key.
    fn new(settings: &Self::Settings) -> Result<Self, &'static str>;
    fn label(&self) -> String;
    fn play(&self, source: &mut impl Source) -> i64;
    /// An outcome to show in an animation frame, never the source's.
    fn decoy(&self, frame: i64) -> i64;
    fn value(&self, outcome: i64) -> String;
    /// The picture before the first press, and for an outcome that has one.
    fn picture(&self, outcome: Option<i64>) -> Option<&'static str>;
    /// The line under an outcome when it is not the label, and its colour.
    fn mark(&self, outcome: i64) -> Option<(&'static str, &'static str)>;
}

/// Spreads frames over `0..span` without random numbers, so an animation
/// takes nothing from the source of results.
pub fn spread(frame: i64, span: i64) -> i64 {
    (frame * 618).rem_euclid(1000) * span / 1000
}

/// A game's settings and the animation's. Mistyped fields are kept as they
/// are: the SDK would replace them with defaults before `new` could refuse
/// them if these were typed.
#[derive(Clone, Serialize, Deserialize)]
pub struct Options<T> {
    #[serde(flatten)]
    game: T,
    animate: Value,
    animation_ms: Value,
}

impl<T: Default> Default for Options<T> {
    fn default() -> Self {
        Self {
            game: T::default(),
            animate: true.into(),
            animation_ms: 500.into(),
        }
    }
}

impl<T> Options<T> {
    /// The game and how long to animate, if at all.
    fn read<G: Game<Settings = T>>(&self) -> Result<(G, Option<Duration>), &'static str> {
        let game = G::new(&self.game)?;
        let ms = whole(&self.animation_ms, &ANIMATION).ok_or("Duration")?;
        let animate = self.animate.as_bool().ok_or("Animation")?;
        Ok((
            game,
            animate.then(|| Duration::from_millis(ms.unsigned_abs())),
        ))
    }
}

/// A whole number within `range`.
pub fn whole(value: &Value, range: &RangeInclusive<i64>) -> Option<i64> {
    value.as_i64().filter(|n| range.contains(n))
}

/// The action that plays `G`.
pub struct Play<G, S> {
    source: S,
    outcome: Option<i64>,
    /// When the animation ends; `None` once the outcome shows.
    ends: Option<Instant>,
    frame: i64,
    game: std::marker::PhantomData<fn() -> G>,
}

impl<G, S: Default> Default for Play<G, S> {
    fn default() -> Self {
        Self {
            source: S::default(),
            outcome: None,
            ends: None,
            frame: 0,
            game: std::marker::PhantomData,
        }
    }
}

impl<G: Game, S: Source> Action for Play<G, S> {
    const ID: &'static str = G::ID;
    const NAME: &'static str = G::NAME;
    const TOOLTIP: &'static str = G::TOOLTIP;
    const ICON: &'static str = G::ICON;
    type Settings = Options<G::Settings>;

    fn form(form: &mut Form) {
        G::form(form);
        form.section("Animation");
        form.checkbox("animate", "Animate the result")
            .default(true)
            .help("Turn off to show the result at once.");
        form.slider("animation_ms", "Duration (ms)", ANIMATION)
            .step(50)
            .default(500)
            .visible_when("animate", true);
    }

    fn key_appear(&mut self, key: &Key<Self>) {
        self.show(key);
    }

    fn key_down(&mut self, key: &Key<Self>) {
        match key.settings().read::<G>() {
            Ok((game, animation)) => {
                self.outcome = Some(game.play(&mut self.source));
                self.ends = animation.map(|length| Instant::now() + length);
                if self.ends.is_some() {
                    key.every(FRAME);
                }
                self.show(key);
            }
            Err(reason) => {
                eprintln!("{}: check the settings: {reason}", G::NAME);
                key.show_alert();
            }
        }
    }

    // The timer stops by itself when the key disappears.
    fn tick(&mut self, key: &Key<Self>) {
        self.frame += 1;
        if self.ends.is_none_or(|end| Instant::now() >= end) {
            self.ends = None;
            key.stop_timer();
        }
        self.show(key);
    }

    fn settings_changed(&mut self, key: &Key<Self>) {
        self.outcome = None;
        self.ends = None;
        key.stop_timer();
        self.show(key);
    }
}

impl<G: Game, S: Source> Play<G, S> {
    /// Draws the key. The SDK sends only a picture that changed.
    fn show(&self, key: &Key<Self>) {
        let look = match key.settings().read::<G>() {
            Ok((game, _)) => self.look(&game),
            Err(reason) => Look {
                picture: None,
                value: "Fix".into(),
                line: reason.into(),
                color: draw::RED,
                busy: false,
                title: format!("Fix · {reason}"),
            },
        };
        key.set_image(&draw::draw(&look));
    }

    fn look(&self, game: &G) -> Look {
        let label = game.label();
        let Some(outcome) = self.outcome else {
            return Look {
                picture: game.picture(None),
                value: String::new(),
                title: label.clone(),
                line: label,
                color: draw::WHITE,
                busy: false,
            };
        };
        let busy = self.ends.is_some();
        let shown = if busy {
            game.decoy(self.frame)
        } else {
            outcome
        };
        let value = game.value(shown);
        let mark = if busy {
            Some((G::BUSY, draw::WHITE))
        } else {
            game.mark(outcome)
        };
        let title = match mark {
            Some((text, _)) => format!("{label} · {value} · {text}"),
            None => format!("{label} · {value}"),
        };
        let (line, color) = mark.map_or((label, draw::WHITE), |(text, color)| (text.into(), color));
        Look {
            picture: game.picture(Some(shown)),
            value,
            line,
            color,
            busy,
            title,
        }
    }
}
