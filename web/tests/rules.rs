use stirling_samurai::level::{Level, TILE};
use stirling_samurai::world::*;

fn seconds(world: &mut World, time: f32, input: Input) -> Vec<Kind> {
    for _ in 0..(time / STEP) as usize {
        world.step(input);
    }
    world.events.drain(..).map(|e| e.kind).collect()
}

/// A level with only the player in it.
fn quiet() -> World {
    let mut world = World::new(1, MAX_HEALTH);
    world.wolves.clear();
    world.rock.body.x = 5000.0;
    world
}

/// One wolf next to the player, who faces it.
fn duel() -> World {
    let mut world = World::new(1, MAX_HEALTH);
    world.wolves.truncate(1);
    world.wolves[0].body.x = 145.0;
    world.rock.body.x = 5000.0;
    world
}

#[test]
fn standing_jump_leaves_the_ground_and_lands_quickly() {
    let mut world = quiet();
    let ground = world.player.body.y;
    let jump = Input {
        jump: true,
        ..Input::default()
    };
    world.step(Input {
        jump_pressed: true,
        ..jump
    });
    let (mut top, mut air) = (ground, 0.0);
    while !world.player.body.grounded {
        world.step(jump);
        top = top.min(world.player.body.y);
        air += STEP;
        assert!(air < 2.0, "never landed");
    }
    assert!(ground - top > 3.0 * TILE, "rose only {}", ground - top);
    assert!(air < 0.85, "floated for {air}");
    assert_eq!(world.player.body.y, ground);
}

#[test]
fn player_cannot_leave_the_map_on_the_left() {
    let mut world = quiet();
    seconds(
        &mut world,
        5.0,
        Input {
            left: true,
            ..Input::default()
        },
    );
    assert!(world.player.body.x >= 0.0);
    assert_eq!(world.player.facing, -1.0);
}

#[test]
fn block_stops_wolf_attacks_only_from_the_front() {
    let block = Input {
        block: true,
        ..Input::default()
    };
    let mut world = duel();
    let events = seconds(&mut world, 4.0, block);
    assert!(events.contains(&Kind::Blocked));
    assert_eq!(world.player.health, MAX_HEALTH);

    let mut world = duel();
    world.player.facing = -1.0;
    seconds(&mut world, 1.0, block);
    assert_eq!(world.player.health, MAX_HEALTH - 1);
}

#[test]
fn three_swings_kill_a_wolf_and_it_is_removed() {
    let mut world = duel();
    let mut hits = Vec::new();
    for _ in 0..12 {
        world.step(Input {
            attack_pressed: true,
            ..Input::default()
        });
        hits.extend(seconds(&mut world, 0.4, Input::default()));
        if world.wolves_slain == 1 {
            break;
        }
        world.wolves[0].body.x = world.player.body.x + 45.0;
    }
    assert_eq!(hits.iter().filter(|k| **k == Kind::WolfHit).count(), 2);
    assert_eq!(world.wolves_slain, 1);
    seconds(&mut world, WOLF_CORPSE + 0.5, Input::default());
    assert!(world.wolves.is_empty());
}

#[test]
fn wolves_chase_in_both_directions() {
    for (start, sign) in [(300.0, -1.0), (700.0, 1.0)] {
        let mut world = duel();
        world.player.body.x = 500.0 + sign * 60.0;
        world.wolves[0].body.x = start + 100.0;
        world.player.body.x = world.wolves[0].body.x + sign * 200.0;
        let before = (world.player.body.x - world.wolves[0].body.x).abs();
        seconds(&mut world, 1.0, Input::default());
        assert!((world.player.body.x - world.wolves[0].body.x).abs() < before - 40.0);
    }
}

#[test]
fn rock_and_fire_hurt_once_then_give_time_to_recover() {
    let mut world = quiet();
    world.rock.body.x = 140.0;
    seconds(&mut world, 1.0, Input::default());
    assert_eq!(world.player.health, MAX_HEALTH - 2);

    let mut world = quiet();
    world.player.body.x = 26.0 * TILE;
    seconds(&mut world, 0.5, Input::default());
    assert_eq!(world.player.health, MAX_HEALTH - 1);
}

#[test]
fn player_dies_at_zero_health() {
    let mut world = quiet();
    world.player.health = 1;
    world.rock.body.x = 140.0;
    let events = seconds(
        &mut world,
        1.0,
        Input {
            right: true,
            ..Input::default()
        },
    );
    assert!(events.contains(&Kind::Dead));
    assert!(world.player.dead.is_some());
    assert!(!world.finished);
}

/// Plays like a careful person would: run right, jump hazards, fight what is in reach.
fn play(number: usize) -> World {
    let mut world = World::new(number, MAX_HEALTH);
    let mut held = 0.0;
    while !world.finished {
        assert!(
            world.time < 120.0,
            "level {number} stuck at x={}",
            world.player.body.x
        );
        assert!(
            world.player.dead.is_none(),
            "level {number} died at x={}",
            world.player.body.x
        );
        let b = world.player.body;
        let ahead = ((b.x + 38.0) / TILE) as i32;
        let row = ((b.y - 1.0) / TILE) as i32;
        let danger = world.level.tile(ahead, row) == 'f' || world.level.is_wall(ahead, row);
        let rock = world.rock.body.x - b.x;
        let wolf = world
            .wolves
            .iter()
            .filter(|w| !matches!(w.mood, Mood::Dead(_)))
            .map(|w| w.body.x - b.x)
            .find(|d| d.abs() < 75.0);
        let leap = b.grounded && (danger || (0.0..75.0).contains(&rock));
        held = if leap { 0.4 } else { held - STEP };
        let behind = wolf.is_some_and(|d| d < 0.0);
        world.step(Input {
            right: !behind,
            left: behind,
            jump: held > 0.0,
            jump_pressed: leap,
            attack_pressed: wolf.is_some(),
            block: false,
        });
    }
    world
}

#[test]
fn both_levels_can_be_finished() {
    for number in 1..=LEVELS {
        let world = play(number);
        println!(
            "level {number}: {:.1}s hp {} coins {} wolves {}",
            world.time, world.player.health, world.coins_taken, world.wolves_slain
        );
    }
}

#[test]
fn every_coin_and_heart_is_reachable() {
    for number in 1..=LEVELS {
        let level = Level::load(number);
        for (x, y) in level.find('g').into_iter().chain(level.find('h')) {
            let (col, row) = ((x / TILE) as i32, (y / TILE) as i32);
            assert!(
                level.is_ground(col, row + 1),
                "level {number}: pickup at {col},{row} floats"
            );
            assert!(
                (level.rows - 1) - (row + 1) <= 3,
                "level {number}: {col},{row} is too high"
            );
        }
    }
}

#[test]
fn wolf_on_a_platform_comes_down_to_the_player() {
    let mut world = duel();
    world.player.body.x = 14.6 * TILE;
    world.wolves[0].body.x = 13.5 * TILE;
    world.wolves[0].body.y = 10.0 * TILE;
    let floor = world.player.body.y;
    seconds(&mut world, 3.0, Input::default());
    assert_eq!(world.wolves[0].body.y, floor);
}
