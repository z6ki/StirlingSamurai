//! Player, wolves, rock, pickups and the rules between them. Distances are pixels, times seconds.
use crate::level::{Level, TILE};

pub const STEP: f32 = 1.0 / 120.0;
pub const MAX_HEALTH: i32 = 7;
pub const LEVELS: usize = 2;

const RUN_SPEED: f32 = 190.0;
const JUMP_SPEED: f32 = 590.0;
const RISE_GRAVITY: f32 = 1500.0;
const FALL_GRAVITY: f32 = 1900.0;
const MAX_FALL: f32 = 700.0;
const COYOTE: f32 = 0.1;
const JUMP_BUFFER: f32 = 0.12;

pub const ATTACK_TIME: f32 = 0.36;
const ATTACK_ACTIVE: std::ops::Range<f32> = 0.1..0.28;
const ATTACK_REACH: f32 = 66.0;
const INVULNERABLE: f32 = 1.2;

const WOLF_SIGHT: f32 = 300.0;
const WOLF_REACH: f32 = 46.0;
pub const WOLF_WINDUP: f32 = 0.45;
pub const WOLF_RECOVER: f32 = 0.7;
pub const WOLF_CORPSE: f32 = 2.0;
const ROCK_SPEED: f32 = 95.0;
const ROCK_RADIUS: f32 = 20.0;

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub jump_pressed: bool,
    pub attack_pressed: bool,
    pub block: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Jump,
    Land,
    Swing,
    WolfHit,
    WolfDead,
    Growl,
    Blocked,
    Hurt,
    Dead,
    Coin,
    Heart,
}

/// Something the renderer should show or play, and where it happened.
#[derive(Clone, Copy)]
pub struct Event {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
}

/// `x` is the centre and `y` the feet.
#[derive(Clone, Copy)]
pub struct Body {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub w: f32,
    pub h: f32,
    pub grounded: bool,
}

impl Body {
    fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            w,
            h,
            grounded: true,
        }
    }

    fn step(&mut self, level: &Level, dt: f32) {
        let g = if self.vy < 0.0 {
            RISE_GRAVITY
        } else {
            FALL_GRAVITY
        };
        self.vy = (self.vy + g * dt).min(MAX_FALL);

        self.x += self.vx * dt;
        if self.vx != 0.0 {
            let side = self.vx.signum();
            let col = tile_at(self.x + side * self.w / 2.0);
            let rows = tile_at(self.y - self.h)..=tile_at(self.y - 1.0);
            if rows.into_iter().any(|row| level.is_wall(col, row)) {
                let edge = if side > 0.0 { col } else { col + 1 } as f32 * TILE;
                self.x = edge - side * (self.w / 2.0 + 0.01);
                self.vx = 0.0;
            }
        }

        let old_feet = self.y;
        self.y += self.vy * dt;
        self.grounded = false;
        if self.vy >= 0.0 {
            let row = tile_at(self.y);
            let top = row as f32 * TILE;
            if old_feet <= top + 0.01 && self.columns().any(|col| level.is_ground(col, row)) {
                self.y = top;
                self.vy = 0.0;
                self.grounded = true;
            }
        }
    }

    fn columns(&self) -> std::ops::RangeInclusive<i32> {
        tile_at(self.x - self.w / 2.0)..=tile_at(self.x + self.w / 2.0 - 0.01)
    }

    fn overlaps_box(&self, left: f32, top: f32, w: f32, h: f32) -> bool {
        self.x + self.w / 2.0 > left
            && self.x - self.w / 2.0 < left + w
            && self.y > top
            && self.y - self.h < top + h
    }

    /// Wolves and rocks hop when a block or low platform is in their way.
    fn hop_if_blocked(&mut self, level: &Level, dir: f32) {
        if !self.grounded {
            return;
        }
        let col = tile_at(self.x + dir * (self.w / 2.0 + 14.0));
        let rows = tile_at(self.y - self.h)..=tile_at(self.y - 1.0);
        if rows.into_iter().any(|row| level.is_ground(col, row)) {
            self.vy = -470.0;
        }
    }
}

fn tile_at(v: f32) -> i32 {
    (v / TILE).floor() as i32
}

pub struct Player {
    pub body: Body,
    pub facing: f32,
    pub health: i32,
    pub attack: Option<f32>,
    pub blocking: bool,
    pub hurt: f32,
    pub invulnerable: f32,
    pub dead: Option<f32>,
    coyote: f32,
    jump_buffer: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Idle,
    Chase,
    Windup(f32),
    Recover(f32),
    Stunned(f32),
    Dead(f32),
}

pub struct Wolf {
    pub body: Body,
    pub facing: f32,
    pub health: i32,
    pub mood: Mood,
    /// Set once per swing so one swing cannot hit twice.
    struck: bool,
}

pub struct Rock {
    pub body: Body,
    pub angle: f32,
}

pub struct World {
    pub number: usize,
    pub level: Level,
    pub player: Player,
    pub wolves: Vec<Wolf>,
    pub rock: Rock,
    pub coins: Vec<(f32, f32)>,
    pub hearts: Vec<(f32, f32)>,
    pub coins_taken: u32,
    pub wolves_slain: u32,
    pub time: f32,
    pub finished: bool,
    pub events: Vec<Event>,
}

impl World {
    pub fn new(number: usize, health: i32) -> Self {
        let level = Level::load(number);
        let floor = level.height() - TILE;
        let wolves = (0..number + 1)
            .map(|i| Wolf {
                body: Body::new(590.0 + i as f32 * 300.0, floor, 40.0, 60.0),
                facing: -1.0,
                health: 3,
                mood: Mood::Idle,
                struck: false,
            })
            .collect();
        let rock_x = if number == 1 { 800.0 } else { 1500.0 };
        Self {
            number,
            player: Player {
                body: Body::new(100.0, floor, 26.0, 58.0),
                facing: 1.0,
                health,
                attack: None,
                blocking: false,
                hurt: 0.0,
                invulnerable: 0.0,
                dead: None,
                coyote: 0.0,
                jump_buffer: 0.0,
            },
            wolves,
            rock: Rock {
                body: Body::new(rock_x, floor, 40.0, 40.0),
                angle: 0.0,
            },
            coins: level.find('g'),
            hearts: level.find('h'),
            coins_taken: 0,
            wolves_slain: 0,
            time: 0.0,
            finished: false,
            events: Vec::new(),
            level,
        }
    }

    pub fn score(&self) -> u32 {
        self.coins_taken * 100 + self.wolves_slain * 250
    }

    pub fn step(&mut self, input: Input) {
        self.time += STEP;
        self.step_player(input);
        self.step_wolves();
        self.step_rock();
        if self.player.dead.is_none() {
            self.collect();
            self.touch_fire();
            self.finished |= self.player.body.x > self.goal_x();
        }
    }

    pub fn goal_x(&self) -> f32 {
        self.level.width() - 50.0
    }

    fn emit(&mut self, kind: Kind, x: f32, y: f32) {
        self.events.push(Event { kind, x, y });
    }

    fn step_player(&mut self, input: Input) {
        let p = &mut self.player;
        let was_grounded = p.body.grounded;
        let mut jumped = false;
        let mut swung = false;

        p.hurt = (p.hurt - STEP).max(0.0);
        p.invulnerable = (p.invulnerable - STEP).max(0.0);
        if let Some(t) = &mut p.dead {
            *t += STEP;
            p.body.vx *= 0.97;
        } else if p.hurt > 0.0 {
            p.blocking = false;
            p.attack = None;
        } else {
            p.attack = p.attack.map(|t| t + STEP).filter(|t| *t < ATTACK_TIME);
            p.blocking = input.block && p.body.grounded && p.attack.is_none();

            let dir = input.right as i32 as f32 - input.left as i32 as f32;
            if dir != 0.0 && p.attack.is_none() {
                p.facing = dir;
            }
            let pace = if p.blocking {
                0.0
            } else if p.attack.is_some() && p.body.grounded {
                0.4
            } else {
                1.0
            };
            let target = dir * RUN_SPEED * pace;
            p.body.vx += (target - p.body.vx) * (STEP * 18.0);
            if (target - p.body.vx).abs() < 1.0 {
                p.body.vx = target;
            }

            p.coyote = if p.body.grounded {
                COYOTE
            } else {
                p.coyote - STEP
            };
            p.jump_buffer = if input.jump_pressed {
                JUMP_BUFFER
            } else {
                p.jump_buffer - STEP
            };
            if p.jump_buffer > 0.0 && p.coyote > 0.0 {
                p.body.vy = -JUMP_SPEED;
                p.jump_buffer = 0.0;
                p.coyote = 0.0;
                jumped = true;
            }
            // Letting go early makes a shorter jump.
            if !input.jump && p.body.vy < -240.0 {
                p.body.vy = -240.0;
            }

            if input.attack_pressed && p.attack.is_none() {
                p.attack = Some(0.0);
                p.blocking = false;
                swung = true;
            }
        }

        p.body.step(&self.level, STEP);
        let half = p.body.w / 2.0;
        p.body.x = p.body.x.clamp(half, self.level.width() - half);

        let (x, y, landed) = (p.body.x, p.body.y, !was_grounded && p.body.grounded);
        if swung {
            self.wolves.iter_mut().for_each(|w| w.struck = false);
            self.emit(Kind::Swing, x, y);
        }
        if jumped {
            self.emit(Kind::Jump, x, y);
        }
        if landed {
            self.emit(Kind::Land, x, y);
        }
        self.strike_wolves();
    }

    fn strike_wolves(&mut self) {
        let p = &self.player;
        if !p.attack.is_some_and(|t| ATTACK_ACTIVE.contains(&t)) {
            return;
        }
        let left = if p.facing > 0.0 {
            p.body.x - 10.0
        } else {
            p.body.x + 10.0 - ATTACK_REACH
        };
        let (top, facing) = (p.body.y - p.body.h, p.facing);
        for wolf in &mut self.wolves {
            if wolf.struck
                || matches!(wolf.mood, Mood::Dead(_))
                || !wolf.body.overlaps_box(left, top, ATTACK_REACH, 50.0)
            {
                continue;
            }
            wolf.struck = true;
            wolf.health -= 1;
            wolf.body.vx = facing * 170.0;
            let kind = if wolf.health > 0 {
                wolf.mood = Mood::Stunned(0.35);
                Kind::WolfHit
            } else {
                wolf.mood = Mood::Dead(0.0);
                self.wolves_slain += 1;
                Kind::WolfDead
            };
            self.events.push(Event {
                kind,
                x: wolf.body.x,
                y: wolf.body.y - 35.0,
            });
        }
    }

    fn step_wolves(&mut self) {
        let (px, py, player_alive) = (
            self.player.body.x,
            self.player.body.y,
            self.player.dead.is_none(),
        );
        let speed = if self.number == 1 { 85.0 } else { 125.0 };
        let mut strikes = Vec::new();

        for wolf in &mut self.wolves {
            let (dx, dy) = (px - wolf.body.x, py - wolf.body.y);
            let toward = if dx < 0.0 { -1.0 } else { 1.0 };
            let sees = player_alive && dx.abs() < WOLF_SIGHT;
            match &mut wolf.mood {
                Mood::Idle => {
                    wolf.body.vx = 0.0;
                    if sees {
                        wolf.mood = Mood::Chase;
                        self.events.push(Event {
                            kind: Kind::Growl,
                            x: wolf.body.x,
                            y: wolf.body.y,
                        });
                    }
                }
                Mood::Chase => {
                    // Standing above a nearby player, keep walking to drop off the edge.
                    let above = dy >= 50.0 && dx.abs() < 90.0;
                    if dx.abs() > 8.0 && !above {
                        wolf.facing = toward;
                    }
                    wolf.body.vx = if above || dx.abs() > WOLF_REACH * 0.8 {
                        wolf.facing * speed
                    } else {
                        0.0
                    };
                    if !player_alive || dx.abs() > WOLF_SIGHT * 1.6 {
                        wolf.mood = Mood::Idle;
                    } else if dx.abs() < WOLF_REACH && dy.abs() < 50.0 && wolf.body.grounded {
                        wolf.mood = Mood::Windup(0.0);
                    } else if wolf.body.vx != 0.0 {
                        wolf.body.hop_if_blocked(&self.level, wolf.facing);
                    }
                }
                Mood::Windup(t) => {
                    wolf.body.vx = 0.0;
                    *t += STEP;
                    if *t >= WOLF_WINDUP {
                        wolf.mood = Mood::Recover(0.0);
                        if dx * wolf.facing > -12.0
                            && dx.abs() < WOLF_REACH + 14.0
                            && dy.abs() < 50.0
                        {
                            strikes.push(wolf.body.x);
                        }
                    }
                }
                Mood::Recover(t) => {
                    wolf.body.vx = 0.0;
                    *t += STEP;
                    if *t >= WOLF_RECOVER {
                        wolf.mood = Mood::Chase;
                    }
                }
                Mood::Stunned(t) => {
                    wolf.body.vx *= 0.96;
                    *t -= STEP;
                    if *t <= 0.0 {
                        wolf.mood = Mood::Chase;
                    }
                }
                Mood::Dead(t) => {
                    wolf.body.vx *= 0.95;
                    *t += STEP;
                }
            }
            wolf.body.step(&self.level, STEP);
        }
        self.wolves
            .retain(|w| !matches!(w.mood, Mood::Dead(t) if t > WOLF_CORPSE));

        for from_x in strikes {
            let side = if from_x > px { 1.0 } else { -1.0 };
            if self.player.blocking && self.player.facing == side {
                self.emit(Kind::Blocked, px + side * 18.0, py - 40.0);
                for wolf in self.wolves.iter_mut().filter(|w| w.body.x == from_x) {
                    wolf.mood = Mood::Stunned(0.7);
                    wolf.body.vx = side * 150.0;
                }
            } else {
                self.hurt_player(1, -side * 200.0, -180.0);
            }
        }
    }

    fn step_rock(&mut self) {
        let px = self.player.body.x;
        let rock = &mut self.rock;
        rock.body.vx = -ROCK_SPEED;
        rock.body.hop_if_blocked(&self.level, -1.0);
        rock.body.step(&self.level, STEP);
        rock.angle -= ROCK_SPEED * STEP / ROCK_RADIUS;
        if rock.body.x < px - 700.0 || rock.body.x < -60.0 {
            rock.body = Body::new(
                px.max(200.0) + 900.0,
                self.level.height() - TILE,
                40.0,
                40.0,
            );
        }
        let (rx, ry) = (rock.body.x, rock.body.y - ROCK_RADIUS);
        let b = &self.player.body;
        let nearest_y = ry.clamp(b.y - b.h, b.y);
        let nearest_x = rx.clamp(b.x - b.w / 2.0, b.x + b.w / 2.0);
        if (rx - nearest_x).hypot(ry - nearest_y) < ROCK_RADIUS - 3.0 {
            self.hurt_player(2, if rx > px { -230.0 } else { 230.0 }, -280.0);
        }
    }

    fn touch_fire(&mut self) {
        let b = self.player.body;
        let row = tile_at(b.y - 1.0);
        let burning = (tile_at(b.x - 8.0)..=tile_at(b.x + 8.0))
            .any(|col| self.level.tile(col, row) == 'f' && b.y > row as f32 * TILE + 12.0);
        if burning {
            // Throw the player on in the direction of travel, never back and forth inside the fire.
            self.hurt_player(1, self.player.facing * 130.0, -330.0);
        }
    }

    fn hurt_player(&mut self, damage: i32, vx: f32, vy: f32) {
        let p = &mut self.player;
        if p.invulnerable > 0.0 || p.dead.is_some() {
            return;
        }
        p.health = (p.health - damage).max(0);
        p.invulnerable = INVULNERABLE;
        p.hurt = 0.3;
        p.attack = None;
        p.blocking = false;
        p.body.vx = vx;
        p.body.vy = vy;
        let (x, y) = (p.body.x, p.body.y - 35.0);
        if p.health == 0 {
            p.dead = Some(0.0);
            self.emit(Kind::Dead, x, y);
        } else {
            self.emit(Kind::Hurt, x, y);
        }
    }

    fn collect(&mut self) {
        let body = self.player.body;
        let touching = |&(x, y): &(f32, f32)| body.overlaps_box(x + 4.0, y + 4.0, 24.0, 28.0);
        let taken: Vec<_> = self.coins.iter().copied().filter(touching).collect();
        self.coins.retain(|c| !touching(c));
        for (x, y) in taken {
            self.coins_taken += 1;
            self.emit(Kind::Coin, x + 16.0, y + 16.0);
        }
        // Hearts stay on the map until they are needed.
        if self.player.health < MAX_HEALTH {
            if let Some(i) = self.hearts.iter().position(touching) {
                let (x, y) = self.hearts.remove(i);
                self.player.health += 1;
                self.emit(Kind::Heart, x + 16.0, y + 16.0);
            }
        }
    }
}
