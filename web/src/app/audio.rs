//! Plays sounds through macroquad's sound plugin. Its functions are called directly because music
//! is made while a level loads, and waiting for it must not stop the picture.
use stirling_samurai::synth::{self, Cue, Track};
use stirling_samurai::world::Kind;

extern "C" {
    fn audio_add_buffer(content: *const u8, length: u32) -> u32;
    fn audio_source_is_loaded(sound: u32) -> bool;
    fn audio_play_buffer(sound: u32, volume: f32, looped: bool) -> u32;
    fn audio_source_delete(sound: u32);
    fn audio_playback_stop(playback: u32);
    fn audio_playback_set_volume(playback: u32, volume: f32);
}

fn add(bytes: &[u8]) -> u32 {
    // The browser takes its own copy.
    unsafe { audio_add_buffer(bytes.as_ptr(), bytes.len() as u32) }
}

/// The recordings from the Java version.
#[derive(Clone, Copy)]
enum Recording {
    Sword,
    Hurt,
    Death,
    Coin,
    Wolf,
    Caw,
}

struct Tune {
    track: Track,
    sound: u32,
    playback: Option<u32>,
    level: f32,
}

pub struct Audio {
    recordings: Vec<u32>,
    cues: Vec<Vec<u32>>,
    tunes: Vec<Tune>,
    wanted: Option<Track>,
    pub music_volume: f32,
    pub effects_volume: f32,
    pub muted: bool,
    /// Quieter while a menu covers the game.
    pub hushed: bool,
    count: usize,
}

const FADE: f32 = 1.4;

impl Audio {
    pub fn load() -> Self {
        let recordings: [&[u8]; 6] = [
            include_bytes!("../../assets/sword.mp3"),
            include_bytes!("../../assets/hurt.mp3"),
            include_bytes!("../../assets/death.mp3"),
            include_bytes!("../../assets/coin.mp3"),
            include_bytes!("../../assets/wolf.mp3"),
            include_bytes!("../../assets/caw.mp3"),
        ];
        let cues = Cue::ALL
            .iter()
            .map(|cue| (0..cue.versions()).map(|v| add(&synth::effect(*cue, v))).collect())
            .collect();
        Self {
            recordings: recordings.into_iter().map(add).collect(),
            cues,
            tunes: Vec::new(),
            wanted: None,
            music_volume: 0.0,
            effects_volume: 0.0,
            muted: false,
            hushed: false,
            count: 0,
        }
    }

    /// Makes the tunes a level needs and lets go of the others. Takes a moment.
    pub fn prepare(&mut self, tracks: &[Track]) {
        self.tunes.retain(|tune| {
            let keep = tracks.contains(&tune.track) || Some(tune.track) == self.wanted;
            if !keep {
                if let Some(playback) = tune.playback {
                    unsafe { audio_playback_stop(playback) };
                }
                unsafe { audio_source_delete(tune.sound) };
            }
            keep
        });
        for &track in tracks {
            if self.tunes.iter().all(|t| t.track != track) {
                let sound = add(&synth::music(track));
                self.tunes.push(Tune { track, sound, playback: None, level: 0.0 });
            }
        }
    }

    pub fn wanted(&self) -> Option<Track> {
        self.wanted
    }

    pub fn music(&mut self, track: Option<Track>) {
        self.wanted = track;
    }

    /// Fades between tunes.
    pub fn update(&mut self, dt: f32) {
        let master = if self.muted { 0.0 } else { self.music_volume * if self.hushed { 0.4 } else { 1.0 } };
        for tune in &mut self.tunes {
            let target = if Some(tune.track) == self.wanted { 1.0 } else { 0.0 };
            let step = dt / FADE;
            tune.level += (target - tune.level).clamp(-step, step);
            match tune.playback {
                None if target > 0.0 && unsafe { audio_source_is_loaded(tune.sound) } => {
                    tune.playback = Some(unsafe { audio_play_buffer(tune.sound, 0.0, true) });
                }
                Some(playback) if tune.level <= 0.0 => {
                    unsafe { audio_playback_stop(playback) };
                    tune.playback = None;
                }
                Some(playback) => unsafe { audio_playback_set_volume(playback, tune.level * master) },
                None => tune.level = 0.0,
            }
        }
    }

    fn start(&self, sound: u32, volume: f32) {
        let volume = volume * self.effects_volume;
        if !self.muted && volume > 0.0 && unsafe { audio_source_is_loaded(sound) } {
            unsafe { audio_play_buffer(sound, volume, false) };
        }
    }

    pub fn cue(&mut self, cue: Cue, volume: f32) {
        self.count += 1;
        let versions = &self.cues[cue as usize];
        self.start(versions[self.count % versions.len()], volume);
    }

    /// `far` fades sounds from off screen: 0 beside the player, 1 out of earshot.
    pub fn play(&mut self, kind: Kind, far: f32) {
        let near = (1.0 - far).clamp(0.0, 1.0);
        let recording = match kind {
            Kind::Swing => Some((Recording::Sword, 0.25)),
            Kind::FoeSlash => Some((Recording::Sword, 0.5)),
            Kind::Hurt => Some((Recording::Hurt, 0.7)),
            Kind::Dead => Some((Recording::Death, 0.8)),
            Kind::Coin => Some((Recording::Coin, 0.45)),
            Kind::Growl => Some((Recording::Wolf, 0.35)),
            Kind::Howl | Kind::Enraged => Some((Recording::Wolf, 0.8)),
            Kind::Caw => Some((Recording::Caw, 0.4)),
            Kind::CrowDown => Some((Recording::Caw, 0.6)),
            _ => None,
        };
        if let Some((recording, volume)) = recording {
            self.start(self.recordings[recording as usize], volume * near);
        }
        let cue = match kind {
            Kind::Step => (Cue::Step, 0.22),
            Kind::Jump | Kind::WallJump => (Cue::Jump, 0.35),
            Kind::SecondJump => (Cue::SecondJump, 0.4),
            Kind::Land => (Cue::Land, 0.35),
            Kind::Dash => (Cue::Dash, 0.5),
            Kind::Swing => (Cue::Swing, 0.45),
            Kind::Finisher => (Cue::Finisher, 0.6),
            Kind::Special => (Cue::Special, 0.9),
            Kind::Throw => (Cue::Throw, 0.45),
            Kind::Hit | Kind::CrowDown => (Cue::Hit, 0.6),
            Kind::HeavyHit | Kind::Hurt => (Cue::HeavyHit, 0.7),
            Kind::Slain => (Cue::Slain, 0.75),
            Kind::BossDown => (Cue::BossDown, 0.9),
            Kind::Alert => (Cue::Alert, 0.4),
            Kind::Warn => (Cue::Warn, 0.5),
            Kind::FoeSwipe => (Cue::Swing, 0.5),
            Kind::Slam => (Cue::Slam, 0.9),
            Kind::Blocked => (Cue::Blocked, 0.6),
            Kind::Parry => (Cue::Parry, 0.85),
            Kind::Heart | Kind::Stars => (Cue::Heart, 0.5),
            Kind::Scroll => (Cue::Scroll, 0.7),
            Kind::Shrine => (Cue::Shrine, 0.7),
            Kind::Crumble => (Cue::Crumble, 0.5),
            Kind::Smash => (Cue::Smash, 0.6),
            Kind::RockLand => (Cue::Slam, 0.3),
            Kind::BossWakes => (Cue::Gong, 0.9),
            _ => return,
        };
        self.cue(cue.0, cue.1 * near);
    }
}
