//! Pictures, the font and the two special ways of drawing them.
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;
use stirling_samurai::level::{FLAME, LEVELS};
use stirling_samurai::world::Breed;

#[derive(Clone, Copy, PartialEq)]
pub enum Pose {
    Idle,
    Walk,
    Run,
    Jump,
    /// The three cuts of a combo.
    Cut,
    Rise,
    Heavy,
    Throw,
    Hurt,
    Dead,
    Guard,
    Dash,
    Slide,
    Thrust,
    Bite,
    Leap,
    Howl,
}

type Rows = &'static [(Pose, usize)];

/// The rows of a warrior's picture and how many frames each has, as `tools/figures.py` draws them.
const WARRIOR: Rows = &[
    (Pose::Idle, 6),
    (Pose::Walk, 8),
    (Pose::Run, 8),
    (Pose::Jump, 6),
    (Pose::Cut, 5),
    (Pose::Rise, 5),
    (Pose::Heavy, 6),
    (Pose::Throw, 3),
    (Pose::Hurt, 2),
    (Pose::Dead, 6),
    (Pose::Guard, 2),
    (Pose::Dash, 1),
    (Pose::Slide, 1),
    (Pose::Thrust, 5),
];
const BEAST: Rows = &[
    (Pose::Idle, 6),
    (Pose::Walk, 8),
    (Pose::Run, 6),
    (Pose::Bite, 5),
    (Pose::Leap, 2),
    (Pose::Howl, 3),
    (Pose::Hurt, 2),
    (Pose::Dead, 4),
];

/// One character: a row of equally large frames for each pose, facing right.
pub struct Sheet {
    texture: Texture2D,
    size: Vec2,
    /// Empty space below the feet.
    foot: f32,
    rows: Rows,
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
    fn new(bytes: &[u8], width: f32, foot: f32, rows: Rows) -> Self {
        let texture = pixels(bytes);
        let size = vec2(width, texture.height() / rows.len() as f32);
        Self { texture, size, foot, rows }
    }

    pub fn frames(&self, pose: Pose) -> usize {
        self.rows.iter().find(|r| r.0 == pose).map_or(1, |r| r.1)
    }

    pub fn looped(&self, pose: Pose, time: f32, frame_time: f32) -> (Pose, usize) {
        (pose, (time / frame_time) as usize % self.frames(pose))
    }

    /// Frame of a one-off animation, `progress` running from 0 to 1.
    pub fn at(&self, pose: Pose, progress: f32) -> (Pose, usize) {
        let frames = self.frames(pose);
        (pose, ((progress.max(0.0) * frames as f32) as usize).min(frames - 1))
    }

    pub fn draw(&self, (pose, frame): (Pose, usize), p: Placing) {
        let row = self.rows.iter().position(|r| r.0 == pose).unwrap_or(0);
        let corner = p.at - vec2(self.size.x / 2.0, self.size.y - self.foot) * p.scale;
        let params = DrawTextureParams {
            dest_size: Some(self.size * p.scale),
            source: Some(Rect::new(
                frame as f32 * self.size.x,
                row as f32 * self.size.y,
                self.size.x,
                self.size.y,
            )),
            flip_x: p.facing < 0.0,
            rotation: p.angle,
            pivot: Some(p.at - vec2(0.0, 28.0 * p.scale.y)),
            ..Default::default()
        };
        draw_texture_ex(&self.texture, corner.x, corner.y, p.tint, params);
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
    pub lamp: Texture2D,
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
    pub seal: Texture2D,
    pub stalactite: Texture2D,
    pub rod: Texture2D,
}

pub struct Assets {
    pub samurai: Sheet,
    ronin: Sheet,
    thrower: Sheet,
    spearman: Sheet,
    captain: Sheet,
    shogun: Sheet,
    eater: Sheet,
    wolf: Sheet,
    red_wolf: Sheet,
    okami: Sheet,
    crow: Sheet,
    pub fire: Sheet,
    pub tiles: Texture2D,
    pub props: Props,
    /// Back to front for each level.
    scenery: [Vec<Layer>; LEVELS],
    pub glow: Texture2D,
    /// Like `glow`, but bright almost to its edge: what a flame shows of a dark place.
    pub pool: Texture2D,
    /// How bright each part of a dark level is, small because light has no fine detail.
    pub dark: RenderTarget,
    /// Darkens what is behind by the picture's colours.
    pub shade: Material,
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

const COVER: BlendFactor = BlendFactor::Value(BlendValue::SourceAlpha);

fn material(fragment: &str, source: BlendFactor, target: BlendFactor) -> Material {
    let params = MaterialParams {
        pipeline_params: PipelineParams {
            color_blend: Some(BlendState::new(Equation::Add, source, target)),
            ..Default::default()
        },
        ..Default::default()
    };
    load_material(ShaderSource::Glsl { vertex: VERTEX, fragment }, params).expect("shader")
}

macro_rules! art {
    ($path:literal) => {
        include_bytes!(concat!("../../art/", $path, ".png"))
    };
}

macro_rules! layers {
    ($($path:literal at $speed:literal),*) => {
        vec![$(Layer { texture: pixels(art!($path)), speed: $speed, drift: 0.0 }),*]
    };
}

impl Assets {
    pub fn load() -> Self {
        // Clouds move by themselves.
        let mut temple = layers!["bg_temple_0" at 0.02, "bg_temple_1" at 0.06, "bg_temple_2" at 0.2, "bg_temple_3" at 0.45];
        (temple[1].drift, temple[3].drift) = (3.0, 7.0);
        let mut storm =
            layers!["bg_storm_0" at 0.02, "bg_storm_1" at 0.06, "bg_storm_2" at 0.22, "bg_storm_3" at 0.45];
        storm[1].drift = 14.0;
        Self {
            samurai: Sheet::new(art!("samurai"), 128.0, 6.0, WARRIOR),
            ronin: Sheet::new(art!("ronin"), 128.0, 6.0, WARRIOR),
            thrower: Sheet::new(art!("thrower"), 128.0, 6.0, WARRIOR),
            spearman: Sheet::new(art!("spearman"), 128.0, 6.0, WARRIOR),
            captain: Sheet::new(art!("captain"), 200.0, 6.0, WARRIOR),
            shogun: Sheet::new(art!("shogun"), 192.0, 6.0, WARRIOR),
            eater: Sheet::new(art!("eater"), 208.0, 6.0, WARRIOR),
            wolf: Sheet::new(art!("wolf"), 104.0, 6.0, BEAST),
            red_wolf: Sheet::new(art!("red_wolf"), 112.0, 6.0, BEAST),
            okami: Sheet::new(art!("okami"), 208.0, 6.0, BEAST),
            // Drawn around its middle, which is 10 pixels above its feet.
            crow: Sheet::new(art!("crow"), 56.0, 14.0, &[(Pose::Idle, 6)]),
            fire: Sheet::new(art!("fire"), 32.0, 0.0, &[(Pose::Idle, 8)]),
            tiles: pixels(art!("tiles")),
            props: Props {
                gate: pixels(art!("gate")),
                lantern: pixels(art!("lantern")),
                lamp: pixels(art!("lamp")),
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
                rock: pixels(art!("rock")),
                coin: pixels(art!("coin")),
                heart: pixels(art!("heart")),
                seal: pixels(art!("seal")),
                stalactite: pixels(art!("stalactite")),
                rod: pixels(art!("rod")),
            },
            scenery: [
                layers!["bg_forest_0" at 0.02, "bg_forest_1" at 0.1, "bg_forest_2" at 0.28, "bg_forest_3" at 0.5],
                temple,
                layers!["bg_night_0" at 0.02, "bg_night_1" at 0.12, "bg_night_2" at 0.3, "bg_night_3" at 0.55],
                layers!["bg_snow_0" at 0.02, "bg_snow_1" at 0.1, "bg_snow_2" at 0.25, "bg_snow_3" at 0.5],
                layers!["bg_cave_0" at 0.02, "bg_cave_1" at 0.15, "bg_cave_2" at 0.4],
                layers!["bg_harbour_0" at 0.02, "bg_harbour_1" at 0.08, "bg_harbour_2" at 0.3],
                layers!["bg_castle_0" at 0.02, "bg_castle_1" at 0.12, "bg_castle_2" at 0.35],
                storm,
                layers!["bg_title_0" at 0.02, "bg_title_1" at 0.12, "bg_title_2" at 0.35],
            ],
            glow: gradient(|far| (1.0 - far).max(0.0).powi(2), WHITE),
            pool: gradient(|far| ((1.0 - far) * 1.9).clamp(0.0, 1.0).powf(1.3), WHITE),
            dark: {
                let dark = render_target(480, 270);
                dark.texture.set_filter(FilterMode::Linear);
                dark
            },
            shade: material(PICTURE, BlendFactor::Value(BlendValue::DestinationColor), BlendFactor::Zero),
            vignette: gradient(|far| ((far - 0.55) * 0.9).max(0.0), WHITE),
            light: material(PICTURE, COVER, BlendFactor::One),
            solid: material(SHAPE, COVER, BlendFactor::OneMinusValue(BlendValue::SourceAlpha)),
            font: load_ttf_font_from_bytes(include_bytes!("../../assets/Jersey10-Regular.ttf"))
                .expect("font"),
        }
    }

    pub fn scenery(&self, number: usize) -> &[Layer] {
        &self.scenery[look(number) - 1]
    }

    pub fn sheet(&self, breed: Breed) -> &Sheet {
        match breed {
            Breed::Wolf => &self.wolf,
            Breed::RedWolf => &self.red_wolf,
            Breed::Ronin => &self.ronin,
            Breed::Thrower => &self.thrower,
            Breed::Crow => &self.crow,
            Breed::Spearman => &self.spearman,
            Breed::Alpha => &self.okami,
            Breed::Captain => &self.captain,
            Breed::Shogun => &self.shogun,
            Breed::Eater => &self.eater,
        }
    }
}

/// The level whose scenery and ground another one shares.
pub fn look(number: usize) -> usize {
    if number == FLAME {
        3
    } else {
        number
    }
}
