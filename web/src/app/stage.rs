//! The level itself: scenery, ground, props, light and weather.
use super::assets::{look, Placing, Pose};
use super::effects::{CREAM, FIRE, GOLD, JADE, RED};
use super::view::{fade, View, INK};
use super::Game;
use macroquad::prelude::*;
use stirling_samurai::body::Ride;
use stirling_samurai::level::{Level, FLAME, TILE};
use stirling_samurai::world::{sight, ShotKind, BOLT_WARNING, LAMP_LIGHT, LOOSE_TIME, ROCK_RADIUS};

/// The scenery of the last level also stands behind the menus.
pub const DUSK: usize = 9;

/// What gives each level its mood.
struct Mood {
    weather: Weather,
    /// Laid over everything but the lights.
    shade: Color,
    /// How dark the corners get.
    edges: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Weather {
    Leaves,
    Petals,
    Fireflies,
    Snow,
    Embers,
    /// Specks in the light of a cave.
    Dust,
    Rain,
}

const LAMP: Color = Color::new(1.0, 0.72, 0.35, 1.0);

fn mood(number: usize) -> Mood {
    let (weather, shade, edges) = match number {
        1 => (Weather::Leaves, Color::new(0.16, 0.05, 0.20, 0.10), 0.7),
        2 => (Weather::Petals, Color::new(0.30, 0.20, 0.45, 0.04), 0.3),
        3 => (Weather::Fireflies, Color::new(0.02, 0.05, 0.18, 0.12), 0.8),
        4 => (Weather::Snow, Color::new(0.20, 0.30, 0.55, 0.08), 0.45),
        5 => (Weather::Dust, Color::new(0.02, 0.01, 0.08, 0.22), 1.0),
        6 => (Weather::Rain, Color::new(0.05, 0.12, 0.20, 0.12), 0.7),
        7 => (Weather::Embers, Color::new(0.25, 0.04, 0.02, 0.12), 0.8),
        FLAME => (Weather::Dust, Color::new(0.0, 0.0, 0.0, 0.0), 0.5),
        8 => (Weather::Rain, Color::new(0.04, 0.02, 0.16, 0.14), 0.85),
        _ => (Weather::Petals, Color::new(0.25, 0.02, 0.10, 0.12), 0.8),
    };
    Mood { weather, shade, edges }
}

fn hash(n: u32) -> f32 {
    let mut n = n.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
    n ^= n >> 15;
    n = n.wrapping_mul(0x85eb_ca6b);
    n ^= n >> 13;
    n as f32 / u32::MAX as f32
}

pub fn scenery(view: &View, number: usize, scroll: f32) {
    let time = get_time() as f32;
    for (i, layer) in view.assets.scenery(number).iter().enumerate() {
        let w = layer.texture.width() / layer.texture.height() * view.frame.h;
        let shift = ((scroll * layer.speed + time * layer.drift) * view.scale).rem_euclid(w);
        let mut x = view.frame.x - shift;
        while x < view.frame.right() {
            // The extra pixel hides the seam between copies.
            view.picture(&layer.texture, vec2(x, view.frame.y), vec2(w + 1.0, view.frame.h), WHITE);
            x += w;
        }
        if i == 0 {
            let (disc, x, y, size, halo) = match number {
                3 => (&view.assets.props.moon, 0.72, 0.20, 58.0, Color::new(0.6, 0.75, 1.0, 0.5)),
                DUSK => (&view.assets.props.sun, 0.20, 0.44, 150.0, Color::new(1.0, 0.45, 0.25, 0.6)),
                _ => continue,
            };
            let at = view.on(view.size.x * x - scroll * 0.01, view.size.y * y);
            let size = Vec2::splat(size * view.scale);
            gl_use_material(&view.assets.light);
            view.picture(&view.assets.glow, at - size * 1.6, size * 3.2, halo);
            gl_use_default_material();
            view.picture(disc, at - size / 2.0, size, WHITE);
        }
    }
}

/// Things drifting through the air. `near` picks the closer half, drawn over everything.
pub fn weather(view: &View, number: usize, scroll: Vec2, near: bool) {
    let kind = mood(number).weather;
    let time = get_time() as f32;
    let count = match kind {
        Weather::Snow => 70,
        Weather::Fireflies => 16,
        Weather::Embers => 34,
        Weather::Dust => 26,
        Weather::Rain => 110,
        _ => 18,
    };
    let bright = matches!(kind, Weather::Fireflies | Weather::Embers);
    if bright {
        gl_use_material(&view.assets.light);
    }
    let (w, h) = (view.size.x + 60.0, view.size.y + 60.0);
    for i in 0..count {
        let (a, b, c) = (hash(i * 3 + near as u32 * 999), hash(i * 3 + 1), hash(i * 3 + 2));
        let depth = if near { 1.1 + c * 0.4 } else { 0.4 + c * 0.4 };
        let (vx, vy, sway) = match kind {
            Weather::Leaves => (-34.0, 26.0, 26.0),
            Weather::Petals => (-46.0, 22.0, 20.0),
            Weather::Fireflies => (6.0, -3.0, 30.0),
            Weather::Snow => (-24.0, 46.0, 14.0),
            Weather::Embers => (18.0, -48.0, 16.0),
            Weather::Dust => (3.0, 7.0, 12.0),
            Weather::Rain => (-150.0, 620.0, 0.0),
        };
        let swing = (time * (0.6 + b) + a * 9.0).sin() * sway;
        let x = (a * w * 3.0 + time * vx * depth + swing - scroll.x * depth).rem_euclid(w) - 30.0;
        let y = (b * h * 3.0 + time * vy * depth + swing * 0.4 - scroll.y * depth).rem_euclid(h) - 30.0;
        let at = view.on(x, y);
        let s = view.scale * depth;
        match kind {
            Weather::Snow => {
                let size = (1.2 + c * 1.6) * s;
                draw_rectangle(at.x, at.y, size, size, Color::new(1.0, 1.0, 1.0, 0.35 + c * 0.5));
            }
            Weather::Leaves | Weather::Petals => {
                let color = match (kind, number) {
                    (Weather::Leaves, _) => Color::new(0.86, 0.42 + c * 0.25, 0.18, 0.85),
                    (_, DUSK) => Color::new(0.80, 0.12, 0.20, 0.85),
                    _ => Color::new(1.0, 0.72 + c * 0.15, 0.82, 0.9),
                };
                // Turning over in the air shows as the leaf growing thin and wide again.
                let turn = (time * (2.0 + b * 2.0) + a * 9.0).sin();
                let long = Vec2::from_angle(time * (0.5 + b) + a * 6.0) * 4.0 * s;
                let wide = long.perp() * 0.45 * turn;
                draw_triangle(at - long * 0.6, at + wide, at + long * 0.6, color);
                draw_triangle(at - long * 0.6, at - wide, at + long * 0.6, fade(color, 0.8));
            }
            Weather::Dust => {
                let glint = 0.12 + 0.2 * (0.5 + 0.5 * (time * (0.4 + c) + a * 9.0).sin());
                draw_rectangle(at.x, at.y, 1.6 * s, 1.6 * s, Color::new(0.75, 0.8, 1.0, glint));
            }
            Weather::Rain => {
                let tail = vec2(3.4, -14.0) * s;
                let color = Color::new(0.75, 0.85, 1.0, if near { 0.30 } else { 0.18 });
                draw_line(at.x, at.y, at.x + tail.x, at.y + tail.y, 0.9 * s, color);
            }
            Weather::Fireflies | Weather::Embers => {
                let pulse = 0.5 + 0.5 * (time * (1.5 + c * 2.0) + a * 9.0).sin();
                let (color, size) = if kind == Weather::Embers {
                    (Color::new(1.0, 0.5, 0.15, 0.4 + pulse * 0.6), 5.0)
                } else {
                    (Color::new(0.75, 1.0, 0.45, pulse), 9.0)
                };
                let r = size * s;
                view.picture(&view.assets.glow, at - r, Vec2::splat(r * 2.0), fade(color, 0.8));
                draw_rectangle(at.x - 0.7 * s, at.y - 0.7 * s, 1.4 * s, 1.4 * s, color);
            }
        }
    }
    if bright {
        gl_use_default_material();
    }
}

/// Which sides of a block are open: 1 top, 2 right, 4 bottom, 8 left.
fn open_sides(level: &Level, col: i32, row: i32) -> usize {
    let open = |c: i32, r: i32| r < level.rows && !level.is_solid(c, r);
    open(col, row - 1) as usize
        | (open(col + 1, row) as usize) << 1
        | (open(col, row + 1) as usize) << 2
        | (open(col - 1, row) as usize) << 3
}

/// Blocks between this one and open air in any direction, up to 3.
fn buried(level: &Level, col: i32, row: i32) -> i32 {
    let open = |c: i32, r: i32| r >= 0 && r < level.rows && !level.is_solid(c, r);
    (1..=3)
        .find(|d| {
            (-d..=*d).any(|i| {
                open(col + i, row - d)
                    || open(col + i, row + d)
                    || open(col - d, row + i)
                    || open(col + d, row + i)
            })
        })
        .unwrap_or(4)
        - 1
}

fn ground(view: &View, game: &Game) {
    let world = &game.world;
    let level = &world.level;
    let props = &view.assets.props;
    let time = get_time() as f32;
    let first = (view.camera.x / TILE).floor() as i32;
    let last = first + (view.size.x / TILE) as i32 + 2;
    let size = Vec2::splat(TILE * view.scale + 0.5);
    let near = |x: f32| (1.0 - (x - world.player.body.x).abs() / 420.0).clamp(0.35, 1.0);
    for row in 0..level.rows {
        for col in first..=last {
            let (x, y) = (col as f32 * TILE, row as f32 * TILE);
            match level.tile(col, row) {
                tile @ (b'#' | b'%') => {
                    let sides = open_sides(level, col, row);
                    // Rock gets darker with depth.
                    let tone = 1.0 - buried(level, col, row) as f32 * 0.16;
                    // The rock repeats every two tiles.
                    let part = (look(world.number) as i32 - 1) * 4 + (row & 1) * 2 + (col & 1);
                    let inset = 0.02;
                    let source = Rect::new(
                        sides as f32 * TILE + inset,
                        part as f32 * TILE + inset,
                        TILE - inset * 2.0,
                        TILE - inset * 2.0,
                    );
                    let at = view.at(x, y);
                    let params = DrawTextureParams {
                        dest_size: Some(size),
                        source: Some(source),
                        ..Default::default()
                    };
                    draw_texture_ex(
                        &view.assets.tiles,
                        at.x,
                        at.y,
                        Color::new(tone, tone, tone, 1.0),
                        params,
                    );
                    if tile == b'%' {
                        view.prop(&props.cracked, x, y, WHITE);
                    }
                }
                b'|' => view.prop(&props.seal, x, y, fade(WHITE, near(x))),
                b'=' => view.prop(&props.plank, x, y, WHITE),
                // The promise of a plank, until a lamp brings it out of the dark.
                b'i' => view.prop(&props.plank, x, y, Color::new(0.45, 0.5, 0.9, 0.3)),
                b'^' => view.prop(&props.spikes, x, y, WHITE),
                b'O' => view.prop(&props.launcher, x, y, WHITE),
                b'L' => view.prop(&props.lantern, x + 4.0, y + TILE - 47.0, WHITE),
                b'f' => {
                    let frame = view.assets.fire.looped(Pose::Idle, time + col as f32 * 0.13, 0.09);
                    let height = 1.25 + (time * 7.0 + x).sin() * 0.1;
                    view.assets.fire.draw(
                        frame,
                        Placing {
                            at: view.at(x + 16.0, y + TILE),
                            scale: vec2(1.1, height) * view.scale,
                            facing: 1.0,
                            angle: 0.0,
                            tint: WHITE,
                        },
                    );
                }
                _ => {}
            }
        }
    }
    for p in &world.platforms {
        match p.ride {
            Ride::Crumble => {
                let worn = p.worn.unwrap_or(0.0);
                if p.holds() {
                    let rattle = if p.worn.is_some() { (time * 70.0).sin() * 1.5 } else { 0.0 };
                    let tint = if p.worn.is_some() {
                        Color::new(1.0, 0.7, 0.6, 1.0)
                    } else {
                        Color::new(0.82, 0.78, 0.78, 1.0)
                    };
                    view.prop(&props.plank, p.x + rattle, p.y, tint);
                } else if worn > 2.4 {
                    view.prop(&props.plank, p.x, p.y, Color::new(1.0, 1.0, 1.0, (worn - 2.4) * 0.8));
                }
            }
            Ride::Slide | Ride::Lift => view.prop(&props.carriage, p.x, p.y, WHITE),
        }
    }
    for spike in world.spikes.iter().filter(|s| s.whole()) {
        let shaking = spike.loose.is_some_and(|t| t < LOOSE_TIME);
        let rattle = if shaking { (time * 80.0).sin() * 2.0 } else { 0.0 };
        view.prop(&props.stalactite, spike.x - 16.0 + rattle, spike.y, WHITE);
    }
    for bolt in &world.bolts {
        view.prop(&props.rod, bolt.x - 16.0, bolt.ground - 48.0, WHITE);
    }
}

/// The sea under the piers.
fn water(view: &View, game: &Game) {
    let time = get_time() as f32;
    let top = game.world.level.height() - 30.0 - view.camera.y;
    view.block(0.0, top, view.size.x, 90.0, Color::new(0.10, 0.20, 0.30, 0.94));
    for i in 0..26 {
        let (a, b) = (hash(i * 2), hash(i * 2 + 1));
        let wide = 14.0 + a * 30.0;
        let x = (a * 3000.0 + time * (8.0 + b * 14.0) - view.camera.x).rem_euclid(view.size.x + 90.0) - 45.0;
        let y = top + 2.0 + b * 26.0 + (time * 1.7 + a * 20.0).sin();
        view.block(x, y, wide, 1.5, Color::new(0.60, 0.80, 0.90, 0.35 - b * 0.2));
    }
    view.block(0.0, top, view.size.x, 1.5, Color::new(0.65, 0.82, 0.90, 0.6));
}

/// What is left to do before a seal, beside it at the player's height.
fn seals(view: &View, game: &Game) {
    let body = &game.world.player.body;
    for seal in &game.world.seals {
        let x = (seal.col as f32 + 0.5) * TILE;
        let near = ((330.0 - (x - body.x).abs()) / 70.0).clamp(0.0, 1.0);
        if near == 0.0 || seal.left >= 100 {
            continue;
        }
        let some = |n: usize, one: &str, more: &str| match n {
            0 => None,
            1 => Some(format!("1 {one}")),
            _ => Some(format!("{n} {more}")),
        };
        let what = [some(seal.left, "enemy", "enemies"), some(seal.dark, "dark lamp", "dark lamps")];
        let text = what.into_iter().flatten().collect::<Vec<_>>().join(", ") + " left";
        let w = view.measure(&text, 18.0) + 18.0;
        let at =
            vec2((x - view.camera.x - w / 2.0).clamp(6.0, view.size.x - w - 6.0), body.y - view.camera.y);
        view.panel(at.x, at.y - 112.0, w, 24.0, fade(INK, 0.85 * near), fade(RED, near));
        view.left(&text, at.x + 9.0, at.y - 95.0, 18.0, fade(CREAM, near));
    }
}

fn lightning(view: &View, game: &Game) {
    let time = get_time() as f32;
    for bolt in &game.world.bolts {
        if bolt.wait > BOLT_WARNING {
            continue;
        }
        let strike = bolt.wait <= 0.0;
        let grow = 1.0 - (bolt.wait / BOLT_WARNING).clamp(0.0, 1.0);
        let color = Color::new(0.65, 0.75, 1.0, 1.0);
        let top = view.camera.y - 20.0;
        let tall = bolt.ground - top;
        let flicker = if strike { 0.5 } else { 0.10 + 0.22 * grow * (time * 40.0).sin().abs() };
        let at = view.at(bolt.x - 14.0, top);
        draw_rectangle(at.x, at.y, 28.0 * view.scale, tall * view.scale, fade(color, flicker));
        view.glow(bolt.x, bolt.ground - 10.0, 30.0 + 60.0 * grow, fade(color, 0.3 + 0.6 * grow));
        if strike {
            let seed = (time * 30.0) as u32;
            let point = |i: u32| {
                let sway = if i == 8 { 0.0 } else { (hash(seed * 11 + i) - 0.5) * 34.0 };
                view.at(bolt.x + sway, top + tall * i as f32 / 8.0)
            };
            for i in 0..8 {
                let (a, b) = (point(i), point(i + 1));
                draw_line(a.x, a.y, b.x, b.y, 7.0 * view.scale, fade(color, 0.6));
                draw_line(a.x, a.y, b.x, b.y, 2.5 * view.scale, WHITE);
            }
        }
    }
}

/// A flame standing on a point.
fn flame(view: &View, x: f32, y: f32, size: f32) {
    let fire = &view.assets.fire;
    let placing = Placing {
        at: view.at(x, y),
        scale: Vec2::splat(size * view.scale),
        facing: 1.0,
        angle: 0.0,
        tint: WHITE,
    };
    fire.draw(fire.looped(Pose::Idle, get_time() as f32 + x * 0.013, 0.09), placing);
}

fn furniture(view: &View, game: &Game) {
    let world = &game.world;
    let props = &view.assets.props;
    let time = get_time() as f32;
    let sealed = world.has_boss() && !world.boss_down;
    let (x, y) = world.gate;
    let tint = if sealed { Color::new(0.45, 0.42, 0.5, 1.0) } else { WHITE };
    view.prop(&props.gate, x + 16.0 - 48.0, y + TILE - 110.0, tint);
    if !sealed {
        gl_use_material(&view.assets.light);
        let pulse = 0.35 + 0.1 * (time * 2.0).sin();
        view.glow(x + 16.0, y - 16.0, 70.0, fade(GOLD, pulse));
        gl_use_default_material();
    }
    for (x, y, lit) in &world.shrines {
        let texture = if *lit { &props.shrine_lit } else { &props.shrine };
        view.prop(texture, *x, y + TILE - 48.0, WHITE);
    }
    for lamp in &world.lamps {
        view.prop(&props.lamp, lamp.x - 12.0, lamp.y, WHITE);
        if lamp.lit {
            flame(view, lamp.x, lamp.y + 5.0, 0.85);
        }
    }
    for (x, y, _) in &world.hints {
        view.prop(&props.sign, *x, y + TILE - 40.0, WHITE);
    }
}

fn pickups(view: &View, game: &Game) {
    let world = &game.world;
    let props = &view.assets.props;
    let time = get_time() as f32;
    let bob = |x: f32| (time * 3.0 + x * 0.05).sin() * 2.5;
    for (x, y) in &world.coins {
        // Squeezing the width makes the flat coin look like it spins.
        let turn = (time * 3.0 + x * 0.02).cos().abs().max(0.15);
        let size = vec2(24.0 * turn, 24.0);
        let at = view.at(x + 16.0 - size.x / 2.0, y + 5.0);
        view.picture(&props.coin, at, size * view.scale, WHITE);
    }
    let hurt = world.player.health < world.player.max_health;
    for (x, y) in &world.hearts {
        if world.player.flame.is_some() {
            flame(view, x + 16.0, y + 28.0 + bob(*x), 0.9);
            continue;
        }
        let beat = 24.0 + (time * 5.0).sin() * 1.5;
        let at = view.at(x + 16.0 - beat / 2.0, y + 16.0 - beat / 2.0 + bob(*x));
        view.picture(
            &props.heart,
            at,
            Vec2::splat(beat * view.scale),
            fade(WHITE, if hurt { 1.0 } else { 0.55 }),
        );
    }
    for (x, y) in &world.scrolls {
        view.prop(&props.scroll, x + 4.0, y + 4.0 + bob(*x), WHITE);
    }
    for (x, y) in &world.drops {
        view.prop(&props.star, x + 2.0, y + 14.0, WHITE);
        view.prop(&props.star, x + 14.0, y + 10.0 + bob(*x) * 0.5, WHITE);
    }
}

fn missiles(view: &View, game: &Game) {
    let props = &view.assets.props;
    let time = get_time() as f32;
    for rock in &game.world.rocks {
        let at = view.at(rock.body.x, rock.body.y - 18.0);
        let size = ROCK_RADIUS * 2.2 * view.scale;
        let params = DrawTextureParams {
            dest_size: Some(Vec2::splat(size)),
            source: Some(Rect::new(0.0, 0.0, 48.0, 48.0)),
            rotation: rock.angle,
            ..Default::default()
        };
        draw_texture_ex(&props.rock, at.x - size / 2.0, at.y - size / 2.0, WHITE, params);
    }
    for shot in &game.world.shots {
        let burns = !shot.hostile && game.world.player.flame.is_some();
        let color = match shot.hostile {
            true => RED,
            false if burns => FIRE,
            false => JADE,
        };
        let back = -shot.vx.signum();
        gl_use_material(&view.assets.light);
        if shot.kind == ShotKind::Wave {
            let rise = 1.0 + (time * 30.0).sin() * 0.15;
            view.glow(shot.x, shot.y + 4.0, 34.0, fade(color, shot.life * 2.0));
            for i in 0..4 {
                let x = shot.x + back * i as f32 * 9.0;
                let tall = (30.0 - i as f32 * 7.0) * rise;
                let (a, b) = (view.at(x, shot.y + 14.0), view.at(x - back * 6.0, shot.y + 14.0 - tall));
                draw_triangle(
                    a,
                    b,
                    view.at(x + back * 14.0, shot.y + 14.0),
                    fade(Color::new(1.0, 0.45, 0.3, 1.0), shot.life * 2.0),
                );
            }
        } else {
            view.glow(shot.x, shot.y, if burns { 34.0 } else { 16.0 }, fade(color, 0.8));
            let (from, to) = (
                view.at(shot.x, shot.y),
                view.at(shot.x + back * 26.0, shot.y - shot.vy / shot.vx.abs() * 26.0),
            );
            draw_line(from.x, from.y, to.x, to.y, 2.0 * view.scale, fade(color, 0.5));
        }
        gl_use_default_material();
        if shot.kind != ShotKind::Wave && !burns {
            let size = 15.0 * view.scale;
            let at = view.at(shot.x, shot.y) - size / 2.0;
            let params = DrawTextureParams {
                dest_size: Some(Vec2::splat(size)),
                rotation: time * 24.0,
                ..Default::default()
            };
            draw_texture_ex(&props.star, at.x, at.y, WHITE, params);
        }
    }
}

/// Hides whatever no light reaches, in the level where the sword carries the light.
fn darkness(view: &View, game: &Game) {
    let world = &game.world;
    let Some(flame) = world.player.flame else { return };
    let time = get_time() as f32;
    let flicker = |x: f32| 1.0 + 0.025 * (time * 9.0 + x).sin() * (time * 5.3 + x * 0.3).sin();
    let dark = &view.assets.dark;
    set_camera(&Camera2D {
        target: view.camera + view.size / 2.0,
        zoom: 2.0 / view.size,
        render_target: Some(dark.clone()),
        ..Default::default()
    });
    clear_background(Color::new(0.07, 0.07, 0.15, 1.0));
    gl_use_material(&view.assets.light);
    let shine = |x: f32, y: f32, radius: f32, color: Color| {
        let r = radius * flicker(x);
        let params = DrawTextureParams { dest_size: Some(Vec2::splat(r * 2.0)), ..Default::default() };
        draw_texture_ex(&view.assets.pool, x - r, y - r, color, params);
    };
    let warm = Color::new(1.0, 0.80, 0.58, 1.0);
    let body = &world.player.body;
    shine(body.x, body.middle(), sight(flame), warm);
    for lamp in &world.lamps {
        if lamp.lit {
            shine(lamp.x, lamp.y, LAMP_LIGHT * 1.15, warm);
        } else {
            shine(lamp.x, lamp.y + 8.0, 34.0, Color::new(0.35, 0.40, 0.75, 1.0));
        }
    }
    for (x, y, lit) in &world.shrines {
        shine(x + 16.0, y + 8.0, if *lit { 150.0 } else { 46.0 }, if *lit { warm } else { fade(warm, 0.5) });
    }
    for (x, y) in world.scrolls.iter().chain(&world.hearts) {
        shine(x + 16.0, y + 16.0, 52.0, warm);
    }
    for (x, y) in &world.coins {
        shine(x + 16.0, y + 16.0, 22.0, fade(warm, 0.7));
    }
    for (x, y, _) in &world.hints {
        shine(x + 16.0, y + 10.0, 40.0, fade(warm, 0.5));
    }
    for shot in &world.shots {
        let color = if shot.hostile { Color::new(1.0, 0.35, 0.3, 0.8) } else { warm };
        shine(shot.x, shot.y, if shot.hostile { 50.0 } else { 120.0 }, color);
    }
    if !world.has_boss() || world.boss_down {
        shine(world.gate.0 + 16.0, world.gate.1 - 16.0, 130.0, warm);
    }
    set_default_camera();
    gl_use_material(&view.assets.shade);
    view.picture(&dark.texture, view.frame.point(), view.frame.size(), WHITE);
    gl_use_default_material();
}

fn lights(view: &View, game: &Game) {
    let world = &game.world;
    let time = get_time() as f32;
    let flicker = |x: f32| 0.85 + 0.15 * (time * 9.0 + x).sin() * (time * 5.3 + x * 0.3).sin();
    let seen = |x: f32| x > view.camera.x - 140.0 && x < view.camera.x + view.size.x + 140.0;
    gl_use_material(&view.assets.light);
    for (tile, lift, radius, color) in
        [(b'L', -12.0, 95.0, LAMP), (b'f', 12.0, 60.0, Color::new(1.0, 0.45, 0.15, 0.7))]
    {
        for (col, row) in world.level.find(tile) {
            let (x, y) = (col as f32 * TILE + 16.0, row as f32 * TILE + lift);
            if seen(x) {
                view.glow(x, y, radius, fade(color, 0.55 * flicker(x)));
            }
        }
    }
    if let Some(flame) = world.player.flame {
        let body = &world.player.body;
        view.glow(body.x, body.middle(), sight(flame) * 0.9, fade(FIRE, 0.22 * flicker(0.0)));
    }
    for lamp in world.lamps.iter().filter(|l| l.lit && seen(l.x)) {
        view.glow(lamp.x, lamp.y, LAMP_LIGHT, fade(FIRE, 0.2));
        view.glow(lamp.x, lamp.y - 6.0, 70.0, fade(LAMP, 0.5 * flicker(lamp.x)));
    }
    for (x, y, lit) in &world.shrines {
        if *lit && seen(*x) {
            view.glow(x + 16.0, y + 10.0, 100.0, fade(GOLD, 0.5 * flicker(*x)));
        }
    }
    for (x, y) in &world.scrolls {
        if seen(*x) {
            view.glow(x + 16.0, y + 16.0, 40.0, fade(GOLD, 0.45));
        }
    }
    for seal in &world.seals {
        let x = (seal.col as f32 + 0.5) * TILE;
        if seen(x) {
            view.glow(x, world.player.body.middle(), 95.0, fade(RED, 0.4 * flicker(x)));
        }
    }
    lightning(view, game);
    gl_use_default_material();
}

fn hints(view: &View, game: &Game, explain: &dyn Fn(&str) -> String) {
    let body = &game.world.player.body;
    // The nearest sign only, so that two never cover each other. Readable from where a level starts.
    let far = |x: f32| (x + 16.0 - body.x).abs();
    let nearest = game.world.hints.iter().min_by(|a, b| far(a.0).total_cmp(&far(b.0)));
    if let Some((x, y, text)) = nearest {
        let near = (230.0 - far(*x)) / 50.0;
        if near <= 0.0 || (y + TILE - body.y).abs() > 130.0 {
            return;
        }
        let near = near.min(1.0);
        let text = explain(text);
        let w = view.measure(&text, 17.0) + 20.0;
        let left = (x + 16.0 - view.camera.x - w / 2.0).clamp(6.0, view.size.x - w - 6.0);
        let top = y - 62.0 - view.camera.y;
        view.panel(left, top, w, 26.0, fade(INK, 0.85 * near), fade(GOLD, 0.7 * near));
        view.left(&text, left + 10.0, top + 18.0, 17.0, fade(CREAM, near));
    }
}

fn sparks(view: &View, game: &Game) {
    let effects = &game.effects;
    for s in effects.sparks.iter().filter(|s| !s.bright) {
        let (at, size) = (view.at(s.at.x, s.at.y), s.size * view.scale);
        draw_rectangle(at.x - size / 2.0, at.y - size / 2.0, size, size, fade(s.color, s.life * 1.5));
    }
    gl_use_material(&view.assets.light);
    for s in effects.sparks.iter().filter(|s| s.bright) {
        let (from, to) = (view.at(s.at.x, s.at.y), s.at - s.speed * 0.035);
        let to = view.at(to.x, to.y);
        let color = fade(s.color, s.life * 1.5);
        draw_line(from.x, from.y, to.x, to.y, s.size * 0.7 * view.scale, color);
        view.glow(s.at.x, s.at.y, s.size * 3.0, fade(color, 0.4));
    }
    for r in &effects.rings {
        let grown = 1.0 - r.life * r.life;
        let at = view.at(r.at.x, r.at.y);
        draw_circle_lines(
            at.x,
            at.y,
            r.size * grown * view.scale,
            5.0 * r.life * view.scale,
            fade(r.color, r.life),
        );
        view.glow(r.at.x, r.at.y, r.size * 1.4, fade(r.color, r.life * 0.4));
    }
    gl_use_default_material();
    for l in &effects.labels {
        // Labels pop up large, then settle.
        let size = l.size * (1.0 + (l.life - 0.85).max(0.0) * 3.0);
        let at = l.at - view.camera;
        view.centred(&l.text, at.x, at.y, size, fade(l.color, l.life * 2.5));
    }
}

pub fn draw(view: &View, game: &Game, explain: &dyn Fn(&str) -> String) {
    let number = game.world.number;
    scenery(view, number, view.camera.x.max(0.0));
    weather(view, number, view.camera, false);
    if number == 6 {
        water(view, game);
    }
    furniture(view, game);
    ground(view, game);
    pickups(view, game);
    super::cast::foes(view, game);
    super::cast::player(view, game);
    missiles(view, game);
    view.cover(mood(number).shade);
    darkness(view, game);
    lights(view, game);
    super::cast::stares(view, game);
    super::cast::blades(view, game);
    sparks(view, game);
    weather(view, number, view.camera, true);
    if game.screen == super::Screen::Playing {
        hints(view, game, explain);
        seals(view, game);
    }

    let edges = |color| view.picture(&view.assets.vignette, view.frame.point(), view.frame.size(), color);
    edges(fade(INK, mood(number).edges));
    if game.effects.hurt > 0.0 {
        edges(fade(RED, game.effects.hurt));
    }
    if game.effects.flash.a > 0.0 {
        view.cover(game.effects.flash);
    }
}
