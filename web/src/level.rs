//! Tile maps. Each file holds chunks separated by `--`, joined left to right and lined up at the
//! bottom, so a chunk only needs as many rows as it uses.
//!
//! `#` stone, `=` platform, `%` cracked wall, `~` crumbling plank, `M` sliding and `V` rising
//! platform, `^` spikes, `f` fire, `O` rock launcher, `v` stalactite, `!` lightning, `g` coin,
//! `h` heart, `S` scroll, `C` shrine, `P` start, `G` gate, `?` hint, `L` lantern, `l` a lamp to light,
//! `i` a plank that is only there once a lamp near it burns, `A`..`Z` boss arena, and one letter per enemy. `|` is a seal that opens once every enemy back to `<` is beaten.

pub const TILE: f32 = 32.0;
pub const ROWS: i32 = 16;
pub const LEVELS: usize = 9;
/// A level of its own, outside the story, where the sword carries a flame. See `flame.rs`.
pub const FLAME: usize = LEVELS + 1;
pub const SCROLLS: usize = 3;

pub struct Info {
    pub name: &'static str,
    /// Seconds to beat for the top rank.
    pub par: f32,
    /// Told before the level starts.
    pub story: [&'static str; 2],
    /// Pages of Kage's diary, in the order the scrolls lie in the level.
    pub scrolls: [&'static str; SCROLLS],
    /// `{move}` and the like stand for whichever buttons the player is using.
    pub hints: &'static [&'static str],
    map: &'static str,
}

pub const INFO: [Info; FLAME] = [
    Info {
        name: "Dusk Forest",
        par: 60.0,
        story: ["The shrine at the edge of the wood has gone dark.", "Wolves walk where travellers used to."],
        scrolls: [
            "I was twelve when I lit my first shrine. The whole village sang.",
            "My teacher says the flame does not belong to us. We only carry it.",
            "A new pupil came today. Stubborn, and quick with a blade. I like this one.",
        ],
        hints: &[
            "{move} to run. {jump} to jump",
            "Jump again in the air to go higher",
            "{attack} to attack. Three quick hits make a combo",
            "Red seals open when the enemies before them fall",
            "{dash} to dash. It carries you across gaps",
            "Planks crumble under your feet. Keep moving",
            "Cracked walls hide secrets. Strike them",
            "Time your jump onto the moving stone",
        ],
        map: include_str!("../levels/1.txt"),
    },
    Info {
        name: "Cloud Temple",
        par: 70.0,
        story: ["The monks who kept the flame are gone.", "Only their crows stayed, and they are hungry."],
        scrolls: [
            "The monks made me Keeper of the Flame. My hands shook, but the light held.",
            "Fever in the valley. I lit every lamp we had. It did not help.",
            "My daughter Yuki is ill. The monks tell me to pray. I am tired of praying.",
        ],
        hints: &[
            "Crows dive at you. Strike them, or press {throw} to throw a star",
            "Hold {block} to block. Block at the last moment to parry",
        ],
        map: include_str!("../levels/2.txt"),
    },
    Info {
        name: "Moonlit Bamboo",
        par: 105.0,
        story: [
            "Something large hunts under the bamboo.",
            "The villagers call her Okami, and they do not go out at night.",
        ],
        scrolls: [
            "Yuki died before the snow melted. All nine shrines were burning that night.",
            "What is a flame worth, if it cannot keep one child warm?",
            "Okami guarded this grove long before me. I put out her shrine, and she forgot her own name.",
        ],
        hints: &[
            "Fighting fills your focus. When it glows, press {special}",
            "A parry sends throwing stars back",
            "Red flashes cannot be blocked. Dash through them",
        ],
        map: include_str!("../levels/3.txt"),
    },
    Info {
        name: "Frozen Pass",
        par: 80.0,
        story: ["The road climbs into the snow.", "Kage's soldiers roll stones on anyone who follows."],
        scrolls: [
            "In the dark I hear her voice. In the light I hear nothing.",
            "Each shrine I put out makes the voice clearer. Four are left.",
            "My old pupil is following me. I have ordered the pass closed.",
        ],
        hints: &[
            "Rocks roll down from the peaks. Jump or dash",
            "Slide down a wall, then jump to kick away from it",
        ],
        map: include_str!("../levels/4.txt"),
    },
    Info {
        name: "Echoing Caves",
        par: 70.0,
        story: ["The pass is blocked. The only way on is under the mountain.", "Do not trust the roof."],
        scrolls: [
            "The miners left when their lamps went out. I did not tell them it was me.",
            "Down here her voice comes from every side. Some of the words are wrong.",
            "She never called me Shogun. Why does she call me that now?",
        ],
        hints: &[
            "Loose stone falls when you pass under it. Do not stop",
            "Spears reach far. Block, or dash past the point",
        ],
        map: include_str!("../levels/5.txt"),
    },
    Info {
        name: "Rainy Harbour",
        par: 80.0,
        story: [
            "Kage's ships burn oil taken from the shrines.",
            "Goro holds the harbour gate, and nobody has passed him.",
        ],
        scrolls: [
            "Goro was a kind man. I told him the dark would make him strong. It did.",
            "The fishermen hide their lamps from me now. They used to wave.",
            "I dreamed that Yuki stood on the pier and did not know my face.",
        ],
        hints: &["Goro's guard is solid from the front. Parry him, or dash behind him"],
        map: include_str!("../levels/6.txt"),
    },
    Info {
        name: "Burning Castle",
        par: 60.0,
        story: [
            "The castle town is on fire, and no one is left to put it out.",
            "Its lord watches from above.",
        ],
        scrolls: [
            "I did not order the fire. The voice did, with my mouth.",
            "Soldiers bow to me. I cannot see their eyes any more.",
            "If my pupil comes, let the gate be weak. Do not write that I said so.",
        ],
        hints: &[],
        map: include_str!("../levels/7.txt"),
    },
    Info {
        name: "Thunder Roofs",
        par: 80.0,
        story: [
            "Over the walls, across the roofs, into the storm.",
            "One shrine still burns, in Kage's own courtyard.",
        ],
        scrolls: [
            "The last flame is outside my window. I have tried to put it out nine times.",
            "It is not her voice. It never was. I think I have always known.",
            "I cannot stop my own hand. But I taught someone who can.",
        ],
        hints: &["The roof glows before lightning strikes. Wait, then go"],
        map: include_str!("../levels/8.txt"),
    },
    Info {
        name: "The Shogun",
        par: 60.0,
        story: [
            "Your teacher is waiting beside the last flame.",
            "He once told you that it does not belong to anyone.",
        ],
        scrolls: [
            "Stubborn, and quick with a blade. I was right about that one.",
            "Tell them about the singing, that first night. Not about the rest.",
            "The flame does not belong to us. Carry it well.",
        ],
        hints: &[],
        map: include_str!("../levels/9.txt"),
    },
    Info {
        name: "The Last Flame",
        par: 150.0,
        story: [
            "Every lamp on this road has been eaten.",
            "Your sword carries the last flame. It is your light, your weapon and your life.",
        ],
        scrolls: [
            "In the dark my blade went through him like smoke. By a lamp, he bled.",
            "He cannot leave a light alone. Wait beside one, and cut him while he eats.",
            "If you can read this, the lamps are burning again. Carry the flame on.",
        ],
        hints: &[
            "The bar is your flame. Hits burn it away. Fighting wins it back",
            "Strike a lamp with {attack} to light it",
            "{throw} throws a spark. Light the lamp across the gap",
            "Enemies are faster where it is dark. Fight them in the light",
            "{special} is a burning slash. It costs a third of your flame",
            "Steel cannot cut him in the dark. Light a lamp, and he will come to eat it",
        ],
        map: include_str!("../levels/flame.txt"),
    },
];

pub const OPENING: [&str; 5] = [
    "Nine shrines keep the dark away from this land.",
    "Kage kept their flames for thirty years, and taught you how to carry one.",
    "This winter he began to put them out.",
    "He calls himself Shogun now, and the things in the dark obey him.",
    "Take your sword. Light the shrines again. Find your teacher.",
];

pub const ENDING: [&str; 3] = [
    "Kage lowers his sword and looks at the flame, as if for the first time.",
    "\"You carried it,\" he says. Then the dark lets go of him.",
    "One by one, across the land, nine lights come back.",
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
        let mut level = Self { cols: rows[0].len() as i32, rows: ROWS, tiles: rows.concat() };
        // A seal reaches from the ground to the sky, whatever else is in its column.
        for (col, row) in level.find(b'|') {
            for above in (0..row).rev().take_while(|&r| level.tile(col, r) != b'#').collect::<Vec<_>>() {
                level.tiles[(above * level.cols + col) as usize] = b'|';
            }
        }
        level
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
            // Nothing jumps over a seal.
            let sealed = row < 0 && self.tile(col, 0) == b'|';
            return if sealed { b'|' } else { b'.' };
        }
        self.tiles[(row * self.cols + col.clamp(0, self.cols - 1)) as usize]
    }

    pub fn clear(&mut self, col: i32, row: i32) {
        self.put(col, row, b'.');
    }

    pub(crate) fn put(&mut self, col: i32, row: i32, tile: u8) {
        self.tiles[(row * self.cols + col) as usize] = tile;
    }

    pub fn is_solid(&self, col: i32, row: i32) -> bool {
        matches!(self.tile(col, row), b'#' | b'%' | b'|')
    }

    /// Solid from above; platforms can be jumped through from below.
    pub fn is_floor(&self, col: i32, row: i32) -> bool {
        matches!(self.tile(col, row), b'#' | b'%' | b'|' | b'=')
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
