//! Progress and settings, kept by the page as a short list of numbers.
//!
//! Slots 0 to 4 are settings and the furthest level, 5 is the version of this layout, 40 onwards
//! are the keys, and 100 onwards are the records of each difficulty.
use super::controls::Keys;
use stirling_samurai::level::{LEVELS, SCROLLS};
use stirling_samurai::world::{Difficulty, World};

extern "C" {
    /// `u32::MAX` when nothing was saved under this number.
    fn save_get(slot: u32) -> u32;
    fn save_set(slot: u32, value: u32);
}

#[derive(Clone, Copy, Default)]
pub struct Record {
    pub score: u32,
    /// Position in `RANKS`; higher is better.
    pub rank: u32,
    /// Tenths of a second.
    pub time: u32,
    /// One bit for each scroll.
    pub scrolls: u32,
}

pub const RANKS: [char; 4] = ['C', 'B', 'A', 'S'];
const VERSION: u32 = 2;

type Records = [Option<Record>; LEVELS];

pub struct Save {
    /// Volumes from 0 to 10.
    pub music: u32,
    pub effects: u32,
    pub shake: bool,
    pub difficulty: Difficulty,
    pub unlocked: usize,
    pub keys: Keys,
    /// One set for each difficulty.
    all: [Records; 3],
}

fn get(slot: u32) -> Option<u32> {
    Some(unsafe { save_get(slot) }).filter(|v| *v != u32::MAX)
}

fn set(slot: u32, value: u32) {
    unsafe { save_set(slot, value) }
}

fn slot(difficulty: usize, level: usize) -> u32 {
    100 + (difficulty * 100 + level * 4) as u32
}

fn record(at: u32) -> Option<Record> {
    let scrolls = get(at + 3)?.min((1 << SCROLLS) - 1);
    Some(Record { score: get(at)?, rank: get(at + 1)?.min(3), time: get(at + 2)?, scrolls })
}

impl Save {
    pub fn load() -> Self {
        let mut save = Self {
            music: get(0).unwrap_or(7).min(10),
            effects: get(1).unwrap_or(8).min(10),
            shake: get(2) != Some(0),
            difficulty: Difficulty::ALL[get(3).unwrap_or(1).min(2) as usize],
            unlocked: (get(4).unwrap_or(1) as usize).clamp(1, LEVELS),
            keys: Keys::load(|i| get(40 + i as u32)),
            all: std::array::from_fn(|d| std::array::from_fn(|level| record(slot(d, level)))),
        };
        if get(5).is_none() && get(4).is_some() {
            save.bring_over();
        }
        save
    }

    /// The first version had six levels, one set of records and only counted scrolls.
    fn bring_over(&mut self) {
        let records = &mut self.all[self.difficulty as usize];
        for (old, new) in [1, 2, 3, 4, 7, 9].into_iter().enumerate() {
            let at = 10 + old as u32 * 4;
            if let Some(found) = record(at) {
                records[new - 1] = Some(Record { scrolls: (1 << found.scrolls.min(3)) - 1, ..found });
            }
        }
        self.unlocked = match self.unlocked {
            6 if records[8].is_some() => 9,
            6 => 8,
            fewer => fewer,
        };
        self.store();
    }

    pub fn store(&self) {
        set(0, self.music);
        set(1, self.effects);
        set(2, self.shake as u32);
        set(3, self.difficulty as u32);
        set(4, self.unlocked as u32);
        set(5, VERSION);
        self.keys.store(|i, key| set(40 + i as u32, key));
        for (d, records) in self.all.iter().enumerate() {
            for (level, record) in records.iter().enumerate() {
                if let Some(r) = record {
                    for (k, value) in [r.score, r.rank, r.time, r.scrolls].into_iter().enumerate() {
                        set(slot(d, level) + k as u32, value);
                    }
                }
            }
        }
    }

    /// Records at the chosen difficulty.
    pub fn records(&self) -> &Records {
        &self.all[self.difficulty as usize]
    }

    /// Keeps the best of each figure. Returns whether the score is a new best.
    pub fn finish(&mut self, world: &World) -> bool {
        let new = Record {
            score: world.final_score(),
            rank: RANKS.iter().position(|r| *r == world.rank()).unwrap_or(0) as u32,
            time: (world.time * 10.0) as u32,
            scrolls: world.scrolls_taken,
        };
        if world.number > LEVELS {
            return false;
        }
        // The setting may have changed since the level began.
        let slot = &mut self.all[world.difficulty as usize][world.number - 1];
        let old = slot.unwrap_or(Record { time: u32::MAX, ..Default::default() });
        *slot = Some(Record {
            score: old.score.max(new.score),
            rank: old.rank.max(new.rank),
            time: old.time.min(new.time),
            scrolls: old.scrolls | new.scrolls,
        });
        self.unlocked = self.unlocked.max((world.number + 1).min(LEVELS));
        self.store();
        new.score > old.score
    }

    /// The first level not finished yet, or the last one.
    pub fn next_level(&self) -> usize {
        self.records().iter().position(Option::is_none).map_or(LEVELS, |i| i + 1).min(self.unlocked)
    }

    pub fn total(&self) -> u32 {
        self.records().iter().flatten().map(|r| r.score).sum()
    }

    /// Scrolls of a level found at any difficulty, one bit each.
    pub fn scrolls(&self, level: usize) -> u32 {
        self.all.iter().filter_map(|records| records[level]).fold(0, |all, r| all | r.scrolls)
    }

    pub fn scrolls_found(&self) -> u32 {
        (0..LEVELS).map(|level| self.scrolls(level).count_ones()).sum()
    }
}
