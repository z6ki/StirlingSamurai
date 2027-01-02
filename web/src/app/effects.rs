//! Everything that is only for show: sparks, slashes, shaking, slow motion and the red scarf.
use super::assets::Pose;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use stirling_samurai::world::{Event, Kind, Player, World};

pub const CREAM: Color = Color::new(0.98, 0.94, 0.86, 1.0);
pub const GOLD: Color = Color::new(1.0, 0.82, 0.25, 1.0);
pub const RED: Color = Color::new(0.90, 0.16, 0.18, 1.0);
/// The flame the sword carries.
pub const FIRE: Color = Color::new(1.0, 0.55, 0.16, 1.0);
pub const JADE: Color = Color::new(0.45, 0.95, 0.85, 1.0);
const BLOOD: Color = Color::new(0.80, 0.08, 0.12, 1.0);
const STEEL: Color = Color::new(0.85, 0.93, 1.0, 1.0);
const DUST: Color = Color::new(0.72, 0.72, 0.78, 0.8);
const STONE: Color = Color::new(0.45, 0.42, 0.52, 1.0);
const FEATHER: Color = Color::new(0.16, 0.14, 0.22, 1.0);

pub struct Spark {
    pub at: Vec2,
    pub speed: Vec2,
    pub size: f32,
    pub color: Color,
    /// 1 when new, 0 when gone.
    pub life: f32,
    fade: f32,
    fall: f32,
    /// Drawn as a streak of light along its path.
    pub bright: bool,
}

pub struct Ring {
    pub at: Vec2,
    pub life: f32,
    pub size: f32,
    pub color: Color,
}

pub struct Label {
    pub at: Vec2,
    pub text: String,
    pub life: f32,
    pub color: Color,
    pub size: f32,
}

/// A copy of the player left behind by a dash.
pub struct Ghost {
    pub at: Vec2,
    pub pose: (Pose, usize),
    pub facing: f32,
    pub life: f32,
}

const SCARF: usize = 8;
const SCARF_LINK: f32 = 4.0;

pub struct Effects {
    pub sparks: Vec<Spark>,
    pub rings: Vec<Ring>,
    pub labels: Vec<Label>,
    pub ghosts: Vec<Ghost>,
    pub scarf: [(Vec2, Vec2); SCARF],
    /// Tint over the whole picture, fading out.
    pub flash: Color,
    /// Sideways and upwards stretch of the player.
    pub stretch: Vec2,
    pub somersault: f32,
    pub combo_pop: f32,
    pub hurt: f32,
    shake: f32,
    freeze: f32,
    slow: f32,
    ghost_wait: f32,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            sparks: Vec::new(),
            rings: Vec::new(),
            labels: Vec::new(),
            ghosts: Vec::new(),
            scarf: [(Vec2::ZERO, Vec2::ZERO); SCARF],
            flash: BLANK,
            stretch: Vec2::ONE,
            somersault: 0.0,
            combo_pop: 0.0,
            hurt: 0.0,
            shake: 0.0,
            freeze: 0.0,
            slow: 0.0,
            ghost_wait: 0.0,
        }
    }
}

struct Burst {
    count: usize,
    color: Color,
    speed: f32,
    fall: f32,
    /// Middle direction and half-width of the fan.
    angle: (f32, f32),
    size: (f32, f32),
    bright: bool,
}

const ROUND: Burst = Burst {
    count: 8,
    color: STEEL,
    speed: 120.0,
    fall: 0.0,
    angle: (0.0, std::f32::consts::PI),
    size: (1.5, 3.5),
    bright: false,
};
const UP: f32 = -std::f32::consts::FRAC_PI_2;

impl Effects {
    /// How fast the game should run just now: 0 during a hit stop, slower after big moments.
    pub fn pace(&mut self, dt: f32) -> f32 {
        if self.freeze > 0.0 {
            self.freeze -= dt;
            return 0.0;
        }
        self.slow = (self.slow - dt).max(0.0);
        if self.slow > 0.0 {
            0.3
        } else {
            1.0
        }
    }

    pub fn show(&mut self, event: Event) {
        let at = vec2(event.x, event.y);
        let ahead = if event.dir < 0.0 { std::f32::consts::PI } else { 0.0 };
        let dust = Burst { color: DUST, speed: 60.0, fall: -20.0, size: (2.0, 4.5), ..ROUND };
        let blood =
            Burst { count: 12, color: BLOOD, speed: 210.0, fall: 620.0, angle: (ahead, 0.9), ..ROUND };
        let metal = Burst { count: 12, color: STEEL, speed: 320.0, fall: 300.0, bright: true, ..ROUND };
        match event.kind {
            Kind::Step => self.burst(at, Burst { count: 2, speed: 30.0, size: (1.5, 3.0), ..dust }),
            Kind::Jump => {
                self.burst(at, dust);
                self.stretch = vec2(0.82, 1.2);
            }
            Kind::WallJump => {
                self.burst(at - vec2(event.dir * 14.0, 20.0), dust);
                self.stretch = vec2(0.82, 1.2);
            }
            Kind::SecondJump => {
                self.ring(at, 26.0, CREAM);
                self.somersault = 1.0;
            }
            Kind::Land => {
                self.burst(at, Burst { count: 10, angle: (0.0, 0.3), speed: 90.0, ..dust });
                self.burst(at, Burst { count: 10, angle: (std::f32::consts::PI, 0.3), speed: 90.0, ..dust });
                self.stretch = vec2(1.22, 0.8);
            }
            Kind::Dash => {
                self.burst(
                    at,
                    Burst { count: 10, angle: (ahead + std::f32::consts::PI, 0.4), speed: 140.0, ..dust },
                );
                self.stretch = vec2(1.25, 0.86);
            }
            Kind::Special => {
                self.ring(at - vec2(0.0, 28.0), 70.0, JADE);
                self.flash = Color { a: 0.25, ..JADE };
                self.shake = 4.0;
            }
            Kind::Hit => {
                self.burst(at, blood);
                self.burst(at, Burst { count: 5, angle: (ahead, 0.6), ..metal });
                self.hit(0.045, 2.0);
            }
            Kind::HeavyHit => {
                self.burst(at, Burst { count: 20, speed: 280.0, ..blood });
                self.burst(at, Burst { angle: (ahead, 0.8), ..metal });
                self.ring(at, 34.0, CREAM);
                self.hit(0.09, 5.0);
            }
            Kind::Slain => {
                self.burst(at, Burst { count: 32, speed: 300.0, ..blood });
                self.ring(at, 44.0, RED);
                self.hit(0.1, 6.0);
            }
            Kind::CrowDown => {
                let feathers =
                    Burst { count: 16, color: FEATHER, speed: 130.0, fall: 60.0, size: (2.0, 4.0), ..ROUND };
                self.burst(at, feathers);
                self.hit(0.05, 3.0);
            }
            Kind::BossDown => {
                self.burst(at, Burst { count: 70, speed: 380.0, angle: ROUND.angle, ..blood });
                self.burst(at, Burst { count: 40, color: GOLD, speed: 420.0, ..metal });
                self.ring(at, 160.0, GOLD);
                self.flash = Color { a: 0.4, ..WHITE };
                self.slow = 2.0;
                self.hit(0.25, 12.0);
            }
            Kind::Enraged => {
                self.ring(at, 120.0, RED);
                self.flash = Color { a: 0.35, ..RED };
                self.slow = 0.5;
                self.shake = 9.0;
            }
            Kind::BossWakes => {
                self.flash = Color { a: 0.3, ..RED };
                self.shake = 6.0;
            }
            Kind::Howl => {
                self.ring(at, 90.0, CREAM);
                self.shake = 5.0;
            }
            Kind::Warn => self.ring(at + vec2(0.0, 16.0), 30.0, RED),
            Kind::Alert | Kind::Growl => self.label(at - vec2(0.0, 26.0), "!", GOLD, 26.0),
            Kind::Slam => {
                for side in [0.0, std::f32::consts::PI] {
                    self.burst(at, Burst { count: 18, angle: (side, 0.5), speed: 220.0, ..dust });
                }
                self.burst(
                    at,
                    Burst {
                        count: 14,
                        color: STONE,
                        speed: 260.0,
                        fall: 700.0,
                        angle: (UP, 0.9),
                        size: (3.0, 6.0),
                        ..ROUND
                    },
                );
                self.hit(0.05, 9.0);
            }
            Kind::RockLand => {
                self.burst(at, Burst { count: 8, angle: (UP, 1.2), ..dust });
                self.shake = self.shake.max(2.0);
            }
            Kind::Blocked => {
                self.burst(at, metal);
                self.hit(0.04, 2.0);
            }
            Kind::Parry => {
                self.burst(at, Burst { count: 26, color: GOLD, speed: 420.0, ..metal });
                self.ring(at, 60.0, GOLD);
                self.label(at - vec2(0.0, 30.0), "PARRY", GOLD, 24.0);
                self.flash = Color { a: 0.35, ..WHITE };
                self.slow = 0.28;
                self.hit(0.1, 5.0);
            }
            Kind::Hurt | Kind::Dead => {
                self.burst(at, Burst { count: 18, angle: ROUND.angle, ..blood });
                self.flash = Color { a: 0.3, ..RED };
                self.hurt = 1.0;
                let last = event.kind == Kind::Dead;
                self.slow = if last { 1.2 } else { 0.0 };
                self.hit(if last { 0.2 } else { 0.08 }, if last { 10.0 } else { 7.0 });
            }
            Kind::Coin => {
                self.burst(at, Burst { color: GOLD, bright: true, ..ROUND });
                self.label(at - vec2(0.0, 12.0), "+100", GOLD, 17.0);
            }
            Kind::Heart => {
                self.burst(at, Burst { count: 14, color: RED, fall: -90.0, ..ROUND });
                self.label(at - vec2(0.0, 12.0), "+2", RED, 20.0);
            }
            Kind::Fuel | Kind::LampLit => {
                let flames =
                    Burst { count: 24, color: FIRE, speed: 150.0, fall: -130.0, bright: true, ..ROUND };
                self.burst(at, flames);
                self.ring(at, 60.0, FIRE);
            }
            Kind::LampOut => {
                self.burst(at, Burst { count: 14, speed: 40.0, fall: -60.0, ..dust });
                self.ring(at, 50.0, Color::new(0.45, 0.35, 0.9, 1.0));
            }
            Kind::PlankShows => self.burst(at, Burst { count: 5, color: FIRE, bright: true, ..dust }),
            Kind::Swallowed => {
                self.burst(at, Burst { color: FEATHER, ..ROUND });
                self.label(at - vec2(0.0, 30.0), "Too dark", STEEL, 20.0);
            }
            Kind::Caught => {
                self.burst(at, Burst { count: 30, color: FIRE, speed: 380.0, ..metal });
                self.ring(at, 80.0, FIRE);
                self.label(at - vec2(0.0, 44.0), "CAUGHT", GOLD, 26.0);
                self.slow = 0.3;
                self.hit(0.1, 7.0);
            }
            Kind::Stars => self.label(at - vec2(0.0, 12.0), "+3 stars", STEEL, 18.0),
            Kind::Scroll => {
                self.burst(at, Burst { count: 30, color: GOLD, speed: 200.0, bright: true, ..ROUND });
                self.ring(at, 50.0, GOLD);
                self.label(at - vec2(0.0, 16.0), "Hidden scroll", GOLD, 22.0);
            }
            Kind::Shrine => {
                self.burst(
                    at,
                    Burst {
                        count: 26,
                        color: GOLD,
                        speed: 130.0,
                        fall: -120.0,
                        bright: true,
                        angle: (UP, 1.4),
                        ..ROUND
                    },
                );
                self.ring(at, 70.0, GOLD);
                self.label(at - vec2(0.0, 36.0), "Shrine lit", GOLD, 22.0);
            }
            Kind::Crumble | Kind::Smash => {
                let rubble =
                    Burst { count: 14, color: STONE, speed: 170.0, fall: 700.0, size: (2.5, 6.0), ..ROUND };
                self.burst(at, rubble);
                self.burst(at, dust);
                self.shake = self.shake.max(if event.kind == Kind::Smash { 4.0 } else { 1.0 });
            }
            Kind::SealOpens => {
                for lift in [-90.0, -45.0, 0.0, 45.0] {
                    let charms = Burst { count: 12, color: CREAM, speed: 190.0, fall: 160.0, ..ROUND };
                    self.burst(at + vec2(0.0, lift), charms);
                }
                self.ring(at, 110.0, RED);
                self.label(at - vec2(0.0, 50.0), "The seal opens", GOLD, 24.0);
                self.shake = self.shake.max(4.0);
            }
            Kind::Loose => self.burst(at, Burst { count: 6, angle: (-UP, 0.6), ..dust }),
            Kind::Bolt => {
                self.burst(at, Burst { count: 18, angle: (UP, 1.3), speed: 300.0, ..metal });
                self.flash = Color::new(0.85, 0.88, 1.0, self.flash.a.max(0.18));
                self.shake = self.shake.max(4.0);
            }
            Kind::Swing
            | Kind::Finisher
            | Kind::Throw
            | Kind::FoeSwipe
            | Kind::FoeSlash
            | Kind::Caw
            | Kind::Fell => {}
        }
    }

    fn hit(&mut self, freeze: f32, shake: f32) {
        self.freeze = self.freeze.max(freeze);
        self.shake = self.shake.max(shake);
        self.combo_pop = 1.0;
    }

    fn ring(&mut self, at: Vec2, size: f32, color: Color) {
        self.rings.push(Ring { at, life: 1.0, size, color });
    }

    fn label(&mut self, at: Vec2, text: &str, color: Color, size: f32) {
        self.labels.push(Label { at, text: text.into(), life: 1.0, color, size });
    }

    pub fn damage(&mut self, x: f32, y: f32, amount: i32) {
        let (color, size) = if amount > 1 { (GOLD, 18.0 + amount as f32 * 2.0) } else { (CREAM, 17.0) };
        self.label(vec2(x + gen_range(-10.0, 10.0), y), &amount.to_string(), color, size);
    }

    fn burst(&mut self, at: Vec2, b: Burst) {
        for _ in 0..b.count {
            let angle = b.angle.0 + gen_range(-b.angle.1, b.angle.1);
            self.sparks.push(Spark {
                at,
                speed: Vec2::from_angle(angle) * gen_range(0.25, 1.0) * b.speed,
                size: gen_range(b.size.0, b.size.1),
                color: b.color,
                life: 1.0,
                fade: gen_range(1.6, 3.2),
                fall: b.fall,
                bright: b.bright,
            });
        }
    }

    /// A slow glowing speck, for fires and lit shrines.
    pub fn ember(&mut self, at: Vec2, color: Color) {
        self.sparks.push(Spark {
            at,
            speed: vec2(gen_range(-12.0, 12.0), gen_range(-60.0, -25.0)),
            size: gen_range(1.0, 2.2),
            color,
            life: 1.0,
            fade: gen_range(0.6, 1.2),
            fall: -15.0,
            bright: true,
        });
    }

    /// The sword's flame gives off sparks, more of them the stronger it is.
    pub fn burn(&mut self, player: &Player, dt: f32) {
        let Some(flame) = player.flame.filter(|_| player.alive()) else { return };
        if gen_range(0.0, 1.0) < dt * (6.0 + flame * 0.3) {
            let along = gen_range(10.0, 34.0);
            let at = vec2(player.body.x + player.facing * along, player.body.y - 26.0 - along * 0.3);
            self.ember(at, FIRE);
        }
    }

    pub fn follow(&mut self, player: &Player, pose: (Pose, usize), dt: f32) {
        self.ghost_wait -= dt;
        let fast = player.dash.is_some() || player.special.is_some_and(|t| t > 0.16);
        if fast && self.ghost_wait <= 0.0 {
            self.ghost_wait = 0.028;
            let at = vec2(player.body.x, player.body.y);
            self.ghosts.push(Ghost { at, pose, facing: player.facing, life: 1.0 });
        }

        let neck = vec2(player.body.x - player.facing * 3.0, player.body.y - 43.0 * self.stretch.y);
        if self.scarf[0].0.distance(neck) > 90.0 {
            self.scarf = std::array::from_fn(|i| {
                let at = neck - vec2(player.facing * SCARF_LINK * i as f32, 0.0);
                (at, at)
            });
        }
        let time = get_time() as f32;
        for (i, (at, last)) in self.scarf.iter_mut().enumerate().skip(1) {
            let flutter = (time * 9.0 - i as f32 * 0.9).sin() * 160.0;
            let push = vec2(-player.facing * 420.0, 260.0 + flutter);
            let next = *at + (*at - *last) * 0.86 + push * dt * dt;
            *last = std::mem::replace(at, next);
        }
        self.scarf[0].0 = neck;
        for i in 1..SCARF {
            let (before, at) = (self.scarf[i - 1].0, self.scarf[i].0);
            self.scarf[i].0 = before + (at - before).clamp_length_max(SCARF_LINK);
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.shake = (self.shake - dt * 24.0).max(0.0);
        self.flash.a = (self.flash.a - dt * 1.8).max(0.0);
        self.hurt = (self.hurt - dt * 1.5).max(0.0);
        self.combo_pop = (self.combo_pop - dt * 5.0).max(0.0);
        self.somersault = (self.somersault - dt * 3.0).max(0.0);
        self.stretch += (Vec2::ONE - self.stretch) * (dt * 11.0).min(1.0);
        for s in &mut self.sparks {
            s.speed.y += s.fall * dt;
            s.speed *= 1.0 - (dt * 1.5).min(1.0);
            s.at += s.speed * dt;
            s.life -= dt * s.fade;
        }
        self.sparks.retain(|s| s.life > 0.0);
        self.rings.iter_mut().for_each(|r| r.life -= dt * 3.2);
        self.rings.retain(|r| r.life > 0.0);
        self.ghosts.iter_mut().for_each(|g| g.life -= dt * 4.0);
        self.ghosts.retain(|g| g.life > 0.0);
        for label in &mut self.labels {
            label.at.y -= 46.0 * dt * label.life;
            label.life -= dt * 1.3;
        }
        self.labels.retain(|l| l.life > 0.0);
    }

    /// Fires and lit shrines near the player give off sparks.
    pub fn smoulder(&mut self, world: &World, dt: f32) {
        let x = world.player.body.x;
        for (left, top, lit) in &world.shrines {
            if *lit && (left - x).abs() < 600.0 && gen_range(0.0, 1.0) < dt * 5.0 {
                self.ember(vec2(left + 16.0 + gen_range(-10.0, 10.0), top + 12.0), GOLD);
            }
        }
        if gen_range(0.0, 1.0) < dt * 24.0 {
            let col = ((x + gen_range(-500.0, 500.0)) / 32.0) as i32;
            for row in 0..world.level.rows {
                if world.level.tile(col, row) == b'f' {
                    let at = vec2(col as f32 * 32.0 + gen_range(4.0, 28.0), row as f32 * 32.0 + 12.0);
                    self.ember(at, Color::new(1.0, 0.55, 0.15, 1.0));
                }
            }
        }
    }

    pub fn shake(&self) -> Vec2 {
        vec2(gen_range(-1.0, 1.0), gen_range(-1.0, 1.0)) * self.shake
    }
}
