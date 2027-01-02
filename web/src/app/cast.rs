//! Drawing the samurai and everyone they meet.
use super::assets::{Placing, Pose, Sheet};
use super::effects::{CREAM, FIRE, GOLD, JADE, RED};
use super::view::{fade, View, INK};
use super::Game;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
use stirling_samurai::world::{Attack, Breed, Foe, Mood, Player, World, COMBO, CORPSE};

/// Which picture shows what the player is doing.
pub fn player_pose(time: f32, player: &Player) -> (Pose, usize) {
    let p = player;
    let progress = |t: f32, whole: f32, frames: &[usize]| {
        frames[((t / whole * frames.len() as f32) as usize).min(frames.len() - 1)]
    };
    if let Some(t) = p.dead {
        (Pose::Dead, progress(t, 0.9, &[0, 1, 2, 3, 4, 5]))
    } else if p.hurt > 0.0 {
        (Pose::Hurt, (p.hurt < 0.16) as usize)
    } else if let Some(t) = p.special {
        (Pose::Heavy, if t < 0.16 { (t > 0.08) as usize } else { 3 })
    } else if p.dash.is_some() {
        (Pose::Dash, 0)
    } else if let Some((step, t)) = p.swing {
        let (pose, frames): (_, &[usize]) = [
            (Pose::Cut, &[1, 2, 2, 3, 4][..]),
            (Pose::Rise, &[1, 2, 3, 3, 4]),
            (Pose::Heavy, &[1, 2, 3, 3, 4, 4, 5]),
        ][step];
        (pose, progress(t, COMBO[step].time, frames))
    } else if p.throwing > 0.0 {
        (Pose::Throw, if p.throwing > 0.2 { 1 } else { 2 })
    } else if p.blocking {
        (Pose::Guard, (p.block_time > 0.04) as usize)
    } else if p.sliding != 0.0 {
        (Pose::Slide, 0)
    } else if !p.body.grounded {
        (Pose::Jump, (2.5 + p.body.vy / 180.0).clamp(0.0, 5.0) as usize)
    } else if p.body.vx.abs() > 20.0 {
        (Pose::Run, (time / 0.058) as usize % 8)
    } else {
        (Pose::Idle, (time / 0.16) as usize % 6)
    }
}

fn shadow(view: &View, world: &World, x: f32, y: f32, width: f32) {
    let col = (x / 32.0).floor() as i32;
    let start = ((y - 2.0) / 32.0).floor() as i32;
    let Some(row) = (start..start + 5).find(|r| world.level.is_floor(col, *r)) else { return };
    let ground = row as f32 * 32.0;
    let near = 1.0 - (ground - y).max(0.0) / 150.0;
    let at = view.at(x, ground);
    draw_ellipse(at.x, at.y, width * near * view.scale, 3.0 * view.scale, 0.0, fade(INK, 0.4 * near));
}

pub fn player(view: &View, game: &Game) {
    let world = &game.world;
    let p = &world.player;
    let sheet = &view.assets.samurai;

    gl_use_material(&view.assets.solid);
    for g in &game.effects.ghosts {
        let color = if p.special.is_some() || p.flame.is_some() {
            spirit(p)
        } else {
            Color::new(0.45, 0.65, 1.0, 1.0)
        };
        sheet.draw(
            g.pose,
            Placing {
                at: view.at(g.at.x, g.at.y),
                scale: Vec2::splat(view.scale),
                facing: g.facing,
                angle: 0.0,
                tint: fade(color, g.life * 0.5),
            },
        );
    }
    gl_use_default_material();
    shadow(view, world, p.body.x, p.body.y, 15.0);

    let pose = player_pose(world.time, p);
    if p.alive() && game.effects.somersault == 0.0 {
        scarf(view, game);
    }
    // Blink while nothing can hurt the player.
    let blink = p.alive() && p.invulnerable > 0.0 && (world.time * 14.0) as i32 % 2 == 0;
    let breath = if pose.0 == Pose::Idle { 1.0 + (world.time * 2.6).sin() * 0.012 } else { 1.0 };
    let placing = Placing {
        at: view.at(p.body.x, p.body.y),
        scale: game.effects.stretch * vec2(1.0, breath) * view.scale,
        facing: if p.sliding != 0.0 { -p.sliding } else { p.facing },
        angle: game.effects.somersault * -p.facing * TAU,
        tint: fade(WHITE, if blink { 0.35 } else { 1.0 }),
    };
    outline(view, sheet, pose, placing, Color::new(0.80, 0.90, 1.0, 0.55));
    sheet.draw(pose, placing);
    let charge = p.special.filter(|t| *t < 0.16);
    if charge.is_some() || p.hurt > 0.2 {
        gl_use_material(&view.assets.solid);
        let color = if charge.is_some() { spirit(p) } else { WHITE };
        sheet.draw(pose, Placing { tint: fade(color, 0.7), ..placing });
        gl_use_default_material();
    }
}

/// The colour of the player's strongest slash.
fn spirit(p: &Player) -> Color {
    if p.flame.is_some() {
        FIRE
    } else {
        JADE
    }
}

/// A thin light edge, so that dark armour stands out from dark scenery.
fn outline(view: &View, sheet: &Sheet, pose: (Pose, usize), placing: Placing, color: Color) {
    gl_use_material(&view.assets.solid);
    for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0)] {
        let at = placing.at + vec2(x, y) * view.scale;
        sheet.draw(pose, Placing { at, tint: fade(color, placing.tint.a), ..placing });
    }
    gl_use_default_material();
}

fn scarf(view: &View, game: &Game) {
    let points = &game.effects.scarf;
    for (i, pair) in points.windows(2).enumerate() {
        let (a, b) = (view.at(pair[0].0.x, pair[0].0.y), view.at(pair[1].0.x, pair[1].0.y));
        let wide = (5.0 - i as f32 * 0.35) * view.scale;
        let shade = if i % 2 == 0 { RED } else { Color::new(0.74, 0.10, 0.15, 1.0) };
        draw_line(a.x, a.y, b.x, b.y, wide + 1.5 * view.scale, INK);
        draw_line(a.x, a.y, b.x, b.y, wide, shade);
    }
}

/// A crescent of light that sweeps round, thickest near its leading edge.
struct Slash {
    at: Vec2,
    facing: f32,
    radius: f32,
    /// Angles for a character facing right; up is negative.
    from: f32,
    to: f32,
    progress: f32,
    color: Color,
}

fn slash(view: &View, s: Slash) {
    if !(0.0..1.0).contains(&s.progress) {
        return;
    }
    const PIECES: usize = 14;
    let lead = (s.progress * 2.2).min(1.0);
    let tail = ((s.progress - 0.35) / 0.65).clamp(0.0, 1.0);
    let strength = 1.0 - tail * tail;
    let point = |k: f32, r: f32| {
        let angle = s.from + (s.to - s.from) * (tail + (lead - tail) * k);
        let out = vec2(angle.cos() * s.facing, angle.sin() * 0.72) * r;
        view.at(s.at.x + out.x, s.at.y + out.y)
    };
    for (deep, color) in [(0.42, fade(s.color, strength * 0.5)), (0.2, fade(WHITE, strength * 0.9))] {
        let inner = |k: f32| s.radius * (1.0 - deep * (k * PI * 0.62).sin().max(0.0));
        for i in 0..PIECES {
            let (a, b) = (i as f32 / PIECES as f32, (i + 1) as f32 / PIECES as f32);
            let (p, q) = (point(a, s.radius), point(b, s.radius));
            let (r, t) = (point(a, inner(a)), point(b, inner(b)));
            draw_triangle(p, q, r, color);
            draw_triangle(q, t, r, color);
        }
    }
}

/// Sword trails, drawn over the lighting so that they shine.
pub fn blades(view: &View, game: &Game) {
    let world = &game.world;
    let p = &world.player;
    gl_use_material(&view.assets.light);
    let chest = vec2(p.body.x + p.facing * 6.0, p.body.y - 32.0);
    if let Some((step, t)) = p.swing {
        let (from, to, radius, delay) =
            [(-2.0, 0.9, 56.0, 0.05), (1.3, -1.5, 58.0, 0.05), (-2.5, 1.5, 78.0, 0.1)][step];
        let progress = (t - delay) / (COMBO[step].time - delay);
        let color = if step == 2 {
            GOLD
        } else if p.flame.is_some() {
            FIRE
        } else {
            Color::new(0.6, 0.8, 1.0, 1.0)
        };
        slash(view, Slash { at: chest, facing: p.facing, radius, from, to, progress, color });
    }
    if let Some(t) = p.special {
        view.glow(p.body.x, p.body.y - 28.0, 90.0, fade(spirit(p), 0.7));
        for (radius, lag) in [(92.0, 0.0), (70.0, 0.05)] {
            let progress = (t - 0.16 - lag) / 0.36;
            slash(
                view,
                Slash {
                    at: chest,
                    facing: p.facing,
                    radius,
                    from: -2.6,
                    to: 1.9,
                    progress,
                    color: spirit(p),
                },
            );
        }
    }
    if let Some(flame) = p.flame.filter(|_| p.alive()) {
        let pulse = 0.25 + 0.05 * (world.time * 11.0).sin();
        view.glow(p.body.x + p.facing * 16.0, p.body.y - 32.0, 26.0 + flame * 0.3, fade(FIRE, pulse));
    }
    if p.focus >= stirling_samurai::world::FULL_FOCUS && p.alive() {
        let pulse = 0.25 + 0.12 * (world.time * 6.0).sin();
        view.glow(p.body.x, p.body.y - 28.0, 52.0, fade(JADE, pulse));
    }
    for foe in world.foes.iter().filter(|f| f.alive()) {
        let size = scale_of(foe.breed);
        let at = vec2(foe.body.x + foe.facing * 8.0, foe.body.y - foe.body.h * 0.55);
        match foe.mood {
            Mood::Strike(attack) | Mood::Recover(attack) => {
                let (from, to, radius) = match attack {
                    Attack::Slash => (-2.0, 1.0, 58.0),
                    Attack::Thrust => (-0.22, 0.22, 88.0),
                    Attack::Claw => (-1.4, 0.9, 46.0),
                    Attack::Rush => (-0.7, 0.7, 60.0),
                    _ => continue,
                };
                let lead = attack.timing().active;
                let t = if matches!(foe.mood, Mood::Strike(_)) { foe.t } else { foe.t + lead };
                let color = Color::new(1.0, 0.35, 0.25, 1.0);
                slash(
                    view,
                    Slash {
                        at,
                        facing: foe.facing,
                        radius: radius * size,
                        from,
                        to,
                        progress: t / (lead + 0.12),
                        color,
                    },
                );
            }
            Mood::Windup(attack) => {
                // Warning light: red cannot be blocked.
                let timing = attack.timing();
                let grow = (foe.t / timing.windup).min(1.0);
                let color = if timing.heavy { RED } else { CREAM };
                let strength = if timing.heavy { 0.9 } else { 0.45 };
                view.glow(
                    at.x + foe.facing * 14.0,
                    at.y - 8.0,
                    (12.0 + grow * 34.0) * size,
                    fade(color, grow * strength),
                );
                if timing.heavy {
                    let c = view.at(at.x, foe.body.y - foe.body.h - 22.0);
                    let s = view.scale * (5.0 + (foe.t * 30.0).sin());
                    draw_triangle(c + vec2(-s, -s * 2.4), c + vec2(s, -s * 2.4), c + vec2(0.0, s * 0.6), RED);
                    draw_circle(c.x, c.y + s * 1.6, s * 0.6, RED);
                }
            }
            _ => {}
        }
    }
    gl_use_default_material();
}

fn scale_of(breed: Breed) -> f32 {
    match breed {
        Breed::Alpha | Breed::Eater => 1.6,
        Breed::Shogun | Breed::Captain => 1.5,
        Breed::Crow => 0.8,
        _ => 1.0,
    }
}

fn is_beast(breed: Breed) -> bool {
    matches!(breed, Breed::Wolf | Breed::RedWolf | Breed::Alpha)
}

fn foe_pose(sheet: &Sheet, world: &World, foe: &Foe) -> (Pose, usize) {
    // Foes that move together should not step together.
    let time = world.time + foe.body.w * 0.37 + foe.max_health as f32 * 0.21;
    match foe.breed {
        Breed::Crow if matches!(foe.mood, Mood::Strike(_) | Mood::Dead) => (Pose::Idle, 6),
        Breed::Crow => sheet.looped(Pose::Idle, time, 0.07),
        breed if is_beast(breed) => beast_pose(sheet, time, foe),
        _ => warrior_pose(sheet, time, foe),
    }
}

fn beast_pose(sheet: &Sheet, time: f32, foe: &Foe) -> (Pose, usize) {
    let still = foe.body.vx.abs() < 5.0;
    match foe.mood {
        Mood::Idle | Mood::Chase | Mood::Guard if still => sheet.looped(Pose::Idle, time, 0.15),
        Mood::Idle | Mood::Guard => sheet.looped(Pose::Walk, time, 0.11),
        Mood::Chase => sheet.looped(Pose::Run, time, if foe.breed.is_boss() { 0.09 } else { 0.07 }),
        Mood::Windup(Attack::Howl) => (Pose::Howl, (foe.t > 0.3) as usize),
        Mood::Strike(Attack::Howl) | Mood::Recover(Attack::Howl) => (Pose::Howl, 2),
        Mood::Windup(_) => (Pose::Bite, (foe.t > 0.12) as usize),
        Mood::Strike(Attack::Pounce | Attack::Leap) => (Pose::Leap, (foe.body.vy > 0.0) as usize),
        Mood::Strike(Attack::Rush) => sheet.looped(Pose::Run, foe.t, 0.035),
        Mood::Strike(_) => (Pose::Bite, 2 + (foe.t > 0.07) as usize),
        Mood::Recover(_) if foe.t < 0.3 => (Pose::Bite, 3 + (foe.t > 0.12) as usize),
        Mood::Recover(_) => sheet.looped(Pose::Idle, time, 0.15),
        Mood::Stunned => sheet.looped(Pose::Hurt, foe.t, 0.13),
        Mood::Dead => sheet.at(Pose::Dead, foe.t / 0.5),
    }
}

fn warrior_pose(sheet: &Sheet, time: f32, foe: &Foe) -> (Pose, usize) {
    let still = foe.body.vx.abs() < 5.0;
    let heavy = foe.breed == Breed::Captain;
    match foe.mood {
        Mood::Idle | Mood::Chase if still && heavy => (Pose::Guard, 0),
        Mood::Idle | Mood::Chase if still => sheet.looped(Pose::Idle, time, 0.16),
        Mood::Chase if !foe.body.grounded => (Pose::Jump, if foe.body.vy < 0.0 { 1 } else { 4 }),
        Mood::Idle => sheet.looped(Pose::Walk, time, 0.12),
        Mood::Chase if heavy => sheet.looped(Pose::Walk, time, 0.085),
        Mood::Chase => sheet.looped(Pose::Run, time, 0.075),
        Mood::Windup(Attack::Thrust) => (Pose::Thrust, (foe.t > 0.15) as usize),
        Mood::Windup(Attack::Throw | Attack::Volley) => (Pose::Throw, 0),
        Mood::Windup(Attack::Rush) if heavy => (Pose::Thrust, 1),
        Mood::Windup(Attack::Rush | Attack::Leap) => (Pose::Heavy, 0),
        Mood::Windup(Attack::Snuff) => (Pose::Heavy, 4),
        Mood::Strike(Attack::Snuff) => (Pose::Heavy, 3),
        Mood::Windup(_) => (Pose::Cut, 0),
        Mood::Strike(Attack::Thrust) => (Pose::Thrust, 2 + (foe.t > 0.06) as usize),
        Mood::Strike(Attack::Throw | Attack::Volley) => (Pose::Throw, 1 + (foe.t > 0.05) as usize),
        Mood::Strike(Attack::Rush) if heavy => (Pose::Thrust, 3),
        Mood::Strike(Attack::Rush) => (Pose::Heavy, 3),
        Mood::Strike(Attack::Leap) if foe.body.vy < 0.0 => (Pose::Heavy, 1),
        Mood::Strike(Attack::Leap) => (Pose::Heavy, 2),
        Mood::Strike(_) => (Pose::Cut, 1 + (foe.t / 0.05).min(2.0) as usize),
        Mood::Recover(attack) if foe.t < 0.3 => match attack {
            Attack::Thrust => (Pose::Thrust, 4),
            Attack::Rush if heavy => (Pose::Thrust, 4),
            Attack::Throw | Attack::Volley => (Pose::Throw, 2),
            Attack::Leap | Attack::Rush => (Pose::Heavy, 4),
            _ => (Pose::Cut, 4),
        },
        Mood::Recover(_) => sheet.looped(Pose::Idle, time, 0.16),
        Mood::Guard => (Pose::Guard, 1),
        Mood::Stunned => sheet.looped(Pose::Hurt, foe.t, 0.13),
        Mood::Dead => sheet.at(Pose::Dead, foe.t / 0.7),
    }
}

pub fn foes(view: &View, game: &Game) {
    let world = &game.world;
    for foe in &world.foes {
        if (foe.body.x - view.camera.x - view.size.x / 2.0).abs() > view.size.x / 2.0 + 120.0 {
            continue;
        }
        let alpha = if foe.alive() { 1.0 } else { (CORPSE - foe.t) * 2.0 };
        if foe.alive() {
            shadow(view, world, foe.body.x, foe.body.y, foe.body.w * 0.6);
        }
        let sheet = view.assets.sheet(foe.breed);
        let pose = foe_pose(sheet, world, foe);
        let mut placing = Placing {
            at: view.at(foe.body.x, foe.body.y),
            scale: Vec2::splat(view.scale),
            facing: foe.facing,
            angle: 0.0,
            tint: fade(WHITE, alpha),
        };
        // Crouch before a blow, then stretch into it.
        match foe.mood {
            Mood::Windup(a) => {
                let k = (foe.t / a.timing().windup).min(1.0);
                placing.scale *= vec2(1.0 + k * 0.05, 1.0 - k * 0.06);
            }
            Mood::Strike(Attack::Dive) => {
                placing.angle = (foe.body.vy / foe.body.vx.abs().max(1.0)).atan() * foe.facing;
            }
            Mood::Strike(_) => placing.scale *= vec2(1.05, 0.98),
            Mood::Stunned if foe.t < 0.15 => placing.scale *= vec2(0.93, 1.05),
            Mood::Dead if foe.breed == Breed::Crow => placing.angle = foe.t * 9.0,
            _ => {}
        }
        if foe.enraged && foe.alive() {
            gl_use_material(&view.assets.light);
            let pulse = 0.4 + 0.15 * (world.time * 7.0).sin();
            view.glow(foe.body.x, foe.body.y - foe.body.h / 2.0, foe.body.h * 1.1, fade(RED, pulse));
            gl_use_default_material();
        }
        outline(view, sheet, pose, placing, Color::new(1.0, 0.72, 0.62, 0.45));
        sheet.draw(pose, placing);
        if foe.alive() && !world.in_light(foe) {
            gl_use_material(&view.assets.solid);
            sheet.draw(pose, Placing { tint: Color::new(0.03, 0.01, 0.06, 0.96), ..placing });
            gl_use_default_material();
        }
        if foe.flash > 0.0 {
            gl_use_material(&view.assets.solid);
            sheet.draw(pose, Placing { tint: fade(WHITE, (foe.flash / 0.12) * 0.75), ..placing });
            gl_use_default_material();
        }
        overhead(view, foe);
    }
}

/// Where the eyes are, from the feet of a foe facing right.
fn eyes(breed: Breed) -> Vec2 {
    match breed {
        Breed::Wolf | Breed::RedWolf => vec2(25.0, -35.0),
        Breed::Crow => vec2(8.0, -11.0),
        Breed::Eater => vec2(12.0, -84.0),
        _ => vec2(6.0, -48.0),
    }
}

/// All that shows of a foe in the dark.
pub fn stares(view: &View, game: &Game) {
    let world = &game.world;
    if world.player.flame.is_none() {
        return;
    }
    gl_use_material(&view.assets.light);
    for foe in world.foes.iter().filter(|f| f.alive() && !world.in_light(f)) {
        let off = eyes(foe.breed);
        let (x, y) = (foe.body.x + off.x * foe.facing, foe.body.y + off.y);
        let size = scale_of(foe.breed);
        view.glow(x, y, 13.0 * size, fade(RED, 0.8));
        for side in [-2.0, 2.0] {
            let at = view.at(x + side * size - size, y - size);
            draw_rectangle(
                at.x,
                at.y,
                2.0 * size * view.scale,
                1.6 * size * view.scale,
                Color::new(1.0, 0.5, 0.35, 1.0),
            );
        }
    }
    gl_use_default_material();
}

/// Health bar and dizzy stars.
fn overhead(view: &View, foe: &Foe) {
    let top = foe.body.y - foe.body.h - 18.0;
    let (x, y) = (foe.body.x - view.camera.x, top - view.camera.y);
    if foe.alive() && !foe.breed.is_boss() && foe.health < foe.max_health {
        view.block(x - 19.0, y - 1.0, 38.0, 6.0, INK);
        view.block(x - 18.0, y, 36.0 * foe.health as f32 / foe.max_health as f32, 4.0, RED);
    }
    if foe.mood == Mood::Stunned {
        for i in 0..3 {
            let angle = foe.t * 6.0 + i as f32 * TAU / 3.0;
            let at = view.on(x + angle.cos() * 16.0, y + 10.0 + angle.sin() * 4.0);
            draw_poly(at.x, at.y, 4, 3.0 * view.scale, 0.0, GOLD);
        }
    }
}
