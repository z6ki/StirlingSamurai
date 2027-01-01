//! The picture area: turning game pixels into screen pixels, and drawing text and shapes in it.
use super::assets::Assets;
use super::effects::CREAM;
use macroquad::prelude::*;

pub const INK: Color = Color::new(0.05, 0.03, 0.08, 1.0);
/// Smallest and largest picture, in game pixels. Tall phones see more height, wide screens more width.
const SHORTEST: f32 = 384.0;
const TALLEST: f32 = 512.0;
const NARROWEST: f32 = 520.0;
const WIDEST: f32 = 960.0;

extern "C" {
    /// Screen pixels at the left, top, right or bottom that a notch or the phone's own bar covers.
    fn inset(side: u32) -> f32;
}

/// The part of the screen that nothing covers, in screen pixels.
pub fn clear_area() -> Rect {
    let [left, top, right, bottom] = [0, 1, 2, 3].map(|side| unsafe { inset(side) });
    Rect::new(left, top, screen_width() - left - right, screen_height() - top - bottom)
}

pub struct View<'a> {
    pub assets: &'a Assets,
    /// Where the picture sits on screen.
    pub frame: Rect,
    /// Screen pixels per game pixel.
    pub scale: f32,
    /// Size in game pixels.
    pub size: Vec2,
    /// The part of the picture that nothing covers, in game pixels.
    pub clear: Rect,
    /// Top left corner of the picture in the level.
    pub camera: Vec2,
    /// Fingers need larger rows and labels than a mouse does.
    pub touch: bool,
}

pub fn fade(color: Color, a: f32) -> Color {
    Color { a: color.a * a.clamp(0.0, 1.0), ..color }
}

pub fn picture_size() -> Vec2 {
    let shape = screen_width() / screen_height();
    let wide = (shape * SHORTEST).clamp(NARROWEST, WIDEST);
    vec2(wide, (wide / shape).clamp(SHORTEST, TALLEST))
}

impl<'a> View<'a> {
    pub fn new(assets: &'a Assets, camera: Vec2, touch: bool) -> Self {
        let (sw, sh, size) = (screen_width(), screen_height(), picture_size());
        let scale = (sw / size.x).min(sh / size.y);
        let (w, h) = (size.x * scale, size.y * scale);
        // Upright, the picture moves up to leave room for the buttons.
        let top = if sh > sw { (sh - h) * 0.3 } else { (sh - h) / 2.0 };
        let frame = Rect::new((sw - w) / 2.0, top, w, h);
        // Whole screen pixels keep neighbouring tiles from showing gaps.
        let dots = scale * screen_dpi_scale();
        let free = clear_area();
        let from = ((free.point() - frame.point()) / scale).max(Vec2::ZERO);
        let to = ((vec2(free.right(), free.bottom()) - frame.point()) / scale).min(size);
        let clear = Rect::new(from.x, from.y, to.x - from.x, to.y - from.y);
        Self { assets, frame, scale, size, clear, camera: (camera * dots).round() / dots, touch }
    }

    /// Screen position of a point in the level.
    pub fn at(&self, x: f32, y: f32) -> Vec2 {
        self.frame.point() + (vec2(x, y) - self.camera) * self.scale
    }

    /// Screen position of a point in the picture, in game pixels from its top left.
    pub fn on(&self, x: f32, y: f32) -> Vec2 {
        self.frame.point() + vec2(x, y) * self.scale
    }

    pub fn picture(&self, texture: &Texture2D, at: Vec2, size: Vec2, tint: Color) {
        let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(texture, at.x, at.y, tint, params);
    }

    /// A prop at its own size, with its top left corner at a point in the level.
    pub fn prop(&self, texture: &Texture2D, x: f32, y: f32, tint: Color) {
        self.picture(texture, self.at(x, y), texture.size() * self.scale, tint);
    }

    pub fn glow(&self, x: f32, y: f32, radius: f32, color: Color) {
        let r = radius * self.scale;
        self.picture(&self.assets.glow, self.at(x, y) - r, Vec2::splat(r * 2.0), color);
    }

    pub fn cover(&self, color: Color) {
        let f = self.frame;
        draw_rectangle(f.x, f.y, f.w, f.h, color);
    }

    /// A box in the picture, in game pixels.
    pub fn block(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let at = self.on(x, y);
        draw_rectangle(at.x, at.y, w * self.scale, h * self.scale, color);
    }

    pub fn panel(&self, x: f32, y: f32, w: f32, h: f32, color: Color, edge: Color) {
        self.block(x, y, w, h, color);
        for (x, y, w, h) in
            [(x, y, w, 1.5), (x, y + h - 1.5, w, 1.5), (x, y, 1.5, h), (x + w - 1.5, y, 1.5, h)]
        {
            self.block(x, y, w, h, edge);
        }
    }

    /// Hides whatever was drawn outside the picture.
    pub fn bars(&self) {
        let (f, sw, sh) = (self.frame, screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, f.y, INK);
        draw_rectangle(0.0, f.bottom(), sw, sh - f.bottom() + 1.0, INK);
        draw_rectangle(0.0, 0.0, f.x, sh, INK);
        draw_rectangle(f.right(), 0.0, sw - f.right() + 1.0, sh, INK);
    }

    /// The size letters are made at, and how much they are then stretched, for a size in game
    /// pixels. The library itself allows for sharper displays. Few sizes, because every new one
    /// adds to the font's texture and sends all of it to the graphics card again.
    fn letters(&self, size: f32) -> (u16, f32) {
        let wanted = size * self.scale;
        let step = if wanted < 32.0 { 2.0 } else { 8.0 };
        let largest = (72.0 / screen_dpi_scale()).max(16.0);
        let made = ((wanted / step).round() * step).clamp(2.0, largest).floor();
        (made as u16, wanted / made)
    }

    /// Makes the letters used in play ahead of time, so that no fight waits for them.
    pub fn prepare_letters(&self) {
        let all: String = (' '..='~').collect();
        for size in 16..=30 {
            self.measure(&all, size as f32);
        }
    }

    pub fn measure(&self, text: &str, size: f32) -> f32 {
        let (made, stretch) = self.letters(size);
        measure_text(text, Some(&self.assets.font), made, stretch).width / self.scale
    }

    /// Text with its baseline at a screen position. `size` is in game pixels.
    pub fn text_at(&self, text: &str, at: Vec2, size: f32, color: Color) {
        let (made, stretch) = self.letters(size);
        let offset = (size * self.scale * 0.06).max(1.0);
        for (shift, color) in [(offset, fade(INK, color.a * 0.8)), (0.0, color)] {
            let params = TextParams {
                font: Some(&self.assets.font),
                font_size: made,
                font_scale: stretch,
                color,
                ..Default::default()
            };
            draw_text_ex(text, at.x + shift, at.y + shift, params);
        }
    }

    pub fn left(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        self.text_at(text, self.on(x, y), size, color);
    }

    pub fn right(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        self.left(text, x - self.measure(text, size), y, size, color);
    }

    pub fn centred(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        self.left(text, x - self.measure(text, size) / 2.0, y, size, color);
    }

    /// Breaks text into lines no wider than `width`.
    pub fn wrap(&self, text: &str, size: f32, width: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split(' ') {
            let line = lines.last_mut().expect("line");
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if line.is_empty() || self.measure(&longer, size) <= width {
                *line = longer;
            } else {
                lines.push(word.to_string());
            }
        }
        lines
    }

    pub fn title(&self, text: &str, y: f32) {
        let x = self.size.x / 2.0;
        self.centred(text, x, y, 44.0, CREAM);
        let half = self.measure(text, 44.0) / 2.0 + 14.0;
        self.block(x - half, y + 9.0, half * 2.0, 2.0, super::effects::RED);
    }
}
