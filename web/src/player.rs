//! What the samurai can do.
use crate::body::{Body, STEP};
use crate::flame::{FULL_FLAME, SLASH_COST, SPARK_COST};
use crate::level::{tile_at, TILE};
use crate::world::{Input, Kind, Shot, ShotKind, World};

pub const MAX_STARS: u32 = 9;
pub const FULL_FOCUS: f32 = 100.0;
pub const SPECIAL_TIME: f32 = 0.55;
pub const DASH_TIME: f32 = 0.2;
pub const DEATH_TIME: f32 = 2.0;

const RUN_SPEED: f32 = 200.0;
const JUMP_SPEED: f32 = 590.0;
const SECOND_JUMP_SPEED: f32 = 500.0;
const CUT_SPEED: f32 = 240.0;
const COYOTE: f32 = 0.1;
const JUMP_BUFFER: f32 = 0.12;
const DASH_SPEED: f32 = 520.0;
const DASH_REST: f32 = 0.45;
const SPECIAL_SPEED: f32 = 640.0;
const WALL_SLIDE: f32 = 90.0;
const WALL_KICK: f32 = 250.0;
const COMBO_WINDOW: f32 = 0.35;
const PARRY_WINDOW: f32 = 0.17;
const INVULNERABLE: f32 = 1.2;

pub struct Move {
    pub time: f32,
    active: std::ops::Range<f32>,
    reach: f32,
    damage: i32,
    lunge: f32,
}

pub const COMBO: [Move; 3] = [
    Move { time: 0.26, active: 0.06..0.17, reach: 66.0, damage: 1, lunge: 60.0 },
    Move { time: 0.26, active: 0.06..0.17, reach: 66.0, damage: 1, lunge: 80.0 },
    Move { time: 0.40, active: 0.10..0.24, reach: 84.0, damage: 2, lunge: 220.0 },
];

#[derive(Clone)]
pub struct Player {
    pub body: Body,
    pub facing: f32,
    pub health: i32,
    pub max_health: i32,
    pub stars: u32,
    pub focus: f32,
    /// How much of the flame is left, in the level where the sword carries one.
    pub flame: Option<f32>,
    /// Seconds since the last wound.
    pub(crate) unhurt: f32,
    /// Combo step and time into it.
    pub swing: Option<(usize, f32)>,
    pub throwing: f32,
    pub special: Option<f32>,
    pub dash: Option<f32>,
    pub blocking: bool,
    pub block_time: f32,
    /// Side of the wall being slid down, or 0.
    pub sliding: f32,
    pub hurt: f32,
    pub invulnerable: f32,
    pub dead: Option<f32>,
    pub(crate) swing_id: u32,
    next_swing: usize,
    combo_left: f32,
    attack_buffer: f32,
    dash_rest: f32,
    air_dash: bool,
    second_jump: bool,
    coyote: f32,
    jump_buffer: f32,
    kick_lock: f32,
    stride: f32,
    safe: (f32, f32),
    safe_for: f32,
}

impl Player {
    pub fn new(col: i32, row: i32, max_health: i32) -> Self {
        let body = Body::at_tile(col, row, 26.0, 56.0);
        Self {
            facing: 1.0,
            health: max_health,
            max_health,
            stars: 5,
            focus: 0.0,
            flame: None,
            unhurt: 0.0,
            swing: None,
            throwing: 0.0,
            special: None,
            dash: None,
            blocking: false,
            block_time: 0.0,
            sliding: 0.0,
            hurt: 0.0,
            invulnerable: 0.0,
            dead: None,
            swing_id: 0,
            next_swing: 0,
            combo_left: 0.0,
            attack_buffer: 0.0,
            dash_rest: 0.0,
            air_dash: true,
            second_jump: true,
            coyote: 0.0,
            jump_buffer: 0.0,
            kick_lock: 0.0,
            stride: 0.0,
            safe: (body.x, body.y),
            safe_for: 0.0,
            body,
        }
    }

    pub fn alive(&self) -> bool {
        self.dead.is_none()
    }

    pub fn with_flame(self) -> Self {
        Self { flame: Some(FULL_FLAME), ..self }
    }

    /// Whether the strongest slash can be used.
    pub fn can_burst(&self) -> bool {
        self.flame.map_or(self.focus >= FULL_FOCUS, |f| f >= SLASH_COST)
    }

    fn can_throw(&self) -> bool {
        self.flame.map_or(self.stars > 0, |f| f >= SPARK_COST)
    }

    pub fn untouchable(&self) -> bool {
        self.invulnerable > 0.0 || self.dash.is_some() || self.special.is_some() || !self.alive()
    }

    fn tick(&mut self) {
        for timer in [
            &mut self.hurt,
            &mut self.invulnerable,
            &mut self.throwing,
            &mut self.combo_left,
            &mut self.attack_buffer,
            &mut self.dash_rest,
            &mut self.jump_buffer,
            &mut self.kick_lock,
        ] {
            *timer = (*timer - STEP).max(0.0);
        }
        if self.combo_left == 0.0 && self.swing.is_none() {
            self.next_swing = 0;
        }
        if let Some((step, t)) = self.swing {
            self.swing = (t + STEP < COMBO[step].time).then_some((step, t + STEP));
        }
        self.special = self.special.map(|t| t + STEP).filter(|t| *t < SPECIAL_TIME);
        self.dash = self.dash.map(|t| t + STEP).filter(|t| *t < DASH_TIME);
    }

    fn steer(&mut self, input: Input) {
        let dir = input.right as i32 as f32 - input.left as i32 as f32;
        if dir != 0.0 && self.swing.is_none() && self.kick_lock == 0.0 {
            self.facing = dir;
        }
        let pace = if self.blocking {
            0.0
        } else if self.swing.is_some() && self.body.grounded {
            0.35
        } else {
            1.0
        };
        if self.kick_lock == 0.0 {
            let target = dir * RUN_SPEED * pace;
            let grip = if self.body.grounded { 18.0 } else { 11.0 };
            self.body.vx += (target - self.body.vx) * STEP * grip;
            if (target - self.body.vx).abs() < 1.0 {
                self.body.vx = target;
            }
        }
        let pressing = dir != 0.0 && self.body.wall == dir;
        self.sliding = if pressing && !self.body.grounded && self.body.vy > 0.0 { dir } else { 0.0 };
        if self.sliding != 0.0 {
            self.body.vy = self.body.vy.min(WALL_SLIDE);
            self.air_dash = true;
        }
    }

    fn jump(&mut self, input: Input, events: &mut Vec<Kind>) {
        if self.body.grounded {
            self.coyote = COYOTE;
            self.second_jump = true;
            self.air_dash = true;
        } else {
            self.coyote -= STEP;
        }
        if input.jump_pressed {
            self.jump_buffer = JUMP_BUFFER;
        }
        if self.jump_buffer > 0.0 {
            let speed = if self.coyote > 0.0 {
                events.push(Kind::Jump);
                Some(JUMP_SPEED)
            } else if self.sliding != 0.0 {
                self.body.vx = -self.sliding * WALL_KICK;
                self.facing = -self.sliding;
                self.kick_lock = 0.16;
                self.sliding = 0.0;
                self.second_jump = true;
                events.push(Kind::WallJump);
                Some(JUMP_SPEED * 0.92)
            } else if self.second_jump && input.jump_pressed {
                self.second_jump = false;
                events.push(Kind::SecondJump);
                Some(SECOND_JUMP_SPEED)
            } else {
                None
            };
            if let Some(speed) = speed {
                self.body.vy = -speed;
                self.jump_buffer = 0.0;
                self.coyote = 0.0;
            }
        }
        // Letting go early makes a shorter jump.
        if !input.jump && self.body.vy < -CUT_SPEED {
            self.body.vy = -CUT_SPEED;
        }
    }

    fn act(&mut self, input: Input, events: &mut Vec<Kind>) {
        if input.special_pressed && self.can_burst() {
            match &mut self.flame {
                Some(flame) => *flame -= SLASH_COST,
                None => self.focus = 0.0,
            }
            self.special = Some(0.0);
            self.swing = None;
            self.dash = None;
            self.blocking = false;
            self.swing_id += 1;
            events.push(Kind::Special);
            return;
        }
        let can_dash = self.dash_rest == 0.0 && (self.body.grounded || self.air_dash);
        if input.dash_pressed && can_dash {
            let dir = input.right as i32 as f32 - input.left as i32 as f32;
            if dir != 0.0 {
                self.facing = dir;
            }
            self.air_dash = false;
            self.dash = Some(0.0);
            self.dash_rest = DASH_TIME + DASH_REST;
            self.swing = None;
            self.blocking = false;
            events.push(Kind::Dash);
            return;
        }
        if input.attack_pressed {
            self.attack_buffer = 0.2;
        }
        if self.attack_buffer > 0.0 && self.swing.is_none() {
            let step = self.next_swing;
            self.swing = Some((step, 0.0));
            self.swing_id += 1;
            self.next_swing = (step + 1) % COMBO.len();
            self.combo_left = COMBO[step].time + COMBO_WINDOW;
            self.attack_buffer = 0.0;
            self.blocking = false;
            self.body.vx = self.facing * COMBO[step].lunge.max(self.body.vx * self.facing);
            if !self.body.grounded {
                self.body.vy = self.body.vy.min(40.0);
            }
            events.push(if step == 2 { Kind::Finisher } else { Kind::Swing });
        }
    }
}

impl World {
    pub(crate) fn step_player(&mut self, input: Input) {
        let p = &mut self.player;
        let was_grounded = p.body.grounded;
        let fall_speed = p.body.vy;
        let mut kinds = Vec::new();
        let mut thrown = false;
        p.tick();
        p.body.weight = 1.0;

        if let Some(t) = &mut p.dead {
            *t += STEP;
            p.body.vx *= 0.97;
        } else if p.hurt > 0.0 {
            p.blocking = false;
            p.swing = None;
        } else if p.special.is_some() || p.dash.is_some() {
            let speed = match p.special {
                Some(t) if t < 0.18 => 0.0,
                Some(t) if t < 0.42 => SPECIAL_SPEED,
                Some(_) => 60.0,
                None => DASH_SPEED,
            };
            p.body.vx = p.facing * speed;
            p.body.vy = 0.0;
            p.body.weight = 0.0;
            if input.jump_pressed {
                p.jump_buffer = JUMP_BUFFER;
            }
        } else {
            let blocking = input.block && p.body.grounded && p.swing.is_none();
            p.block_time = if blocking && p.blocking { p.block_time + STEP } else { 0.0 };
            p.blocking = blocking;
            p.steer(input);
            p.jump(input, &mut kinds);
            p.act(input, &mut kinds);
            if input.throw_pressed && p.can_throw() && p.throwing == 0.0 && p.swing.is_none() {
                match &mut p.flame {
                    Some(flame) => *flame -= SPARK_COST,
                    None => p.stars -= 1,
                }
                p.throwing = 0.25;
                p.blocking = false;
                thrown = true;
                kinds.push(Kind::Throw);
            }
        }

        p.body.step(&self.level, &self.platforms);
        let (left, right) = self.arena.filter(|_| self.boss_awake).unwrap_or((0.0, self.level.width()));
        p.body.x = p.body.x.clamp(left + 13.0, right - 13.0);
        if let Some(platform) = p.body.on.map(|i| &mut self.platforms[i]) {
            if platform.ride == crate::body::Ride::Crumble && platform.worn.is_none() {
                platform.worn = Some(0.0);
            }
        }

        if !was_grounded && p.body.grounded && fall_speed > 150.0 {
            kinds.push(Kind::Land);
        }
        if p.body.grounded && p.alive() {
            p.stride += p.body.vx.abs() * STEP;
            if p.stride > 58.0 {
                p.stride = 0.0;
                kinds.push(Kind::Step);
            }
        }
        let (x, y, facing) = (p.body.x, p.body.y, p.facing);
        if thrown {
            self.shots.push(Shot::new(
                ShotKind::Star,
                x + facing * 18.0,
                y - 38.0,
                facing * 480.0,
                0.0,
                false,
            ));
        }
        for kind in kinds {
            self.emit(kind, x, y, facing);
        }
        self.remember_safe_ground();
        self.strike();
    }

    /// Falling into a pit returns the player to the last firm footing.
    fn remember_safe_ground(&mut self) {
        let p = &mut self.player;
        let b = &p.body;
        let row = tile_at(b.y);
        let firm = b.grounded
            && b.on.is_none()
            && p.hurt == 0.0
            && (tile_at(b.x - 30.0)..=tile_at(b.x + 30.0))
                .all(|col| self.level.is_floor(col, row) && !self.level.is_hazard(col, row - 1));
        p.safe_for = if firm { p.safe_for + STEP } else { 0.0 };
        if p.safe_for > 0.1 {
            p.safe = (b.x, b.y);
        }
        if b.y > self.level.height() + 80.0 && p.alive() {
            let (x, y) = p.safe;
            p.body = Body::new(x, y, p.body.w, p.body.h);
            p.invulnerable = 0.0;
            p.dash = None;
            p.special = None;
            self.emit(Kind::Fell, x, y - 30.0, 0.0);
            self.damage_player(1, 0.0, 0.0);
        }
    }

    fn strike(&mut self) {
        let p = &self.player;
        let (reach, damage, finisher) = match (p.special, p.swing) {
            (Some(t), _) if t > 0.16 => (80.0, 5, true),
            (None, Some((step, t))) if COMBO[step].active.contains(&t) => {
                (COMBO[step].reach, COMBO[step].damage, step == 2)
            }
            _ => return,
        };
        let special = p.special.is_some();
        let (facing, id) = (p.facing, p.swing_id);
        let left = if facing > 0.0 { p.body.x - 12.0 } else { p.body.x + 12.0 - reach };
        let top = p.body.y - p.body.h - 6.0;
        let height = p.body.h + 4.0;

        for i in 0..self.foes.len() {
            let foe = &mut self.foes[i];
            if foe.last_hit != id && foe.alive() && foe.body.touches(left, top, reach, height) {
                foe.last_hit = id;
                self.hit_foe(i, damage, facing, finisher, special);
            }
        }
        self.kindle(left, top, reach, height);
        for col in tile_at(left)..=tile_at(left + reach) {
            for row in tile_at(top)..=tile_at(top + height - 1.0) {
                if self.level.tile(col, row) == b'%' {
                    self.level.clear(col, row);
                    let (x, y) = ((col as f32 + 0.5) * TILE, (row as f32 + 0.5) * TILE);
                    self.emit(Kind::Smash, x, y, facing);
                }
            }
        }
        let deflected: Vec<(f32, f32)> = self
            .shots
            .iter()
            .filter(|s| s.hostile && s.kind == ShotKind::Star)
            .filter(|s| s.x > left && s.x < left + reach && s.y > top && s.y < top + height)
            .map(|s| (s.x, s.y))
            .collect();
        for (x, y) in deflected {
            self.shots.retain(|s| (s.x, s.y) != (x, y));
            self.emit(Kind::Blocked, x, y, facing);
        }
    }

    /// Whether an attack coming from `side` is stopped, and whether it was a parry.
    pub(crate) fn guard_against(&self, side: f32) -> (bool, bool) {
        let p = &self.player;
        let guarded = p.blocking && p.facing == side;
        (guarded, guarded && p.block_time < PARRY_WINDOW)
    }

    pub(crate) fn damage_player(&mut self, damage: i32, vx: f32, vy: f32) -> bool {
        if self.player.untouchable() {
            return false;
        }
        let burns = self.difficulty.burns();
        let p = &mut self.player;
        match &mut p.flame {
            // A hit never puts out a burning flame at once: it leaves embers, and the next one ends it.
            Some(flame) if *flame >= 1.0 => *flame = (*flame - damage as f32 * burns).max(0.0),
            Some(_) => p.health = 0,
            None => p.health = (p.health - damage).max(0),
        }
        p.unhurt = 0.0;
        p.invulnerable = INVULNERABLE;
        p.hurt = 0.28;
        p.swing = None;
        p.blocking = false;
        p.body.vx = vx;
        p.body.vy = vy;
        self.combo = 0;
        let (x, y) = (p.body.x, p.body.middle());
        let kind = if p.health == 0 {
            p.dead = Some(0.0);
            self.deaths += 1;
            Kind::Dead
        } else {
            Kind::Hurt
        };
        self.emit(kind, x, y, vx.signum());
        true
    }
}
