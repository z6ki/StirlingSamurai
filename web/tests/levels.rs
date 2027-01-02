//! Searches real play for proof that every level works.
use std::collections::{HashMap, HashSet, VecDeque};
use stirling_samurai::level::{Level, FLAME, LEVELS};
use stirling_samurai::world::*;

fn side(dir: i32) -> Input {
    Input { left: dir < 0, right: dir > 0, ..Input::default() }
}

/// Every way of moving worth trying from a standing position.
fn moves() -> Vec<Vec<(f32, Input)>> {
    let mut all = vec![vec![(0.6, Input::default())]];
    for dir in [-1, 1] {
        let run = side(dir);
        let hold = Input { jump: true, ..run };
        let leap = Input { jump_pressed: true, ..hold };
        let dash = Input { dash_pressed: true, ..hold };
        all.push(vec![(0.12, run)]);
        all.push(vec![(0.12, run), (1.4, Input::default())]);
        all.push(vec![(0.12, Input { attack_pressed: true, ..run }), (0.4, Input::default())]);
        all.push(vec![(0.1, leap), (1.6, run)]);
        all.push(vec![(0.4, leap), (1.6, run)]);
        for wait in [0.2, 0.36, 0.55] {
            all.push(vec![(wait, leap), (0.4, leap), (1.6, run)]);
            all.push(vec![(wait, leap), (0.35, leap), (0.3, dash), (1.6, run)]);
            all.push(vec![(wait, leap), (0.4, leap), (1.6, side(-dir))]);
        }
        // Climb by kicking off a wall and coming back to it.
        let mut climb = vec![(0.4, leap)];
        for i in 0..8 {
            let to = side(if i % 2 == 0 { -dir } else { dir });
            climb.push((0.42, Input { jump: true, jump_pressed: true, ..to }));
        }
        all.push(climb);
        all.push(vec![
            (0.45, leap),
            (0.3, Input { jump_pressed: true, ..hold }),
            (0.3, Input { jump_pressed: true, ..hold }),
            (0.3, Input { jump_pressed: true, ..hold }),
            (1.0, run),
        ]);
    }
    all
}

#[test]
fn everything_can_be_reached_without_being_hurt() {
    let mut problems = Vec::new();
    let only = std::env::var("LEVEL").ok().and_then(|n| n.parse::<usize>().ok());
    for number in (1..=LEVELS).filter(|n| only.is_none_or(|o| o == *n)) {
        let mut start = World::new(number, Difficulty::Samurai);
        start.foes.clear();
        start.boss_down = true;
        let arena_wall = start.arena.map(|a| (a.1 / 32.0) as i32);
        for (col, row) in Level::load(number).find(b'#') {
            if Some(col) == arena_wall && row < 13 {
                start.level.clear(col, row);
            }
        }
        start.arena = None;
        let wanted: HashSet<(char, i32, i32)> = pickups(&start);
        let mut found = HashSet::new();
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([start]);
        let mut finished = false;
        let moves = moves();
        while let Some(from) = queue.pop_front() {
            for steps in &moves {
                let mut world = from.clone();
                let health = world.player.health;
                let mut air = 0.0;
                'play: for (time, input) in steps {
                    let mut input = *input;
                    for _ in 0..(time / STEP) as usize {
                        world.step(input);
                        input = input.held();
                        let landed = world.player.body.grounded && air > 0.15;
                        air = if world.player.body.grounded { 0.0 } else { air + STEP };
                        if landed || world.player.health < health {
                            break 'play;
                        }
                    }
                }
                world.events.clear();
                found.extend(wanted.difference(&pickups(&world)).copied());
                finished |= world.finished;
                let b = world.player.body;
                // Waiting for a moving platform, or having opened a wall, makes a place new again.
                let moving = world.platforms.iter().any(|p| p.w > 40.0 && (p.x - b.x).abs() < 420.0);
                let phase = if moving { (world.time * 1.3) as i32 % 9 } else { 0 };
                let near = |x: f32| (x - b.x).abs() < 200.0;
                let stormy = world.bolts.iter().any(|s| near(s.x)) || world.spikes.iter().any(|s| near(s.x));
                let phase = if stormy { phase * 6 + (world.time * 2.0) as i32 % 6 } else { phase };
                let closed = world.level.find(b'%').len();
                let key = ((b.x / 24.0) as i32, (b.y / 16.0) as i32, phase, closed);
                if b.grounded && world.player.health == health && !world.finished && seen.insert(key) {
                    queue.push_back(world);
                }
            }
        }
        let missing: Vec<_> = wanted.difference(&found).collect();
        if !finished || !missing.is_empty() {
            problems.push(format!("level {number}: gate {finished}, missing {missing:?}"));
        }
        let scrolls = wanted.iter().filter(|w| w.0 == 'S').count();
        assert_eq!(scrolls, 3, "scrolls in level {number}");
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

fn pickups(world: &World) -> HashSet<(char, i32, i32)> {
    let at = |c: char, x: f32, y: f32| (c, (x / 32.0) as i32, (y / 32.0) as i32);
    let coins = world.coins.iter().map(|p| at('g', p.0, p.1));
    let scrolls = world.scrolls.iter().map(|p| at('S', p.0, p.1));
    let shrines = world.shrines.iter().filter(|s| !s.2).map(|s| at('C', s.0, s.1));
    coins.chain(scrolls).chain(shrines).collect()
}

/// Walking distance to the gate through open tiles, so the search knows which way is forward.
fn distances(level: &Level) -> HashMap<(i32, i32), i32> {
    let gate = level.find(b'G')[0];
    let mut far = HashMap::from([(gate, 0)]);
    let mut queue = VecDeque::from([gate]);
    while let Some((col, row)) = queue.pop_front() {
        let d = far[&(col, row)];
        for next in [(col - 1, row), (col + 1, row), (col, row - 1), (col, row + 1)] {
            let inside = (0..level.cols).contains(&next.0) && (0..level.rows).contains(&next.1);
            let wall = level.tile(next.0, next.1) == b'#' && level.arena_gap(next.0);
            if inside && !wall && !far.contains_key(&next) {
                far.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }
    far
}

trait ArenaGap {
    fn arena_gap(&self, col: i32) -> bool;
}

impl ArenaGap for Level {
    /// False in the column of the wall that falls with the boss.
    fn arena_gap(&self, col: i32) -> bool {
        self.find(b'Z').first().is_none_or(|z| z.0 != col)
    }
}

/// Plays with enemies on, always keeping the most promising positions.
fn win(number: usize, difficulty: Difficulty) -> (World, Vec<Input>) {
    const TURN: usize = 24;
    const KEEP: usize = 48;
    let start = World::new(number, difficulty);
    let far = distances(&start.level);
    let choices: Vec<Input> = {
        let mut all = vec![Input::default(), Input { block: true, ..Input::default() }];
        for dir in [-1, 1] {
            let run = side(dir);
            all.push(run);
            all.push(Input { attack_pressed: true, ..run });
            all.push(Input { dash_pressed: true, ..run });
            all.push(Input { jump: true, ..run });
            all.push(Input { jump: true, jump_pressed: true, ..run });
            all.push(Input { special_pressed: true, throw_pressed: number != FLAME, ..run });
            if number == FLAME {
                all.push(Input { throw_pressed: true, ..run });
            }
        }
        all
    };
    let worth = |w: &World| {
        let b = w.player.body;
        let place = ((b.x / 32.0) as i32, ((b.y - 2.0) / 32.0) as i32);
        let mut left = far.get(&place).copied().unwrap_or(500) as f32 * 32.0;
        // Inside a sealed stretch only its enemies matter.
        if let Some(seal) = w.seals.first() {
            left += 6000.0 * w.seals.len() as f32;
            if place.0 >= seal.from {
                let group = || w.foes.iter().filter(|f| seal.holds(f));
                let steps = |x: f32, y: f32| {
                    let place = ((x / 32.0) as i32, ((y - 2.0) / 32.0) as i32);
                    far.get(&place).copied().unwrap_or(500) as f32 * 32.0
                };
                let near =
                    |f: &Foe| (steps(f.body.x, f.body.y) - steps(b.x, b.y)).abs().max((f.body.x - b.x).abs());
                left = 6000.0 * w.seals.len() as f32 - if number == FLAME { 5500.0 } else { 2500.0 }
                    + (0..16).filter_map(|row| far.get(&(seal.from, row))).min().copied().unwrap_or(0) as f32
                        * 32.0
                    + w.lamps
                        .iter()
                        .filter(|l| !l.lit && (seal.from..seal.col).contains(&((l.x / 32.0) as i32)))
                        .map(|l| 500.0 + (l.x - b.x).abs() * 0.5)
                        .sum::<f32>()
                    + group().map(|f| f.health as f32 * 100.0).sum::<f32>()
                    + if seal.left > 0 { group().map(near).fold(900.0, f32::min) * 0.8 } else { 0.0 };
            }
        }
        if let Some(boss) = w.boss() {
            left += boss.health as f32 * 90.0;
            if w.boss_awake {
                left = 3000.0 + boss.health as f32 * 90.0 + ((boss.body.x - b.x).abs() - 60.0).max(0.0) * 1.2;
            } else {
                left += 6000.0;
            }
        }
        -left
            + w.player.flame.unwrap_or(0.0) * 4.0
            + match w.arena.filter(|_| w.boss_awake && number == FLAME) {
                // One burning lamp is enough to cut him by, and he puts them all out when enraged.
                Some((from, to)) => {
                    let gap = |l: &&Lamp| if l.lit { 0.0 } else { 300.0 + (l.x - b.x).abs() };
                    let inside = w.lamps.iter().filter(|l| l.x > from && l.x < to);
                    7000.0 - inside.map(|l| gap(&l)).fold(1500.0, f32::min)
                        + if w.boss().is_some_and(|f| f.enraged) { 2000.0 } else { 0.0 }
                }
                None => w.lamps.iter().filter(|l| l.lit).count() as f32 * 700.0,
            }
            + w.player.health as f32 * 70.0
            + w.slain as f32 * 60.0
            + w.player.focus * 0.3
            - if w.player.alive() { 0.0 } else { 1e6 }
    };
    let mut beam = vec![(start, Vec::<u8>::new())];
    for _ in 0..(300.0 / STEP) as usize / TURN {
        let mut next: Vec<(f32, World, usize, u8)> = Vec::new();
        for (from, (world, _)) in beam.iter().enumerate() {
            for (c, choice) in choices.iter().enumerate() {
                let mut world = world.clone();
                let mut input = *choice;
                for _ in 0..TURN {
                    world.step(input);
                    input = input.held();
                    if world.finished {
                        break;
                    }
                }
                world.events.clear();
                world.numbers.clear();
                if world.finished {
                    let mut path = beam[from].1.clone();
                    path.push(c as u8);
                    let inputs = path.iter().map(|&c| choices[c as usize]).collect();
                    return (world, inputs);
                }
                if world.player.alive() {
                    next.push((worth(&world), world, from, c as u8));
                }
            }
        }
        assert!(!next.is_empty(), "level {number}: every line of play ends in defeat");
        next.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut seen = HashSet::new();
        next.retain(|(_, w, ..)| {
            let b = w.player.body;
            let foes: i32 = w.foes.iter().map(|f| f.health).sum();
            seen.insert((
                (b.x / 12.0) as i32,
                (b.y / 12.0) as i32,
                (b.vy / 150.0) as i32,
                w.player.health,
                foes,
            ))
        });
        next.truncate(KEEP);
        beam = next
            .into_iter()
            .map(|(_, world, from, c)| {
                let mut path = beam[from].1.clone();
                path.push(c);
                (world, path)
            })
            .collect();
    }
    let best = &beam[0].0;
    let place = |b: &stirling_samurai::body::Body| (b.x / 32.0, b.y / 32.0);
    let near = |f: &&Foe| f.alive() && (f.body.x - best.player.body.x).abs() < 900.0;
    let foes: Vec<_> =
        best.foes.iter().filter(near).map(|f| (f.breed, f.health, place(&f.body), f.mood)).collect();
    panic!("level {number}: stuck at {:.1?} with {foes:.1?} near", place(&best.player.body));
}

#[test]
fn every_level_can_be_won_with_enemies_on() {
    let results: Vec<String> = std::thread::scope(|s| {
        let only = std::env::var("LEVEL").ok().and_then(|n| n.parse::<usize>().ok());
        let runs: Vec<_> = (1..=LEVELS)
            .chain([FLAME])
            .filter(move |n| only.is_none_or(|o| o == *n))
            .flat_map(|n| [(n, Difficulty::Samurai), (n, Difficulty::Master)])
            .map(|(n, d)| {
                s.spawn(move || {
                    let (w, inputs) = win(n, d);
                    if let (Ok(dir), Difficulty::Samurai) = (std::env::var("SAVE_REPLAYS"), d) {
                        let text: String = inputs
                            .iter()
                            .map(|i| {
                                let bits = [
                                    i.left,
                                    i.right,
                                    i.jump,
                                    i.block,
                                    i.jump_pressed,
                                    i.attack_pressed,
                                    i.throw_pressed,
                                    i.dash_pressed,
                                    i.special_pressed,
                                ];
                                let n: u32 = bits.iter().enumerate().map(|(b, on)| (*on as u32) << b).sum();
                                format!("{n} ")
                            })
                            .collect();
                        std::fs::write(format!("{dir}/{n}.txt"), text).expect("replay");
                    }
                    format!(
                        "level {n} {d:?}: {:.0}s, health {}, slain {}/{}, coins {}/{}",
                        w.time, w.player.health, w.slain, w.foes_total, w.coins_taken, w.coins_total
                    )
                })
            })
            .collect();
        runs.into_iter()
            .map(|r| r.join().unwrap_or_else(|e| format!("FAILED {:?}", e.downcast_ref::<String>())))
            .collect()
    });
    println!("{}", results.join("\n"));
    assert!(!results.iter().any(|r| r.starts_with("FAILED")), "{}", results.join("\n"));
}
