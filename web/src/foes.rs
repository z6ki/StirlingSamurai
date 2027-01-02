//! Enemies: what each one is like, and how it decides what to do.
use crate::body::{Body, STEP};
use crate::level::{FLAME, TILE};
use crate::world::{Kind, Shot, ShotKind, World};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Breed {
    Wolf,
    RedWolf,
    Ronin,
    Thrower,
    Crow,
    Spearman,
    Alpha,
    Captain,
    Shogun,
    Eater,
}

struct Nature {
    health: i32,
    speed: f32,
    size: (f32, f32),
    sight: f32,
    reach: f32,
    score: u32,
}

impl Breed {
    pub fn from_tile(tile: u8, level: usize) -> Option<Self> {
        Some(match tile {
            b'w' => Self::Wolf,
            b'r' => Self::RedWolf,
            b'n' => Self::Ronin,
            b't' => Self::Thrower,
            b'c' => Self::Crow,
            b's' => Self::Spearman,
            b'B' if level == FLAME => Self::Eater,
            b'B' if level < 4 => Self::Alpha,
            b'B' if level < 7 => Self::Captain,
            b'B' => Self::Shogun,
            _ => return None,
        })
    }

    fn nature(self) -> Nature {
        let (health, speed, size, sight, reach, score) = match self {
            Self::Wolf => (3, 90.0, (46.0, 42.0), 300.0, 48.0, 250),
            Self::RedWolf => (3, 140.0, (46.0, 42.0), 340.0, 48.0, 350),
            Self::Ronin => (5, 105.0, (26.0, 56.0), 330.0, 62.0, 450),
            Self::Thrower => (3, 80.0, (26.0, 56.0), 380.0, 330.0, 400),
            Self::Crow => (1, 230.0, (26.0, 20.0), 260.0, 0.0, 200),
            Self::Spearman => (4, 85.0, (26.0, 56.0), 360.0, 104.0, 450),
            Self::Alpha => (100, 135.0, (92.0, 78.0), 2000.0, 84.0, 3000),
            Self::Captain => (72, 105.0, (46.0, 86.0), 2000.0, 128.0, 4500),
            Self::Shogun => (84, 150.0, (40.0, 86.0), 2000.0, 96.0, 6000),
            Self::Eater => (78, 125.0, (40.0, 86.0), 2000.0, 92.0, 5000),
        };
        Nature { health, speed, size, sight, reach, score }
    }

    pub fn is_boss(self) -> bool {
        matches!(self, Self::Alpha | Self::Captain | Self::Shogun | Self::Eater)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Alpha => "Okami, the Pack Mother",
            Self::Captain => "Goro, the Gatekeeper",
            Self::Shogun => "Kage, the Fallen Shogun",
            Self::Eater => "Yami, the Lamp Eater",
            _ => "",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Attack {
    Claw,
    Pounce,
    Slash,
    Thrust,
    Throw,
    Dive,
    Rush,
    Leap,
    Volley,
    Howl,
    /// Bending over a lamp to eat its light.
    Snuff,
}

pub struct Timing {
    pub windup: f32,
    pub active: f32,
    pub recover: f32,
    /// Heavy attacks flash red and go through a block.
    pub heavy: bool,
}

impl Attack {
    pub fn timing(self) -> Timing {
        let (windup, active, recover, heavy) = match self {
            Self::Claw => (0.42, 0.12, 0.65, false),
            Self::Pounce => (0.45, 0.60, 0.70, false),
            Self::Slash => (0.40, 0.14, 0.60, false),
            Self::Thrust => (0.50, 0.16, 0.75, false),
            Self::Throw => (0.45, 0.10, 0.95, false),
            Self::Dive => (0.35, 0.90, 0.80, false),
            Self::Rush => (0.60, 0.32, 0.90, true),
            Self::Leap => (0.45, 1.00, 0.85, true),
            Self::Volley => (0.50, 0.36, 0.70, false),
            Self::Howl => (0.90, 0.10, 0.60, false),
            Self::Snuff => (1.00, 0.15, 0.70, false),
        };
        Timing { windup, active, recover, heavy }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Idle,
    Chase,
    Windup(Attack),
    Strike(Attack),
    Recover(Attack),
    Guard,
    Stunned,
    Dead,
}

pub const CORPSE: f32 = 1.6;
const PARRY_STUN: f32 = 1.5;
/// How long the Lamp Eater reels when he is hit while eating, and how long he then stays away.
const CAUGHT_STUN: f32 = 1.7;
const SATED: f32 = 3.0;
const MAX_PACK: usize = 2;
/// Damage a boss takes while stunned before it shakes the stun off.
const BOSS_PATIENCE: i32 = 6;

#[derive(Clone)]
pub struct Foe {
    pub breed: Breed,
    pub body: Body,
    pub facing: f32,
    pub health: i32,
    pub max_health: i32,
    pub mood: Mood,
    /// Seconds in the current mood.
    pub t: f32,
    /// Counts down after a hit, for the white flash.
    pub flash: f32,
    pub enraged: bool,
    pub(crate) last_hit: u32,
    home: (f32, f32),
    stun: f32,
    rest: f32,
    landed_hit: bool,
    volley: u32,
    last_attack: Option<Attack>,
    aim: (f32, f32),
    summoned: bool,
    /// Damage taken during this stun.
    beaten: i32,
    /// Attacks made in a row without a rest.
    chain: u32,
    /// Seconds until the Lamp Eater wants another light.
    sated: f32,
}

impl Foe {
    pub fn new(breed: Breed, body: Body) -> Self {
        let nature = breed.nature();
        let body = Body { w: nature.size.0, h: nature.size.1, ..body };
        Self {
            breed,
            facing: -1.0,
            health: nature.health,
            max_health: nature.health,
            mood: Mood::Idle,
            t: 0.0,
            flash: 0.0,
            enraged: false,
            last_hit: 0,
            home: (body.x, body.y),
            stun: 0.0,
            rest: 0.6,
            landed_hit: false,
            volley: 0,
            last_attack: None,
            aim: (0.0, 0.0),
            summoned: false,
            beaten: 0,
            chain: 0,
            sated: 1.0,
            body,
        }
    }

    pub fn at_tile(breed: Breed, col: i32, row: i32) -> Self {
        Self::new(breed, Body::at_tile(col, row, 0.0, 0.0))
    }

    pub fn alive(&self) -> bool {
        self.mood != Mood::Dead
    }

    fn enter(&mut self, mood: Mood) {
        self.mood = mood;
        self.t = 0.0;
        self.landed_hit = false;
        self.volley = 0;
        self.beaten = 0;
    }

    /// Full health and back home, for when the player returns to a shrine.
    pub(crate) fn reset(&mut self) {
        *self = Self::new(self.breed, Body::new(self.home.0, self.home.1, 0.0, 0.0));
    }

    /// Column it started in. Summoned foes belong to no seal.
    pub(crate) fn home_column(&self) -> i32 {
        if self.summoned {
            i32::MIN
        } else {
            crate::level::tile_at(self.home.0)
        }
    }

    /// The gatekeeper stops every blow from the front unless he is busy.
    pub fn holds_guard(&self) -> bool {
        self.breed == Breed::Captain && matches!(self.mood, Mood::Idle | Mood::Chase | Mood::Guard)
    }

    pub(crate) fn is_summoned(&self) -> bool {
        self.summoned
    }
}

impl World {
    pub(crate) fn step_foes(&mut self) {
        // Each foe is taken out while it thinks, so it can act on the rest of the world.
        for i in 0..self.foes.len() {
            let mut foe = self.foes[i].clone();
            let close = (foe.body.x - self.player.body.x).abs() < 1100.0;
            if close {
                self.step_foe(&mut foe);
            }
            self.foes[i] = foe;
        }
        self.foes.append(&mut self.arrivals);
        self.foes.retain(|f| !(f.mood == Mood::Dead && f.t > CORPSE));
    }

    fn step_foe(&mut self, foe: &mut Foe) {
        foe.t += STEP;
        foe.flash = (foe.flash - STEP).max(0.0);
        foe.rest = (foe.rest - STEP).max(0.0);
        foe.sated = (foe.sated - STEP).max(0.0);
        let nature = foe.breed.nature();
        let dx = self.player.body.x - foe.body.x;
        let dy = self.player.body.y - foe.body.y;
        let toward = if dx < 0.0 { -1.0 } else { 1.0 };
        let hurry = self.difficulty.speed() * if foe.enraged { 1.25 } else { 1.0 } * self.haste(foe);

        match foe.mood {
            Mood::Idle => self.idle(foe, &nature, dx, dy),
            Mood::Chase => self.chase(foe, &nature, dx, dy, toward, hurry),
            Mood::Windup(attack) => {
                foe.body.vx *= 0.9;
                if foe.breed == Breed::Crow {
                    foe.body.vy = -20.0;
                }
                if foe.t * hurry >= attack.timing().windup {
                    foe.enter(Mood::Strike(attack));
                    self.begin(foe, attack, dx, dy);
                }
            }
            Mood::Strike(attack) => self.continue_attack(foe, attack, dx, dy),
            Mood::Recover(attack) => {
                if foe.breed == Breed::Crow {
                    foe.body.vx = foe.facing * 60.0;
                    foe.body.vy = ((foe.home.1 - foe.body.y) * 3.0).clamp(-190.0, 190.0);
                } else {
                    foe.body.vx *= 0.9;
                }
                if foe.t * hurry >= attack.timing().recover {
                    foe.rest = 0.25;
                    foe.enter(Mood::Chase);
                }
            }
            Mood::Guard => {
                foe.body.vx = 0.0;
                foe.facing = toward;
                if foe.t > 0.6 {
                    foe.enter(Mood::Windup(Attack::Slash));
                }
            }
            Mood::Stunned => {
                foe.body.vx *= 0.95;
                if foe.t > foe.stun {
                    foe.enter(Mood::Chase);
                }
            }
            Mood::Dead => foe.body.vx *= 0.96,
        }

        foe.body.weight = if foe.breed == Breed::Crow && foe.alive() { 0.0 } else { 1.0 };
        if foe.breed == Breed::Crow && foe.alive() {
            foe.body.x += foe.body.vx * STEP;
            foe.body.y += foe.body.vy * STEP;
        } else {
            foe.body.step(&self.level, &self.platforms);
        }
        if let Some((left, right)) = self.arena.filter(|_| foe.breed.is_boss() || foe.summoned) {
            let half = foe.body.w / 2.0;
            foe.body.x = foe.body.x.clamp(left + half, right - half);
        }
        if foe.body.y > self.level.height() + 60.0 && foe.alive() {
            self.kill(foe, 0.0);
        }
    }

    fn idle(&mut self, foe: &mut Foe, nature: &Nature, dx: f32, dy: f32) {
        if foe.breed == Breed::Crow {
            foe.body.vx = (foe.t * 0.9).cos() * 34.0;
            foe.body.vy = (foe.t * 2.2).sin() * 16.0;
            foe.facing = if foe.body.vx < 0.0 { -1.0 } else { 1.0 };
        } else if !foe.breed.is_boss() {
            // Pace around home, resting between walks.
            let walking = (foe.t % 3.4) < 1.7;
            if walking {
                let off = foe.body.x - foe.home.0;
                if off.abs() > 50.0 {
                    foe.facing = -off.signum();
                }
                if foe.body.unsafe_ahead(&self.level, foe.facing) || foe.body.blocked(&self.level, foe.facing)
                {
                    foe.facing = -foe.facing;
                }
            }
            foe.body.vx = if walking { foe.facing * nature.speed * 0.35 } else { 0.0 };
        }
        let ready = !foe.breed.is_boss() || self.boss_awake;
        if ready && self.player.alive() && dx.abs() < nature.sight && dy.abs() < 170.0 {
            foe.enter(Mood::Chase);
            foe.rest = 0.35;
            let kind = match foe.breed {
                Breed::Wolf | Breed::RedWolf | Breed::Alpha => Kind::Growl,
                Breed::Crow => Kind::Caw,
                _ => Kind::Alert,
            };
            self.emit(kind, foe.body.x, foe.body.y - foe.body.h, foe.facing);
        }
    }

    fn chase(&mut self, foe: &mut Foe, nature: &Nature, dx: f32, dy: f32, toward: f32, hurry: f32) {
        if !self.player.alive() || (dx.abs() > nature.sight * 1.7 && !foe.breed.is_boss()) {
            foe.enter(Mood::Idle);
            return;
        }
        // Standing above a nearby player, keep walking to drop off the edge.
        let above = dy >= 50.0 && dx.abs() < 90.0 && foe.breed != Breed::Crow;
        // The gatekeeper turns slowly, so a dash gets behind him.
        let turning = foe.breed == Breed::Captain && toward != foe.facing && foe.t % 0.7 < 0.7 - STEP;
        if dx.abs() > 8.0 && !above && !turning {
            foe.facing = toward;
        }
        if foe.breed == Breed::Eater && self.seek_lamp(foe, nature, dx, hurry) {
            return;
        }
        if foe.rest == 0.0 && (foe.body.grounded || foe.breed == Breed::Crow) {
            if let Some(attack) = self.choose(foe, nature, dx, dy) {
                foe.last_attack = Some(attack);
                foe.enter(Mood::Windup(attack));
                let kind = match attack {
                    Attack::Howl => Kind::Howl,
                    _ if attack.timing().heavy => Kind::Warn,
                    _ => return,
                };
                self.emit(kind, foe.body.x, foe.body.y - foe.body.h, foe.facing);
                return;
            }
        }
        if foe.breed == Breed::Crow {
            foe.body.vx = foe.facing * 70.0;
            foe.body.vy = (foe.t * 5.0).sin() * 30.0;
            return;
        }

        let mut dir = foe.facing;
        let mut speed = nature.speed * hurry;
        match foe.breed {
            Breed::Thrower if dx.abs() < 130.0 => dir = -dir,
            Breed::Thrower if dx.abs() < 260.0 => speed = 0.0,
            _ if !above && dx.abs() < nature.reach * 0.75 => speed = 0.0,
            _ => {}
        }
        if speed > 0.0 && foe.body.grounded {
            if foe.body.blocked(&self.level, dir) {
                foe.body.vy = -500.0;
            } else if foe.body.unsafe_ahead(&self.level, dir) {
                speed = 0.0;
            }
        }
        foe.body.vx = dir * speed;
    }

    /// The Lamp Eater cannot leave a light alone, unless the player stands in his way.
    fn seek_lamp(&mut self, foe: &mut Foe, nature: &Nature, dx: f32, hurry: f32) -> bool {
        let Some(lamp) = self.bait(foe.body.x).filter(|_| foe.sated == 0.0 && foe.body.grounded) else {
            return false;
        };
        let off = lamp - foe.body.x;
        if off.abs() < 40.0 {
            foe.facing = if off < 0.0 { -1.0 } else { 1.0 };
            foe.enter(Mood::Windup(Attack::Snuff));
            self.emit(Kind::Howl, foe.body.x, foe.body.y - foe.body.h, foe.facing);
            return true;
        }
        let blocked = dx.abs() < nature.reach && dx.signum() == off.signum();
        if !blocked {
            foe.facing = off.signum();
            foe.body.vx = foe.facing * nature.speed * 1.2 * hurry;
        }
        !blocked
    }

    fn choose(&mut self, foe: &Foe, nature: &Nature, dx: f32, dy: f32) -> Option<Attack> {
        let (far, level) = (dx.abs(), dy.abs() < 60.0);
        let near = level && far < nature.reach;
        match foe.breed {
            Breed::Wolf => near.then_some(Attack::Claw),
            Breed::RedWolf if near => Some(Attack::Claw),
            Breed::RedWolf => {
                let clear = !foe.body.unsafe_ahead(&self.level, foe.facing);
                (dy.abs() < 110.0 && (90.0..200.0).contains(&far) && clear && self.chance(0.02))
                    .then_some(Attack::Pounce)
            }
            Breed::Ronin => near.then_some(Attack::Slash),
            Breed::Spearman => near.then_some(Attack::Thrust),
            Breed::Thrower => (dy.abs() < 120.0 && far < nature.reach).then_some(Attack::Throw),
            Breed::Crow => (far < 190.0 && dy > 20.0).then_some(Attack::Dive),
            Breed::Alpha => {
                let pack = self.foes.iter().filter(|f| f.summoned && f.alive()).count();
                let howled = foe.last_attack == Some(Attack::Howl);
                if foe.enraged && !howled && pack < MAX_PACK && self.chance(0.01) {
                    Some(Attack::Howl)
                } else if near {
                    Some(Attack::Claw)
                } else if far > 120.0 && self.chance(0.02) {
                    Some(if self.chance(0.4) { Attack::Rush } else { Attack::Leap })
                } else {
                    None
                }
            }
            Breed::Captain if foe.facing != dx.signum() => None,
            Breed::Captain => {
                if near {
                    Some(if self.chance(0.72) { Attack::Thrust } else { Attack::Leap })
                } else if far > 170.0 && self.chance(0.015) {
                    Some(if self.chance(0.5) { Attack::Rush } else { Attack::Leap })
                } else {
                    None
                }
            }
            Breed::Shogun | Breed::Eater => {
                let pick = if near {
                    if self.chance(0.7) {
                        Attack::Slash
                    } else {
                        Attack::Leap
                    }
                } else if !self.chance(0.03) {
                    return None;
                } else {
                    match self.roll() {
                        r if r < 0.35 => Attack::Rush,
                        r if r < 0.65 => Attack::Volley,
                        _ => Attack::Leap,
                    }
                };
                // Never the same long attack twice running.
                (foe.last_attack != Some(pick) || pick == Attack::Slash).then_some(pick)
            }
        }
    }

    fn begin(&mut self, foe: &mut Foe, attack: Attack, dx: f32, dy: f32) {
        let (x, y) = (foe.body.x, foe.body.y);
        match attack {
            Attack::Claw => foe.body.vx = foe.facing * 90.0,
            Attack::Slash => {
                foe.body.vx = foe.facing * if foe.breed == Breed::Shogun { 210.0 } else { 130.0 }
            }
            Attack::Thrust => foe.body.vx = foe.facing * 110.0,
            Attack::Pounce => {
                foe.body.vx = foe.facing * (dx.abs() * 2.1).clamp(200.0, 400.0);
                foe.body.vy = -350.0;
            }
            Attack::Leap => {
                foe.body.vx = (dx * 1.15).clamp(-430.0, 430.0);
                foe.body.vy = -640.0;
            }
            Attack::Rush => foe.body.vx = foe.facing * 620.0,
            Attack::Dive => {
                let far = dx.hypot(dy - 26.0).max(1.0);
                foe.aim = (dx / far * 330.0, (dy - 26.0) / far * 330.0);
                foe.facing = if dx < 0.0 { -1.0 } else { 1.0 };
            }
            Attack::Howl => {
                let (left, right) = self.arena.unwrap_or((0.0, self.level.width()));
                let side = if x - left > right - x { left + 40.0 } else { right - 40.0 };
                let mut wolf = Foe::new(Breed::Wolf, Body::new(side, y, 0.0, 0.0));
                wolf.summoned = true;
                self.arrivals.push(wolf);
            }
            Attack::Snuff => {
                self.snuff(x - 60.0, x + 60.0);
                foe.sated = SATED;
                if foe.enraged {
                    self.waves(foe, &[-1.0, 1.0]);
                }
            }
            Attack::Throw | Attack::Volley => {}
        }
        let kind = match attack {
            Attack::Throw | Attack::Volley | Attack::Howl | Attack::Snuff => return,
            Attack::Claw | Attack::Pounce | Attack::Dive => Kind::FoeSwipe,
            _ => Kind::FoeSlash,
        };
        self.emit(kind, x + foe.facing * 20.0, y - foe.body.h / 2.0, foe.facing);
    }

    fn continue_attack(&mut self, foe: &mut Foe, attack: Attack, dx: f32, dy: f32) {
        let timing = attack.timing();
        let mut done = foe.t >= timing.active;
        let reach = foe.breed.nature().reach;
        let b = foe.body;
        match attack {
            Attack::Claw | Attack::Slash | Attack::Thrust => {
                let left = if foe.facing > 0.0 { b.x - 10.0 } else { b.x + 10.0 - reach - 8.0 };
                self.try_hit(foe, 1, timing.heavy, (left, b.y - b.h, reach + 8.0, b.h));
                if done && attack == Attack::Slash && foe.breed == Breed::Shogun {
                    if foe.enraged {
                        self.waves(foe, &[foe.facing]);
                    }
                    // Second cut of the pair.
                    if self.chance(0.5) {
                        foe.enter(Mood::Windup(Attack::Slash));
                        foe.t = 0.15;
                        foe.facing = if dx < 0.0 { -1.0 } else { 1.0 };
                        return;
                    }
                }
                // Okami bites in pairs, and in threes once she is angry. Goro thrusts again.
                let most = match foe.breed {
                    Breed::Alpha => 1 + foe.enraged as u32,
                    Breed::Captain => foe.enraged as u32,
                    _ => 0,
                };
                if done && foe.chain < most && dx.abs() < reach * 1.6 {
                    foe.chain += 1;
                    foe.enter(Mood::Windup(attack));
                    foe.t = attack.timing().windup * 0.45;
                    foe.facing = if dx < 0.0 { -1.0 } else { 1.0 };
                    return;
                }
            }
            Attack::Pounce => {
                self.try_hit(foe, 1, false, (b.x - b.w / 2.0, b.y - b.h, b.w, b.h));
                done = foe.t > 0.1 && b.grounded;
            }
            Attack::Rush => {
                let wide = b.w + 50.0;
                self.try_hit(foe, 2, true, (b.x - wide / 2.0, b.y - b.h, wide, b.h));
            }
            Attack::Leap => {
                done = foe.t > 0.1 && b.grounded;
                if done {
                    self.try_hit(foe, 2, true, (b.x - 60.0, b.y - 40.0, 120.0, 44.0));
                    self.emit(Kind::Slam, b.x, b.y, 0.0);
                    self.waves(foe, &[-1.0, 1.0]);
                }
            }
            Attack::Dive => {
                (foe.body.vx, foe.body.vy) = foe.aim;
                self.try_hit(foe, 1, false, (b.x - 13.0, b.y - 20.0, 26.0, 20.0));
                let col = crate::level::tile_at(b.x);
                done |= foe.landed_hit || self.level.is_solid(col, crate::level::tile_at(b.y));
            }
            Attack::Throw | Attack::Volley => {
                let count = if attack == Attack::Throw { 1 } else { 3 + 2 * foe.enraged as u32 };
                if foe.volley < count && foe.t >= foe.volley as f32 * 0.08 {
                    let y = b.y - b.h * 0.65;
                    let slant = foe.volley as f32 * 45.0 - (count - 1) as f32 * 22.0;
                    let vy =
                        ((dy - 28.0 - (y - b.y)) / dx.abs().max(60.0) * 270.0).clamp(-150.0, 150.0) + slant;
                    let shot =
                        Shot::new(ShotKind::Star, b.x + foe.facing * 20.0, y, foe.facing * 270.0, vy, true);
                    self.shots.push(shot);
                    self.emit(Kind::Throw, b.x, y, foe.facing);
                    foe.volley += 1;
                }
                done &= foe.volley >= count;
            }
            Attack::Howl | Attack::Snuff => {}
        }
        if done && matches!(foe.mood, Mood::Strike(_)) {
            foe.chain = 0;
            foe.enter(Mood::Recover(attack));
        }
    }

    fn waves(&mut self, foe: &Foe, sides: &[f32]) {
        for side in sides {
            let x = foe.body.x + side * 50.0;
            self.shots.push(Shot::new(ShotKind::Wave, x, foe.body.y - 14.0, side * 260.0, 0.0, true));
        }
    }

    /// One attack can connect once. A block or parry counts as connecting.
    fn try_hit(&mut self, foe: &mut Foe, damage: i32, heavy: bool, area: (f32, f32, f32, f32)) {
        if foe.landed_hit || !self.player.body.touches(area.0, area.1, area.2, area.3) {
            return;
        }
        let side = if foe.body.x > self.player.body.x { 1.0 } else { -1.0 };
        let (guarded, parried) = self.guard_against(side);
        let (x, y) = (self.player.body.x + side * 20.0, self.player.body.middle() - 8.0);
        if guarded && !heavy {
            foe.landed_hit = true;
            if parried {
                foe.stun = if foe.breed.is_boss() { 1.1 } else { PARRY_STUN };
                foe.body.vx = side * 120.0;
                foe.enter(Mood::Stunned);
                self.gain_focus(25.0);
                self.emit(Kind::Parry, x, y, side);
            } else {
                foe.body.vx = side * 140.0;
                self.player.body.vx = -side * 120.0;
                self.gain_focus(6.0);
                self.emit(Kind::Blocked, x, y, side);
            }
        } else if self.damage_player(damage, -side * 220.0, -200.0) {
            foe.landed_hit = true;
        }
    }

    pub(crate) fn hit_foe(&mut self, i: usize, damage: i32, dir: f32, finisher: bool, special: bool) {
        let mut foe = self.foes[i].clone();
        let (x, y) = (foe.body.x, foe.body.middle());
        let facing_blow = foe.facing != dir;
        let guarded = foe.mood == Mood::Guard && !finisher || foe.holds_guard() && !special;
        if guarded && facing_blow {
            foe.body.vx = dir * 60.0;
            self.emit(Kind::Blocked, x - dir * 14.0, y, dir);
            self.foes[i] = foe;
            return;
        }
        if foe.breed == Breed::Eater && !special && !self.in_light(&foe) {
            self.emit(Kind::Swallowed, x - dir * 14.0, y, dir);
            return;
        }
        let stunned = foe.mood == Mood::Stunned && foe.stun >= 1.0;
        let damage = if stunned && !special { damage * 2 } else { damage };
        foe.health = (foe.health - damage).max(0);
        foe.flash = 0.12;
        self.combo += 1;
        self.combo_left = 2.5;
        self.best_combo = self.best_combo.max(self.combo);
        if !special {
            self.gain_focus(if finisher { 9.0 } else { 5.0 });
        }
        if foe.health == 0 {
            self.kill(&mut foe, dir);
        } else {
            self.emit(if finisher || stunned { Kind::HeavyHit } else { Kind::Hit }, x, y, dir);
            self.numbers.push((x, y - 20.0, damage));
            if foe.breed.is_boss() {
                foe.beaten += damage;
                if stunned && foe.beaten >= BOSS_PATIENCE {
                    foe.rest = 0.15;
                    foe.enter(Mood::Chase);
                    foe.body.vx = dir * 200.0;
                }
                if !foe.enraged && foe.health * 2 <= foe.max_health {
                    foe.enraged = true;
                    foe.rest = 0.5;
                    foe.enter(Mood::Chase);
                    self.emit(Kind::Enraged, x, y, 0.0);
                    if let Some((left, right)) = self.arena.filter(|_| foe.breed == Breed::Eater) {
                        self.snuff(left, right);
                    }
                } else if foe.mood == Mood::Windup(Attack::Snuff) {
                    foe.stun = CAUGHT_STUN;
                    foe.sated = CAUGHT_STUN + SATED;
                    foe.enter(Mood::Stunned);
                    self.emit(Kind::Caught, x, y, dir);
                }
            } else if foe.breed == Breed::Ronin && !finisher && foe.mood != Mood::Stunned && self.chance(0.35)
            {
                foe.enter(Mood::Guard);
            } else if !stunned || finisher {
                foe.stun = if finisher { 0.55 } else { 0.32 };
                foe.body.vx = dir * if finisher { 260.0 } else { 120.0 };
                foe.enter(Mood::Stunned);
            }
        }
        self.foes[i] = foe;
    }

    fn kill(&mut self, foe: &mut Foe, dir: f32) {
        foe.health = 0;
        foe.enter(Mood::Dead);
        foe.body.vx = dir * 190.0;
        foe.body.vy = -130.0;
        let score = foe.breed.nature().score;
        // Summoned wolves give nothing, so a boss fight cannot be farmed.
        if !foe.summoned {
            self.slain += 1;
            self.score += score + self.combo.min(20) * 10;
        }
        self.flame_from_kill();
        let (x, y) = (foe.body.x, foe.body.middle());
        if foe.breed.is_boss() {
            self.boss_down = true;
            self.boss_awake = false;
            if let Some((left, _)) = self.arena.take() {
                // With him gone, every lamp he ate burns again.
                for i in 0..self.lamps.len() {
                    let (x, y, lit) = (self.lamps[i].x, self.lamps[i].y, self.lamps[i].lit);
                    if x > left && !lit {
                        self.lamps[i].lit = true;
                        self.emit(Kind::LampLit, x, y, 0.0);
                    }
                }
            }
            self.shots.retain(|s| !s.hostile);
            for other in self.foes.iter_mut().filter(|f| f.summoned) {
                other.enter(Mood::Dead);
            }
            let gone: Vec<_> = self
                .level
                .find(b'#')
                .into_iter()
                .filter(|c| c.0 == self.arena_wall && c.1 < self.arena_floor)
                .collect();
            gone.into_iter().for_each(|(col, row)| self.level.clear(col, row));
            self.emit(Kind::BossDown, x, y, dir);
        } else {
            let kind = if foe.breed == Breed::Crow { Kind::CrowDown } else { Kind::Slain };
            self.emit(kind, x, y, dir);
            // Stars drop now and then, more often when the player is out.
            let odds = if self.player.stars < 3 { 0.6 } else { 0.25 };
            if !foe.summoned && self.player.flame.is_none() && self.chance(odds) {
                self.drops.push((x - TILE / 2.0, foe.body.y - TILE));
            }
        }
    }
}
