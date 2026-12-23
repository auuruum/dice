//! Draws faces roughly as Deckly does on a 72 px key, for a look without
//! Deckly or a device. The layout follows `draw_face` in Deckly's
//! `crates/deckly/src/render.rs`; the user's title style, JPEG encoding and
//! the device's screen can still make a key look different.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};
use deckly_sdk::Face;
use std::path::Path;

const KEY: usize = 72;
const GAP: usize = 8;
/// How much larger the second picture is.
const ZOOM: usize = 4;

/// Deckly's default fonts, regular and bold.
const FONTS: [(&str, &str); 5] = [
    (
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    ),
    (
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    ),
    (
        "/usr/share/fonts/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/dejavu/DejaVuSans-Bold.ttf",
    ),
    (
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\segoeuib.ttf",
    ),
    (
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
    ),
];

struct Canvas {
    width: usize,
    rgb: Vec<u8>,
}

impl Canvas {
    fn blend(&mut self, x: usize, y: usize, color: [u8; 3], cover: f32) {
        let at = (y * self.width + x) * 3;
        for (dst, src) in self.rgb[at..at + 3].iter_mut().zip(color) {
            *dst = (f32::from(src) * cover + f32::from(*dst) * (1.0 - cover)).round() as u8;
        }
    }

    fn save(&self, name: &str) {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let file = std::fs::File::create(&path).unwrap();
        let height = self.rgb.len() / 3 / self.width;
        let mut png = png::Encoder::new(file, self.width as u32, height as u32);
        png.set_color(png::ColorType::Rgb);
        png.write_header()
            .unwrap()
            .write_image_data(&self.rgb)
            .unwrap();
        eprintln!("wrote {}", path.display());
    }
}

/// A centred line, shrunk to fit, with Deckly's dark outline.
fn line(
    img: &mut Canvas,
    (left, top): (usize, usize),
    font: &FontVec,
    text: &str,
    (px, baseline): (f32, f32),
    color: [u8; 3],
) {
    let measure = |px: f32| {
        let font = font.as_scaled(PxScale::from(px));
        let mut width = 0.0;
        let mut glyphs = Vec::new();
        for id in text.chars().map(|c| font.glyph_id(c)) {
            if let Some((last, _)) = glyphs.last() {
                width += font.kern(*last, id);
            }
            glyphs.push((id, width));
            width += font.h_advance(id);
        }
        (width, glyphs)
    };
    let room = KEY as f32 * 0.92;
    let full = measure(px).0;
    let px = if full > room { px * room / full } else { px };
    let (width, glyphs) = measure(px);
    let start = (KEY as f32 - width) / 2.0;
    for (dx, dy, color) in [
        (-1.0, 0.0, [0; 3]),
        (1.0, 0.0, [0; 3]),
        (0.0, -1.0, [0; 3]),
        (0.0, 1.0, [0; 3]),
        (0.0, 0.0, color),
    ] {
        for (id, x) in &glyphs {
            let glyph = id.with_scale_and_position(px, point(start + x + dx, baseline + dy));
            let Some(outline) = font.outline_glyph(glyph) else {
                continue;
            };
            let corner = outline.px_bounds().min;
            outline.draw(|x, y, cover| {
                let (x, y) = (corner.x as i32 + x as i32, corner.y as i32 + y as i32);
                let on_key = 0..KEY as i32;
                if on_key.contains(&x) && on_key.contains(&y) {
                    img.blend(left + x as usize, top + y as usize, color, cover.min(1.0));
                }
            });
        }
    }
}

/// Writes the faces, in rows, at their real size and enlarged.
pub fn write(rows: &[Vec<Face>]) {
    let (regular, bold) = FONTS
        .iter()
        .find_map(|(regular, bold)| {
            let load = |path| FontVec::try_from_vec(std::fs::read(path).ok()?).ok();
            Some((load(regular)?, load(bold)?))
        })
        .expect("one of Deckly's default fonts");
    let columns = rows.iter().map(Vec::len).max().unwrap();
    let step = KEY + GAP;
    let (width, height) = (columns * step + GAP, rows.len() * step + GAP);
    let mut img = Canvas {
        width,
        rgb: vec![40; width * height * 3],
    };
    for (row, faces) in rows.iter().enumerate() {
        for (column, face) in faces.iter().enumerate() {
            let at = (GAP + column * step, GAP + row * step);
            let background = face.background.unwrap().0;
            for i in 0..KEY * KEY {
                img.blend(at.0 + i % KEY, at.1 + i / KEY, background, 1.0);
            }
            let color = face.color.unwrap().0;
            for (text, font, place) in [
                (&face.label, &regular, (11.0, 14.0)),
                (&face.value, &bold, (24.0, 44.0)),
                (&face.detail, &regular, (10.0, 59.0)),
            ] {
                if let Some(text) = text {
                    line(&mut img, at, font, text, place, color);
                }
            }
        }
    }
    img.save("preview.png");
    let wide = width * ZOOM;
    let mut large = Canvas {
        width: wide,
        rgb: Vec::with_capacity(img.rgb.len() * ZOOM * ZOOM),
    };
    for i in 0..wide * height * ZOOM {
        let at = (i / wide / ZOOM * width + i % wide / ZOOM) * 3;
        large.rgb.extend_from_slice(&img.rgb[at..at + 3]);
    }
    large.save("preview-large.png");
}
