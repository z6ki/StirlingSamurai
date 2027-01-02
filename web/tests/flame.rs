//! The level where the sword carries a flame.
use stirling_samurai::level::{FLAME, TILE};
use stirling_samurai::world::*;

fn seconds(world: &mut World, time: f32, input: Input) -> Vec<Kind> {
    world.step(input);
    for _ in 1..(time / STEP) as usize {
        world.step(input.held());
    }
    world.events.drain(..).map(|e| e.kind).collect()
}

fn attack() -> Input {
    Input { attack_pressed: true, ..Input::default() }
}

fn quiet() -> World {
    let mut world = World::new(FLAME, Difficulty::Samurai);
    world.foes.clear();
    world
}

fn flame(world: &World) -> f32 {
    world.player.flame.expect("flame")
}

/// Stands the player beside the nth lamp of the level, facing it.
fn beside(world: &mut World, lamp: usize) {
    world.player.body.x = world.lamps[lamp].x - 30.0;
    world.player.body.y = world.lamps[lamp].y + 36.0;
    world.player.facing = 1.0;
}

/// The player next to the awake boss, beside the first lamp of the arena.
fn arena() -> (World, usize) {
    let mut world = World::new(FLAME, Difficulty::Samurai);
    world.foes.retain(|f| f.breed.is_boss());
    let (left, _) = world.arena.expect("arena");
    let first = world.lamps.iter().position(|l| l.x > left).expect("lamp");
    beside(&mut world, first);
    world.player.body.x = left + 120.0;
    seconds(&mut world, 0.05, Input::default());
    assert!(world.boss_awake);
    (world, first)
}

#[test]
fn hits_burn_the_flame_and_embers_give_one_last_chance() {
    let mut world = quiet();
    world.hints.clear();
    let mut hits = 0;
    while world.player.alive() {
        world.player.invulnerable = 0.0;
        let before = flame(&world);
        world.player.hurt = 0.0;
        let (x, y) = (world.player.body.x, world.player.body.y - 30.0);
        world.shots.push(Shot { kind: ShotKind::Star, x, y, vx: -10.0, vy: 0.0, hostile: true, life: 1.0 });
        seconds(&mut world, 0.05, Input::default());
        hits += 1;
        assert!(flame(&world) < before || !world.player.alive());
        assert!(hits < 10);
    }
    assert_eq!(hits, 6, "five hits to burn down and one to end it");
}

#[test]
fn a_dying_flame_recovers_enough_for_a_spark() {
    let mut world = quiet();
    world.player.flame = Some(0.0);
    seconds(&mut world, 3.0, Input::default());
    assert!(flame(&world) < 1.0);
    seconds(&mut world, 12.0, Input::default());
    assert!((SPARK_COST..30.0).contains(&flame(&world)), "{}", flame(&world));
}

#[test]
fn a_blow_or_a_spark_lights_a_lamp_and_shows_hidden_planks() {
    let mut world = quiet();
    beside(&mut world, 0);
    assert!(seconds(&mut world, 0.3, attack()).contains(&Kind::LampLit));
    assert!(world.lamps[0].lit);

    let hidden = world.level.find(b'i').len();
    let gap = world.level.find(b'i')[0];
    world.player.body.x = gap.0 as f32 * TILE - 40.0;
    world.player.body.y = gap.1 as f32 * TILE;
    world.player.flame = Some(50.0);
    let kinds = seconds(&mut world, 2.0, Input { throw_pressed: true, ..Input::default() });
    assert!(kinds.contains(&Kind::LampLit), "the spark crosses the gap");
    assert!(world.level.find(b'i').len() < hidden);
    assert!(world.level.is_floor(gap.0, gap.1));
}

#[test]
fn steel_cuts_the_lamp_eater_only_by_a_lamp() {
    for lit in [false, true] {
        let (mut world, lamp) = arena();
        world.lamps[lamp].lit = lit;
        let x = world.lamps[lamp].x;
        world.player.body.x = x - 20.0;
        world.foes[0].body.x = x + 30.0;
        let before = world.foes[0].health;
        let kinds = seconds(&mut world, 0.25, attack());
        assert_eq!(world.foes[0].health < before, lit);
        assert_eq!(kinds.contains(&Kind::Swallowed), !lit);
    }
}

#[test]
fn the_burning_slash_cuts_him_anywhere_but_costs_flame() {
    let (mut world, _) = arena();
    world.foes[0].body.x = world.player.body.x + 60.0;
    let (health, before) = (world.foes[0].health, flame(&world));
    seconds(&mut world, 0.6, Input { special_pressed: true, ..Input::default() });
    assert!(world.foes[0].health < health);
    assert!(flame(&world) < before);
}

#[test]
fn he_comes_to_eat_a_lit_lamp_and_can_be_caught_at_it() {
    let (mut world, _) = arena();
    let last = world.lamps.len() - 1;
    world.lamps[last].lit = true;
    world.player.body.x = world.lamps[last].x - 400.0;
    let mut eating = false;
    for _ in 0..(8.0 / STEP) as usize {
        world.step(Input::default());
        eating |= world.foes[0].mood == Mood::Windup(Attack::Snuff);
        if eating {
            break;
        }
        world.player.body.x = world.lamps[last].x - 400.0;
    }
    assert!(eating);
    world.events.clear();
    world.player.body.x = world.foes[0].body.x - 40.0;
    world.player.facing = 1.0;
    let mut caught = world.clone();
    assert!(seconds(&mut caught, 0.2, attack()).contains(&Kind::Caught));
    assert!(caught.lamps[last].lit);
    world.player.body.x -= 300.0;
    assert!(seconds(&mut world, 1.3, Input::default()).contains(&Kind::LampOut), "left alone, he eats it");
}

/// Fights the boss with quick but simple reactions. Returns seconds taken and flame lost, if he falls.
fn duel(lamps: bool, delay: f32) -> Option<(f32, f32)> {
    let (mut world, first) = arena();
    if !lamps {
        world.lamps.truncate(first);
    }
    let (start, mut lost) = (world.time, 0.0);
    for step in 0..(240.0 / STEP) as u32 {
        let me = world.player.body;
        let Some(boss) = world.boss().cloned() else { return Some((world.time - start, lost)) };
        let near = (boss.body.x - me.x).abs();
        let run = |x: f32| Input { left: x < me.x, right: x > me.x, ..Input::default() };
        let threat = match boss.mood {
            Mood::Windup(Attack::Snuff) => None,
            Mood::Windup(a) if boss.t > delay && near < 220.0 => Some(a.timing().heavy),
            Mood::Strike(a) if near < 220.0 => Some(a.timing().heavy),
            _ => None,
        };
        let lamp = world
            .lamps
            .iter()
            .filter(|l| lamps && !l.lit && world.arena.is_some_and(|a| l.x > a.0 && l.x < a.1))
            .min_by(|a, b| (a.x - me.x).abs().total_cmp(&(b.x - me.x).abs()));
        let burning =
            world.lamps.iter().any(|l| l.lit && world.arena.is_some_and(|a| l.x > a.0 && l.x < a.1));
        let input = match (threat, lamp) {
            (Some(true), _) => Input { dash_pressed: true, ..run(boss.body.x) },
            (Some(false), _) => Input { block: true, ..run(boss.body.x) },
            (None, Some(l)) if !burning => {
                let close = (l.x - me.x).abs() < 50.0;
                Input { attack_pressed: close && step % 8 == 0, ..run(l.x) }
            }
            _ if near > 75.0 => run(boss.body.x),
            _ => Input { attack_pressed: step % 8 == 0, ..run(boss.body.x) },
        };
        let before = flame(&world);
        world.step(input);
        world.events.clear();
        lost += (before - flame(&world)).max(0.0);
        world.player.flame = Some(60.0);
    }
    None
}

#[test]
fn the_lamp_eater_puts_up_a_fight_and_only_falls_to_light() {
    for delay in [0.2, 0.3] {
        let (time, lost) = duel(true, delay).expect("he can be beaten");
        println!("reacting after {delay}s: {time:.0}s, {lost:.0} flame lost");
        assert!((25.0..100.0).contains(&time), "{time}s");
        assert!(duel(false, delay).is_none(), "beaten without lighting a lamp");
    }
}
