//! The flame the sword carries in one level. It stands in for hearts, stars and focus at once: hits
//! burn it away, sparks and the burning slash spend it, and it decides how far the player can see.
use crate::body::STEP;
use crate::foes::{Breed, Foe};
use crate::level::{tile_at, TILE};
use crate::world::{Kind, World};

pub const FULL_FLAME: f32 = 100.0;
pub const SPARK_COST: f32 = 8.0;
pub const SLASH_COST: f32 = 30.0;
/// How far a lamp shines.
pub const LAMP_LIGHT: f32 = 170.0;
/// Left alone, a dying flame recovers up to here, so that nobody is ever stuck without a spark.
const EMBERS: f32 = 20.0;
const EMBERS_AFTER: f32 = 4.0;
const EMBERS_SPEED: f32 = 4.0;
const LAMP_GAIN: f32 = 12.0;
const SLAIN_GAIN: f32 = 8.0;
pub(crate) const HEART_GAIN: f32 = 35.0;
/// Columns on either side of a lamp in which it brings planks out of the dark.
const PLANKS: i32 = 21;
/// How much faster enemies are where no light falls.
const DARK_HASTE: f32 = 1.3;

#[derive(Clone)]
pub struct Lamp {
    /// Middle of its light.
    pub x: f32,
    pub y: f32,
    pub lit: bool,
}

impl Lamp {
    pub(crate) fn at_tile(col: i32, row: i32) -> Self {
        Self { x: (col as f32 + 0.5) * TILE, y: row as f32 * TILE - 4.0, lit: false }
    }

    fn touches(&self, left: f32, top: f32, w: f32, h: f32) -> bool {
        left < self.x + 12.0 && left + w > self.x - 12.0 && top < self.y + 36.0 && top + h > self.y - 14.0
    }
}

/// How far the player sees with this much flame.
pub fn sight(flame: f32) -> f32 {
    75.0 + 2.1 * flame
}

impl World {
    pub fn by_lamp(&self, x: f32, y: f32) -> bool {
        self.lamps.iter().any(|l| l.lit && (l.x - x).hypot(l.y - y) < LAMP_LIGHT)
    }

    /// Whether any light falls on a foe. The Lamp Eater swallows the light the player carries.
    pub fn in_light(&self, foe: &Foe) -> bool {
        let (x, y) = (foe.body.x, foe.body.middle());
        let Some(flame) = self.player.flame else { return true };
        let carried = (self.player.body.x - x).hypot(self.player.body.middle() - y) < sight(flame);
        self.by_lamp(x, y) || carried && foe.breed != Breed::Eater
    }

    pub(crate) fn haste(&self, foe: &Foe) -> f32 {
        if self.in_light(foe) {
            1.0
        } else {
            DARK_HASTE
        }
    }

    pub(crate) fn gain_flame(&mut self, amount: f32) {
        if let Some(flame) = &mut self.player.flame {
            *flame = (*flame + amount).min(FULL_FLAME);
        }
    }

    pub(crate) fn flame_from_kill(&mut self) {
        self.gain_flame(SLAIN_GAIN);
    }

    pub(crate) fn step_flame(&mut self) {
        let p = &mut self.player;
        p.unhurt += STEP;
        let alive = p.alive();
        if let Some(flame) = p.flame.as_mut().filter(|f| alive && **f < EMBERS) {
            if p.unhurt > EMBERS_AFTER {
                *flame = (*flame + EMBERS_SPEED * STEP).min(EMBERS);
            }
        }
    }

    /// Lights whatever lamps a blow or spark touches. Returns whether there were any.
    pub(crate) fn kindle(&mut self, left: f32, top: f32, w: f32, h: f32) -> bool {
        let mut any = false;
        for i in 0..self.lamps.len() {
            let lamp = &mut self.lamps[i];
            if lamp.lit || !lamp.touches(left, top, w, h) {
                continue;
            }
            lamp.lit = true;
            any = true;
            let (x, y) = (lamp.x, lamp.y);
            self.gain_flame(LAMP_GAIN);
            self.emit(Kind::LampLit, x, y, 0.0);
            for (col, row) in self.level.find(b'i') {
                if (col - tile_at(x)).abs() <= PLANKS {
                    self.level.put(col, row, b'=');
                    self.emit(Kind::PlankShows, (col as f32 + 0.5) * TILE, row as f32 * TILE, 0.0);
                }
            }
        }
        any
    }

    /// Puts out the lamps between two places.
    pub(crate) fn snuff(&mut self, from: f32, to: f32) {
        for i in 0..self.lamps.len() {
            let lamp = &mut self.lamps[i];
            if lamp.lit && (from..=to).contains(&lamp.x) {
                lamp.lit = false;
                let (x, y) = (lamp.x, lamp.y);
                self.emit(Kind::LampOut, x, y, 0.0);
            }
        }
    }

    /// The burning lamp nearest to the Lamp Eater, inside his arena.
    pub(crate) fn bait(&self, x: f32) -> Option<f32> {
        let (left, right) = self.arena?;
        let lit = self.lamps.iter().filter(|l| l.lit && l.x > left && l.x < right).map(|l| l.x);
        lit.min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()))
    }
}
