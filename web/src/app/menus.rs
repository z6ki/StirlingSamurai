//! Every screen apart from the level itself. Each one draws itself and says what was chosen.
use super::assets::{Placing, Pose};
use super::controls::{Controls, Device, Nav};
use super::effects::{CREAM, GOLD, RED};
use super::save::{Save, RANKS};
use super::stage;
use super::view::{fade, View, INK};
use super::{clock, Game};
use macroquad::prelude::*;
use stirling_samurai::level::{INFO, LEVELS};
use stirling_samurai::world::Difficulty;

/// Height of each of `count` rows that start at `top`.
fn row_height(view: &View, top: f32, count: usize) -> f32 {
    if view.touch {
        (44.0 / view.scale).min((view.size.y - top - 28.0) / count as f32)
    } else {
        27.0
    }
}

/// A column of choices. Returns the one picked.
fn list(view: &View, nav: Nav, cursor: &mut usize, rows: &[String], x: f32, top: f32) -> Option<usize> {
    let row_height = row_height(view, top, rows.len());
    let size = if view.touch { 27.0 } else { 23.0 };
    if nav.down {
        *cursor += 1;
    }
    if nav.up {
        *cursor += rows.len() - 1;
    }
    *cursor %= rows.len();
    let mut picked = nav.confirm.then_some(*cursor);
    let wide = rows.iter().map(|r| view.measure(r, size)).fold(150.0, f32::max) + 44.0;
    for (i, row) in rows.iter().enumerate() {
        let y = top + i as f32 * row_height;
        let at = view.on(x - wide / 2.0, y);
        let area = Rect::new(at.x, at.y, wide * view.scale, row_height * view.scale);
        if nav.point.is_some_and(|p| area.contains(p)) {
            *cursor = i;
            if nav.click {
                picked = Some(i);
            }
        }
        let chosen = *cursor == i;
        if chosen {
            view.block(x - wide / 2.0, y + 1.0, wide, row_height - 3.0, fade(RED, 0.85));
            view.block(x - wide / 2.0 - 3.0, y + 1.0, 3.0, row_height - 3.0, GOLD);
        }
        view.centred(
            row,
            x,
            y + row_height / 2.0 + size * 0.24,
            size,
            if chosen { WHITE } else { fade(CREAM, 0.85) },
        );
    }
    picked
}

fn dim(view: &View, amount: f32) {
    view.cover(fade(INK, amount));
}

/// The dusk scene behind the title and the ending.
fn dusk(view: &View, time: f32, pose: Option<Pose>) {
    let scroll = time * 14.0;
    stage::scenery(view, 6, scroll);
    stage::weather(view, 6, vec2(scroll, 0.0), false);
    let ground = view.size.y * 0.93;
    view.block(0.0, ground, view.size.x, view.size.y, Color::new(0.10, 0.03, 0.12, 1.0));
    view.block(0.0, ground, view.size.x, 2.0, Color::new(0.42, 0.14, 0.24, 1.0));
    if let Some(pose) = pose {
        let sheet = view.assets.samurai.sheet(pose);
        let frame = sheet.looped(time, if pose == Pose::Idle { 0.16 } else { 0.1 });
        let breath = 1.0 + (time * 2.4).sin() * 0.012;
        let at = view.on(view.size.x * 0.17, ground + 2.0);
        let scale = vec2(2.0, 2.0 * breath) * view.scale;
        sheet.draw(frame, Placing { at, scale, facing: 1.0, angle: 0.0, tint: WHITE });
    }
    stage::weather(view, 6, vec2(scroll, 0.0), true);
}

fn footer(view: &View, controls: &Controls, back: bool) {
    let text = match (controls.device, back) {
        (Device::Touch, _) => "Tap to choose",
        (Device::Keyboard, true) => "Arrows and Enter to choose     Esc to go back",
        (Device::Keyboard, false) => "Arrows and Enter to choose     F for full screen",
        (Device::Gamepad, true) => "A to choose     B to go back",
        (Device::Gamepad, false) => "A to choose",
    };
    let size = if view.touch { 19.0 } else { 15.0 };
    view.centred(text, view.size.x / 2.0, view.size.y - 9.0, size, fade(CREAM, 0.7));
}

/// A way out for fingers and mice. Also true for the back key.
pub fn back(view: &View, nav: Nav) -> bool {
    let (w, h) = if view.touch { (96.0, 40.0) } else { (70.0, 26.0) };
    let at = view.on(10.0, 10.0);
    let over = nav.point.is_some_and(|p| Rect::new(at.x, at.y, w * view.scale, h * view.scale).contains(p));
    view.panel(10.0, 10.0, w, h, fade(INK, 0.6), fade(CREAM, 0.5));
    view.centred("Back", 10.0 + w / 2.0, 10.0 + h / 2.0 + 6.0, if view.touch { 26.0 } else { 20.0 }, CREAM);
    nav.back || (over && nav.click)
}

pub enum TitleChoice {
    Continue,
    New,
    Levels,
    Settings,
    Help,
}

pub fn title(view: &View, game: &mut Game, controls: &Controls) -> Option<TitleChoice> {
    let time = get_time() as f32;
    dusk(view, time, Some(Pose::Idle));
    let middle = view.size.x * 0.58;
    let top = view.size.y * 0.24;
    view.centred("STIRLING", middle, top, 62.0, CREAM);
    view.centred("SAMURAI", middle, top + 46.0, 62.0, GOLD);

    if !game.woken {
        let pulse = 0.65 + 0.35 * (time * 3.0).sin();
        let text = match controls.device {
            Device::Touch => "Tap to start",
            Device::Keyboard => "Press Enter or click to start",
            Device::Gamepad => "Press A to start",
        };
        let y = view.size.y * 0.60;
        view.block(middle - 160.0, y - 24.0, 320.0, 34.0, fade(INK, 0.6));
        view.centred(text, middle, y, 26.0, fade(CREAM, pulse));
        return None;
    }
    let mut rows = Vec::new();
    let mut choices = Vec::new();
    let mut add = |text: String, choice| {
        rows.push(text);
        choices.push(choice);
    };
    if game.save.records[0].is_some() {
        let next = game.save.next_level();
        add(format!("Continue: {}", INFO[next - 1].name), TitleChoice::Continue);
    }
    add("New game".into(), TitleChoice::New);
    add("Choose level".into(), TitleChoice::Levels);
    add("Settings".into(), TitleChoice::Settings);
    add("How to play".into(), TitleChoice::Help);
    let picked = list(view, controls.nav, &mut game.cursor, &rows, middle, top + 66.0);
    let total = game.save.total();
    if total > 0 {
        view.right(&format!("Best total {total}"), view.size.x - 12.0, 22.0, 18.0, GOLD);
    }
    footer(view, controls, false);
    picked.map(|i| choices.swap_remove(i))
}

pub fn difficulty(view: &View, game: &mut Game, controls: &Controls) -> Option<Difficulty> {
    dusk(view, get_time() as f32, None);
    dim(view, 0.55);
    view.title("Choose your path", view.size.y * 0.26);
    let rows = Difficulty::ALL.map(|d| d.name().to_string());
    let x = view.size.x / 2.0;
    let top = view.size.y * 0.38;
    let picked = list(view, controls.nav, &mut game.cursor, &rows, x, top);
    let about = [
        "10 hearts and slower enemies",
        "7 hearts. The way it was meant to be",
        "5 hearts and faster enemies",
    ];
    view.centred(about[game.cursor], x, top + row_height(view, top, 3) * 3.0 + 26.0, 20.0, GOLD);
    footer(view, controls, true);
    picked.map(|i| Difficulty::ALL[i])
}

pub fn levels(view: &View, game: &mut Game, controls: &Controls) -> Option<usize> {
    dusk(view, get_time() as f32, None);
    dim(view, 0.6);
    view.title("Levels", 44.0);
    let nav = controls.nav;
    let moves =
        nav.right as usize + nav.down as usize * 3 + nav.left as usize * (LEVELS - 1) + nav.up as usize * 3;
    game.cursor = (game.cursor + moves) % LEVELS;
    let mut picked = nav.confirm.then_some(game.cursor);
    let (w, h, gap) = (154.0, 118.0, 12.0);
    let left = (view.size.x - w * 3.0 - gap * 2.0) / 2.0;
    let top = 66.0 + (view.size.y - 384.0) / 3.0;
    for i in 0..LEVELS {
        let (x, y) = (left + (i % 3) as f32 * (w + gap), top + (i / 3) as f32 * (h + gap));
        let open = i < game.save.unlocked;
        let at = view.on(x, y);
        if nav.point.is_some_and(|p| Rect::new(at.x, at.y, w * view.scale, h * view.scale).contains(p)) {
            game.cursor = i;
            if nav.click {
                picked = Some(i);
            }
        }
        // A small window onto each level's scenery.
        for layer in &view.assets.scenery[i] {
            let tall = layer.texture.height();
            let params = DrawTextureParams {
                dest_size: Some(vec2(w, 66.0) * view.scale),
                source: Some(Rect::new(tall * 0.35, tall * 0.35, tall * 0.6 * w / 66.0, tall * 0.6)),
                ..Default::default()
            };
            draw_texture_ex(&layer.texture, at.x, at.y, if open { WHITE } else { DARKGRAY }, params);
        }
        view.block(x, y + 66.0, w, h - 66.0, fade(INK, 0.92));
        let name = format!("{}. {}", i + 1, INFO[i].name);
        view.left(&name, x + 7.0, y + 84.0, 18.0, if open { CREAM } else { GRAY });
        match (&game.save.records[i], open) {
            (Some(r), _) => {
                view.left(
                    &format!("{}   {}", r.score, clock(r.time as f32 / 10.0)),
                    x + 7.0,
                    y + 104.0,
                    16.0,
                    fade(CREAM, 0.8),
                );
                view.right(
                    &RANKS[r.rank as usize].to_string(),
                    x + w - 8.0,
                    y + 106.0,
                    34.0,
                    rank_color(r.rank as usize),
                );
                for k in 0..r.scrolls {
                    let at = view.on(x + 6.0 + k as f32 * 18.0, y + 5.0);
                    view.picture(&view.assets.props.scroll, at, Vec2::splat(17.0 * view.scale), WHITE);
                }
            }
            (None, true) => view.left("Not finished yet", x + 7.0, y + 104.0, 16.0, fade(CREAM, 0.6)),
            (None, false) => view.left("Locked", x + 7.0, y + 104.0, 16.0, GRAY),
        }
        if game.cursor == i {
            view.panel(x - 2.0, y - 2.0, w + 4.0, h + 4.0, BLANK, GOLD);
        }
    }
    footer(view, controls, true);
    picked.filter(|i| *i < game.save.unlocked).map(|i| i + 1)
}

fn rank_color(rank: usize) -> Color {
    [
        Color::new(0.75, 0.6, 0.5, 1.0),
        Color::new(0.75, 0.82, 0.9, 1.0),
        GOLD,
        Color::new(1.0, 0.45, 0.35, 1.0),
    ][rank]
}

/// Returns true to leave.
pub fn settings(view: &View, game: &mut Game, controls: &Controls) -> bool {
    dusk(view, get_time() as f32, None);
    dim(view, 0.65);
    view.title("Settings", view.size.y * 0.22);
    let bar = |v: u32| format!("{}{}", "|".repeat(v as usize), ".".repeat(10 - v as usize));
    let save = &game.save;
    let rows = [
        format!("Music  {}", bar(save.music)),
        format!("Sounds  {}", bar(save.effects)),
        format!("Screen shake: {}", if save.shake { "on" } else { "off" }),
        format!("Difficulty: {}", save.difficulty.name()),
        "Back".to_string(),
    ];
    let mut nav = controls.nav;
    let x = view.size.x / 2.0;
    let top = view.size.y * 0.32;
    // Clicking the left half of a row turns it down, the right half up.
    let lower = nav.click && nav.point.is_some_and(|p| p.x < view.on(x, 0.0).x);
    nav.confirm |= nav.left || nav.right;
    let picked = list(view, nav, &mut game.cursor, &rows, x, top);
    let note = match (game.cursor, view.touch) {
        (3, _) => "Applies from the next level you start",
        (0 | 1, true) => "Tap the left side for less, the right side for more",
        (0 | 1, false) => "Left for less, Right for more",
        _ => "",
    };
    view.centred(note, x, view.size.y * 0.29, 17.0, fade(CREAM, 0.7));
    footer(view, controls, true);
    let down = nav.left || lower;
    let turn = |v: u32| if down { v.saturating_sub(1) } else { (v + 1).min(10) };
    match picked {
        Some(0) => game.save.music = turn(game.save.music),
        Some(1) => game.save.effects = turn(game.save.effects),
        Some(2) => game.save.shake = !game.save.shake,
        Some(3) => {
            let step = if down { 2 } else { 1 };
            game.save.difficulty = Difficulty::ALL[(game.save.difficulty as usize + step) % 3];
        }
        Some(_) => return !(nav.left || nav.right),
        None => return nav.back,
    }
    game.save.store();
    nav.back
}

/// Returns true to leave.
pub fn help(view: &View, controls: &Controls) -> bool {
    dusk(view, get_time() as f32, None);
    dim(view, 0.7);
    view.title("How to play", 44.0);
    let rows = [
        ("{move}", "Run"),
        ("{jump}", "Jump. Again in the air for a second jump"),
        ("{attack}", "Attack. The third quick hit is the strongest"),
        ("{dash}", "Dash through enemies and over gaps"),
        ("{block}", "Block. Just before a hit lands, it is a parry"),
        ("{throw}", "Throw a star"),
        ("{special}", "Spirit slash, when the green bar is full"),
    ];
    let x = view.size.x / 2.0 - 230.0;
    let top = 80.0 + (view.size.y - 384.0) / 3.0;
    for (i, (button, text)) in rows.iter().enumerate() {
        let y = top + i as f32 * 26.0;
        view.left(&controls.explain(button), x, y, 20.0, GOLD);
        view.left(text, x + 130.0, y, 20.0, CREAM);
    }
    let y = top + rows.len() as f32 * 26.0 + 10.0;
    view.left("Red flashes cannot be blocked: dash away. Shrines restore your health.", x, y, 18.0, CREAM);
    view.left("Each level hides three scrolls. Some are behind cracked walls.", x, y + 22.0, 18.0, CREAM);
    if controls.device == Device::Keyboard {
        view.left(
            "P pause     M mute     F full screen     A gamepad works too",
            x,
            y + 48.0,
            18.0,
            fade(CREAM, 0.7),
        );
    }
    footer(view, controls, true);
    back(view, controls.nav) || controls.nav.any()
}

pub enum PauseChoice {
    Resume,
    Restart,
    Settings,
    Help,
    Leave,
}

pub fn paused(view: &View, game: &mut Game, controls: &Controls) -> Option<PauseChoice> {
    dim(view, 0.65);
    view.title("Paused", view.size.y * 0.24);
    let rows = ["Resume", "Restart level", "Settings", "How to play", "Leave level"].map(String::from);
    let (x, top) = (view.size.x / 2.0, view.size.y * 0.33);
    let picked = list(view, controls.nav, &mut game.cursor, &rows, x, top);
    footer(view, controls, true);
    if controls.nav.back {
        return Some(PauseChoice::Resume);
    }
    Some(match picked? {
        0 => PauseChoice::Resume,
        1 => PauseChoice::Restart,
        2 => PauseChoice::Settings,
        3 => PauseChoice::Help,
        _ => PauseChoice::Leave,
    })
}

/// Shown while a level's music is made.
pub fn card(view: &View, number: usize, shown: f32) {
    view.cover(INK);
    let (x, y) = (view.size.x / 2.0, view.size.y * 0.46);
    view.centred(&format!("Level {number}"), x, y - 40.0, 24.0, fade(GOLD, shown));
    view.centred(INFO[number - 1].name, x, y, 50.0, fade(CREAM, shown));
    view.block(x - 90.0, y + 14.0, 180.0 * shown, 2.0, RED);
}

/// Some(true) to rise again at the last shrine, Some(false) to leave.
pub fn defeat(view: &View, game: &mut Game, controls: &Controls) -> Option<bool> {
    let shown = (game.since * 1.4).min(1.0);
    view.cover(fade(Color::new(0.16, 0.0, 0.03, 1.0), 0.8 * shown));
    let y = view.size.y * 0.36;
    let wide = view.size.x * shown;
    view.block((view.size.x - wide) / 2.0, y - 46.0, wide, 62.0, fade(INK, 0.8));
    view.centred("DEFEATED", view.size.x / 2.0, y, 60.0 + (1.0 - shown) * 30.0, fade(RED, shown));
    let lit = game.world.shrines.iter().any(|s| s.2);
    let again = if lit { "Rise at the shrine" } else { "Try again" };
    let rows = [again.to_string(), "Leave level".into()];
    // A held attack key must not skip this.
    let nav = if game.since > 0.5 { controls.nav } else { Nav::default() };
    let picked = list(view, nav, &mut game.cursor, &rows, view.size.x / 2.0, y + 44.0);
    footer(view, controls, false);
    picked.map(|i| i == 0)
}

fn go_on(view: &View, controls: &Controls) {
    let text = match controls.device {
        Device::Touch => "Tap to go on",
        Device::Keyboard => "Press Enter to go on",
        Device::Gamepad => "Press A to go on",
    };
    view.centred(text, view.size.x / 2.0, view.size.y - 9.0, 20.0, GOLD);
}

/// Returns true to go on.
pub fn result(view: &View, game: &Game, controls: &Controls) -> bool {
    let world = &game.world;
    dim(view, (game.since * 2.0).min(0.8));
    view.title(&format!("{} cleared", INFO[world.number - 1].name), view.size.y * 0.18);
    let par = INFO[world.number - 1].par;
    let lines = [
        ("Time", format!("{}  (goal {})", clock(world.time), clock(par)), world.time <= par),
        (
            "Coins",
            format!("{} of {}", world.coins_taken, world.coins_total),
            world.coins_taken * 5 >= world.coins_total * 4,
        ),
        (
            "Enemies",
            format!("{} of {}", world.slain, world.foes_total),
            world.slain * 5 >= world.foes_total * 4,
        ),
        ("Scrolls", format!("{} of 3", world.scrolls_taken), world.scrolls_taken == 3),
        ("Defeats", world.deaths.to_string(), world.deaths == 0),
        ("Best combo", format!("{} hits", world.best_combo), world.best_combo >= 10),
    ];
    let x = view.size.x / 2.0 - 210.0;
    let top = view.size.y * 0.32;
    for (i, (name, value, good)) in lines.iter().enumerate() {
        let shown = ((game.since - 0.3 - i as f32 * 0.14) * 5.0).clamp(0.0, 1.0);
        let y = top + i as f32 * 25.0;
        view.left(name, x + (1.0 - shown) * -20.0, y, 21.0, fade(CREAM, shown * 0.8));
        view.left(value, x + 110.0, y, 21.0, fade(if *good { GOLD } else { CREAM }, shown));
    }
    let shown = ((game.since - 1.3) * 3.0).clamp(0.0, 1.0);
    let y = top + 6.0 * 25.0 + 12.0;
    let score = (world.final_score() as f32 * shown) as u32;
    view.left(&format!("Score {score}"), x, y, 30.0, CREAM);
    if game.new_best && shown == 1.0 {
        view.left("New best", x + 170.0, y, 22.0, GOLD);
    }
    // The rank lands like a seal.
    let stamp = ((game.since - 1.6) * 4.0).clamp(0.0, 1.0);
    if stamp > 0.0 {
        let rank = world.rank();
        let place = RANKS.iter().position(|r| *r == rank).unwrap_or(0);
        let at = view.on(view.size.x / 2.0 + 145.0, top + 62.0);
        let r = (58.0 + (1.0 - stamp) * 60.0) * view.scale;
        draw_circle(at.x, at.y, r, fade(RED, 0.25 * stamp));
        draw_circle_lines(at.x, at.y, r, 4.0 * view.scale, fade(RED, stamp));
        let size = 92.0 + (1.0 - stamp) * 80.0;
        view.centred(
            &rank.to_string(),
            view.size.x / 2.0 + 147.0,
            top + 90.0,
            size,
            fade(rank_color(place), stamp),
        );
    }
    if game.since > 1.8 {
        go_on(view, controls);
    }
    game.since > 1.0 && controls.nav.any()
}

/// Returns true to go back to the title.
pub fn victory(view: &View, game: &Game, controls: &Controls, save: &Save) -> bool {
    let time = get_time() as f32;
    dusk(view, time, Some(Pose::Walk));
    let x = view.size.x * 0.62;
    let left = x - 130.0;
    view.block(left - 14.0, 16.0, 288.0, view.size.y - 48.0, fade(INK, 0.6));
    view.centred("VICTORY", x, 62.0, 56.0, GOLD);
    view.centred("The Shogun has fallen. The road home is open.", x, 86.0, 16.0, CREAM);
    for (i, record) in save.records.iter().enumerate() {
        let y = 118.0 + i as f32 * 27.0;
        view.left(INFO[i].name, left, y, 20.0, CREAM);
        if let Some(r) = record {
            view.right(&r.score.to_string(), left + 205.0, y, 20.0, fade(CREAM, 0.85));
            view.right(
                &RANKS[r.rank as usize].to_string(),
                left + 250.0,
                y,
                26.0,
                rank_color(r.rank as usize),
            );
        }
    }
    view.centred(&format!("Total {}", save.total()), x, 118.0 + 6.0 * 27.0 + 14.0, 28.0, GOLD);
    let scrolls: u32 = save.records.iter().flatten().map(|r| r.scrolls).sum();
    view.centred(&format!("{scrolls} of 18 scrolls found"), x, 118.0 + 6.0 * 27.0 + 36.0, 18.0, CREAM);
    go_on(view, controls);
    game.since > 1.0 && controls.nav.any()
}
