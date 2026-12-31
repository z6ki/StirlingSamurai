//! Pictures, the font and the two special ways of drawing them.
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;
use stirling_samurai::level::LEVELS;
use stirling_samurai::world::Breed;

/// One horizontal strip of equally wide frames.
pub struct Sheet {
    texture: Texture2D,
    pub frames: usize,
    /// Where the body's centre sits inside a frame, so animations of different widths line up.
    anchor: f32,
    /// The wolf strips were mirrored as whole images, so they face left and play right to left.
    mirrored: bool,
}

/// How to draw one frame, with the feet at `at`, in screen pixels.
#[derive(Clone, Copy)]
pub struct Placing {
    pub at: Vec2,
    pub scale: Vec2,
    pub facing: f32,
    /// Turn around the middle of the body.
    pub angle: f32,
    pub tint: Color,
}

impl Sheet {
    fn new(bytes: &[u8], frames: usize, anchor: f32, mirrored: bool) -> Self {
        // Some strips have a faint box behind the figure, which would show against dark scenery.
        let mut image = Image::from_file_with_format(bytes, None).expect("picture");
        for pixel in image.get_image_data_mut() {
            if pixel[3] < 60 {
                *pixel = [0; 4];
            }
        }
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        Self { texture, frames, anchor, mirrored }
    }

    pub fn looped(&self, time: f32, frame_time: f32) -> usize {
        (time / frame_time) as usize % self.frames
    }

    /// Frame for a one-off animation, `progress` running from 0 to 1.
    pub fn at(&self, progress: f32) -> usize {
        ((progress.max(0.0) * self.frames as f32) as usize).min(self.frames - 1)
    }

    pub fn draw(&self, frame: usize, p: Placing) {
        let width = (self.texture.width() / self.frames as f32).floor();
        let height = self.texture.height();
        let index = if self.mirrored { self.frames - 1 - frame } else { frame };
        let flip = (p.facing < 0.0) != self.mirrored;
        let anchor = if flip { width - self.anchor } else { self.anchor };
        let params = DrawTextureParams {
            dest_size: Some(vec2(width, height) * p.scale),
            source: Some(Rect::new(index as f32 * width, 0.0, width, height)),
            flip_x: flip,
            rotation: p.angle,
            pivot: Some(p.at - vec2(0.0, height * 0.45 * p.scale.y)),
            ..Default::default()
        };
        let corner = p.at - vec2(anchor, height) * p.scale;
        draw_texture_ex(&self.texture, corner.x, corner.y, p.tint, params);
    }
}

/// The animations of one kind of character. Wolves have no jump or guard of their own.
pub struct Kit {
    pub idle: Sheet,
    pub walk: Sheet,
    pub run: Sheet,
    pub jump: Sheet,
    pub attack: Sheet,
    pub hurt: Sheet,
    pub dead: Sheet,
    pub guard: Sheet,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pose {
    Idle,
    Walk,
    Run,
    Jump,
    Attack,
    Hurt,
    Dead,
    Guard,
}

impl Kit {
    pub fn sheet(&self, pose: Pose) -> &Sheet {
        match pose {
            Pose::Idle => &self.idle,
            Pose::Walk => &self.walk,
            Pose::Run => &self.run,
            Pose::Jump => &self.jump,
            Pose::Attack => &self.attack,
            Pose::Hurt => &self.hurt,
            Pose::Dead => &self.dead,
            Pose::Guard => &self.guard,
        }
    }
}

pub struct Layer {
    pub texture: Texture2D,
    /// Scroll speed relative to the ground.
    pub speed: f32,
    /// Pixels per second it drifts by itself.
    pub drift: f32,
}

pub struct Props {
    pub gate: Texture2D,
    pub lantern: Texture2D,
    pub shrine: Texture2D,
    pub shrine_lit: Texture2D,
    pub scroll: Texture2D,
    pub star: Texture2D,
    pub spikes: Texture2D,
    pub plank: Texture2D,
    pub carriage: Texture2D,
    pub cracked: Texture2D,
    pub sign: Texture2D,
    pub launcher: Texture2D,
    pub sun: Texture2D,
    pub moon: Texture2D,
    pub rock: Texture2D,
    pub coin: Texture2D,
    pub heart: Texture2D,
}

pub struct Assets {
    pub samurai: Kit,
    ronin: Kit,
    thrower: Kit,
    shogun: Kit,
    wolf: Kit,
    red_wolf: Kit,
    pub fire: Sheet,
    pub birds: Sheet,
    pub tiles: Texture2D,
    pub props: Props,
    /// Back to front for each level.
    pub scenery: [Vec<Layer>; LEVELS],
    pub glow: Texture2D,
    pub vignette: Texture2D,
    /// Adds light instead of covering what is behind.
    pub light: Material,
    /// Fills the picture's shape with the tint, for hit flashes.
    pub solid: Material,
    pub font: Font,
}

fn pixels(bytes: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(bytes, None);
    texture.set_filter(FilterMode::Nearest);
    texture
}

/// A round gradient from the centre outwards.
fn gradient(shade: impl Fn(f32) -> f32, color: Color) -> Texture2D {
    const SIZE: u16 = 96;
    let mut image = Image::gen_image_color(SIZE, SIZE, BLANK);
    let half = SIZE as f32 / 2.0;
    for y in 0..SIZE as u32 {
        for x in 0..SIZE as u32 {
            let far = vec2(x as f32 + 0.5 - half, y as f32 + 0.5 - half).length() / half;
            image.set_pixel(x, y, Color { a: shade(far).clamp(0.0, 1.0), ..color });
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Linear);
    texture
}

const VERTEX: &str = "#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0;
varying lowp vec2 uv; varying lowp vec4 color;
uniform mat4 Model; uniform mat4 Projection;
void main() { gl_Position = Projection * Model * vec4(position, 1); color = color0 / 255.0; uv = texcoord; }";
const PICTURE: &str = "#version 100
varying lowp vec2 uv; varying lowp vec4 color; uniform sampler2D Texture;
void main() { gl_FragColor = color * texture2D(Texture, uv); }";
const SHAPE: &str = "#version 100
varying lowp vec2 uv; varying lowp vec4 color; uniform sampler2D Texture;
void main() { gl_FragColor = vec4(color.rgb, color.a * texture2D(Texture, uv).a); }";

fn material(fragment: &str, target: BlendFactor) -> Material {
    let source = BlendFactor::Value(BlendValue::SourceAlpha);
    let params = MaterialParams {
        pipeline_params: PipelineParams {
            color_blend: Some(BlendState::new(Equation::Add, source, target)),
            ..Default::default()
        },
        ..Default::default()
    };
    load_material(ShaderSource::Glsl { vertex: VERTEX, fragment }, params).expect("shader")
}

/// Files shared with the Java version, from the top of the repository.
macro_rules! shared {
    ($path:expr) => {
        include_bytes!(concat!("../../../", $path))
    };
}

macro_rules! art {
    ($path:expr) => {
        include_bytes!(concat!("../../art/", $path, ".png"))
    };
}

/// The samurai strips all have the same layout, whichever outfit they show.
macro_rules! warrior {
    ($load:ident, $idle:expr, $walk:expr, $run:expr, $jump:expr, $attack:expr, $hurt:expr, $dead:expr, $guard:expr) => {
        Kit {
            idle: Sheet::new($load!($idle), 6, 34.0, false),
            walk: Sheet::new($load!($walk), 9, 34.0, false),
            run: Sheet::new($load!($run), 8, 29.0, false),
            jump: Sheet::new($load!($jump), 9, 25.0, false),
            attack: Sheet::new($load!($attack), 4, 32.0, false),
            hurt: Sheet::new($load!($hurt), 3, 34.0, false),
            dead: Sheet::new($load!($dead), 6, 26.0, false),
            guard: Sheet::new($load!($guard), 2, 21.0, false),
        }
    };
}

macro_rules! outfit {
    ($who:literal) => {
        warrior!(
            art,
            concat!($who, "_idle"),
            concat!($who, "_walk"),
            concat!($who, "_run"),
            concat!($who, "_jump"),
            concat!($who, "_attack"),
            concat!($who, "_hurt"),
            concat!($who, "_dead"),
            concat!($who, "_protection")
        )
    };
}

macro_rules! beast {
    ($who:literal, $walk:literal, $walk_frames:literal, $walk_anchor:literal, $attack_frames:literal) => {
        Kit {
            idle: Sheet::new(shared!(concat!("Enemy/", $who, "_Idle.png")), 8, 42.0, true),
            walk: Sheet::new(shared!(concat!("Enemy/", $walk)), $walk_frames, $walk_anchor, true),
            run: Sheet::new(shared!("Enemy/R_Run.png"), 9, 56.0, true),
            jump: Sheet::new(shared!("Enemy/R_Run.png"), 9, 56.0, true),
            attack: Sheet::new(shared!(concat!("Enemy/", $who, "_Attack.png")), $attack_frames, 54.0, true),
            hurt: Sheet::new(shared!(concat!("Enemy/", $who, "_Hurt.png")), 2, 41.0, true),
            dead: Sheet::new(shared!(concat!("Enemy/", $who, "_Dead.png")), 2, 47.0, true),
            guard: Sheet::new(shared!(concat!("Enemy/", $who, "_Idle.png")), 8, 42.0, true),
        }
    };
}

fn layer(bytes: &[u8], speed: f32) -> Layer {
    Layer { texture: pixels(bytes), speed, drift: 0.0 }
}

impl Assets {
    pub fn load() -> Self {
        Self {
            samurai: warrior!(
                shared,
                "images/Idle.png",
                "images/Walk.png",
                "images/Run.png",
                "images/Jump.png",
                "images/Attack.png",
                "images/Hurt.png",
                "images/Dead.png",
                "images/Protection.png"
            ),
            ronin: outfit!("ronin"),
            thrower: outfit!("thrower"),
            shogun: outfit!("shogun"),
            wolf: beast!("W", "W_Walk.png", 11, 48.0, 6),
            red_wolf: beast!("R", "R_Run.png", 9, 56.0, 5),
            fire: Sheet::new(shared!("images/fire1.png"), 8, 16.0, false),
            birds: Sheet::new(shared!("images/birds.png"), 4, 25.0, false),
            tiles: pixels(art!("tiles")),
            props: Props {
                gate: pixels(art!("gate")),
                lantern: pixels(art!("lantern")),
                shrine: pixels(art!("shrine")),
                shrine_lit: pixels(art!("shrine_lit")),
                scroll: pixels(art!("scroll")),
                star: pixels(art!("star")),
                spikes: pixels(art!("spikes")),
                plank: pixels(art!("plank")),
                carriage: pixels(art!("carriage")),
                cracked: pixels(art!("cracked")),
                sign: pixels(art!("sign")),
                launcher: pixels(art!("launcher")),
                sun: pixels(art!("sun")),
                moon: pixels(art!("moon")),
                rock: pixels(shared!("images/rock.png")),
                coin: pixels(shared!("images/g_coins1.png")),
                heart: pixels(shared!("images/heart.png")),
            },
            scenery: [
                vec![layer(shared!("Background/1.png"), 0.1), layer(shared!("Background/2.png"), 0.35)],
                vec![
                    Layer { drift: 3.0, ..layer(shared!("Background/far2.png"), 0.05) },
                    Layer { drift: 6.0, ..layer(shared!("Background/middle2.png"), 0.2) },
                    layer(shared!("Background/near3.png"), 0.4),
                ],
                vec![
                    layer(art!("bg_night_0"), 0.02),
                    layer(art!("bg_night_1"), 0.12),
                    layer(art!("bg_night_2"), 0.3),
                    layer(art!("bg_night_3"), 0.55),
                ],
                vec![
                    layer(art!("bg_snow_0"), 0.02),
                    layer(art!("bg_snow_1"), 0.1),
                    layer(art!("bg_snow_2"), 0.25),
                    layer(art!("bg_snow_3"), 0.5),
                ],
                vec![
                    layer(art!("bg_castle_0"), 0.02),
                    layer(art!("bg_castle_1"), 0.12),
                    layer(art!("bg_castle_2"), 0.35),
                ],
                vec![
                    layer(art!("bg_title_0"), 0.02),
                    layer(art!("bg_title_1"), 0.12),
                    layer(art!("bg_title_2"), 0.35),
                ],
            ],
            glow: gradient(|far| (1.0 - far).max(0.0).powi(2), WHITE),
            vignette: gradient(|far| ((far - 0.55) * 0.9).max(0.0), WHITE),
            light: material(PICTURE, BlendFactor::One),
            solid: material(SHAPE, BlendFactor::OneMinusValue(BlendValue::SourceAlpha)),
            font: load_ttf_font_from_bytes(include_bytes!("../../assets/Jersey10-Regular.ttf"))
                .expect("font"),
        }
    }

    pub fn kit(&self, breed: Breed) -> &Kit {
        match breed {
            Breed::Wolf | Breed::Alpha => &self.wolf,
            Breed::RedWolf => &self.red_wolf,
            Breed::Ronin => &self.ronin,
            Breed::Thrower => &self.thrower,
            // Crows have a strip of their own.
            Breed::Crow | Breed::Shogun => &self.shogun,
        }
    }
}
