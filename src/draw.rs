//! Draws the rounded boxes and text.

use ab_glyph::{Font, FontRef, Glyph, PxScale, ScaleFont, point};

pub type Color = u32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, (x, y): (f32, f32)) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    fn inset(&self, by: f32) -> Self {
        Self::new(self.x + by, self.y + by, self.w - 2.0 * by, self.h - 2.0 * by)
    }
}

pub struct Fonts {
    regular: FontRef<'static>,
    bold: FontRef<'static>,
}

impl Fonts {
    pub fn load() -> Self {
        let font = |data| FontRef::try_from_slice(data).expect("built-in font");
        Self {
            regular: font(include_bytes!("../assets/NotoSans-Regular.ttf")),
            bold: font(include_bytes!("../assets/NotoSans-Bold.ttf")),
        }
    }
}

/// Positions are in logical pixels, `scale` turns them into real ones.
pub struct Canvas<'a> {
    pub pixels: &'a mut [u32],
    pub width: usize,
    pub height: usize,
    pub scale: f32,
    pub fonts: &'a Fonts,
}

impl Canvas<'_> {
    fn blend(&mut self, x: i32, y: i32, color: Color, alpha: f32) {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height || alpha <= 0.0 {
            return;
        }
        let px = &mut self.pixels[y as usize * self.width + x as usize];
        let a = (alpha.min(1.0) * 256.0) as u32;
        let mix = |shift: u32| {
            let (from, to) = ((*px >> shift) & 255, (color >> shift) & 255);
            ((from * (256 - a) + to * a) >> 8) << shift
        };
        *px = mix(16) | mix(8) | mix(0);
    }

    pub fn fill(&mut self, r: Rect, radius: f32, color: Color) {
        let s = self.scale;
        let (x0, y0, x1, y1) = (r.x * s, r.y * s, (r.x + r.w) * s, (r.y + r.h) * s);
        let radius = (radius * s).min((x1 - x0) / 2.0).min((y1 - y0) / 2.0).max(0.0);
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        for y in y0.floor() as i32..y1.ceil() as i32 {
            for x in x0.floor() as i32..x1.ceil() as i32 {
                // distance from the pixel to the edge of the rounded box
                let dx = (x as f32 + 0.5 - cx).abs() - (x1 - x0) / 2.0 + radius;
                let dy = (y as f32 + 0.5 - cy).abs() - (y1 - y0) / 2.0 + radius;
                let d = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius;
                self.blend(x, y, color, 0.5 - d);
            }
        }
    }

    pub fn boxed(&mut self, r: Rect, radius: f32, fill: Color, border: Color) {
        self.fill(r, radius, border);
        self.fill(r.inset(1.0), radius - 1.0, fill);
    }

    /// The little "opens a menu" triangle, centred on (cx, cy).
    pub fn arrow(&mut self, cx: f32, cy: f32, color: Color) {
        let s = self.scale;
        let (cx, cy, half, h) = (cx * s, cy * s, 4.0 * s, 4.5 * s);
        for y in 0..h.ceil() as i32 {
            let w = half * (1.0 - (y as f32 + 0.5) / h).max(0.0);
            for x in (cx - half).floor() as i32..(cx + half).ceil() as i32 {
                let cover = w + 0.5 - (x as f32 + 0.5 - cx).abs();
                self.blend(x, (cy - h / 2.0) as i32 + y, color, cover);
            }
        }
    }

    /// Text centred on (cx, cy).
    pub fn text(&mut self, text: &str, cx: f32, cy: f32, size: f32, bold: bool, color: Color) {
        let fonts = self.fonts;
        let font = if bold { &fonts.bold } else { &fonts.regular };
        let em = font.units_per_em().unwrap_or(1000.0);
        let scaled = font.as_scaled(PxScale::from(size * self.scale * font.height_unscaled() / em));
        let width: f32 = text.chars().map(|c| scaled.h_advance(scaled.glyph_id(c))).sum();
        let mut x = (cx * self.scale - width / 2.0).round();
        // capitals and digits are about 0.71 em tall in Noto Sans: centre those
        let y = (cy * self.scale + 0.357 * size * self.scale).round();
        for c in text.chars() {
            let id = scaled.glyph_id(c);
            let glyph: Glyph = id.with_scale_and_position(scaled.scale(), point(x, y));
            x += scaled.h_advance(id);
            if let Some(shape) = font.outline_glyph(glyph) {
                let b = shape.px_bounds();
                shape.draw(|gx, gy, a| self.blend(b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32, color, a));
            }
        }
    }
}
