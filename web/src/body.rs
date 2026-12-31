//! Movement and collision shared by everything that walks, rolls or rides.
use crate::level::{tile_at, Level, TILE};

pub const STEP: f32 = 1.0 / 120.0;
const RISE_GRAVITY: f32 = 1500.0;
const FALL_GRAVITY: f32 = 1900.0;
const MAX_FALL: f32 = 700.0;
const SLIDE_RANGE: f32 = 7.0 * TILE;
const LIFT_RANGE: f32 = 5.0 * TILE;
const CRUMBLE_AFTER: f32 = 0.45;
const CRUMBLE_BACK: f32 = 3.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Ride {
    Slide,
    Lift,
    Crumble,
}

#[derive(Clone, Copy)]
pub struct Platform {
    pub ride: Ride,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    home: (f32, f32),
    moved: (f32, f32),
    /// Seconds since a crumbling plank was stepped on.
    pub worn: Option<f32>,
}

impl Platform {
    pub fn new(ride: Ride, col: i32, row: i32) -> Self {
        let (x, y) = (col as f32 * TILE, row as f32 * TILE);
        let w = if ride == Ride::Crumble { TILE } else { 3.0 * TILE };
        Self { ride, x, y, w, home: (x, y), moved: (0.0, 0.0), worn: None }
    }

    pub fn holds(&self) -> bool {
        self.worn.is_none_or(|t| t < CRUMBLE_AFTER)
    }

    /// Returns true at the moment a plank gives way.
    pub fn step(&mut self, time: f32) -> bool {
        let swing = (1.0 - (time * 0.9).cos()) / 2.0;
        let (x, y) = match self.ride {
            Ride::Slide => (self.home.0 + swing * SLIDE_RANGE, self.home.1),
            Ride::Lift => (self.home.0, self.home.1 - swing * LIFT_RANGE),
            Ride::Crumble => self.home,
        };
        self.moved = (x - self.x, y - self.y);
        (self.x, self.y) = (x, y);
        let held = self.holds();
        self.worn = self.worn.map(|t| t + STEP).filter(|t| *t < CRUMBLE_BACK);
        held && !self.holds()
    }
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
    /// Side of the wall being pressed against, or 0.
    pub wall: f32,
    pub on: Option<usize>,
    /// 1 for normal weight, 0 to float.
    pub weight: f32,
}

impl Body {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, vx: 0.0, vy: 0.0, w, h, grounded: true, wall: 0.0, on: None, weight: 1.0 }
    }

    /// Standing on the bottom of a tile.
    pub fn at_tile(col: i32, row: i32, w: f32, h: f32) -> Self {
        Self::new((col as f32 + 0.5) * TILE, (row + 1) as f32 * TILE, w, h)
    }

    pub fn middle(&self) -> f32 {
        self.y - self.h / 2.0
    }

    pub fn step(&mut self, level: &Level, platforms: &[Platform]) {
        if let Some(p) = self.on.map(|i| &platforms[i]).filter(|p| p.holds()) {
            self.x += p.moved.0;
            self.y += p.moved.1;
        }
        let g = if self.vy < 0.0 { RISE_GRAVITY } else { FALL_GRAVITY };
        self.vy = (self.vy + g * self.weight * STEP).min(MAX_FALL);

        self.x += self.vx * STEP;
        self.wall = 0.0;
        if self.vx != 0.0 {
            let side = self.vx.signum();
            let col = tile_at(self.x + side * self.w / 2.0);
            if self.rows().any(|row| level.is_solid(col, row)) {
                let edge = if side > 0.0 { col } else { col + 1 } as f32 * TILE;
                self.x = edge - side * (self.w / 2.0 + 0.01);
                self.vx = 0.0;
                self.wall = side;
            }
        }

        let old_feet = self.y;
        self.y += self.vy * STEP;
        self.grounded = false;
        self.on = None;
        if self.vy >= 0.0 {
            self.land(level, platforms, old_feet);
        } else {
            let row = tile_at(self.y - self.h);
            if self.columns().any(|col| level.is_solid(col, row)) {
                self.y = (row + 1) as f32 * TILE + self.h;
                self.vy = 0.0;
            }
        }
    }

    fn land(&mut self, level: &Level, platforms: &[Platform], old_feet: f32) {
        let row = tile_at(self.y);
        let top = row as f32 * TILE;
        if old_feet <= top + 0.01 && self.columns().any(|col| level.is_floor(col, row)) {
            self.y = top;
            self.vy = 0.0;
            self.grounded = true;
            return;
        }
        let (left, right) = (self.x - self.w / 2.0, self.x + self.w / 2.0);
        let found = platforms.iter().position(|p| {
            p.holds()
                && right > p.x
                && left < p.x + p.w
                && old_feet <= p.y - p.moved.1.min(0.0) + 1.0
                && self.y >= p.y
        });
        if let Some(i) = found {
            self.y = platforms[i].y;
            self.vy = 0.0;
            self.grounded = true;
            self.on = Some(i);
        }
    }

    pub fn columns(&self) -> std::ops::RangeInclusive<i32> {
        tile_at(self.x - self.w / 2.0)..=tile_at(self.x + self.w / 2.0 - 0.01)
    }

    pub fn rows(&self) -> std::ops::RangeInclusive<i32> {
        tile_at(self.y - self.h)..=tile_at(self.y - 1.0)
    }

    pub fn touches(&self, left: f32, top: f32, w: f32, h: f32) -> bool {
        self.x + self.w / 2.0 > left
            && self.x - self.w / 2.0 < left + w
            && self.y > top
            && self.y - self.h < top + h
    }

    pub fn blocked(&self, level: &Level, dir: f32) -> bool {
        let col = tile_at(self.x + dir * (self.w / 2.0 + 14.0));
        self.rows().any(|row| level.is_solid(col, row))
    }

    /// Whether the next stride would end in a pit or a hazard.
    pub fn unsafe_ahead(&self, level: &Level, dir: f32) -> bool {
        let col = tile_at(self.x + dir * (self.w / 2.0 + 10.0));
        let feet = tile_at(self.y - 1.0);
        match (feet..level.rows).find(|&row| level.is_floor(col, row) || level.is_hazard(col, row)) {
            Some(row) => level.is_hazard(col, row),
            None => true,
        }
    }
}
