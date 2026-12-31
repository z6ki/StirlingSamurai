//! Tile maps, read from the same `maps/*.txt` files as the Java version.

pub const TILE: f32 = 32.0;

pub struct Level {
    pub cols: i32,
    pub rows: i32,
    tiles: Vec<char>,
}

impl Level {
    pub fn load(number: usize) -> Self {
        Self::parse(match number {
            1 => include_str!("../../maps/map.txt"),
            _ => include_str!("../../maps/map_2.txt"),
        })
    }

    pub fn parse(text: &str) -> Self {
        let mut lines = text.lines();
        let mut size = lines
            .next()
            .expect("map header")
            .split_whitespace()
            .map(|n| n.parse::<i32>().expect("map size"));
        let (cols, rows) = (size.next().expect("cols"), size.next().expect("rows"));
        let tiles: Vec<char> = lines
            .skip_while(|l| !l.starts_with("#map"))
            .skip(1)
            .take(rows as usize)
            .flat_map(|l| l.trim_end().chars())
            .collect();
        assert_eq!(
            tiles.len(),
            (cols * rows) as usize,
            "map rows do not match its header"
        );
        Self { cols, rows, tiles }
    }

    pub fn width(&self) -> f32 {
        self.cols as f32 * TILE
    }

    pub fn height(&self) -> f32 {
        self.rows as f32 * TILE
    }

    /// Columns past either end repeat the edge column, so the ground carries on off screen.
    pub fn tile(&self, col: i32, row: i32) -> char {
        if !(0..self.rows).contains(&row) {
            return '.';
        }
        self.tiles[(row * self.cols + col.clamp(0, self.cols - 1)) as usize]
    }

    pub fn is_ground(&self, col: i32, row: i32) -> bool {
        matches!(self.tile(col, row), 'x' | 'y' | 'z')
    }

    /// Floating platforms can be jumped through from below; blocks resting on ground cannot.
    pub fn is_wall(&self, col: i32, row: i32) -> bool {
        self.is_ground(col, row) && (row == self.rows - 1 || self.is_ground(col, row + 1))
    }

    pub fn find(&self, wanted: char) -> Vec<(f32, f32)> {
        let mut found = Vec::new();
        for row in 0..self.rows {
            for col in 0..self.cols {
                if self.tile(col, row) == wanted {
                    found.push((col as f32 * TILE, row as f32 * TILE));
                }
            }
        }
        found
    }
}
