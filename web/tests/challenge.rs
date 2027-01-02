//! Simple scripted players, to keep the game from being too easy.
use stirling_samurai::level::{FLAME, LEVELS};
use stirling_samurai::world::*;

/// Holds right, jumps at whatever is in the way and swings now and then.
fn careless(world: &World, step: u32) -> Input {
    let b = world.player.body;
    let level = &world.level;
    let ahead = ((b.x + 40.0) / 32.0) as i32;
    let row = ((b.y - 4.0) / 32.0) as i32;
    let gap = !(row..16).any(|r| level.is_floor(ahead, r)) || level.is_hazard(ahead, row);
    let wall = level.is_solid(ahead, row);
    let jump = (gap || wall) && step % 40 < 30;
    Input {
        right: true,
        jump,
        jump_pressed: jump && step.is_multiple_of(40),
        dash_pressed: step.is_multiple_of(700),
        attack_pressed: step.is_multiple_of(90),
        ..Input::default()
    }
}

#[test]
fn nobody_runs_past_the_enemies() {
    for number in (1..=LEVELS).chain([FLAME]) {
        let mut world = World::new(number, Difficulty::Samurai);
        let sealed: usize = world.foes.iter().filter(|f| world.seals.iter().any(|s| s.holds(f))).count();
        assert!(
            sealed * 2 >= world.foes_total,
            "level {number}: only {sealed} of {} guard a seal",
            world.foes_total
        );
        for step in 0..(120.0 / STEP) as u32 {
            world.step(careless(&world, step));
            world.player.health = 7;
            world.player.flame = world.player.flame.map(|_| 50.0);
            world.events.clear();
            let first = world.seals.first();
            assert!(
                first.is_none_or(|s| world.player.body.x < s.col as f32 * 32.0),
                "level {number}: got past at {:?} {:?}",
                (world.player.body.x / 32.0, world.player.body.y / 32.0),
                first.map(|s| (s.col, s.from, s.left))
            );
            if world.finished {
                break;
            }
        }
    }
}

/// Blocks at the last moment, dashes from red attacks and otherwise hits. Returns seconds taken.
fn duel(number: usize, delay: f32) -> (f32, i32) {
    let mut world = World::new(number, Difficulty::Samurai);
    world.foes.retain(|f| f.breed.is_boss());
    let (left, _) = world.arena.expect("arena");
    world.player.body.x = left + 100.0;
    world.player.body.y = world.foes[0].body.y;
    let (start, mut hearts) = (world.time, 0);
    for step in 0..(240.0 / STEP) as u32 {
        let me = world.player.body;
        let Some(boss) = world.boss() else { return (world.time - start, hearts) };
        let threat = world.foes.iter().find_map(|f| match f.mood {
            Mood::Windup(a) if f.t > delay && (f.body.x - me.x).abs() < 220.0 => {
                Some((a.timing().heavy, f.body.x))
            }
            Mood::Strike(a) if (f.body.x - me.x).abs() < 220.0 => Some((a.timing().heavy, f.body.x)),
            _ => None,
        });
        let toward = boss.body.x > me.x;
        let far = (boss.body.x - me.x).abs() > 60.0 + boss.body.w / 2.0;
        let input = match threat {
            Some((true, x)) => {
                Input { left: x < me.x, right: x > me.x, dash_pressed: true, ..Input::default() }
            }
            Some((false, _)) => Input { block: true, left: !toward, right: toward, ..Input::default() },
            None if far => Input { left: !toward, right: toward, ..Input::default() },
            None => Input { left: !toward, right: toward, attack_pressed: step % 8 == 0, ..Input::default() },
        };
        let before = world.player.health;
        world.step(input);
        world.events.clear();
        hearts += (before - world.player.health).max(0);
        world.player.health = 7;
    }
    (240.0, hearts)
}

#[test]
fn bosses_put_up_a_fight() {
    for number in [3, 6, 9] {
        for delay in [0.2, 0.3] {
            let (seconds, hearts) = duel(number, delay);
            println!("boss of level {number}, reacting after {delay}s: {seconds:.0}s, {hearts} hearts lost");
            assert!((20.0..90.0).contains(&seconds), "level {number} took {seconds}s");
        }
    }
}
