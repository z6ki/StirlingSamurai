//! One level in play: the player, enemies, hazards and pickups, and the rules between them.
//! Distances are pixels and times are seconds.
pub use crate::body::STEP;
use crate::body::{Body, Platform, Ride};
use crate::flame::HEART_GAIN;
pub use crate::flame::{sight, Lamp, FULL_FLAME, LAMP_LIGHT, SLASH_COST, SPARK_COST};
pub use crate::foes::{Attack, Breed, Foe, Mood, CORPSE};
use crate::level::{tile_at, Level, FLAME, INFO, SCROLLS, TILE};
pub use crate::player::{Player, COMBO, DASH_TIME, DEATH_TIME, FULL_FOCUS, MAX_STARS, SPECIAL_TIME};

const ROCK_SPEED: f32 = 150.0;
pub const ROCK_RADIUS: f32 = 20.0;
const ROCK_EVERY: f32 = 2.8;
const BOLT_EVERY: f32 = 3.0;
pub const BOLT_WARNING: f32 = 0.9;
pub const BOLT_TIME: f32 = 0.2;
pub const LOOSE_TIME: f32 = 0.3;
const SPIKE_BACK: f32 = 3.5;

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub block: bool,
    pub jump_pressed: bool,
    pub attack_pressed: bool,
    pub throw_pressed: bool,
    pub dash_pressed: bool,
    pub special_pressed: bool,
}

impl Input {
    /// The same buttons, still held but no longer newly pressed.
    pub fn held(self) -> Self {
        Self { left: self.left, right: self.right, jump: self.jump, block: self.block, ..Self::default() }
    }

    /// Adds the presses of an earlier frame that has not been played yet.
    pub fn with_presses(self, earlier: Self) -> Self {
        Self {
            jump_pressed: self.jump_pressed || earlier.jump_pressed,
            attack_pressed: self.attack_pressed || earlier.attack_pressed,
            throw_pressed: self.throw_pressed || earlier.throw_pressed,
            dash_pressed: self.dash_pressed || earlier.dash_pressed,
            special_pressed: self.special_pressed || earlier.special_pressed,
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Step,
    Jump,
    SecondJump,
    WallJump,
    Land,
    Dash,
    Swing,
    Finisher,
    Special,
    Throw,
    Hit,
    HeavyHit,
    Slain,
    CrowDown,
    BossDown,
    Enraged,
    Growl,
    Howl,
    Caw,
    Alert,
    Warn,
    FoeSwipe,
    FoeSlash,
    Slam,
    Blocked,
    Parry,
    Hurt,
    Fell,
    Dead,
    Coin,
    Heart,
    Stars,
    Scroll,
    Shrine,
    Crumble,
    Smash,
    RockLand,
    BossWakes,
    SealOpens,
    Loose,
    Bolt,
    /// Something that feeds the flame.
    Fuel,
    LampLit,
    LampOut,
    PlankShows,
    /// A blow that the dark swallowed.
    Swallowed,
    /// The Lamp Eater caught with his mouth full.
    Caught,
}

/// Something the renderer should show or play, and where it happened.
#[derive(Clone, Copy)]
pub struct Event {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub dir: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Difficulty {
    Gentle,
    Samurai,
    Master,
}

impl Difficulty {
    pub const ALL: [Self; 3] = [Self::Gentle, Self::Samurai, Self::Master];

    pub fn health(self) -> i32 {
        [10, 7, 5][self as usize]
    }

    /// Flame lost for each heart a hit would cost.
    pub(crate) fn burns(self) -> f32 {
        [14.0, 20.0, 28.0][self as usize]
    }

    pub(crate) fn speed(self) -> f32 {
        [0.8, 1.0, 1.18][self as usize]
    }

    pub fn name(self) -> &'static str {
        ["Gentle", "Samurai", "Master"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ShotKind {
    Star,
    Wave,
}

#[derive(Clone, Copy)]
pub struct Shot {
    pub kind: ShotKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hostile: bool,
    pub life: f32,
}

impl Shot {
    pub(crate) fn new(kind: ShotKind, x: f32, y: f32, vx: f32, vy: f32, hostile: bool) -> Self {
        let life = if kind == ShotKind::Wave { 0.9 } else { 2.0 };
        Self { kind, x, y, vx, vy, hostile, life }
    }
}

/// A stretch of ground that lets nobody on until its enemies are beaten.
#[derive(Clone)]
pub struct Seal {
    pub col: i32,
    pub from: i32,
    pub left: usize,
    /// Lamps that still have to be lit as well.
    pub dark: usize,
}

impl Seal {
    pub fn holds(&self, foe: &Foe) -> bool {
        foe.alive() && (self.from..self.col).contains(&foe.home_column())
    }
}

/// A stalactite that comes down on whoever passes below.
#[derive(Clone)]
pub struct Spike {
    pub x: f32,
    pub y: f32,
    home: f32,
    vy: f32,
    /// Seconds since it came loose.
    pub loose: Option<f32>,
}

impl Spike {
    pub fn whole(&self) -> bool {
        self.loose.is_none_or(|t| t < LOOSE_TIME) || self.vy > 0.0
    }
}

/// A place that lightning strikes again and again.
#[derive(Clone)]
pub struct Bolt {
    pub x: f32,
    pub ground: f32,
    /// Seconds until it strikes; below zero while it does.
    pub wait: f32,
}

#[derive(Clone)]
pub struct Rock {
    pub body: Body,
    pub angle: f32,
    life: f32,
}

#[derive(Clone)]
pub struct World {
    pub number: usize,
    pub difficulty: Difficulty,
    pub level: Level,
    pub player: Player,
    pub foes: Vec<Foe>,
    pub shots: Vec<Shot>,
    pub rocks: Vec<Rock>,
    pub platforms: Vec<Platform>,
    pub seals: Vec<Seal>,
    pub spikes: Vec<Spike>,
    pub bolts: Vec<Bolt>,
    pub lamps: Vec<Lamp>,
    pub coins: Vec<(f32, f32)>,
    pub hearts: Vec<(f32, f32)>,
    pub scrolls: Vec<(f32, f32)>,
    /// Throwing stars left by enemies.
    pub drops: Vec<(f32, f32)>,
    pub shrines: Vec<(f32, f32, bool)>,
    pub hints: Vec<(f32, f32, &'static str)>,
    pub gate: (f32, f32),
    pub arena: Option<(f32, f32)>,
    pub boss_awake: bool,
    pub boss_down: bool,
    pub coins_total: usize,
    pub foes_total: usize,
    pub coins_taken: usize,
    /// One bit for each scroll picked up, in level order.
    pub scrolls_taken: u32,
    /// The scroll just picked up, until the app shows its text.
    pub reading: Option<usize>,
    pub slain: usize,
    pub score: u32,
    pub deaths: u32,
    pub time: f32,
    pub combo: u32,
    pub combo_left: f32,
    pub best_combo: u32,
    pub finished: bool,
    pub events: Vec<Event>,
    /// Damage dealt, to float above the target.
    pub numbers: Vec<(f32, f32, i32)>,
    pub(crate) arrivals: Vec<Foe>,
    pub(crate) arena_wall: i32,
    pub(crate) arena_floor: i32,
    launchers: Vec<(f32, f32, f32)>,
    scroll_spots: Vec<(f32, f32)>,
    respawn: (f32, f32),
    seed: u32,
}

impl World {
    pub fn new(number: usize, difficulty: Difficulty) -> Self {
        let level = Level::load(number);
        let corner = |(col, row): (i32, i32)| (col as f32 * TILE, row as f32 * TILE);
        let spots = |tile| level.find(tile).into_iter().map(corner).collect::<Vec<_>>();

        let start = level.find(b'P')[0];
        let mut player = Player::new(start.0, start.1, difficulty.health());
        if number == FLAME {
            player = player.with_flame();
        }
        let mut foes = Vec::new();
        for tile in *b"wrntcsB" {
            let breed = Breed::from_tile(tile, number).expect("enemy tile");
            foes.extend(level.find(tile).into_iter().map(|(col, row)| Foe::at_tile(breed, col, row)));
        }
        let platforms = [(b'M', Ride::Slide), (b'V', Ride::Lift), (b'~', Ride::Crumble)]
            .into_iter()
            .flat_map(|(tile, ride)| {
                level.find(tile).into_iter().map(move |(col, row)| Platform::new(ride, col, row))
            })
            .collect();
        let hints = spots(b'?').into_iter().zip(INFO[number - 1].hints).map(|((x, y), text)| (x, y, *text));
        let gate = corner(level.find(b'G')[0]);
        let wall = level.find(b'Z').first().copied();
        let arena =
            level.find(b'A').first().map(|a| (a.0 as f32 * TILE, wall.expect("arena end").0 as f32 * TILE));
        let coins = spots(b'g');
        let mut columns: Vec<i32> = level.find(b'|').into_iter().map(|c| c.0).collect();
        columns.dedup();
        let starts: Vec<i32> = level.find(b'<').into_iter().map(|c| c.0).collect();
        let seals = columns
            .into_iter()
            .map(|col| {
                let from = *starts.iter().rfind(|c| **c < col).expect("start of the sealed stretch");
                Seal { col, from, left: usize::MAX, dark: 0 }
            })
            .collect();
        let spikes = spots(b'v')
            .into_iter()
            .map(|(x, y)| Spike { x: x + 16.0, y, home: y, vy: 0.0, loose: None })
            .collect();
        let bolts = level
            .find(b'!')
            .into_iter()
            .enumerate()
            .map(|(i, (col, row))| Bolt {
                x: (col as f32 + 0.5) * TILE,
                ground: (row + 1) as f32 * TILE,
                wait: 1.0 + (i % 3) as f32 * BOLT_EVERY / 3.0,
            })
            .collect();
        Self {
            number,
            difficulty,
            respawn: (player.body.x, player.body.y),
            player,
            foes_total: foes.len(),
            foes,
            shots: Vec::new(),
            rocks: Vec::new(),
            platforms,
            seals,
            spikes,
            bolts,
            lamps: level.find(b'l').into_iter().map(|(col, row)| Lamp::at_tile(col, row)).collect(),
            coins_total: coins.len(),
            coins,
            hearts: spots(b'h'),
            scrolls: spots(b'S'),
            drops: Vec::new(),
            shrines: spots(b'C').into_iter().map(|(x, y)| (x, y, false)).collect(),
            hints: hints.collect(),
            gate,
            arena,
            boss_awake: false,
            boss_down: false,
            coins_taken: 0,
            scrolls_taken: 0,
            reading: None,
            scroll_spots: spots(b'S'),
            slain: 0,
            score: 0,
            deaths: 0,
            time: 0.0,
            combo: 0,
            combo_left: 0.0,
            best_combo: 0,
            finished: false,
            events: Vec::new(),
            numbers: Vec::new(),
            arrivals: Vec::new(),
            arena_wall: wall.map_or(-1, |w| w.0),
            arena_floor: tile_at(gate.1) + 1,
            launchers: spots(b'O').into_iter().map(|(x, y)| (x, y, 0.5)).collect(),
            seed: 0x9e37_79b9 ^ number as u32,
            level,
        }
    }

    pub fn step(&mut self, input: Input) {
        self.time += STEP;
        self.combo_left = (self.combo_left - STEP).max(0.0);
        if self.combo_left == 0.0 {
            self.combo = 0;
        }
        for i in 0..self.platforms.len() {
            if self.platforms[i].step(self.time) {
                let p = self.platforms[i];
                self.emit(Kind::Crumble, p.x + p.w / 2.0, p.y, 0.0);
            }
        }
        self.step_player(input);
        self.step_flame();
        self.wake_boss();
        self.step_foes();
        self.open_seals();
        self.step_rocks();
        self.step_spikes();
        self.step_bolts();
        self.step_shots();
        if self.player.alive() {
            self.collect();
            self.touch_hazards();
            let open = !self.has_boss() || self.boss_down;
            let (x, y) = self.gate;
            self.finished |= open && self.player.body.touches(x + 6.0, y - TILE, 20.0, 2.0 * TILE);
        }
    }

    pub fn has_boss(&self) -> bool {
        self.arena_wall >= 0
    }

    pub fn boss(&self) -> Option<&Foe> {
        self.foes.iter().find(|f| f.breed.is_boss() && f.alive())
    }

    /// After a defeat: back to the last shrine with full health. Slain enemies stay slain.
    pub fn revive(&mut self) {
        let old = &self.player;
        let mut player = Player::new(0, 0, old.max_health);
        player.body = Body::new(self.respawn.0, self.respawn.1, player.body.w, player.body.h);
        player.stars = old.stars.max(5);
        player.swing_id = old.swing_id;
        player.invulnerable = 1.5;
        if old.flame.is_some() {
            player = player.with_flame();
        }
        self.player = player;
        self.foes.retain(|f| f.alive() && !f.is_summoned());
        self.foes.iter_mut().for_each(Foe::reset);
        self.shots.clear();
        self.rocks.clear();
        self.boss_awake = false;
    }

    /// Whole-level grade: S, A, B or C.
    pub fn rank(&self) -> char {
        let coins = self.coins_taken as f32 / self.coins_total.max(1) as f32;
        let slain = self.slain as f32 / self.foes_total.max(1) as f32;
        let quick = self.time <= INFO[self.number - 1].par;
        let marks = (self.deaths == 0) as u32 * 2
            + quick as u32
            + (coins >= 0.8) as u32
            + (slain >= 0.8) as u32
            + (self.scrolls_found() == SCROLLS) as u32;
        match marks {
            6 => 'S',
            4..=5 => 'A',
            2..=3 => 'B',
            _ => 'C',
        }
    }

    pub fn scrolls_found(&self) -> usize {
        self.scrolls_taken.count_ones() as usize
    }

    pub fn final_score(&self) -> u32 {
        let spare = (INFO[self.number - 1].par * 1.5 - self.time).max(0.0) as u32;
        let health = self.player.flame.map_or(self.player.health as u32 * 100, |f| f as u32 * 7);
        let bonus = health + spare * 20 + self.scrolls_found() as u32 * 500;
        (self.score + bonus).saturating_sub(self.deaths * 500)
    }

    pub(crate) fn emit(&mut self, kind: Kind, x: f32, y: f32, dir: f32) {
        self.events.push(Event { kind, x, y, dir });
    }

    pub(crate) fn roll(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }

    pub(crate) fn chance(&mut self, odds: f32) -> bool {
        self.roll() < odds
    }

    pub(crate) fn gain_focus(&mut self, amount: f32) {
        if self.player.flame.is_some() {
            self.gain_flame(amount * 0.6);
        } else {
            self.player.focus = (self.player.focus + amount).min(FULL_FOCUS);
        }
    }

    fn wake_boss(&mut self) {
        let Some((left, right)) = self.arena else { return };
        if !self.boss_awake && self.player.alive() && self.player.body.x > left + 110.0 {
            self.boss_awake = true;
            self.snuff(left, right);
            let (x, y) = self.boss().map_or((0.0, 0.0), |b| (b.body.x, b.body.middle()));
            self.emit(Kind::BossWakes, x, y, 0.0);
        }
    }

    fn open_seals(&mut self) {
        for i in 0..self.seals.len() {
            let seal = &self.seals[i];
            let left = self.foes.iter().filter(|f| seal.holds(f)).count();
            let inside = self.seals[i].from..self.seals[i].col;
            let dark = self.lamps.iter().filter(|l| !l.lit && inside.contains(&tile_at(l.x))).count();
            (self.seals[i].left, self.seals[i].dark) = (left, dark);
            if left + dark == 0 {
                let col = self.seals[i].col;
                for row in
                    (0..self.level.rows).filter(|&r| self.level.tile(col, r) == b'|').collect::<Vec<_>>()
                {
                    self.level.clear(col, row);
                }
                let y = self.player.body.middle();
                self.emit(Kind::SealOpens, (col as f32 + 0.5) * TILE, y, 0.0);
            }
        }
        self.seals.retain(|s| s.left + s.dark > 0);
    }

    fn step_spikes(&mut self) {
        let body = self.player.body;
        for i in 0..self.spikes.len() {
            let s = &mut self.spikes[i];
            let Some(t) = &mut s.loose else {
                let below = body.y > s.y && body.y - s.y < 11.0 * TILE;
                if below && (body.x - s.x).abs() < 44.0 && self.player.alive() {
                    s.loose = Some(0.0);
                    let (x, y) = (s.x, s.y);
                    self.emit(Kind::Loose, x, y, 0.0);
                }
                continue;
            };
            *t += STEP;
            if *t > SPIKE_BACK {
                *s = Spike { y: s.home, vy: 0.0, loose: None, ..*s };
            } else if *t >= LOOSE_TIME && *t - STEP < LOOSE_TIME {
                s.vy = 60.0;
            } else if s.vy > 0.0 {
                s.vy = (s.vy + 1500.0 * STEP).min(640.0);
                s.y += s.vy * STEP;
                let (x, y) = (s.x, s.y);
                let landed = self.level.is_floor(tile_at(x), tile_at(y + 26.0)) || y > self.level.height();
                if landed {
                    s.vy = 0.0;
                    self.emit(Kind::Smash, x, y + 20.0, 0.0);
                } else if body.touches(x - 8.0, y, 16.0, 26.0) {
                    self.damage_player(1, if body.x < x { -150.0 } else { 150.0 }, -120.0);
                }
            }
        }
    }

    fn step_bolts(&mut self) {
        let body = self.player.body;
        for i in 0..self.bolts.len() {
            let b = &mut self.bolts[i];
            let before = b.wait;
            b.wait -= STEP;
            if b.wait < -BOLT_TIME {
                b.wait += BOLT_EVERY;
            }
            let (x, ground, wait) = (b.x, b.ground, b.wait);
            if before > 0.0 && wait <= 0.0 {
                self.emit(Kind::Bolt, x, ground, 0.0);
            }
            if wait <= 0.0 && body.y > 0.0 && body.touches(x - 14.0, -200.0, 28.0, ground + 200.0) {
                self.damage_player(2, if body.x < x { -190.0 } else { 190.0 }, -230.0);
            }
        }
    }

    fn step_rocks(&mut self) {
        let px = self.player.body.x;
        for i in 0..self.launchers.len() {
            let (x, y, wait) = &mut self.launchers[i];
            // Only while the player is on the way up, not after they have passed.
            if (-60.0..760.0).contains(&(*x - px)) {
                *wait -= STEP;
                if *wait <= 0.0 {
                    *wait = ROCK_EVERY;
                    let body = Body::new(*x + 16.0, *y + TILE, 36.0, 36.0);
                    self.rocks.push(Rock { body, angle: 0.0, life: 9.0 });
                }
            }
        }
        for i in 0..self.rocks.len() {
            let rock = &mut self.rocks[i];
            let falling = rock.body.vy;
            rock.life -= STEP;
            rock.body.vx = -ROCK_SPEED;
            rock.body.step(&self.level, &self.platforms);
            rock.angle -= ROCK_SPEED * STEP / ROCK_RADIUS;
            if rock.body.wall != 0.0 {
                rock.life = 0.0;
            }
            let (x, y, ended) = (rock.body.x, rock.body.y - 18.0, rock.life <= 0.0);
            if rock.body.grounded && falling > 250.0 {
                self.emit(Kind::RockLand, x, y + 18.0, 0.0);
            }
            if ended {
                self.emit(Kind::Smash, x, y, 0.0);
            }
            if self.player.body.touches(x - 15.0, y - 15.0, 30.0, 30.0) {
                let side = if x > px { -1.0 } else { 1.0 };
                self.damage_player(2, side * 230.0, -260.0);
            }
        }
        let floor = self.level.height() + 60.0;
        self.rocks.retain(|r| r.life > 0.0 && r.body.y < floor);
    }

    fn step_shots(&mut self) {
        let mut shots = std::mem::take(&mut self.shots);
        for shot in &mut shots {
            shot.x += shot.vx * STEP;
            shot.y += shot.vy * STEP;
            shot.life -= STEP;
            if self.level.is_solid(tile_at(shot.x), tile_at(shot.y)) {
                shot.life = 0.0;
                self.emit(Kind::Blocked, shot.x, shot.y, 0.0);
            } else if shot.kind == ShotKind::Wave
                && !self.level.is_floor(tile_at(shot.x), tile_at(shot.y + 20.0))
            {
                shot.life = 0.0;
            } else if shot.hostile {
                self.shot_meets_player(shot);
            } else if self.player.flame.is_some() && self.kindle(shot.x - 8.0, shot.y - 8.0, 16.0, 16.0) {
                shot.life = 0.0;
            } else {
                let hit = self
                    .foes
                    .iter()
                    .position(|f| f.alive() && f.body.touches(shot.x - 8.0, shot.y - 8.0, 16.0, 16.0));
                if let Some(i) = hit {
                    shot.life = 0.0;
                    self.hit_foe(i, 1, shot.vx.signum(), false, false);
                }
            }
        }
        shots.append(&mut self.shots);
        shots.retain(|s| s.life > 0.0);
        self.shots = shots;
    }

    fn shot_meets_player(&mut self, shot: &mut Shot) {
        let (half, tall) = if shot.kind == ShotKind::Wave { (14.0, 14.0) } else { (7.0, 7.0) };
        if !self.player.body.touches(shot.x - half, shot.y - tall, half * 2.0, tall * 2.0) {
            return;
        }
        let side = -shot.vx.signum();
        let (guarded, parried) = self.guard_against(side);
        if parried && shot.kind == ShotKind::Star {
            shot.hostile = false;
            shot.vx = -shot.vx * 1.7;
            shot.vy = -shot.vy * 1.7;
            shot.life = 1.5;
            self.gain_focus(15.0);
            self.emit(Kind::Parry, shot.x, shot.y, side);
        } else if guarded {
            shot.life = 0.0;
            self.gain_focus(4.0);
            self.emit(Kind::Blocked, shot.x, shot.y, side);
        } else if self.damage_player(1, -side * 170.0, -170.0) {
            shot.life = 0.0;
        }
    }

    fn touch_hazards(&mut self) {
        let b = self.player.body;
        let row = tile_at(b.y - 1.0);
        let touching = (tile_at(b.x - 8.0)..=tile_at(b.x + 8.0))
            .any(|col| self.level.is_hazard(col, row) && b.y > row as f32 * TILE + 12.0);
        if touching {
            // Thrown on in the direction of travel, high enough to jump again on the way.
            self.damage_player(1, self.player.facing * 130.0, -430.0);
        }
    }

    fn collect(&mut self) {
        let body = self.player.body;
        let touching = |&(x, y): &(f32, f32)| body.touches(x + 4.0, y + 4.0, 24.0, 28.0);
        let take = |spots: &mut Vec<(f32, f32)>| {
            let i = spots.iter().position(touching)?;
            Some(spots.swap_remove(i))
        };
        if let Some((x, y)) = take(&mut self.coins) {
            self.coins_taken += 1;
            self.score += 100;
            self.emit(Kind::Coin, x + 16.0, y + 16.0, 0.0);
        }
        if let Some((x, y)) = take(&mut self.scrolls) {
            let place = self.scroll_spots.iter().position(|s| *s == (x, y)).unwrap_or(0);
            self.scrolls_taken |= 1 << place;
            self.reading = Some(place);
            self.emit(Kind::Scroll, x + 16.0, y + 16.0, 0.0);
        }
        // Hearts and stars stay where they are until they are needed.
        let hurt = self.player.flame.map_or(self.player.health < self.player.max_health, |f| f < 80.0);
        if hurt {
            if let Some((x, y)) = take(&mut self.hearts) {
                self.gain_flame(HEART_GAIN);
                self.player.health = (self.player.health + 2).min(self.player.max_health);
                let kind = if self.player.flame.is_some() { Kind::Fuel } else { Kind::Heart };
                self.emit(kind, x + 16.0, y + 16.0, 0.0);
            }
        }
        if self.player.stars < MAX_STARS && self.player.flame.is_none() {
            if let Some((x, y)) = take(&mut self.drops) {
                self.player.stars = (self.player.stars + 3).min(MAX_STARS);
                self.emit(Kind::Stars, x + 16.0, y + 16.0, 0.0);
            }
        }
        let shrine = self.shrines.iter_mut().find(|(x, y, lit)| !lit && touching(&(*x, *y)));
        if let Some((x, y, lit)) = shrine {
            *lit = true;
            let (x, y) = (*x + 16.0, *y + TILE);
            self.respawn = (x, y);
            self.player.health = self.player.max_health;
            self.gain_flame(FULL_FLAME);
            self.player.stars = self.player.stars.max(5);
            self.emit(Kind::Shrine, x, y - 20.0, 0.0);
        }
    }
}
