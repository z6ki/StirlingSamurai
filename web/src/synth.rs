//! All music and every sound effect is played by these small instruments when the game starts,
//! which keeps the download small and lets every tune loop without a gap.
use std::f32::consts::TAU;

pub const RATE: usize = 32_000;
const SR: f32 = RATE as f32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    Title,
    Forest,
    Temple,
    Night,
    Snow,
    Cave,
    Harbour,
    Castle,
    Storm,
    Boss,
}

impl Track {
    pub const ALL: [Self; 10] = [
        Self::Title,
        Self::Forest,
        Self::Temple,
        Self::Night,
        Self::Snow,
        Self::Cave,
        Self::Harbour,
        Self::Castle,
        Self::Storm,
        Self::Boss,
    ];

    /// The last level is quiet until its boss wakes.
    pub fn for_level(number: usize) -> Self {
        Self::ALL[1..9].get(number - 1).copied().unwrap_or(Self::Night)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Step,
    Jump,
    SecondJump,
    Land,
    Dash,
    Swing,
    Finisher,
    Special,
    Throw,
    Hit,
    HeavyHit,
    Slain,
    Blocked,
    Parry,
    Warn,
    Alert,
    Slam,
    Heart,
    Scroll,
    Shrine,
    Crumble,
    Smash,
    Gong,
    BossDown,
    Select,
    Confirm,
    Victory,
    Defeat,
    Clash,
    Hurt,
    Death,
    Coin,
    Growl,
    Howl,
    Caw,
    Seal,
    Loose,
    Thunder,
    Turn,
}

impl Cue {
    /// In the order they are declared, so a cue's number is its place here.
    #[rustfmt::skip]
    pub const ALL: [Self; 39] = [
        Self::Step, Self::Jump, Self::SecondJump, Self::Land, Self::Dash, Self::Swing, Self::Finisher,
        Self::Special, Self::Throw, Self::Hit, Self::HeavyHit, Self::Slain, Self::Blocked, Self::Parry,
        Self::Warn, Self::Alert, Self::Slam, Self::Heart, Self::Scroll, Self::Shrine, Self::Crumble,
        Self::Smash, Self::Gong, Self::BossDown, Self::Select, Self::Confirm, Self::Victory, Self::Defeat,
        Self::Clash, Self::Hurt, Self::Death, Self::Coin, Self::Growl, Self::Howl, Self::Caw, Self::Seal,
        Self::Loose, Self::Thunder, Self::Turn,
    ];

    /// Often heard sounds come in several versions so they do not grate.
    pub fn versions(self) -> u32 {
        match self {
            Self::Step | Self::Swing | Self::Hit => 3,
            Self::Clash | Self::Hurt | Self::Growl | Self::Caw => 2,
            _ => 1,
        }
    }
}

struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// State-variable filter; returns low and band outputs.
#[derive(Default)]
struct Filter {
    low: f32,
    band: f32,
}

impl Filter {
    fn run(&mut self, input: f32, cutoff: f32, damping: f32) -> (f32, f32) {
        let f = 2.0 * (std::f32::consts::PI * (cutoff / SR).min(0.16)).sin();
        self.low += f * self.band;
        let high = input - self.low - damping * self.band;
        self.band += f * high;
        (self.low, self.band)
    }
}

fn pitch(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

/// A stereo recording. In a loop, sound past the end carries on from the beginning.
struct Tape {
    left: Vec<f32>,
    right: Vec<f32>,
    looped: bool,
    noise: Noise,
}

impl Tape {
    fn new(seconds: f32, looped: bool) -> Self {
        let n = (seconds * SR) as usize;
        Self { left: vec![0.0; n], right: vec![0.0; n], looped, noise: Noise(0x1234_5678) }
    }

    fn lay(&mut self, at: f32, pan: f32, sound: impl IntoIterator<Item = f32>) {
        let start = (at.max(0.0) * SR) as usize;
        let n = self.left.len();
        let (l, r) = ((1.0 - pan).min(1.0), (1.0 + pan).min(1.0));
        for (i, s) in sound.into_iter().enumerate() {
            let mut k = start + i;
            if k >= n {
                if !self.looped {
                    break;
                }
                k %= n;
            }
            self.left[k] += s * l;
            self.right[k] += s * r;
        }
    }

    /// Plucked string, for koto (bright) and bass (dark).
    fn pluck(&mut self, at: f32, note: f32, volume: f32, seconds: f32, bright: f32, pan: f32) {
        let period = SR / pitch(note);
        // The softening filter below adds a little delay of its own.
        let delay = period - 0.38;
        let size = delay as usize + 1;
        let part = size as f32 - delay;
        let mut smooth = 0.0;
        let mut string: Vec<f32> = (0..size)
            .map(|_| {
                smooth += (self.noise.next() - smooth) * bright;
                smooth
            })
            .collect();
        let mean = string.iter().sum::<f32>() / size as f32;
        let peak = string.iter().fold(0.01f32, |m, s| m.max((s - mean).abs()));
        string.iter_mut().for_each(|s| *s = (*s - mean) / peak);

        let keep = 0.001f32.powf(period / SR / (seconds * 1.6));
        let n = (seconds * SR) as usize;
        let mut last = 0.0;
        let sound: Vec<f32> = (0..n)
            .map(|i| {
                let k = i % size;
                let (a, b) = (string[k], string[(k + 1) % size]);
                let out = a * (1.0 - part) + b * part;
                string[k] = (out * 0.62 + last * 0.38) * keep;
                last = out;
                let end = ((n - i) as f32 / 900.0).min(1.0);
                out * volume * end
            })
            .collect();
        self.lay(at, pan, sound);
    }

    /// Bamboo flute: breathy, scooping up to the note, with vibrato that grows.
    fn flute(&mut self, at: f32, note: f32, volume: f32, seconds: f32, pan: f32) {
        let f = pitch(note);
        let mut noise = Noise(0xabcd ^ (note * 8.0) as u32);
        let mut filter = Filter::default();
        let mut phase = 0.0;
        let n = (seconds * SR) as usize;
        let sound: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f32 / SR;
                let scoop = 1.0 - 0.035 * (-t * 16.0).exp();
                let vibrato = 1.0 + 0.007 * (t * 1.6).min(1.0) * (TAU * 5.1 * t).sin();
                phase += f * scoop * vibrato / SR;
                let p = phase * TAU;
                let tone = p.sin() + 0.28 * (2.0 * p).sin() + 0.10 * (3.0 * p).sin();
                let breath = filter.run(noise.next(), f * 2.0, 0.5).1;
                let swell = (t / 0.09).min(1.0) * ((seconds - t) / 0.16).clamp(0.0, 1.0);
                (tone * 0.55 + breath * (0.10 + 0.35 * (-t * 14.0).exp())) * swell * volume
            })
            .collect();
        self.lay(at, pan, sound);
    }

    /// Soft held notes underneath everything.
    fn pad(&mut self, at: f32, note: f32, volume: f32, seconds: f32) {
        let f = pitch(note);
        for (pan, detune) in [(-0.6, 0.997), (0.6, 1.003)] {
            let mut filter = Filter::default();
            let n = ((seconds + 0.8) * SR) as usize;
            let sound: Vec<f32> = (0..n)
                .map(|i| {
                    let t = i as f32 / SR;
                    let saw = (f * detune * t).fract() * 2.0 - 1.0;
                    let swell = (t / 0.8).min(1.0) * ((seconds + 0.8 - t) / 0.8).clamp(0.0, 1.0);
                    filter.run(saw, 420.0 + 160.0 * (t * 0.7).sin(), 1.2).0 * swell * volume
                })
                .collect();
            self.lay(at, pan, sound);
        }
    }

    /// Short bowed notes that drive the fights.
    fn bow(&mut self, at: f32, note: f32, volume: f32, seconds: f32) {
        let f = pitch(note);
        let mut filter = Filter::default();
        let n = (seconds * SR) as usize;
        let sound: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f32 / SR;
                let saw = (f * t).fract() + (f * 1.006 * t).fract() - 1.0;
                let shape = (t / 0.012).min(1.0) * (1.0 - t / seconds);
                filter.run(saw, 500.0 + 1400.0 * shape, 0.7).0 * shape * volume
            })
            .collect();
        self.lay(at, 0.15, sound);
    }

    fn drum(&mut self, at: f32, high: f32, low: f32, volume: f32, ring: f32, pan: f32) {
        let mut noise = Noise(0x7777 ^ (high * 10.0) as u32);
        let mut filter = Filter::default();
        let mut phase = 0.0;
        let n = (ring * 2.2 * SR) as usize;
        let sound: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f32 / SR;
                phase += (low + (high - low) * (-t * 26.0).exp()) / SR;
                let skin = (phase * TAU).sin() * (-t * 4.5 / ring).exp();
                let slap = filter.run(noise.next(), high * 7.0, 0.8).0 * (-t * 60.0).exp();
                let end = ((n - i) as f32 / 400.0).min(1.0);
                (skin + slap * 0.6) * volume * end
            })
            .collect();
        self.lay(at, pan, sound);
    }

    fn taiko(&mut self, at: f32, volume: f32) {
        self.drum(at, 150.0, 58.0, volume, 0.55, -0.1);
    }

    fn rim(&mut self, at: f32, volume: f32) {
        self.drum(at, 900.0, 520.0, volume * 0.5, 0.06, 0.35);
    }

    fn bell(&mut self, at: f32, note: f32, volume: f32, seconds: f32, pan: f32) {
        let f = pitch(note);
        let n = (seconds * SR) as usize;
        let parts = [(1.0, 1.0, 1.0), (2.01, 0.5, 1.7), (2.77, 0.35, 2.4), (5.4, 0.18, 4.0)];
        let sound: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f32 / SR;
                let end = ((n - i) as f32 / 900.0).min(1.0);
                let ring: f32 = parts
                    .iter()
                    .map(|(ratio, amp, fade)| {
                        amp * (TAU * f * ratio * t).sin() * (-t * fade * 5.0 / seconds).exp()
                    })
                    .sum();
                ring * volume * 0.5 * end * (t / 0.002).min(1.0)
            })
            .collect();
        self.lay(at, pan, sound);
    }

    fn gong(&mut self, at: f32, volume: f32, seconds: f32) {
        let mut noise = Noise(0x5151);
        let mut filter = Filter::default();
        let n = (seconds * SR) as usize;
        let sound: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f32 / SR;
                let fade = (-t * 4.0 / seconds).exp() * ((n - i) as f32 / 2000.0).min(1.0);
                let hum: f32 = [73.0, 109.0, 147.5, 211.0, 263.0, 338.0]
                    .iter()
                    .enumerate()
                    .map(|(k, f)| (TAU * f * t + (3.0 * t + k as f32).sin()).sin() / (k + 2) as f32)
                    .sum();
                let shimmer = filter.run(noise.next(), 2600.0, 0.6).1 * (t * 3.0).min(1.0) * 0.12;
                (hum * 0.6 + shimmer) * fade * volume
            })
            .collect();
        self.lay(at, 0.0, sound);
    }

    /// Filtered noise that sweeps from one pitch to another: blades, wind, rubble.
    fn whoosh(&mut self, at: f32, from: f32, to: f32, volume: f32, seconds: f32, attack: f32) {
        let seed = self.noise.next().to_bits() | 1;
        let mut noise = Noise(seed);
        let mut filter = Filter::default();
        let n = (seconds * SR) as usize;
        let sound: Vec<f32> = (0..n)
            .map(|i| {
                let k = i as f32 / n as f32;
                let shape = (k / attack).min(1.0) * ((1.0 - k) / (1.0 - attack)).powi(2);
                filter.run(noise.next(), from * (to / from).powf(k), 0.45).1 * shape * volume
            })
            .collect();
        self.lay(at, 0.0, sound);
    }

    fn clang(&mut self, at: f32, base: f32, volume: f32, seconds: f32) {
        for (k, ratio) in [1.0, 1.48, 2.13, 2.71, 3.92].iter().enumerate() {
            let note = 69.0 + 12.0 * (base * ratio / 440.0).log2();
            self.bell(at, note, volume / (k + 2) as f32, seconds / (1.0 + k as f32 * 0.35), 0.0);
        }
        self.whoosh(at, 6000.0, 4000.0, volume * 0.8, 0.05, 0.05);
    }

    /// A throat: a buzzing source through two vowel filters. `bend` gives the pitch over 0 to 1.
    fn voice(&mut self, volume: f32, seconds: f32, rough: f32, bend: impl Fn(f32) -> f32, vowel: [f32; 2]) {
        let mut noise = Noise(self.noise.next().to_bits() | 1);
        let (mut low, mut high) = (Filter::default(), Filter::default());
        let (mut phase, mut jitter) = (0.0f32, 0.0);
        let n = (seconds * SR) as usize;
        let sound: Vec<f32> = (0..n)
            .map(|i| {
                let k = i as f32 / n as f32;
                jitter += (noise.next() - jitter) * 0.004;
                phase = (phase + bend(k) * (1.0 + jitter * rough * 6.0) / SR).fract();
                let growl = 1.0 - rough * 0.6 * (0.5 + 0.5 * (TAU * 31.0 * i as f32 / SR).sin());
                let source = (phase * 2.0 - 1.0) * growl + noise.next() * rough * 0.5;
                let open = low.run(source, vowel[0], 0.35).1 + 0.6 * high.run(source, vowel[1], 0.3).1;
                let shape = (k / 0.12).min(1.0) * ((1.0 - k) / 0.4).min(1.0);
                open * shape * volume
            })
            .collect();
        self.lay(0.0, 0.0, sound);
    }

    fn room(&mut self, wet: f32) {
        Room::new(self.looped).run(self, wet, usize::MAX);
    }

    /// WAV with its loudest point at about `peak`.
    fn wav(&self, peak: f32) -> Vec<u8> {
        let loudest = self.left.iter().chain(&self.right).fold(1e-6f32, |m, s| m.max(s.abs()));
        let mut out = self.header();
        self.encode(1.35 * peak / loudest, 0..self.left.len(), &mut out);
        out
    }

    /// The start of a WAV file: 16-bit stereo.
    fn header(&self) -> Vec<u8> {
        let size = self.left.len() * 4;
        let mut out = Vec::with_capacity(size + HEADER);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(size as u32 + 36).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
        out.extend_from_slice(&(RATE as u32).to_le_bytes());
        out.extend_from_slice(&(RATE as u32 * 4).to_le_bytes());
        out.extend_from_slice(b"\x04\0\x10\0data");
        out.extend_from_slice(&(size as u32).to_le_bytes());
        out
    }

    fn encode(&self, gain: f32, part: std::ops::Range<usize>, out: &mut Vec<u8>) {
        for (l, r) in self.left[part.clone()].iter().zip(&self.right[part]) {
            for s in [l, r] {
                // Soft limiting rounds off the peaks that the extra gain pushes up.
                let v = (s * gain).tanh().clamp(-0.98, 0.98);
                out.extend_from_slice(&((v * 32767.0) as i16).to_le_bytes());
            }
        }
    }
}

const HEADER: usize = 44;

/// Echo of a wooden hall, in one channel.
struct Hall {
    combs: [(Vec<f32>, usize, f32); 4],
    passers: [(Vec<f32>, usize); 2],
}

impl Hall {
    fn new(spread: usize) -> Self {
        Self {
            combs: [1129, 1277, 1399, 1523].map(|d| (vec![0.0; d + spread], 0, 0.0)),
            passers: [403, 137].map(|d| (vec![0.0; d + spread], 0)),
        }
    }

    fn echo(&mut self, input: f32) -> f32 {
        let mut sum = 0.0;
        for (line, k, soft) in &mut self.combs {
            let out = line[*k];
            *soft += (out - *soft) * 0.6;
            line[*k] = input * 0.25 + *soft * 0.82;
            *k = if *k + 1 == line.len() { 0 } else { *k + 1 };
            sum += out;
        }
        for (line, k) in &mut self.passers {
            let held = line[*k];
            line[*k] = sum + held * 0.5;
            sum = held - sum * 0.5;
            *k = if *k + 1 == line.len() { 0 } else { *k + 1 };
        }
        sum
    }
}

/// Lays an echo over a tape, as far at a time as asked.
struct Room {
    halls: [Hall; 2],
    at: usize,
    /// Going through the end of a loop first leaves its tail sounding at the start.
    warming: bool,
}

const TAIL: usize = RATE * 2;

impl Room {
    fn new(looped: bool) -> Self {
        Self { halls: [Hall::new(0), Hall::new(23)], at: 0, warming: looped }
    }

    /// Returns true once the whole tape is done.
    fn run(&mut self, tape: &mut Tape, wet: f32, count: usize) -> bool {
        let n = tape.left.len();
        if std::mem::take(&mut self.warming) {
            for i in n.saturating_sub(TAIL)..n {
                self.halls[0].echo(tape.left[i]);
                self.halls[1].echo(tape.right[i]);
            }
        }
        let end = self.at.saturating_add(count).min(n);
        for i in self.at..end {
            tape.left[i] += self.halls[0].echo(tape.left[i]) * wet;
            tape.right[i] += self.halls[1].echo(tape.right[i]) * wet;
        }
        self.at = end;
        end == n
    }
}

const HIRAJOSHI: [f32; 5] = [0.0, 2.0, 3.0, 7.0, 8.0];
const IN_SCALE: [f32; 5] = [0.0, 1.0, 5.0, 7.0, 8.0];
const YO: [f32; 5] = [0.0, 2.0, 5.0, 7.0, 9.0];

/// Tunes are written as scale steps, one token per eighth note, eight to a bar. `.` rests, and a
/// trailing `'` or `,` moves up or down an octave.
struct Score {
    scale: [f32; 5],
    root: f32,
    tempo: f32,
    /// Four-bar koto phrases, and the order they are played in.
    koto: &'static [&'static str],
    flute: &'static [&'static str],
    form: &'static [(usize, Option<usize>, u8)],
    /// Bass step for each bar of a phrase.
    bass: [i32; 4],
    /// One bar of sixteenths: `O` big drum, `o` softer, `x` rim, `.` nothing.
    beats: &'static [&'static str],
    drive: bool,
}

fn score(track: Track) -> Score {
    match track {
        Track::Title => Score {
            scale: HIRAJOSHI,
            root: 57.0,
            tempo: 72.0,
            koto: &[
                "0 . 2 3 . 4 3 . 2 . 0 . 4, . . . 0 . 2 3 . 0' 4 . 3 . 2 . . . . .",
                "3 . 4 0' . 2' 0' . 4 . 3 . 2 . . . 3 . 2 0 . 4, 0 . 2 . . . . . . .",
            ],
            flute: &[
                "3 - - - 2 - 3 - 4 - - - - - . . 0' - - - 4 - 3 - 2 - - - - - . .",
                "0' - - 2' 0' - 4 - 3 - - - . . . . 4 - 3 - 2 - 0 - 2 - - - - - . .",
            ],
            form: &[(0, None, 0), (1, None, 0), (0, Some(0), 1), (1, Some(1), 1)],
            bass: [0, 3, 4, 0],
            beats: &["................", "O...............", "O.......o......."],
            drive: false,
        },
        Track::Forest => Score {
            scale: YO,
            root: 57.0,
            tempo: 108.0,
            koto: &[
                "0 2 3 . 4 3 2 . 0 . 2 3 2 . 0 . 4, 0 2 . 3 2 0 . 2 . . 3 2 . . .",
                "3 4 0' . 4 3 . 2 3 . 4 . 3 2 . . 0 2 3 4 3 . 2 0 4, . 0 . 0 . . .",
                "0' . 4 0' . 2' 0' 4 3 . 4 3 2 . 0 . 0' . 4 3 . 2 3 4 0 . 2 . 0 . . .",
            ],
            flute: &[
                "3 - - - 4 - 3 - 2 - - - 0 - - - 4, - 0 - 2 - 3 - 2 - - - - - . .",
                "0' - - - 4 - 3 - 4 - - - 2 - - - 3 - 4 - 3 - 2 - 0 - - - - - . .",
            ],
            form: &[
                (0, None, 1),
                (1, None, 1),
                (0, Some(0), 2),
                (1, Some(1), 2),
                (2, None, 2),
                (2, Some(1), 2),
                (0, Some(0), 1),
                (1, None, 2),
            ],
            bass: [0, 3, 2, 0],
            beats: &["................", "O...x...o...x...", "O...x.o.O.o.x.x."],
            drive: false,
        },
        Track::Temple => Score {
            scale: YO,
            root: 62.0,
            tempo: 120.0,
            koto: &[
                "0 3 2 3 4 3 2 3 0 3 2 3 4 . 3 . 4, 2 0 2 3 2 0 2 4, 2 0 2 3 . 2 .",
                "4 0' 4 3 4 . 3 2 3 4 3 2 3 . 2 0 2 3 2 0 2 . 0 4, 0 . 2 . 0 . . .",
                "0' 4 3 4 0' 4 3 4 2' 0' 4 0' 2' . 0' . 4 3 2 3 4 3 2 3 0 2 3 4 0' . . .",
            ],
            flute: &[
                "4 - - - 3 - - - 2 - 3 - 4 - - - 3 - - - 2 - - - 0 - - - - - . .",
                "0' - - - 2' - 0' - 4 - - - 3 - 4 - 0' - - - 4 - 3 - 4 - - - - - . .",
            ],
            form: &[
                (0, None, 1),
                (0, Some(0), 1),
                (1, None, 2),
                (1, Some(1), 2),
                (2, None, 2),
                (2, Some(1), 2),
                (0, None, 0),
                (0, Some(0), 1),
            ],
            bass: [0, 4, 3, 2],
            beats: &["....x.......x...", "O.....x.o...x...", "O..o..x.O.o.x.xx"],
            drive: false,
        },
        Track::Night => Score {
            scale: IN_SCALE,
            root: 55.0,
            tempo: 100.0,
            koto: &[
                "0 . . 1 0 . 4, . 3, . 4, . 0 . . . 0 . 1 . 2 . 3 . 2 1 0 . 1 . . .",
                "3 . 4 3 . 2 1 . 2 . 3 2 . 1 0 . 1 . 2 1 . 0 4, . 0 . . . . . . .",
                "0' . 4 3 4 . 3 2 3 . 2 1 2 . 1 0 1 0 4, 0 1 . 2 . 3 . 4 . 0' . . .",
            ],
            flute: &[
                "3 - - - - - 4 - 3 - - - 2 - 1 - 2 - - - - - 1 - 0 - - - - - . .",
                "0' - - - 1' - 0' - 4 - - - 3 - - - 4 - 3 - 2 - 1 - 0 - - - - - . .",
            ],
            form: &[
                (0, None, 0),
                (0, Some(0), 1),
                (1, None, 1),
                (1, Some(1), 2),
                (2, None, 2),
                (2, Some(1), 2),
                (0, Some(0), 1),
            ],
            bass: [0, 0, 1, 0],
            beats: &["O...............", "O.....o.....x...", "O..o..o.O...x.x."],
            drive: false,
        },
        Track::Snow => Score {
            scale: HIRAJOSHI,
            root: 60.0,
            tempo: 92.0,
            koto: &[
                "0 3 0' 3 2 3 4 3 0 3 0' 3 2 . . . 4, 2 4 2 0 2 3 2 4, 2 4 2 3 . . .",
                "3 0' 2' 0' 4 0' 3 . 2 4 0' 4 3 4 2 . 0 2 3 4 3 2 0 . 4, . 0 . . . . .",
            ],
            flute: &[
                "0' - - - - - 4 - 3 - - - - - - - 4 - - - 3 - 2 - 3 - - - - - . .",
                "2' - - - 0' - 4 - 0' - - - 3 - - - 2 - 3 - 4 - 3 - 0 - - - - - . .",
            ],
            form: &[
                (0, None, 0),
                (0, Some(0), 0),
                (1, None, 1),
                (1, Some(1), 2),
                (0, None, 1),
                (1, Some(1), 2),
            ],
            bass: [0, 4, 3, 0],
            beats: &["................", "O.......x.......", "O...x...o..ox..."],
            drive: false,
        },
        Track::Cave => Score {
            scale: IN_SCALE,
            root: 50.0,
            tempo: 84.0,
            koto: &[
                "0 . . . 3 . . 4 . . 1 . . . . . 0 . . . 2 . . 1 . . 4, . . . . .",
                "3 . 4 . . . 0' . . 4 . 3 . . . . 2 . 3 . . . 1 . 0 . . . 1 . . .",
                "0 3 0' 3 . . 1 4 1' 4 . . 0 3 0' 3 2 . . . 1 2 1 . 0 . 4, . 0 . . .",
            ],
            flute: &[
                "3 - - - - - - - 4 - - - 3 - 1 - 2 - - - - - 1 - 0 - - - - - . .",
                "0' - - - - - 1' - 0' - - - - - . . 4 - - - 3 - 1 - 0 - - - - - . .",
            ],
            form: &[
                (0, None, 0),
                (0, Some(0), 1),
                (1, None, 1),
                (2, None, 2),
                (1, Some(1), 2),
                (2, Some(0), 2),
            ],
            bass: [0, 0, 1, 0],
            beats: &["o...............", "O.......x.......", "O..x..o.....x.o."],
            drive: false,
        },
        Track::Harbour => Score {
            scale: HIRAJOSHI,
            root: 55.0,
            tempo: 116.0,
            koto: &[
                "0 . 3 2 0 . 2 3 4 . 3 2 3 . . . 0 . 3 2 0 . 2 0 4, . 0 . 0 . . .",
                "3 . 0' 4 3 . 4 0' 2' . 0' 4 3 . . . 4 . 3 2 3 . 2 0 2 . 4, . 0 . . .",
                "0' 0' 4 3 4 . 3 2 3 3 2 0 2 . 0 . 0' 0' 4 3 4 . 0' 2' 0' . 4 3 0' . . .",
            ],
            flute: &[
                "3 - - 4 3 - 2 - 0 - - - 2 - 3 - 4 - - 3 2 - 3 - 0 - - - - - . .",
                "0' - - 2' 0' - 4 - 3 - - - 4 - 0' - 2' - - 0' 4 - 3 - 0' - - - - - . .",
            ],
            form: &[
                (0, None, 1),
                (0, Some(0), 1),
                (1, None, 2),
                (1, Some(1), 2),
                (2, None, 2),
                (2, Some(1), 2),
                (0, Some(0), 1),
            ],
            bass: [0, 3, 4, 0],
            beats: &["O.......o.......", "O..o..x.O..o..x.", "O..o..x.O.oo..xx"],
            drive: false,
        },
        Track::Storm => Score {
            scale: HIRAJOSHI,
            root: 57.0,
            tempo: 140.0,
            koto: &[
                "0 2 3 0 2 3 0 2 3 4 3 2 3 . 0 . 0 2 3 0 2 3 4 0' 4 . 3 . 2 . . .",
                "0' . 4 0' . 4 3 . 4 . 3 4 . 3 2 . 3 . 2 3 . 2 0 . 2 0 4, 0 0 . . .",
                "0' 2' 0' 4 0' 4 3 4 3 4 3 2 3 2 0 2 0 2 3 4 0' 4 3 4 0' 2' 3' 2' 0' . . .",
            ],
            flute: &[
                "0' - - - 4 - - - 3 - 4 - 0' - - - 2' - - - 0' - 4 - 3 - - - - - . .",
                "3' - - - 2' - 0' - 2' - - - 4 - - - 0' - 4 - 3 - 2 - 0 - - - - - . .",
            ],
            form: &[
                (0, None, 1),
                (0, Some(0), 2),
                (1, None, 1),
                (1, Some(0), 2),
                (2, None, 2),
                (2, Some(1), 2),
                (0, None, 1),
                (1, Some(1), 2),
            ],
            bass: [0, 4, 3, 4],
            beats: &["O.......O.......", "O..O....O..O..x.", "O..Oo.x.O.oOo.xx"],
            drive: true,
        },
        Track::Castle => Score {
            scale: IN_SCALE,
            root: 57.0,
            tempo: 132.0,
            koto: &[
                "0 0 1 0 3 . 2 1 0 0 1 0 4, . 0 . 0 0 1 0 3 . 4 3 2 . 1 . 0 . . .",
                "3 3 4 3 0' . 4 3 2 2 3 2 4 . 3 2 1 1 2 1 3 . 2 1 0 . 1 . 0 . . .",
                "0' 4 0' 1' 0' 4 3 . 4 3 4 0' 4 3 2 . 3 2 3 4 3 2 1 . 2 1 0 1 0 . . .",
            ],
            flute: &[
                "3 - - - 2 - 3 - 4 - - - 3 - - - 2 - - - 1 - 2 - 0 - - - - - . .",
                "0' - - - 1' - 0' - 4 - - - 0' - - - 4 - 3 - 2 - 1 - 0 - - - - - . .",
            ],
            form: &[
                (0, None, 1),
                (0, Some(0), 2),
                (1, None, 2),
                (1, Some(1), 2),
                (2, None, 2),
                (2, Some(1), 2),
                (0, None, 1),
                (1, Some(1), 2),
            ],
            bass: [0, 0, 1, 0],
            beats: &["O.......O.......", "O..o..o.O..o..o.", "O.oOx.o.O.oOx.xx"],
            drive: true,
        },
        Track::Boss => Score {
            scale: IN_SCALE,
            root: 52.0,
            tempo: 150.0,
            koto: &[
                "0 . 0 1 . 0 3 . 0 . 0 1 . 0 4, . 0 . 0 1 . 0 4 . 3 . 2 . 1 . 0 .",
                "0' . 4 3 . 4 0' . 1' . 0' 4 . 3 4 . 3 . 2 1 . 2 3 . 2 1 0 1 0 . . .",
                "0 1 0 3 0 1 0 4 0 1 0 0' 0 4 3 1 0 1 0 3 0 1 0 4 3 2 1 2 1 0 4, 0",
            ],
            flute: &[
                "0' - - - - - 4 - 3 - - - 4 - - - 0' - - - 1' - 0' - 4 - - - 3 - - -",
                "3' - - - 1' - 0' - 1' - - - 0' - 4 - 3 - 4 - 0' - 4 - 3 - 1 - 0 - . .",
            ],
            form: &[
                (0, None, 1),
                (0, None, 2),
                (1, Some(0), 2),
                (1, Some(1), 2),
                (2, None, 1),
                (2, Some(0), 2),
                (1, None, 2),
                (1, Some(1), 2),
            ],
            bass: [0, 0, 1, 1],
            beats: &["O.......O.......", "O..O..O.O..O.x.x", "O.oOx.oOO.oOxxOO"],
            drive: true,
        },
    }
}

impl Score {
    fn note(&self, step: i32) -> f32 {
        self.root + self.scale[step.rem_euclid(5) as usize] + 12.0 * step.div_euclid(5) as f32
    }

    /// Notes of a phrase as start, length (both in eighths) and scale step.
    fn read(phrase: &str) -> Vec<(usize, usize, i32)> {
        let mut notes: Vec<(usize, usize, i32)> = Vec::new();
        for (i, token) in phrase.split_whitespace().enumerate() {
            match token {
                "." => {}
                "-" => notes.last_mut().expect("held note").1 += 1,
                _ => {
                    let step = token[..1].parse::<i32>().expect("scale step");
                    let shift = token.matches('\'').count() as i32 - token.matches(',').count() as i32;
                    notes.push((i, 1, step + 5 * shift));
                }
            }
        }
        notes
    }
}

enum Sound {
    Pluck { note: f32, volume: f32, seconds: f32, bright: f32, pan: f32 },
    Flute { note: f32, seconds: f32 },
    Pad { note: f32, volume: f32, seconds: f32 },
    Bow { note: f32, volume: f32, seconds: f32 },
    Taiko(f32),
    Rim(f32),
    Bell(f32),
}

enum Stage {
    Playing,
    Echoing(Box<Room>),
    Writing { gain: f32, out: Vec<u8> },
}

/// Works on one tune in small steps, so that the picture keeps moving while music is made.
pub struct Composer {
    pub track: Track,
    tape: Tape,
    notes: Vec<(f32, Sound)>,
    stage: Stage,
    loudness: f32,
}

impl Composer {
    pub fn new(track: Track) -> Self {
        let s = score(track);
        let eighth = 30.0 / s.tempo;
        let phrase = eighth * 32.0;
        let tape = Tape::new(phrase * s.form.len() as f32, true);
        let mut loose = Noise(0x0bad_cafe);
        let mut notes = Vec::new();
        for (part, &(koto, flute, energy)) in s.form.iter().enumerate() {
            let start = part as f32 * phrase;
            for (i, _, step) in Score::read(s.koto[koto]) {
                let volume = [0.34, 0.21, 0.27, 0.21, 0.27, 0.21, 0.27, 0.21][i % 8];
                let at = start + i as f32 * eighth + loose.next() * 0.006;
                let note = s.note(step);
                notes.push((at, Sound::Pluck { note, volume, seconds: 1.6, bright: 0.75, pan: -0.25 }));
                // The first beat of each bar gets a low octave, as a koto player's thumb would.
                if i % 8 == 0 {
                    let (note, volume) = (s.note(step - 5), volume * 0.6);
                    notes.push((
                        at + 0.012,
                        Sound::Pluck { note, volume, seconds: 1.8, bright: 0.5, pan: -0.1 },
                    ));
                }
            }
            if let Some(flute) = flute {
                for (i, len, step) in Score::read(s.flute[flute]) {
                    let seconds = len as f32 * eighth * 0.96;
                    notes.push((start + i as f32 * eighth, Sound::Flute { note: s.note(step + 5), seconds }));
                }
            }
            for (bar, step) in s.bass.iter().enumerate() {
                let at = start + bar as f32 * 8.0 * eighth;
                let low = s.note(step - 10);
                let seconds = eighth * 8.0;
                let volume = if s.drive { 0.05 } else { 0.07 };
                notes.push((at, Sound::Pad { note: low + 12.0, volume, seconds }));
                notes.push((at, Sound::Pad { note: low + 19.0, volume: 0.035, seconds }));
                if energy > 0 {
                    for beat in [0.0, 3.0, 6.0] {
                        let bass =
                            Sound::Pluck { note: low, volume: 0.34, seconds: 1.2, bright: 0.18, pan: 0.0 };
                        notes.push((at + beat * eighth, bass));
                    }
                }
                if s.drive {
                    for i in 0..16 {
                        let volume = if i % 4 == 0 { 0.16 } else { 0.09 };
                        let note = low + if i % 8 == 6 { 24.0 } else { 12.0 };
                        let bow = Sound::Bow { note, volume, seconds: eighth * 0.48 };
                        notes.push((at + i as f32 * eighth / 2.0, bow));
                    }
                }
                for (i, hit) in s.beats[energy as usize].bytes().enumerate() {
                    let when = at + i as f32 * eighth / 2.0;
                    match hit {
                        b'O' => notes.push((when, Sound::Taiko(0.55))),
                        b'o' => notes.push((when, Sound::Taiko(0.28))),
                        b'x' => notes.push((when, Sound::Rim(0.24))),
                        _ => {}
                    }
                }
            }
            // A fill leads into the next phrase.
            if energy == 2 {
                for (i, v) in [0.2, 0.26, 0.34, 0.44].into_iter().enumerate() {
                    notes.push((start + phrase - eighth * (2.0 - i as f32 * 0.5), Sound::Taiko(v)));
                }
            }
            if part % 4 == 0 {
                notes.push((start, Sound::Bell(s.note(10))));
            }
        }
        // Quiet tunes come up to the same level; fights stay a little louder.
        let loudness = if s.drive { 0.15 } else { 0.115 };
        Self { track, tape, notes, stage: Stage::Playing, loudness }
    }

    /// Does a few milliseconds of work. Returns the finished WAV once there is nothing left to do.
    pub fn work(&mut self) -> Option<Vec<u8>> {
        const BLOCK: usize = 16_384;
        let tape = &mut self.tape;
        match &mut self.stage {
            Stage::Playing => match self.notes.pop() {
                Some((at, sound)) => match sound {
                    Sound::Pluck { note, volume, seconds, bright, pan } => {
                        tape.pluck(at, note, volume, seconds, bright, pan);
                    }
                    Sound::Flute { note, seconds } => tape.flute(at, note, 0.17, seconds, 0.3),
                    Sound::Pad { note, volume, seconds } => tape.pad(at, note, volume, seconds),
                    Sound::Bow { note, volume, seconds } => tape.bow(at, note, volume, seconds),
                    Sound::Taiko(volume) => tape.taiko(at, volume),
                    Sound::Rim(volume) => tape.rim(at, volume),
                    Sound::Bell(note) => tape.bell(at, note, 0.10, 3.0, 0.5),
                },
                None => self.stage = Stage::Echoing(Box::new(Room::new(true))),
            },
            Stage::Echoing(room) => {
                if room.run(tape, 0.30, BLOCK) {
                    let sum: f32 = tape.left.iter().chain(&tape.right).map(|s| s * s).sum();
                    let gain = self.loudness / (sum / tape.left.len() as f32 / 2.0).sqrt();
                    self.stage = Stage::Writing { gain, out: tape.header() };
                }
            }
            Stage::Writing { gain, out } => {
                let from = (out.len() - HEADER) / 4;
                let to = (from + BLOCK).min(tape.left.len());
                tape.encode(*gain, from..to, out);
                if to == tape.left.len() {
                    return Some(std::mem::take(out));
                }
            }
        }
        None
    }
}

pub fn effect(cue: Cue, version: u32) -> Vec<u8> {
    let v = version as f32;
    let mut t = Tape::new(length(cue), false);
    t.noise = Noise(0x2468_ace1 ^ (version * 7919 + cue as u32 * 104_729));
    let mut echo = 0.0;
    match cue {
        Cue::Step => {
            t.whoosh(0.0, 700.0 + v * 130.0, 300.0, 0.6, 0.06, 0.08);
            t.drum(0.0, 160.0 + v * 15.0, 80.0, 0.25, 0.04, 0.0);
        }
        Cue::Jump => {
            t.whoosh(0.0, 500.0, 1500.0, 0.8, 0.18, 0.3);
            t.drum(0.0, 200.0, 110.0, 0.3, 0.05, 0.0);
        }
        Cue::SecondJump => {
            t.whoosh(0.0, 900.0, 2800.0, 0.8, 0.22, 0.3);
            t.bell(0.0, 84.0, 0.12, 0.3, 0.0);
        }
        Cue::Land => {
            t.drum(0.0, 150.0, 60.0, 0.7, 0.09, 0.0);
            t.whoosh(0.0, 900.0, 250.0, 0.5, 0.14, 0.05);
        }
        Cue::Dash => {
            t.whoosh(0.0, 600.0, 3200.0, 1.0, 0.14, 0.4);
            t.whoosh(0.08, 3000.0, 700.0, 0.7, 0.22, 0.1);
        }
        Cue::Swing => t.whoosh(0.0, 1300.0 + v * 350.0, 3600.0 - v * 400.0, 1.0, 0.17, 0.45),
        Cue::Finisher => {
            t.whoosh(0.0, 700.0, 4200.0, 1.0, 0.26, 0.5);
            t.clang(0.1, 2100.0, 0.10, 0.4);
        }
        Cue::Special => {
            t.whoosh(0.0, 200.0, 2600.0, 0.6, 0.2, 0.9);
            t.whoosh(0.18, 4200.0, 500.0, 1.0, 0.5, 0.05);
            t.clang(0.18, 1250.0, 0.35, 1.3);
            t.taiko(0.18, 0.9);
            echo = 0.4;
        }
        Cue::Throw => {
            t.whoosh(0.0, 2600.0, 5000.0, 0.7, 0.09, 0.3);
            t.clang(0.0, 3400.0, 0.06, 0.16);
        }
        Cue::Hit => {
            t.drum(0.0, 260.0 - v * 25.0, 90.0, 0.9, 0.07, 0.0);
            t.whoosh(0.0, 2400.0 - v * 300.0, 600.0, 0.9, 0.11, 0.04);
        }
        Cue::HeavyHit => {
            t.drum(0.0, 240.0, 52.0, 1.0, 0.16, 0.0);
            t.whoosh(0.0, 3200.0, 350.0, 1.0, 0.2, 0.03);
        }
        Cue::Slain => {
            t.drum(0.0, 200.0, 45.0, 1.0, 0.24, 0.0);
            t.whoosh(0.0, 3600.0, 250.0, 1.0, 0.36, 0.03);
            t.pluck(0.03, 45.0, 0.4, 0.7, 0.9, 0.0);
            echo = 0.25;
        }
        Cue::Blocked => t.clang(0.0, 1500.0, 0.6, 0.28),
        Cue::Parry => {
            t.clang(0.0, 2350.0, 0.7, 1.1);
            t.drum(0.0, 220.0, 60.0, 0.7, 0.15, 0.0);
            t.bell(0.02, 91.0, 0.25, 1.1, 0.0);
            echo = 0.4;
        }
        Cue::Warn => {
            t.bow(0.0, 75.0, 0.8, 0.22);
            t.bow(0.0, 81.0, 0.8, 0.30);
        }
        Cue::Alert => {
            t.pluck(0.0, 76.0, 0.5, 0.2, 0.9, 0.0);
            t.pluck(0.07, 81.0, 0.6, 0.3, 0.9, 0.0);
        }
        Cue::Slam => {
            t.drum(0.0, 130.0, 36.0, 1.0, 0.45, 0.0);
            t.whoosh(0.0, 1500.0, 120.0, 1.0, 0.6, 0.02);
        }
        Cue::Heart => {
            for (i, note) in [69.0, 74.0, 78.0].iter().enumerate() {
                t.bell(i as f32 * 0.07, *note, 0.5, 0.6, 0.0);
            }
        }
        Cue::Scroll => {
            for (i, note) in [69.0, 72.0, 76.0, 77.0, 81.0].iter().enumerate() {
                t.pluck(i as f32 * 0.075, *note, 0.5, 1.2, 0.8, 0.0);
            }
            t.bell(0.4, 93.0, 0.2, 1.1, 0.0);
            echo = 0.4;
        }
        Cue::Shrine => {
            t.bell(0.0, 57.0, 0.7, 2.4, 0.0);
            t.bell(0.0, 69.0, 0.35, 2.0, 0.0);
            t.whoosh(0.0, 400.0, 1800.0, 0.25, 0.7, 0.5);
            echo = 0.5;
        }
        Cue::Crumble | Cue::Smash => {
            let big = cue == Cue::Smash;
            for i in 0..if big { 9 } else { 5 } {
                let at = i as f32 * 0.035 + t.noise.next().abs() * 0.03;
                let f = 900.0 + t.noise.next() * 500.0;
                t.whoosh(at, f, f * 0.4, 0.7, 0.1, 0.05);
            }
            t.drum(0.0, 170.0, 55.0, if big { 0.9 } else { 0.3 }, 0.14, 0.0);
        }
        Cue::Gong => {
            t.gong(0.0, 0.9, 3.4);
            t.taiko(0.0, 0.8);
        }
        Cue::BossDown => {
            t.gong(0.0, 0.8, 3.6);
            for i in 0..6 {
                t.taiko(i as f32 * (0.34 - i as f32 * 0.03), 0.5 + i as f32 * 0.08);
            }
            echo = 0.3;
        }
        Cue::Select => t.pluck(0.0, 76.0, 0.5, 0.14, 0.7, 0.0),
        Cue::Confirm => {
            t.pluck(0.0, 69.0, 0.5, 0.5, 0.8, 0.0);
            t.pluck(0.06, 76.0, 0.5, 0.6, 0.8, 0.0);
            t.rim(0.0, 0.6);
        }
        Cue::Clash => {
            t.whoosh(0.0, 1500.0 + v * 300.0, 5200.0, 1.0, 0.2, 0.55);
            t.clang(0.05, 2700.0 + v * 260.0, 0.16, 0.35);
        }
        Cue::Hurt => {
            let base = 175.0 - v * 22.0;
            t.voice(1.0, 0.26, 0.5, move |k| base * (1.25 - 0.55 * k), [620.0, 1250.0]);
            t.drum(0.0, 190.0, 60.0, 0.8, 0.1, 0.0);
        }
        Cue::Death => {
            t.voice(1.0, 0.75, 0.6, |k| 190.0 * (1.15 - 0.65 * k), [560.0, 1050.0]);
            t.drum(0.0, 170.0, 42.0, 0.9, 0.3, 0.0);
            t.drum(0.62, 120.0, 40.0, 0.8, 0.2, 0.0);
            echo = 0.35;
        }
        Cue::Coin => {
            t.bell(0.0, 88.0, 0.5, 0.35, 0.0);
            t.bell(0.055, 95.0, 0.6, 0.6, 0.0);
        }
        Cue::Growl => {
            let base = 72.0 + v * 9.0;
            t.voice(1.0, 0.6, 1.0, move |k| base * (1.0 + 0.35 * (k * 3.1).sin()), [380.0, 900.0]);
        }
        Cue::Howl => {
            let bend = |k: f32| 250.0 + 300.0 * (k * 5.0).min(1.0) - 170.0 * ((k - 0.6) * 2.5).max(0.0);
            t.voice(0.8, 1.7, 0.12, bend, [520.0, 950.0]);
            t.voice(0.5, 1.5, 0.12, move |k| bend(k) * 1.26, [600.0, 1100.0]);
            echo = 0.7;
        }
        Cue::Caw => {
            let base = 520.0 + v * 60.0;
            t.voice(1.0, 0.24, 0.9, move |k| base * (1.1 - 0.35 * k), [1250.0, 2300.0]);
        }
        Cue::Seal => {
            for (i, note) in [57.0, 64.0, 69.0, 76.0].iter().enumerate() {
                t.bell(i as f32 * 0.06, *note, 0.5, 1.4, 0.0);
            }
            t.whoosh(0.0, 5000.0, 900.0, 0.6, 0.5, 0.05);
            t.taiko(0.0, 0.7);
            echo = 0.4;
        }
        Cue::Loose => {
            for i in 0..4 {
                let f = 1800.0 + t.noise.next() * 500.0;
                t.whoosh(i as f32 * 0.06, f, 900.0, 0.7, 0.05, 0.1);
            }
        }
        Cue::Thunder => {
            t.whoosh(0.0, 7000.0, 900.0, 1.0, 0.16, 0.02);
            t.whoosh(0.03, 900.0, 90.0, 1.0, 1.6, 0.02);
            t.drum(0.02, 110.0, 32.0, 1.0, 0.6, 0.0);
            t.whoosh(0.4, 200.0, 70.0, 0.9, 1.2, 0.3);
            echo = 0.3;
        }
        // A page of the story.
        Cue::Turn => t.whoosh(0.0, 2400.0, 5200.0, 0.6, 0.16, 0.5),
        Cue::Victory => {
            let tune = [
                (0.0, 69.0),
                (0.16, 71.0),
                (0.32, 74.0),
                (0.48, 76.0),
                (0.8, 81.0),
                (1.12, 78.0),
                (1.28, 81.0),
            ];
            for (at, note) in tune {
                t.pluck(at, note, 0.5, 1.6, 0.8, -0.2);
                t.pluck(at, note - 12.0, 0.35, 1.6, 0.6, 0.2);
            }
            t.flute(1.28, 81.0, 0.3, 1.8, 0.0);
            for at in [0.0, 0.48, 0.8, 1.28] {
                t.taiko(at, 0.7);
            }
            echo = 0.4;
        }
        Cue::Defeat => {
            for (at, note) in [(0.0, 64.0), (0.35, 60.0), (0.7, 59.0), (1.2, 52.0)] {
                t.pluck(at, note, 0.55, 2.0, 0.5, 0.0);
            }
            t.flute(0.7, 71.0, 0.2, 1.7, 0.0);
            t.gong(1.2, 0.35, 2.2);
            echo = 0.45;
        }
    }
    if echo > 0.0 {
        t.room(echo);
    }
    t.wav(0.85)
}

fn length(cue: Cue) -> f32 {
    match cue {
        Cue::Step | Cue::Throw | Cue::Select => 0.18,
        Cue::Special | Cue::Parry | Cue::Scroll | Cue::Howl | Cue::Thunder | Cue::Seal => 2.0,
        Cue::Shrine => 2.6,
        Cue::Gong | Cue::BossDown | Cue::Victory | Cue::Defeat => 3.8,
        Cue::Slam | Cue::Slain | Cue::Heart | Cue::Confirm | Cue::Coin | Cue::Death | Cue::Growl => 1.2,
        _ => 0.5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plucked_strings_are_in_tune() {
        for note in [40.0f32, 57.0, 69.0, 81.0, 88.0] {
            let mut tape = Tape::new(1.0, false);
            tape.pluck(0.0, note, 1.0, 1.0, 0.7, 0.0);
            let strength = |cents: f32| {
                let f = pitch(note + cents / 100.0);
                let (mut a, mut b) = (0.0, 0.0);
                for (i, s) in tape.left[2000..].iter().enumerate() {
                    let t = TAU * f * i as f32 / SR;
                    a += s * t.cos();
                    b += s * t.sin();
                }
                a.hypot(b)
            };
            let best =
                (-60i32..=60).step_by(2).max_by(|a, b| strength(*a as f32).total_cmp(&strength(*b as f32)));
            assert!(best.unwrap().abs() <= 8, "note {note} is off by {best:?} cents");
        }
    }
}
