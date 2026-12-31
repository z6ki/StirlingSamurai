//! Tile maps. Each file holds chunks separated by `--`, joined left to right and lined up at the
//! bottom, so a chunk only needs as many rows as it uses.
//!
//! `#` stone, `=` platform, `%` cracked wall, `~` crumbling plank, `M` sliding and `V` rising
//! platform, `^` spikes, `f` fire, `O` rock launcher, `g` coin, `h` heart, `S` scroll, `C` shrine,
//! `P` start, `G` gate, `?` hint, `L` lantern, `A`..`Z` boss arena, and one letter per enemy.

pub const TILE: f32 = 32.0;
pub const ROWS: i32 = 16;
pub const LEVELS: usize = 6;

pub struct Info {
    pub name: &'static str,
    /// Seconds to beat for the top rank.
    pub par: f32,
    /// `{move}` and the like stand for whichever buttons the player is using.
    pub hints: &'static [&'static str],
    map: &'static str,
}

pub const INFO: [Info; LEVELS] = [
    Info {
        name: "Dusk Forest",
        par: 80.0,
        hints: &[
            "{move} to run. {jump} to jump",
            "Jump again in the air to go higher",
            "{attack} to attack. Three quick hits make a combo",
            "{dash} to dash. It carries you across gaps",
            "Planks crumble under your feet. Keep moving",
            "Cracked walls hide secrets. Strike them",
            "Time your jump onto the moving stone",
        ],
        map: include_str!("../levels/1.txt"),
    },
    Info {
        name: "Cloud Temple",
        par: 90.0,
        hints: &[
            "Crows dive at you. Strike them, or press {throw} to throw a star",
            "Hold {block} to block. Block at the last moment to parry",
        ],
        map: include_str!("../levels/2.txt"),
    },
    Info {
        name: "Moonlit Bamboo",
        par: 120.0,
        hints: &[
            "Fighting fills your focus. When it glows, press {special}",
            "A parry sends throwing stars back",
            "Red flashes cannot be blocked. Dash through them",
        ],
        map: include_str!("../levels/3.txt"),
    },
    Info {
        name: "Frozen Pass",
        par: 110.0,
        hints: &[
            "Rocks roll down from the peaks. Jump or dash",
            "Slide down a wall, then jump to kick away from it",
        ],
        map: include_str!("../levels/4.txt"),
    },
    Info { name: "Burning Castle", par: 120.0, hints: &[], map: include_str!("../levels/5.txt") },
    Info { name: "The Shogun", par: 110.0, hints: &[], map: include_str!("../levels/6.txt") },
];

#[derive(Clone)]
pub struct Level {
    pub cols: i32,
    pub rows: i32,
    tiles: Vec<u8>,
}

impl Level {
    pub fn load(number: usize) -> Self {
        Self::parse(INFO[number - 1].map)
    }

    pub fn parse(text: &str) -> Self {
        let mut rows = vec![Vec::new(); ROWS as usize];
        for chunk in text.split("--\n") {
            let lines: Vec<&[u8]> = chunk.lines().map(str::as_bytes).collect();
            let width = lines.iter().map(|l| l.len()).max().unwrap_or(0);
            let blank = ROWS as usize - lines.len();
            for (i, row) in rows.iter_mut().enumerate() {
                let line = if i < blank { &[][..] } else { lines[i - blank] };
                row.extend_from_slice(line);
                row.resize(row.len() + width - line.len(), b'.');
            }
        }
        Self { cols: rows[0].len() as i32, rows: ROWS, tiles: rows.concat() }
    }

    pub fn width(&self) -> f32 {
        self.cols as f32 * TILE
    }

    pub fn height(&self) -> f32 {
        self.rows as f32 * TILE
    }

    /// Columns past either end repeat the edge column, so the ground carries on off screen.
    pub fn tile(&self, col: i32, row: i32) -> u8 {
        if !(0..self.rows).contains(&row) {
            return b'.';
        }
        self.tiles[(row * self.cols + col.clamp(0, self.cols - 1)) as usize]
    }

    pub fn clear(&mut self, col: i32, row: i32) {
        self.tiles[(row * self.cols + col) as usize] = b'.';
    }

    pub fn is_solid(&self, col: i32, row: i32) -> bool {
        matches!(self.tile(col, row), b'#' | b'%')
    }

    /// Solid from above; platforms can be jumped through from below.
    pub fn is_floor(&self, col: i32, row: i32) -> bool {
        matches!(self.tile(col, row), b'#' | b'%' | b'=')
    }

    pub fn is_hazard(&self, col: i32, row: i32) -> bool {
        matches!(self.tile(col, row), b'f' | b'^')
    }

    /// Columns and rows of every tile of one kind, left to right.
    pub fn find(&self, wanted: u8) -> Vec<(i32, i32)> {
        let mut found = Vec::new();
        for col in 0..self.cols {
            for row in 0..self.rows {
                if self.tile(col, row) == wanted {
                    found.push((col, row));
                }
            }
        }
        found
    }
}

pub fn tile_at(v: f32) -> i32 {
    (v / TILE).floor() as i32
}
