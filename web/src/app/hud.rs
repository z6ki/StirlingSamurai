//! What sits on top of the level while playing.
use super::assets::{Placing, Pose};
use super::controls::{Button, Controls, BUTTONS};
use super::effects::{CREAM, FIRE, GOLD, JADE, RED};
use super::view::{fade, View, INK};
use super::{clock, Game};
use macroquad::prelude::*;
use stirling_samurai::level::{FLAME, INFO, SCROLLS};
use stirling_samurai::world::{FULL_FLAME, FULL_FOCUS, SLASH_COST};

const LOST: Color = Color::new(0.0, 0.0, 0.0, 0.5);

/// The one bar that stands for life, weapon and sight.
fn flame(view: &View, left: f32, top: f32, flame: f32, alive: bool) {
    let time = get_time() as f32;
    let low = flame < 25.0 && alive;
    let (x, y, w, h) = (left + 40.0, top + 14.0, 164.0, 15.0);
    let beat = if low { 0.6 + 0.4 * (time * 9.0).sin() } else { 0.0 };
    view.panel(x, y, w, h, INK, if low { fade(RED, 0.4 + beat) } else { fade(CREAM, 0.7) });
    let wide = (w - 4.0) * flame / FULL_FLAME;
    view.block(x + 2.0, y + 2.0, wide, h - 4.0, if low { RED } else { FIRE });
    view.block(x + 2.0, y + 2.0, wide, 3.0, Color::new(1.0, 0.85, 0.45, 0.8));
    // Up to here there is enough for the burning slash.
    view.block(x + 2.0 + (w - 4.0) * SLASH_COST / FULL_FLAME, y + 2.0, 1.5, h - 4.0, fade(INK, 0.7));
    let size = 0.55 + flame / FULL_FLAME * 0.6;
    let fire = &view.assets.fire;
    let placing = Placing {
        at: view.on(left + 24.0, top + 33.0),
        scale: Vec2::splat(size * view.scale),
        facing: 1.0,
        angle: 0.0,
        tint: if alive { WHITE } else { LOST },
    };
    fire.draw(fire.looped(Pose::Idle, time, 0.09), placing);
}

pub fn draw(view: &View, game: &Game, muted: bool) {
    let world = &game.world;
    let p = &world.player;
    let props = &view.assets.props;
    let time = get_time() as f32;
    let s = view.scale;
    let (left, top) = (view.clear.x, view.clear.y);

    if let Some(left_over) = p.flame {
        flame(view, left, top, left_over, p.alive());
    }
    let hearts = if p.flame.is_some() { 0 } else { p.max_health };
    let low = p.health <= 2 && p.alive();
    for i in 0..hearts {
        let beat = if low && i < p.health { 1.0 + (time * 9.0).sin() * 0.08 } else { 1.0 };
        let size = 19.0 * beat;
        let at =
            view.on(left + 12.0 + i as f32 * 20.0 + (19.0 - size) / 2.0, top + 10.0 + (19.0 - size) / 2.0);
        let tint = if i < p.health { WHITE } else { LOST };
        view.picture(&props.heart, at, Vec2::splat(size * s), tint);
    }

    // Focus fills up and then glows until it is used.
    let full = p.focus >= FULL_FOCUS;
    if p.flame.is_none() {
        view.panel(left + 12.0, top + 34.0, 104.0, 9.0, INK, fade(CREAM, 0.6));
    }
    let color = if full { Color::new(0.75, 1.0, 0.95, 1.0) } else { JADE };
    view.block(left + 14.0, top + 36.0, 100.0 * p.focus / FULL_FOCUS, 5.0, color);
    if full {
        gl_use_material(&view.assets.light);
        let at = view.on(left + 4.0, top + 24.0);
        view.picture(
            &view.assets.glow,
            at,
            vec2(120.0, 30.0) * s,
            fade(JADE, 0.5 + 0.3 * (time * 6.0).sin()),
        );
        gl_use_default_material();
    }

    if p.flame.is_none() {
        view.picture(&props.star, view.on(left + 12.0, top + 49.0), Vec2::splat(15.0 * s), WHITE);
        view.left(&p.stars.to_string(), left + 31.0, top + 62.0, 19.0, CREAM);
    }
    // Without the stars there is room further left.
    let row = if p.flame.is_some() { left - 40.0 } else { left };
    view.picture(&props.coin, view.on(row + 52.0, top + 49.0), Vec2::splat(14.0 * s), WHITE);
    view.left(&world.coins_taken.to_string(), row + 70.0, top + 62.0, 19.0, GOLD);
    for i in 0..SCROLLS {
        let tint = if world.scrolls_taken >> i & 1 == 1 { WHITE } else { fade(WHITE, 0.35) };
        view.picture(
            &props.scroll,
            view.on(row + 98.0 + i as f32 * 16.0, top + 48.0),
            Vec2::splat(16.0 * s),
            tint,
        );
    }

    let edge = view.clear.right() - 12.0;
    view.right(&format!("{}", world.score), edge, top + 26.0, 24.0, CREAM);
    view.right(&clock(world.time), edge, top + 43.0, 17.0, fade(CREAM, 0.75));
    if muted {
        view.right("Muted", edge, top + 59.0, 15.0, fade(CREAM, 0.75));
    }

    if world.combo > 1 {
        let life = (world.combo_left / 2.5).clamp(0.0, 1.0);
        let size = 30.0 + game.effects.combo_pop * 12.0;
        let color = if world.combo >= 10 { GOLD } else { CREAM };
        view.right(&format!("{} hits", world.combo), edge, top + 92.0, size, fade(color, life * 3.0));
        view.block(edge - 60.0 * life, top + 98.0, 60.0 * life, 3.0, color);
    }

    if world.boss_awake {
        if let Some(boss) = world.boss() {
            let w = (view.size.x * 0.55).min(420.0);
            let x = (view.size.x - w) / 2.0;
            // On touch screens the buttons take up the bottom of the picture, and pause the top.
            let y = if view.touch { top + 84.0 } else { view.size.y - 26.0 };
            let part = |health: f32| (w - 4.0) * (health / boss.max_health as f32).clamp(0.0, 1.0);
            view.centred(boss.breed.name(), view.size.x / 2.0, y - 6.0, 21.0, CREAM);
            view.panel(x, y, w, 11.0, INK, fade(GOLD, 0.8));
            view.block(x + 2.0, y + 2.0, part(game.boss_trail), 7.0, CREAM);
            view.block(x + 2.0, y + 2.0, part(boss.health as f32), 7.0, RED);
            view.block(x + w / 2.0 - 0.5, y + 2.0, 1.0, 7.0, INK);
        }
    }
    if game.boss_banner > 0.0 {
        let name = game.world.boss().map_or("", |b| b.breed.name());
        let shown = (game.boss_banner * 2.0).min((2.6 - game.boss_banner) * 4.0).clamp(0.0, 1.0);
        let y = view.size.y * 0.42;
        view.block(0.0, y - 34.0, view.size.x, 50.0 * shown, fade(INK, 0.75 * shown));
        view.centred(name, view.size.x / 2.0, y, 36.0, fade(RED, shown));
    }
}

/// How long a scroll's text stays.
pub const READING: f32 = 7.0;

/// The text of a scroll that was just found.
pub fn scroll(view: &View, number: usize, place: usize, left: f32) {
    let shown = (left * 3.0).min((READING - left) * 4.0).clamp(0.0, 1.0);
    let lines = view.wrap(INFO[number - 1].scrolls[place], 19.0, 330.0);
    let (w, h) = (380.0, 34.0 + lines.len() as f32 * 19.0);
    let (x, y) = ((view.size.x - w) / 2.0, view.clear.y + 76.0 - (1.0 - shown) * 10.0);
    view.panel(x, y, w, h, fade(INK, 0.9 * shown), fade(GOLD, 0.8 * shown));
    let from = if number == FLAME { "Cut into the wood" } else { "From Kage's diary" };
    view.centred(from, x + w / 2.0, y + 18.0, 16.0, fade(GOLD, shown));
    for (i, line) in lines.iter().enumerate() {
        view.centred(line, x + w / 2.0, y + 38.0 + i as f32 * 19.0, 19.0, fade(CREAM, shown));
    }
}

pub fn buttons(view: &View, game: &Game, controls: &Controls) {
    let props = &view.assets.props;
    let ready = game.world.player.can_burst();
    let burns = game.world.player.flame.is_some();
    for button in BUTTONS {
        if button == Button::Special && !ready {
            continue;
        }
        let (at, r) = button.place();
        let held = controls.is_held(button);
        let edge = match button {
            Button::Special if burns => FIRE,
            Button::Special => JADE,
            _ => CREAM,
        };
        draw_circle(at.x, at.y, r, fade(if held { GOLD } else { INK }, 0.4));
        draw_circle_lines(at.x, at.y, r, 2.0, fade(edge, 0.7));
        let arrow = |dir: Vec2| {
            let side = dir.perp() * r * 0.4;
            let tail = at - dir * r * 0.25;
            draw_triangle(at + dir * r * 0.45, tail + side, tail - side, CREAM);
        };
        let label = |text: &str| {
            let size = r * 0.6 / view.scale;
            let width = view.measure(text, size) * view.scale;
            view.text_at(text, at + vec2(-width / 2.0, r * 0.2), size, edge);
        };
        match button {
            Button::Left => arrow(vec2(-1.0, 0.0)),
            Button::Right => arrow(vec2(1.0, 0.0)),
            Button::Jump => label("JUMP"),
            Button::Attack => label("HIT"),
            Button::Dash => label("DASH"),
            Button::Block => label("BLOCK"),
            Button::Special => label(if burns { "FIRE" } else { "SPIRIT" }),
            Button::Star if burns => label("SPARK"),
            Button::Star => view.picture(&props.star, at - r * 0.5, Vec2::splat(r), WHITE),
            Button::Pause => {
                for x in [-0.35, 0.1] {
                    draw_rectangle(at.x + x * r, at.y - r * 0.4, r * 0.25, r * 0.8, CREAM);
                }
            }
        }
    }
}
