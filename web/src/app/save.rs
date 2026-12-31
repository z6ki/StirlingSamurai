//! Progress and settings, kept by the page as a short list of numbers.
use stirling_samurai::level::LEVELS;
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
    pub scrolls: u32,
}

pub const RANKS: [char; 4] = ['C', 'B', 'A', 'S'];

pub struct Save {
    /// Volumes from 0 to 10.
    pub music: u32,
    pub effects: u32,
    pub shake: bool,
    pub difficulty: Difficulty,
    pub unlocked: usize,
    pub records: [Option<Record>; LEVELS],
}

fn get(slot: u32) -> Option<u32> {
    Some(unsafe { save_get(slot) }).filter(|v| *v != u32::MAX)
}

fn set(slot: u32, value: u32) {
    unsafe { save_set(slot, value) }
}

impl Save {
    pub fn load() -> Self {
        let records = std::array::from_fn(|i| {
            let at = 10 + i as u32 * 4;
            Some(Record {
                score: get(at)?,
                rank: get(at + 1)?.min(3),
                time: get(at + 2)?,
                scrolls: get(at + 3)?.min(3),
            })
        });
        Self {
            music: get(0).unwrap_or(7).min(10),
            effects: get(1).unwrap_or(8).min(10),
            shake: get(2) != Some(0),
            difficulty: Difficulty::ALL[get(3).unwrap_or(1).min(2) as usize],
            unlocked: (get(4).unwrap_or(1) as usize).clamp(1, LEVELS),
            records,
        }
    }

    pub fn store(&self) {
        set(0, self.music);
        set(1, self.effects);
        set(2, self.shake as u32);
        set(3, self.difficulty as u32);
        set(4, self.unlocked as u32);
        for (i, record) in self.records.iter().enumerate() {
            if let Some(r) = record {
                let at = 10 + i as u32 * 4;
                for (k, value) in [r.score, r.rank, r.time, r.scrolls].into_iter().enumerate() {
                    set(at + k as u32, value);
                }
            }
        }
    }

    /// Keeps the best of each figure. Returns whether the score is a new best.
    pub fn finish(&mut self, world: &World) -> bool {
        let new = Record {
            score: world.final_score(),
            rank: RANKS.iter().position(|r| *r == world.rank()).unwrap_or(0) as u32,
            time: (world.time * 10.0) as u32,
            scrolls: world.scrolls_taken as u32,
        };
        let slot = &mut self.records[world.number - 1];
        let old = slot.unwrap_or(Record { time: u32::MAX, ..Default::default() });
        *slot = Some(Record {
            score: old.score.max(new.score),
            rank: old.rank.max(new.rank),
            time: old.time.min(new.time),
            scrolls: old.scrolls.max(new.scrolls),
        });
        self.unlocked = self.unlocked.max((world.number + 1).min(LEVELS));
        self.store();
        new.score > old.score
    }

    /// The first level not finished yet, or the last one.
    pub fn next_level(&self) -> usize {
        self.records.iter().position(Option::is_none).map_or(LEVELS, |i| i + 1).min(self.unlocked)
    }

    pub fn total(&self) -> u32 {
        self.records.iter().flatten().map(|r| r.score).sum()
    }
}
