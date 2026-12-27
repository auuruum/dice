//! Draws the keys: transparent, so that the wallpaper stays visible, and
//! with lettering as outlines, so that they look the same on every system.

use ab_glyph::{Font, FontRef, OutlineCurve, Point};
use deckly_sdk::Image;
use std::fmt::Write;

pub const WHITE: &str = "#fff";
pub const GOLD: &str = "#ffd24a";
pub const RED: &str = "#ff6b74";
/// Values that are not the result.
const GREY: &str = "#b4bccb";
/// The width a line may take of the 72 units of a key.
const ROOM: f32 = 64.0;

/// The height of capitals and digits, as a part of the font size.
const CAPITALS: f32 = 0.71;

/// What a key shows: a picture or a large value, and a line under it.
pub struct Look {
    /// An SVG file on a 72 × 72 grid.
    pub picture: Option<&'static str>,
    /// Shown when there is no picture.
    pub value: String,
    pub line: String,
    pub color: &'static str,
    /// Still hiding the result.
    pub busy: bool,
    /// The key in words.
    pub title: String,
}

/// Bold lettering, centred, shrunk to fit, with a dark edge that reads on
/// any wallpaper. Characters the font lacks are left out.
fn lettering(text: &str, size: f32, baseline: f32, color: &str) -> String {
    let Ok(font) = FontRef::try_from_slice(include_bytes!("font.ttf")) else {
        return String::new();
    };
    let units = font.units_per_em().unwrap_or(1000.0);
    let mut path = String::new();
    let mut x = 0.0;
    for id in text
        .chars()
        .map(|c| font.glyph_id(c))
        .filter(|id| id.0 != 0)
    {
        let at = |p: Point| format!("{:.0} {:.0}", x + p.x, -p.y);
        let mut pen = None;
        for curve in font.outline(id).map(|o| o.curves).unwrap_or_default() {
            let (from, to, step) = match curve {
                OutlineCurve::Line(a, b) => (a, b, format!("L{}", at(b))),
                OutlineCurve::Quad(a, b, c) => (a, c, format!("Q{} {}", at(b), at(c))),
                OutlineCurve::Cubic(a, b, c, d) => {
                    (a, d, format!("C{} {} {}", at(b), at(c), at(d)))
                }
            };
            if pen != Some(from) {
                // Writing to a String cannot fail.
                let _ = write!(path, "M{}", at(from));
            }
            path.push_str(&step);
            pen = Some(to);
        }
        x += font.h_advance_unscaled(id);
    }
    if x <= 0.0 {
        return String::new();
    }
    let scale = (size / units).min(ROOM / x);
    let left = 36.0 - x * scale / 2.0;
    // A shrunk line stays in the middle of the height it would have had.
    let baseline = baseline - (size - scale * units) * CAPITALS / 2.0;
    let edge = if size > 20.0 { 3.0 } else { 2.4 } / scale;
    format!(
        r##"<path transform="translate({left:.2} {baseline:.2}) scale({scale:.5})" d="{path}" fill="{color}" stroke="#10131c" stroke-opacity=".8" stroke-width="{edge:.0}" stroke-linejoin="round" paint-order="stroke"/>"##
    )
}

pub fn draw(look: &Look) -> Image {
    let color = if look.busy { GREY } else { look.color };
    let main = match look.picture {
        Some(picture) => {
            let opacity = if look.busy { 0.6 } else { 1.0 };
            format!(
                r#"<g transform="translate(13 7) scale(.64)" opacity="{opacity}">{picture}</g>"#
            )
        }
        None => lettering(&look.value, 38.0, 46.0, color),
    };
    let line = lettering(&look.line, 11.5, 65.0, color);
    let title = look.title.replace('&', "&amp;").replace('<', "&lt;");
    Image::svg(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="144" height="144" viewBox="0 0 72 72"><title>{title}</title>{main}{line}</svg>"#
        )
        .into_bytes(),
    )
}
