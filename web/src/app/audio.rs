//! Plays sounds through macroquad's sound plugin. Its functions are called directly because music
//! is made while the game runs, and waiting for it must not stop the picture.
use macroquad::time::get_time;
use stirling_samurai::synth::{self, Composer, Cue, Track};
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

struct Tune {
    track: Track,
    sound: u32,
    playback: Option<u32>,
    level: f32,
}

impl Tune {
    fn ready(&self) -> bool {
        self.playback.is_some() || unsafe { audio_source_is_loaded(self.sound) }
    }
}

pub struct Audio {
    cues: Vec<Vec<u32>>,
    tunes: Vec<Tune>,
    /// Tunes still to be made, the next one first.
    composers: Vec<Composer>,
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
        let cues = Cue::ALL
            .iter()
            .map(|cue| (0..cue.versions()).map(|v| add(&synth::effect(*cue, v))).collect())
            .collect();
        Self {
            cues,
            tunes: Vec::new(),
            composers: Vec::new(),
            wanted: None,
            music_volume: 0.0,
            effects_volume: 0.0,
            muted: false,
            hushed: false,
            count: 0,
        }
    }

    /// Orders the tunes that will be needed, most urgent first, and lets go of the others.
    pub fn prepare(&mut self, tracks: &[Track]) {
        self.tunes.retain(|tune| {
            let keep = tracks.contains(&tune.track);
            if !keep {
                if let Some(playback) = tune.playback {
                    unsafe { audio_playback_stop(playback) };
                }
                unsafe { audio_source_delete(tune.sound) };
            }
            keep
        });
        let mut begun = std::mem::take(&mut self.composers);
        for &track in tracks {
            if self.tunes.iter().any(|t| t.track == track) {
                continue;
            }
            let half_done = begun.iter().position(|c| c.track == track);
            self.composers.push(half_done.map_or_else(|| Composer::new(track), |i| begun.swap_remove(i)));
        }
    }

    pub fn music(&mut self, track: Option<Track>) {
        self.wanted = track;
    }

    /// Spends up to this many seconds on making music.
    pub fn compose(&mut self, seconds: f64) {
        let end = get_time() + seconds;
        while get_time() < end {
            let Some(composer) = self.composers.first_mut() else { return };
            if let Some(wav) = composer.work() {
                let track = self.composers.remove(0).track;
                self.tunes.push(Tune { track, sound: add(&wav), playback: None, level: 0.0 });
            }
        }
    }

    /// Fades between tunes.
    pub fn update(&mut self, dt: f32) {
        let master = if self.muted { 0.0 } else { self.music_volume * if self.hushed { 0.4 } else { 1.0 } };
        // Until the wanted tune is ready, the current one plays on.
        let waiting =
            self.wanted.is_some_and(|w| !self.tunes.iter().any(|tune| tune.track == w && tune.ready()));
        for tune in &mut self.tunes {
            let stays = Some(tune.track) == self.wanted || waiting && tune.playback.is_some();
            let target = if stays { 1.0 } else { 0.0 };
            let step = dt / FADE;
            tune.level += (target - tune.level).clamp(-step, step);
            match tune.playback {
                None if target > 0.0 && tune.ready() => {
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

    pub fn cue(&mut self, cue: Cue, volume: f32) {
        self.count += 1;
        let versions = &self.cues[cue as usize];
        let sound = versions[self.count % versions.len()];
        let volume = volume * self.effects_volume;
        if !self.muted && volume > 0.0 && unsafe { audio_source_is_loaded(sound) } {
            unsafe { audio_play_buffer(sound, volume, false) };
        }
    }

    /// `far` fades sounds from off screen: 0 beside the player, 1 out of earshot.
    pub fn play(&mut self, kind: Kind, far: f32) {
        let near = (1.0 - far).clamp(0.0, 1.0);
        let cues: &[(Cue, f32)] = match kind {
            Kind::Step => &[(Cue::Step, 0.22)],
            Kind::Jump | Kind::WallJump => &[(Cue::Jump, 0.35)],
            Kind::SecondJump => &[(Cue::SecondJump, 0.4)],
            Kind::Land => &[(Cue::Land, 0.35)],
            Kind::Dash => &[(Cue::Dash, 0.5)],
            Kind::Swing => &[(Cue::Swing, 0.5)],
            Kind::Finisher => &[(Cue::Finisher, 0.6)],
            Kind::Special => &[(Cue::Special, 0.9)],
            Kind::Throw => &[(Cue::Throw, 0.45)],
            Kind::Hit => &[(Cue::Hit, 0.6)],
            Kind::HeavyHit => &[(Cue::HeavyHit, 0.7)],
            Kind::CrowDown => &[(Cue::Hit, 0.6), (Cue::Caw, 0.4)],
            Kind::Slain => &[(Cue::Slain, 0.75)],
            Kind::BossDown => &[(Cue::BossDown, 0.9)],
            Kind::Enraged => &[(Cue::Howl, 0.5), (Cue::Gong, 0.6)],
            Kind::Growl => &[(Cue::Growl, 0.45)],
            Kind::Howl => &[(Cue::Howl, 0.7)],
            Kind::Caw => &[(Cue::Caw, 0.35)],
            Kind::Alert => &[(Cue::Alert, 0.4)],
            Kind::Warn => &[(Cue::Warn, 0.5)],
            Kind::FoeSwipe => &[(Cue::Swing, 0.5)],
            Kind::FoeSlash => &[(Cue::Clash, 0.45)],
            Kind::Slam => &[(Cue::Slam, 0.9)],
            Kind::Blocked => &[(Cue::Blocked, 0.6)],
            Kind::Parry => &[(Cue::Parry, 0.85)],
            Kind::Hurt => &[(Cue::Hurt, 0.6), (Cue::HeavyHit, 0.6)],
            Kind::Dead => &[(Cue::Death, 0.8)],
            Kind::Coin => &[(Cue::Coin, 0.35)],
            Kind::Heart | Kind::Stars => &[(Cue::Heart, 0.5)],
            Kind::Scroll => &[(Cue::Scroll, 0.7)],
            Kind::Shrine => &[(Cue::Shrine, 0.7)],
            Kind::Crumble => &[(Cue::Crumble, 0.5)],
            Kind::Smash => &[(Cue::Smash, 0.6)],
            Kind::RockLand => &[(Cue::Slam, 0.3)],
            Kind::BossWakes => &[(Cue::Gong, 0.9)],
            Kind::SealOpens => &[(Cue::Seal, 0.7)],
            Kind::Loose => &[(Cue::Loose, 0.6)],
            Kind::Bolt => &[(Cue::Thunder, 0.7)],
            Kind::Fuel => &[(Cue::Heart, 0.5)],
            Kind::LampLit => &[(Cue::Shrine, 0.45)],
            Kind::LampOut => &[(Cue::Dash, 0.6), (Cue::Growl, 0.35)],
            Kind::Swallowed => &[(Cue::Blocked, 0.3)],
            Kind::Caught => &[(Cue::Parry, 0.7), (Cue::Howl, 0.5)],
            Kind::PlankShows | Kind::Fell => &[],
        };
        for (cue, volume) in cues {
            self.cue(*cue, volume * near);
        }
    }
}
