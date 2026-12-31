use macroquad::audio::*;
use macroquad::prelude::*;
use stirling_samurai::world::Kind;

/// One horizontal strip of equally wide frames.
pub struct Sheet {
    texture: Texture2D,
    frames: usize,
    /// Where the body's centre sits inside a frame, so animations of different widths line up.
    anchor: f32,
    /// The wolf strips were mirrored as whole images, so they face left and play right to left.
    mirrored: bool,
}

impl Sheet {
    fn new(bytes: &[u8], frames: usize, anchor: f32, mirrored: bool) -> Self {
        Self {
            texture: texture(bytes),
            frames,
            anchor,
            mirrored,
        }
    }

    pub fn looped(&self, time: f32, frame_time: f32) -> usize {
        (time / frame_time) as usize % self.frames
    }

    /// Frame for a one-off animation, `progress` running from 0 to 1.
    pub fn at(&self, progress: f32) -> usize {
        ((progress.max(0.0) * self.frames as f32) as usize).min(self.frames - 1)
    }

    /// Draws with the feet at `x`, `y`. `scale` is screen pixels per game pixel.
    pub fn draw(&self, frame: usize, x: f32, y: f32, scale: f32, facing: f32, tint: Color) {
        let width = (self.texture.width() / self.frames as f32).floor();
        let height = self.texture.height();
        let index = if self.mirrored {
            self.frames - 1 - frame
        } else {
            frame
        };
        let flip = (facing < 0.0) != self.mirrored;
        let anchor = if flip {
            width - self.anchor
        } else {
            self.anchor
        };
        draw_texture_ex(
            &self.texture,
            x - anchor * scale,
            y - height * scale,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(width * scale, height * scale)),
                source: Some(Rect::new(index as f32 * width, 0.0, width, height)),
                flip_x: flip,
                ..Default::default()
            },
        );
    }
}

pub struct WolfSheets {
    pub idle: Sheet,
    pub walk: Sheet,
    pub attack: Sheet,
    pub hurt: Sheet,
    pub dead: Sheet,
}

pub struct Assets {
    pub idle: Sheet,
    pub run: Sheet,
    pub jump: Sheet,
    pub attack: Sheet,
    pub hurt: Sheet,
    pub dead: Sheet,
    pub block: Sheet,
    pub wolves: [WolfSheets; 2],
    pub fire: Sheet,
    pub birds: Sheet,
    pub rock: Texture2D,
    pub coin: Texture2D,
    pub heart: Texture2D,
    pub tiles: [(char, Texture2D); 3],
    pub under: Texture2D,
    /// Per level, back to front, each with its scroll speed relative to the ground.
    pub backgrounds: [Vec<(Texture2D, f32)>; 2],
    pub title: Texture2D,
    pub wasted: Texture2D,
    pub pause: Texture2D,
    pub victory: Texture2D,
    pub font: Font,
    sounds: Vec<(Kind, Sound, f32)>,
    music: Sound,
    playing: bool,
    pub muted: bool,
}

fn texture(bytes: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(bytes, None);
    texture.set_filter(FilterMode::Nearest);
    texture
}

fn smooth(bytes: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(bytes, None);
    texture.set_filter(FilterMode::Linear);
    texture
}

/// Files shared with the Java version, from the top of the repository.
macro_rules! shared {
    ($path:literal) => {
        include_bytes!(concat!("../../../", $path))
    };
}

macro_rules! own {
    ($path:literal) => {
        include_bytes!(concat!("../../assets/", $path))
    };
}

const MUSIC_VOLUME: f32 = 0.25;

impl Assets {
    pub async fn load() -> Self {
        let mut sounds = Vec::new();
        let files: [(Kind, &[u8], f32); 9] = [
            (Kind::Jump, own!("jump.mp3"), 0.5),
            (Kind::Swing, own!("sword.mp3"), 0.6),
            (Kind::WolfHit, own!("hurt.mp3"), 0.5),
            (Kind::WolfDead, own!("caw.mp3"), 0.6),
            (Kind::Growl, own!("wolf.mp3"), 0.35),
            (Kind::Blocked, own!("sword.mp3"), 0.9),
            (Kind::Hurt, own!("hurt.mp3"), 0.8),
            (Kind::Dead, own!("death.mp3"), 0.8),
            (Kind::Coin, own!("coin.mp3"), 0.5),
        ];
        for (kind, bytes, volume) in files {
            sounds.push((kind, sound(bytes).await, volume));
        }

        Self {
            idle: Sheet::new(shared!("images/Idle.png"), 6, 34.0, false),
            run: Sheet::new(shared!("images/Run.png"), 8, 29.0, false),
            jump: Sheet::new(shared!("images/Jump.png"), 9, 25.0, false),
            attack: Sheet::new(shared!("images/Attack.png"), 4, 32.0, false),
            hurt: Sheet::new(shared!("images/Hurt.png"), 3, 34.0, false),
            dead: Sheet::new(shared!("images/Dead.png"), 6, 26.0, false),
            block: Sheet::new(shared!("images/Protection.png"), 2, 21.0, false),
            wolves: [
                WolfSheets {
                    idle: Sheet::new(shared!("Enemy/W_Idle.png"), 8, 42.0, true),
                    walk: Sheet::new(shared!("Enemy/W_Walk.png"), 11, 48.0, true),
                    attack: Sheet::new(shared!("Enemy/W_Attack.png"), 6, 54.0, true),
                    hurt: Sheet::new(shared!("Enemy/W_Hurt.png"), 2, 41.0, true),
                    dead: Sheet::new(shared!("Enemy/W_Dead.png"), 2, 47.0, true),
                },
                WolfSheets {
                    idle: Sheet::new(shared!("Enemy/R_Idle.png"), 8, 42.0, true),
                    walk: Sheet::new(shared!("Enemy/R_Run.png"), 9, 56.0, true),
                    attack: Sheet::new(shared!("Enemy/R_Attack.png"), 5, 54.0, true),
                    hurt: Sheet::new(shared!("Enemy/R_Hurt.png"), 2, 41.0, true),
                    dead: Sheet::new(shared!("Enemy/R_Dead.png"), 2, 47.0, true),
                },
            ],
            fire: Sheet::new(shared!("images/fire1.png"), 8, 16.0, false),
            birds: Sheet::new(shared!("images/birds.png"), 4, 25.0, false),
            rock: texture(shared!("images/rock.png")),
            coin: texture(shared!("images/g_coins1.png")),
            heart: texture(shared!("images/heart.png")),
            tiles: [
                ('x', texture(shared!("maps/Tile_14.png"))),
                ('y', texture(shared!("maps/Tile_15.png"))),
                ('z', texture(shared!("maps/Tile_17.png"))),
            ],
            under: texture(shared!("maps/Tile_12.png")),
            backgrounds: [
                vec![
                    (texture(shared!("Background/1.png")), 0.1),
                    (texture(shared!("Background/2.png")), 0.35),
                ],
                vec![
                    (texture(shared!("Background/far2.png")), 0.05),
                    (texture(shared!("Background/middle2.png")), 0.2),
                    (texture(shared!("Background/near3.png")), 0.4),
                ],
            ],
            title: smooth(shared!("Background/StartScreen.png")),
            wasted: smooth(shared!("Background/GameOver.png")),
            pause: smooth(own!("pause.png")),
            victory: smooth(own!("victory.png")),
            font: load_ttf_font_from_bytes(own!("Jersey10-Regular.ttf")).expect("font"),
            sounds,
            music: sound(own!("music.mp3")).await,
            playing: false,
            muted: false,
        }
    }

    pub fn play(&self, kind: Kind) {
        let kind = if kind == Kind::Heart {
            Kind::Coin
        } else {
            kind
        };
        if self.muted {
            return;
        }
        if let Some((_, sound, volume)) = self.sounds.iter().find(|(k, ..)| *k == kind) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: *volume,
                },
            );
        }
    }

    pub fn start_music(&mut self) {
        if !self.playing {
            self.playing = true;
            let volume = if self.muted { 0.0 } else { MUSIC_VOLUME };
            play_sound(
                &self.music,
                PlaySoundParams {
                    looped: true,
                    volume,
                },
            );
        }
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if self.playing {
            set_sound_volume(&self.music, if self.muted { 0.0 } else { MUSIC_VOLUME });
        }
    }
}

async fn sound(bytes: &[u8]) -> Sound {
    load_sound_from_bytes(bytes).await.expect("sound")
}
