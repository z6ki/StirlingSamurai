use macroquad::prelude::*;
use macroquad::rand::gen_range;
use stirling_samurai::world::{Event, Kind};

pub struct Spark {
    pub at: Vec2,
    pub size: f32,
    pub color: Color,
    /// 1 when new, 0 when gone.
    pub life: f32,
    speed: Vec2,
    fall: f32,
}

#[derive(Default)]
pub struct Effects {
    pub sparks: Vec<Spark>,
    pub labels: Vec<(Vec2, &'static str, f32)>,
    shake: f32,
}

const GOLD: Color = Color::new(1.0, 0.82, 0.25, 1.0);
const BLOOD: Color = Color::new(0.78, 0.09, 0.12, 1.0);
const STEEL: Color = Color::new(0.85, 0.93, 1.0, 1.0);
const DUST: Color = Color::new(0.62, 0.66, 0.74, 1.0);

impl Effects {
    pub fn show(&mut self, event: Event) {
        let at = vec2(event.x, event.y);
        match event.kind {
            Kind::Jump => self.burst(at, 5, DUST, 50.0, 0.0),
            Kind::Land => self.burst(at, 7, DUST, 70.0, 0.0),
            Kind::WolfHit => self.burst(at, 12, BLOOD, 170.0, 500.0),
            Kind::WolfDead => {
                self.burst(at, 26, BLOOD, 230.0, 500.0);
                self.labels.push((at, "+250", 1.0));
                self.shake = 5.0;
            }
            Kind::Blocked => {
                self.burst(at, 14, STEEL, 220.0, 300.0);
                self.labels.push((at, "BLOCK", 1.0));
                self.shake = 2.0;
            }
            Kind::Hurt => {
                self.burst(at, 14, BLOOD, 180.0, 500.0);
                self.shake = 6.0;
            }
            Kind::Dead => {
                self.burst(at, 30, BLOOD, 240.0, 500.0);
                self.shake = 9.0;
            }
            Kind::Coin => {
                self.burst(at, 8, GOLD, 110.0, 150.0);
                self.labels.push((at, "+100", 1.0));
            }
            Kind::Heart => self.burst(at, 12, Color::new(1.0, 0.35, 0.4, 1.0), 110.0, -80.0),
            Kind::Swing | Kind::Growl => {}
        }
    }

    fn burst(&mut self, at: Vec2, count: usize, color: Color, speed: f32, fall: f32) {
        for _ in 0..count {
            let angle = gen_range(0.0, std::f32::consts::TAU);
            self.sparks.push(Spark {
                at,
                size: gen_range(1.5, 3.5),
                color,
                life: gen_range(0.6, 1.0),
                speed: Vec2::from_angle(angle) * gen_range(0.3, 1.0) * speed,
                fall,
            });
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.shake = (self.shake - dt * 22.0).max(0.0);
        for s in &mut self.sparks {
            s.speed.y += s.fall * dt;
            s.at += s.speed * dt;
            s.life -= dt * 2.0;
        }
        self.sparks.retain(|s| s.life > 0.0);
        for (at, _, life) in &mut self.labels {
            at.y -= 40.0 * dt;
            *life -= dt * 1.4;
        }
        self.labels.retain(|l| l.2 > 0.0);
    }

    pub fn shake(&self) -> Vec2 {
        vec2(gen_range(-1.0, 1.0), gen_range(-1.0, 1.0)) * self.shake
    }
}
