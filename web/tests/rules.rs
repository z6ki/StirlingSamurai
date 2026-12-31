use stirling_samurai::level::TILE;
use stirling_samurai::world::*;

fn seconds(world: &mut World, time: f32, input: Input) -> Vec<Kind> {
    world.step(input);
    for _ in 1..(time / STEP) as usize {
        world.step(input.held());
    }
    world.events.drain(..).map(|e| e.kind).collect()
}

fn quiet() -> World {
    let mut world = World::new(1, Difficulty::Samurai);
    world.foes.clear();
    world
}

/// One enemy just in front of the player, who faces it.
fn duel(breed: Breed) -> World {
    let mut world = quiet();
    let (x, y) = (world.player.body.x + 44.0, world.player.body.y);
    let mut foe = Foe::at_tile(breed, 0, 0);
    (foe.body.x, foe.body.y) = (x, y);
    foe.mood = Mood::Chase;
    world.foes.push(foe);
    world
}

fn attack() -> Input {
    Input { attack_pressed: true, ..Input::default() }
}

#[test]
fn jumps_rise_and_land_quickly_and_a_second_jump_goes_higher() {
    let mut heights = Vec::new();
    for double in [false, true] {
        let mut world = quiet();
        let ground = world.player.body.y;
        let hold = Input { jump: true, ..Input::default() };
        world.step(Input { jump_pressed: true, ..hold });
        let (mut top, mut air) = (ground, 0.0);
        while !world.player.body.grounded {
            let again = double && (0.35..0.36).contains(&air);
            world.step(Input { jump_pressed: again, ..hold });
            top = top.min(world.player.body.y);
            air += STEP;
            assert!(air < 2.0, "never landed");
        }
        assert_eq!(world.player.body.y, ground);
        heights.push((ground - top) / TILE);
    }
    assert!(heights[0] > 3.3 && heights[1] > heights[0] + 2.0, "{heights:?} tiles");
}

#[test]
fn player_cannot_leave_the_map_on_the_left() {
    let mut world = quiet();
    seconds(&mut world, 5.0, Input { left: true, ..Input::default() });
    assert!(world.player.body.x >= 0.0);
    assert_eq!(world.player.facing, -1.0);
}

#[test]
fn holding_block_stops_a_claw_only_from_the_front() {
    let block = Input { block: true, ..Input::default() };
    let mut world = duel(Breed::Wolf);
    let events = seconds(&mut world, 3.0, block);
    assert!(events.contains(&Kind::Blocked), "{events:?}");
    assert_eq!(world.player.health, 7);

    let mut world = duel(Breed::Wolf);
    world.player.facing = -1.0;
    seconds(&mut world, 1.5, block);
    assert_eq!(world.player.health, 6);
}

#[test]
fn a_well_timed_block_parries_and_leaves_the_enemy_open() {
    let mut world = duel(Breed::Wolf);
    while !matches!(world.foes[0].mood, Mood::Windup(_)) {
        world.step(Input::default());
    }
    seconds(&mut world, 0.35, Input::default());
    let events = seconds(&mut world, 0.2, Input { block: true, ..Input::default() });
    assert!(events.contains(&Kind::Parry), "{events:?}");
    assert_eq!(world.foes[0].mood, Mood::Stunned);
    // Double damage while reeling: two light hits finish a three-health wolf.
    seconds(&mut world, 0.4, attack());
    seconds(&mut world, 0.4, attack());
    assert_eq!(world.slain, 1);
}

#[test]
fn heavy_attacks_go_through_a_block_but_not_a_dash() {
    let block = Input { block: true, ..Input::default() };
    for (dash, health) in [(false, 5), (true, 7)] {
        let mut world = duel(Breed::Shogun);
        world.foes[0].mood = Mood::Windup(Attack::Rush);
        world.foes[0].t = 0.0;
        seconds(&mut world, 0.58, block);
        let input = Input { dash_pressed: dash, right: dash, block: !dash, ..Input::default() };
        seconds(&mut world, 0.3, input);
        assert_eq!(world.player.health, health);
    }
}

#[test]
fn a_combo_kills_a_wolf_and_the_body_is_cleared() {
    let mut world = duel(Breed::Wolf);
    let mut events = Vec::new();
    for _ in 0..3 {
        events.extend(seconds(&mut world, 0.3, attack()));
    }
    assert!(events.contains(&Kind::Finisher) && events.contains(&Kind::Slain), "{events:?}");
    seconds(&mut world, CORPSE + 0.5, Input::default());
    assert!(world.foes.is_empty());
}

#[test]
fn falling_in_a_pit_costs_one_heart_and_returns_to_firm_ground() {
    let mut world = quiet();
    let pit = (70..100).find(|&c| (13..16).all(|r| !world.level.is_floor(c, r))).expect("pit");
    let edge = pit as f32 * TILE;
    world.player.body.x = edge - 70.0;
    seconds(&mut world, 0.3, Input::default());
    let events = seconds(&mut world, 1.2, Input { right: true, ..Input::default() });
    assert!(events.contains(&Kind::Fell));
    assert_eq!(world.player.health, 6);
    assert!(world.player.body.x < edge);
}

#[test]
fn defeat_returns_to_the_last_shrine_with_full_health() {
    let mut world = World::new(1, Difficulty::Samurai);
    let (x, y, _) = world.shrines[0];
    (world.player.body.x, world.player.body.y) = (x + 16.0, y + TILE);
    seconds(&mut world, 0.1, Input::default());
    assert!(world.shrines[0].2);
    world.player.health = 0;
    world.player.dead = Some(DEATH_TIME);
    world.revive();
    assert_eq!((world.player.body.x, world.player.health), (x + 16.0, 7));
    assert!(world.player.alive());
}

#[test]
fn the_gate_stays_shut_until_the_boss_falls() {
    let mut world = World::new(3, Difficulty::Samurai);
    world.foes.retain(|f| f.breed.is_boss());
    let gate = world.gate;
    (world.player.body.x, world.player.body.y) = (gate.0 + 16.0, gate.1 + TILE);
    seconds(&mut world, 0.2, Input::default());
    assert!(!world.finished);
    world.boss_down = true;
    world.arena = None;
    world.player.body.x = gate.0 + 16.0;
    seconds(&mut world, 0.2, Input::default());
    assert!(world.finished);
}
