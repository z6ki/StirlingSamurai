use super::assets::Assets;
use super::controls::{Button, Controls, BUTTONS};
use super::{Game, Screen, FADE};
use macroquad::prelude::*;
use stirling_samurai::level::TILE;
use stirling_samurai::world::{
    Mood, ATTACK_TIME, MAX_HEALTH, WOLF_CORPSE, WOLF_RECOVER, WOLF_WINDUP,
};

const TALL: f32 = 384.0;
const NARROWEST: f32 = 520.0;
const WIDEST: f32 = 960.0;
const INK: Color = Color::new(0.05, 0.04, 0.08, 1.0);
const CREAM: Color = Color::new(0.98, 0.94, 0.86, 1.0);
const RED: Color = Color::new(0.86, 0.15, 0.17, 1.0);
const GOLD: Color = Color::new(1.0, 0.82, 0.25, 1.0);

/// Maps game pixels to the screen: `frame` is where the picture sits, `scale` how large it is.
pub struct View {
    frame: Rect,
    scale: f32,
    camera: Vec2,
}

impl View {
    pub fn new(game: &Game) -> Self {
        let (sw, sh) = (screen_width(), screen_height());
        let wide = (sw / sh * TALL).clamp(NARROWEST, WIDEST);
        let scale = (sw / wide).min(sh / TALL);
        let (w, h) = (wide * scale, TALL * scale);
        let frame = Rect::new((sw - w) / 2.0, (sh - h) / 2.0, w, h);

        let (level, player) = (&game.world.level, &game.world.player.body);
        let mut camera = vec2(
            (player.x - wide * 0.38).clamp(0.0, (level.width() - wide).max(0.0)),
            level.height() - TALL,
        );
        if game.screen == Screen::Playing {
            camera += game.effects.shake();
        }
        // Whole screen pixels keep neighbouring tiles from showing gaps.
        let dots = scale * screen_dpi_scale();
        camera = (camera * dots).round() / dots;
        Self {
            frame,
            scale,
            camera,
        }
    }

    fn at(&self, x: f32, y: f32) -> Vec2 {
        vec2(
            self.frame.x + (x - self.camera.x) * self.scale,
            self.frame.y + (y - self.camera.y) * self.scale,
        )
    }

    fn picture(&self, texture: &Texture2D, at: Vec2, size: Vec2, tint: Color) {
        let params = DrawTextureParams {
            dest_size: Some(size),
            ..Default::default()
        };
        draw_texture_ex(texture, at.x, at.y, tint, params);
    }

    pub fn draw(&self, game: &Game, assets: &Assets, controls: &Controls) {
        clear_background(INK);
        match game.screen {
            Screen::Title => self.title(game, assets, controls),
            Screen::Victory => self.victory(game, assets, controls),
            Screen::Paused => {
                self.cover(&assets.pause);
                self.shade(0.45);
                self.banner(assets, "PAUSED", CREAM);
                let hint = if controls.touch {
                    "Tap to resume"
                } else {
                    "Click or press P to resume"
                };
                self.text(assets, hint, 0.5, 0.60, 22.0, CREAM);
            }
            Screen::Playing | Screen::GameOver => {
                self.scene(game, assets);
                self.bars();
                if game.screen == Screen::Playing {
                    self.hud(game, assets);
                    if controls.touch {
                        self.buttons(assets, controls);
                    }
                } else {
                    self.shade(0.65);
                    let size = vec2(TALL * 4.0 / 3.0, TALL) * self.scale * 0.8;
                    let at = self.frame.center() - size * vec2(0.5, 0.6);
                    self.picture(&assets.wasted, at, size, WHITE);
                    let hint = if controls.touch {
                        "Tap to try again"
                    } else {
                        "Click or press Enter to try again"
                    };
                    self.text(assets, hint, 0.5, 0.80, 24.0, CREAM);
                }
            }
        }
        if controls.touch && self.frame.y > 60.0 {
            let at = vec2(self.frame.center().x, self.frame.y - 24.0);
            self.text_at(
                assets,
                "Turn your phone sideways for a bigger picture",
                at,
                24.0,
                CREAM,
            );
        }
    }

    /// Covers whatever was drawn outside the picture.
    fn bars(&self) {
        let (f, sw, sh) = (self.frame, screen_width(), screen_height());
        if f.y > 0.5 {
            draw_rectangle(0.0, 0.0, sw, f.y, INK);
            draw_rectangle(0.0, f.bottom(), sw, f.y + 1.0, INK);
        }
        if f.x > 0.5 {
            draw_rectangle(0.0, 0.0, f.x, sh, INK);
            draw_rectangle(f.right(), 0.0, f.x + 1.0, sh, INK);
        }
    }

    fn scene(&self, game: &Game, assets: &Assets) {
        self.background(game, assets);
        self.birds(assets);
        self.gate(game);
        self.tiles(game, assets);
        self.pickups(game, assets);
        self.wolves(game, assets);
        self.player(game, assets);

        let rock = &game.world.rock;
        let at = self.at(rock.body.x, rock.body.y - 22.0);
        let size = 48.0 * self.scale;
        draw_texture_ex(
            &assets.rock,
            at.x - size / 2.0,
            at.y - size / 2.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::splat(size)),
                source: Some(Rect::new(0.0, 0.0, 48.0, 48.0)),
                rotation: rock.angle,
                ..Default::default()
            },
        );

        for s in &game.effects.sparks {
            let (at, size) = (self.at(s.at.x, s.at.y), s.size * self.scale);
            draw_rectangle(
                at.x,
                at.y,
                size,
                size,
                Color {
                    a: s.life.min(1.0),
                    ..s.color
                },
            );
        }
        for (at, label, life) in &game.effects.labels {
            let at = self.at(at.x, at.y);
            self.text_at(assets, label, at, 18.0, Color { a: *life, ..CREAM });
        }
    }

    fn background(&self, game: &Game, assets: &Assets) {
        for (texture, speed) in &assets.backgrounds[game.world.number - 1] {
            let w = texture.width() / texture.height() * self.frame.h;
            let shift = (self.camera.x.max(0.0) * speed * self.scale) % w;
            let mut x = self.frame.x - shift;
            while x < self.frame.right() {
                // The extra pixel hides the seam between copies.
                self.picture(
                    texture,
                    vec2(x, self.frame.y),
                    vec2(w + 1.0, self.frame.h),
                    WHITE,
                );
                x += w;
            }
        }
    }

    fn birds(&self, assets: &Assets) {
        let time = get_time() as f32;
        for i in 0..4 {
            let i = i as f32;
            let lane = self.frame.w / self.scale + 160.0;
            let x =
                lane - (time * (38.0 + i * 5.0) + i * 230.0 + self.camera.x * 0.5) % lane - 50.0;
            let y = 80.0 + i * 27.0 % 70.0 + (time * 1.3 + i).sin() * 6.0;
            let frame = assets.birds.looped(time + i * 0.2, 0.18);
            let at = vec2(self.frame.x + x * self.scale, self.frame.y + y * self.scale);
            assets
                .birds
                .draw(frame, at.x, at.y, self.scale * 0.7, 1.0, WHITE);
        }
    }

    /// A torii gate marks the end of the level.
    fn gate(&self, game: &Game) {
        let world = &game.world;
        let (x, y) = (world.goal_x() - 4.0, world.level.height() - TILE);
        let dark = Color::new(0.45, 0.07, 0.1, 1.0);
        for (left, top, w, h, color) in [
            (-34.0, -92.0, 8.0, 92.0, RED),
            (26.0, -92.0, 8.0, 92.0, RED),
            (-28.0, -92.0, 2.0, 92.0, dark),
            (32.0, -92.0, 2.0, 92.0, dark),
            (-42.0, -82.0, 84.0, 6.0, RED),
            (-4.0, -98.0, 8.0, 18.0, RED),
            (-50.0, -106.0, 100.0, 9.0, RED),
            (-54.0, -111.0, 108.0, 5.0, INK),
        ] {
            let at = self.at(x + left, y + top);
            draw_rectangle(at.x, at.y, w * self.scale, h * self.scale, color);
        }
    }

    fn tiles(&self, game: &Game, assets: &Assets) {
        let level = &game.world.level;
        let first = (self.camera.x / TILE).floor() as i32;
        let last = first + (self.frame.w / self.scale / TILE) as i32 + 2;
        let size = Vec2::splat(TILE * self.scale + 0.5);
        for row in 0..level.rows {
            for col in first..=last {
                let tile = level.tile(col, row);
                let (x, y) = (col as f32 * TILE, row as f32 * TILE);
                if tile == 'f' {
                    let frame = assets
                        .fire
                        .looped(get_time() as f32 + col as f32 * 0.13, 0.1);
                    let at = self.at(x + 16.0, y + TILE);
                    assets.fire.draw(frame, at.x, at.y, self.scale, 1.0, WHITE);
                } else if level.is_ground(col, row) {
                    // A block standing on the ground would otherwise show grass underneath it.
                    let covered = level.is_ground(col, row - 1);
                    let found = assets.tiles.iter().find(|(c, _)| *c == tile);
                    if let Some((_, texture)) = found {
                        let texture = if covered { &assets.under } else { texture };
                        self.picture(texture, self.at(x, y), size, WHITE);
                    }
                }
            }
        }
    }

    fn pickups(&self, game: &Game, assets: &Assets) {
        let time = get_time() as f32;
        let world = &game.world;
        for (x, y) in &world.coins {
            // Squeezing the width makes the flat coin look like it spins.
            let turn = (time * 3.0 + x * 0.02).cos().abs().max(0.15);
            let size = vec2(24.0 * turn, 24.0);
            let at = self.at(x + 16.0 - size.x / 2.0, y + 5.0);
            self.picture(&assets.coin, at, size * self.scale, WHITE);
        }
        let full = world.player.health == MAX_HEALTH;
        for (x, y) in &world.hearts {
            let bob = (time * 3.0 + x).sin() * 2.0;
            let tint = Color {
                a: if full { 0.6 } else { 1.0 },
                ..WHITE
            };
            self.picture(
                &assets.heart,
                self.at(x + 5.0, y + 5.0 + bob),
                Vec2::splat(22.0 * self.scale),
                tint,
            );
        }
    }

    fn wolves(&self, game: &Game, assets: &Assets) {
        let sheets = &assets.wolves[game.world.number - 1];
        let time = game.world.time;
        for wolf in &game.world.wolves {
            let phase = time + wolf.health as f32 * 0.2;
            let (sheet, frame) = match wolf.mood {
                Mood::Idle => (&sheets.idle, sheets.idle.looped(phase, 0.12)),
                Mood::Chase if wolf.body.vx == 0.0 => {
                    (&sheets.idle, sheets.idle.looped(phase, 0.12))
                }
                Mood::Chase => (&sheets.walk, sheets.walk.looped(phase, 0.07)),
                Mood::Windup(t) => (&sheets.attack, sheets.attack.at(t / WOLF_WINDUP * 0.75)),
                Mood::Recover(t) if t < WOLF_RECOVER * 0.4 => {
                    (&sheets.attack, sheets.attack.at(0.75 + t / WOLF_RECOVER))
                }
                Mood::Recover(_) => (&sheets.idle, sheets.idle.looped(phase, 0.12)),
                Mood::Stunned(t) => (&sheets.hurt, sheets.hurt.looped(t, 0.1)),
                Mood::Dead(t) => (&sheets.dead, sheets.dead.at(t / 0.4)),
            };
            let tint = match wolf.mood {
                Mood::Dead(t) => Color {
                    a: ((WOLF_CORPSE - t) * 2.0).clamp(0.0, 1.0),
                    ..WHITE
                },
                Mood::Stunned(_) => Color::new(1.0, 0.6, 0.6, 1.0),
                _ => WHITE,
            };
            let at = self.at(wolf.body.x, wolf.body.y);
            sheet.draw(frame, at.x, at.y, self.scale, wolf.facing, tint);

            if wolf.health < 3 && wolf.health > 0 {
                let bar = self.at(wolf.body.x - 18.0, wolf.body.y - 100.0);
                let s = self.scale;
                draw_rectangle(bar.x - s, bar.y - s, 38.0 * s, 6.0 * s, INK);
                draw_rectangle(bar.x, bar.y, 12.0 * wolf.health as f32 * s, 4.0 * s, RED);
            }
        }
    }

    fn player(&self, game: &Game, assets: &Assets) {
        let p = &game.world.player;
        let time = game.world.time;
        let (sheet, frame) = if let Some(t) = p.dead {
            (&assets.dead, assets.dead.at(t / 1.2))
        } else if p.hurt > 0.0 {
            (&assets.hurt, assets.hurt.looped(time, 0.1))
        } else if let Some(t) = p.attack {
            (&assets.attack, assets.attack.at(t / ATTACK_TIME))
        } else if p.blocking {
            (&assets.block, 1)
        } else if !p.body.grounded {
            // Frames 2 to 7 are the airborne ones; pick by speed so any jump height looks right.
            (
                &assets.jump,
                (4.5 + p.body.vy / 160.0).clamp(2.0, 7.0) as usize,
            )
        } else if p.body.vx.abs() > 20.0 {
            (&assets.run, assets.run.looped(time, 0.075))
        } else {
            (&assets.idle, assets.idle.looped(time, 0.14))
        };
        // Blink while nothing can hurt the player.
        let blink = p.dead.is_none() && p.invulnerable > 0.0 && (time * 14.0) as i32 % 2 == 0;
        let tint = Color {
            a: if blink { 0.4 } else { 1.0 },
            ..WHITE
        };
        let drop = if p.dead.is_none() && !p.body.grounded && p.attack.is_none() && p.hurt <= 0.0 {
            12.0
        } else {
            0.0
        };
        let at = self.at(p.body.x, p.body.y + drop);
        sheet.draw(frame, at.x, at.y, self.scale, p.facing, tint);
    }

    fn hud(&self, game: &Game, assets: &Assets) {
        let (f, s) = (self.frame, self.scale);
        for i in 0..MAX_HEALTH {
            let full = i < game.world.player.health;
            let tint = if full {
                WHITE
            } else {
                Color::new(0.0, 0.0, 0.0, 0.45)
            };
            let at = vec2(f.x + (12.0 + i as f32 * 21.0) * s, f.y + 11.0 * s);
            self.picture(&assets.heart, at, Vec2::splat(19.0 * s), tint);
        }
        let coins = format!("{}", game.coins + game.world.coins_taken);
        self.picture(
            &assets.coin,
            vec2(f.x + 13.0 * s, f.y + 35.0 * s),
            Vec2::splat(17.0 * s),
            WHITE,
        );
        self.text_left(
            assets,
            &coins,
            vec2(f.x + 36.0 * s, f.y + 50.0 * s),
            22.0,
            GOLD,
        );

        let score = format!("Score {}", game.score());
        let width = self.measure(assets, &score, 22.0);
        self.text_left(
            assets,
            &score,
            vec2(f.right() - width - 12.0 * s, f.y + 28.0 * s),
            22.0,
            CREAM,
        );
        if assets.muted {
            let width = self.measure(assets, "Muted", 16.0);
            self.text_left(
                assets,
                "Muted",
                vec2(f.right() - width - 12.0 * s, f.y + 46.0 * s),
                16.0,
                CREAM,
            );
        }

        if game.since < 2.0 && game.leaving.is_none() {
            let fade = (2.0 - game.since).min(1.0);
            let name = format!("LEVEL {}", game.world.number);
            self.text(assets, &name, 0.5, 0.40, 54.0, Color { a: fade, ..CREAM });
        }
        let dark = match game.leaving {
            Some(t) => t / FADE,
            None => 1.0 - game.since / FADE,
        };
        if dark > 0.0 {
            draw_rectangle(
                f.x,
                f.y,
                f.w,
                f.h,
                Color {
                    a: dark.min(1.0),
                    ..INK
                },
            );
        }
    }

    fn buttons(&self, assets: &Assets, controls: &Controls) {
        for button in BUTTONS {
            let (at, r) = button.place();
            let fill = if controls.is_held(button) { GOLD } else { INK };
            draw_circle(at.x, at.y, r, Color { a: 0.3, ..fill });
            draw_circle_lines(at.x, at.y, r, 2.0, Color { a: 0.7, ..CREAM });
            let arrow = |dir: Vec2| {
                let side = dir.perp() * r * 0.4;
                let tail = at - dir * r * 0.25;
                draw_triangle(at + dir * r * 0.45, tail + side, tail - side, CREAM);
            };
            match button {
                Button::Left => arrow(vec2(-1.0, 0.0)),
                Button::Right => arrow(vec2(1.0, 0.0)),
                Button::Jump => arrow(vec2(0.0, -1.0)),
                Button::Attack => self.button_label(assets, "HIT", at, r),
                Button::Block => self.button_label(assets, "BLOCK", at, r),
                Button::Pause => {
                    for x in [-0.35, 0.1] {
                        draw_rectangle(at.x + x * r, at.y - r * 0.4, r * 0.25, r * 0.8, CREAM);
                    }
                }
            }
        }
    }

    fn button_label(&self, assets: &Assets, label: &str, at: Vec2, r: f32) {
        self.text_at(
            assets,
            label,
            at + vec2(0.0, r * 0.2),
            r * 0.7 / self.scale,
            CREAM,
        );
    }

    fn title(&self, game: &Game, assets: &Assets, controls: &Controls) {
        self.cover(&assets.title);
        self.shade(0.25);
        self.text(assets, "STIRLING SAMURAI", 0.5, 0.27, 66.0, CREAM);
        let start = if controls.touch {
            "Tap to start"
        } else {
            "Click or press Enter to start"
        };
        let pulse = 0.65 + 0.35 * (get_time() as f32 * 3.0).sin();
        self.text(assets, start, 0.5, 0.39, 26.0, Color { a: pulse, ..GOLD });
        let lines = [
            "Arrows  move and jump     A  attack     D  block",
            "P  pause     M  mute     F  full screen",
        ];
        if !controls.touch {
            for (i, line) in lines.iter().enumerate() {
                self.text(assets, line, 0.5, 0.88 + i as f32 * 0.06, 19.0, CREAM);
            }
        }
        if game.best > 0 {
            self.text(
                assets,
                &format!("Best score {}", game.best),
                0.5,
                0.47,
                20.0,
                CREAM,
            );
        }
    }

    fn victory(&self, game: &Game, assets: &Assets, controls: &Controls) {
        self.cover(&assets.victory);
        self.shade(0.45);
        self.banner(assets, "VICTORY", GOLD);
        self.text(
            assets,
            &format!("Score {}", game.banked),
            0.5,
            0.60,
            34.0,
            CREAM,
        );
        let best = if game.new_best {
            "New best score!".into()
        } else {
            format!("Best score {}", game.best)
        };
        self.text(
            assets,
            &format!("{} coins     {best}", game.coins),
            0.5,
            0.69,
            22.0,
            CREAM,
        );
        let again = if controls.touch {
            "Tap to play again"
        } else {
            "Click or press Enter to play again"
        };
        self.text(assets, again, 0.5, 0.85, 22.0, CREAM);
    }

    fn banner(&self, assets: &Assets, text: &str, color: Color) {
        self.text(assets, text, 0.5, 0.48, 76.0, color);
    }

    fn shade(&self, amount: f32) {
        let f = self.frame;
        draw_rectangle(f.x, f.y, f.w, f.h, Color { a: amount, ..INK });
    }

    /// Fills the picture area without stretching the image, trimming what does not fit.
    fn cover(&self, texture: &Texture2D) {
        let (f, tw, th) = (self.frame, texture.width(), texture.height());
        let zoom = (f.w / tw).max(f.h / th);
        let (w, h) = (f.w / zoom, f.h / zoom);
        draw_texture_ex(
            texture,
            f.x,
            f.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(f.w, f.h)),
                source: Some(Rect::new((tw - w) / 2.0, (th - h) * 0.7, w, h)),
                ..Default::default()
            },
        );
    }

    /// Centred text; `x` and `y` are fractions of the picture, `size` is in game pixels.
    fn text(&self, assets: &Assets, text: &str, x: f32, y: f32, size: f32, color: Color) {
        let at = vec2(
            self.frame.x + self.frame.w * x,
            self.frame.y + self.frame.h * y,
        );
        self.text_at(assets, text, at, size, color);
    }

    fn text_at(&self, assets: &Assets, text: &str, at: Vec2, size: f32, color: Color) {
        let width = self.measure(assets, text, size);
        self.text_left(assets, text, at - vec2(width / 2.0, 0.0), size, color);
    }

    fn measure(&self, assets: &Assets, text: &str, size: f32) -> f32 {
        measure_text(
            text,
            Some(&assets.font),
            (size * self.scale).round() as u16,
            1.0,
        )
        .width
    }

    fn text_left(&self, assets: &Assets, text: &str, at: Vec2, size: f32, color: Color) {
        // Draw glyphs at the display's real resolution so they stay sharp.
        let dpi = screen_dpi_scale();
        let font_size = (size * self.scale * dpi).round() as u16;
        let offset = (size * self.scale * 0.06).max(1.0);
        let shadow = Color {
            a: color.a * 0.8,
            ..INK
        };
        for (shift, color) in [(offset, shadow), (0.0, color)] {
            draw_text_ex(
                text,
                at.x + shift,
                at.y + shift,
                TextParams {
                    font: Some(&assets.font),
                    font_size,
                    font_scale: 1.0 / dpi,
                    color,
                    ..Default::default()
                },
            );
        }
    }
}
