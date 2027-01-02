//! Every screen apart from the level itself. Each one draws itself and says what was chosen.
use super::assets::{Placing, Pose};
use super::controls::{Controls, Device, Keys, Nav, ACTIONS, CHOICES};
use super::effects::{CREAM, GOLD, RED};
use super::save::RANKS;
use super::stage;
use super::stage::DUSK;
use super::view::{fade, View, INK};
use super::{clock, full_screen, FullScreen, Game};
use macroquad::prelude::*;
use stirling_samurai::level::{ENDING, FLAME, INFO, LEVELS, OPENING, SCROLLS};
use stirling_samurai::world::Difficulty;

/// Height of each of `count` rows that start at `top`.
fn row_height(view: &View, top: f32, count: usize) -> f32 {
    if view.touch {
        (44.0 / view.scale).min((view.clear.bottom() - top - 28.0) / count as f32)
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
    stage::scenery(view, DUSK, scroll);
    stage::weather(view, DUSK, vec2(scroll, 0.0), false);
    let ground = view.size.y * 0.93;
    view.block(0.0, ground, view.size.x, view.size.y, Color::new(0.10, 0.03, 0.12, 1.0));
    view.block(0.0, ground, view.size.x, 2.0, Color::new(0.42, 0.14, 0.24, 1.0));
    if let Some(pose) = pose {
        let sheet = &view.assets.samurai;
        let frame = sheet.looped(pose, time, if pose == Pose::Idle { 0.16 } else { 0.1 });
        let breath = 1.0 + (time * 2.4).sin() * 0.012;
        let at = view.on(view.size.x * 0.17, ground + 2.0);
        let scale = vec2(3.0, 3.0 * breath) * view.scale;
        sheet.draw(frame, Placing { at, scale, facing: 1.0, angle: 0.0, tint: WHITE });
    }
    stage::weather(view, DUSK, vec2(scroll, 0.0), true);
}

fn footer(view: &View, controls: &Controls, back: bool) {
    let text = match (controls.device, back) {
        (Device::Touch, _) => "Tap to choose",
        (Device::Keyboard, true) => "Arrows or WASD, and Enter to choose     Esc to go back",
        (Device::Keyboard, false) => "Arrows or WASD, and Enter to choose     F for full screen",
        (Device::Gamepad, true) => "A to choose     B to go back",
        (Device::Gamepad, false) => "A to choose",
    };
    let size = if view.touch { 19.0 } else { 15.0 };
    view.centred(text, view.size.x / 2.0, view.clear.bottom() - 9.0, size, fade(CREAM, 0.7));
}

/// A button in the top left corner. True when it is chosen.
fn corner(view: &View, nav: Nav, label: &str) -> bool {
    let (size, h) = if view.touch { (26.0, 44.0 / view.scale) } else { (20.0, 26.0) };
    let w = (view.measure(label, size) + 24.0).max(if view.touch { 96.0 } else { 70.0 });
    let (x, y) = (view.clear.x + 10.0, view.clear.y + 10.0);
    let at = view.on(x, y);
    let over = nav.point.is_some_and(|p| Rect::new(at.x, at.y, w * view.scale, h * view.scale).contains(p));
    view.panel(x, y, w, h, fade(INK, 0.6), fade(CREAM, 0.5));
    view.centred(label, x + w / 2.0, y + h / 2.0 + 6.0, size, CREAM);
    over && nav.click
}

/// A way out for fingers and mice. Also true for the back key.
pub fn back(view: &View, nav: Nav) -> bool {
    corner(view, nav, "Back") || nav.back
}

/// Keyboards have a key for this.
fn full_screen_button(view: &View, nav: Nav) -> bool {
    let label = match full_screen() {
        FullScreen::Impossible => return false,
        FullScreen::On => "Leave full screen",
        FullScreen::Off | FullScreen::FromHome => "Full screen",
    };
    view.touch && corner(view, nav, label)
}

/// How to get full screen on an iPhone, where a page cannot do it by itself. Returns true to leave.
pub fn install(view: &View, controls: &Controls) -> bool {
    dusk(view, get_time() as f32, None);
    dim(view, 0.72);
    view.title("Full screen", view.size.y * 0.2);
    let x = view.size.x / 2.0;
    let mut y = view.size.y * 0.34;
    view.centred("iPhones only allow this from the Home Screen:", x, y, 21.0, CREAM);
    y += 40.0;
    for (i, step) in [
        "Tap the Share button. If you cannot see it, tap the three dots first",
        "Choose Add to Home Screen, then Add",
        "Open Samurai from your Home Screen",
    ]
    .iter()
    .enumerate()
    {
        view.left(&format!("{}", i + 1), x - 230.0, y, 28.0, GOLD);
        for line in view.wrap(step, 23.0, 420.0) {
            view.left(&line, x - 200.0, y, 23.0, CREAM);
            y += 25.0;
        }
        y += 14.0;
    }
    back(view, controls.nav)
}

pub enum TitleChoice {
    /// The level where the sword carries a flame.
    Flame,
    Continue,
    New,
    Levels,
    Scrolls,
    Settings,
    Help,
    FullScreen,
}

pub fn title(view: &View, game: &mut Game, controls: &Controls) -> Option<TitleChoice> {
    let time = get_time() as f32;
    dusk(view, time, Some(Pose::Idle));
    let middle = view.size.x * 0.58;
    let top = view.size.y * if view.touch { 0.16 } else { 0.24 };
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
    add(format!("New: {}", INFO[FLAME - 1].name), TitleChoice::Flame);
    if game.save.records().iter().any(Option::is_some) {
        let next = game.save.next_level();
        add(format!("Continue: {}", INFO[next - 1].name), TitleChoice::Continue);
    }
    add("New game".into(), TitleChoice::New);
    add("Choose level".into(), TitleChoice::Levels);
    if game.save.scrolls_found() > 0 {
        add("Kage's diary".into(), TitleChoice::Scrolls);
    }
    add("Settings".into(), TitleChoice::Settings);
    add("How to play".into(), TitleChoice::Help);
    let picked = list(view, controls.nav, &mut game.cursor, &rows, middle, top + 66.0);
    let total = game.save.total();
    if total > 0 {
        view.right(
            &format!("{} best total {total}", game.save.difficulty.name()),
            view.clear.right() - 12.0,
            view.clear.y + 22.0,
            18.0,
            GOLD,
        );
    }
    footer(view, controls, false);
    if full_screen_button(view, controls.nav) {
        return Some(TitleChoice::FullScreen);
    }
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
    let y = top + row_height(view, top, 3) * 3.0 + 26.0;
    view.centred(about[game.cursor], x, y, 20.0, GOLD);
    view.centred("Each path keeps its own records", x, y + 24.0, 17.0, fade(CREAM, 0.7));
    footer(view, controls, true);
    picked.map(|i| Difficulty::ALL[i])
}

pub fn levels(view: &View, game: &mut Game, controls: &Controls) -> Option<usize> {
    dusk(view, get_time() as f32, None);
    dim(view, 0.6);
    view.title("Levels", 38.0);
    view.right(game.save.difficulty.name(), view.clear.right() - 12.0, view.clear.y + 24.0, 18.0, GOLD);
    let nav = controls.nav;
    let moves = nav.right as usize
        + nav.down as usize * 3
        + nav.left as usize * (LEVELS - 1)
        + nav.up as usize * (LEVELS - 3);
    game.cursor = (game.cursor + moves) % LEVELS;
    let mut picked = nav.confirm.then_some(game.cursor);
    let (w, h, gap) = (154.0, 92.0, 9.0);
    let thumb = 50.0;
    let left = (view.size.x - w * 3.0 - gap * 2.0) / 2.0;
    let top = 58.0 + (view.size.y - 384.0) / 3.0;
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
        for layer in view.assets.scenery(i + 1) {
            let tall = layer.texture.height();
            let params = DrawTextureParams {
                dest_size: Some(vec2(w, thumb) * view.scale),
                source: Some(Rect::new(tall * 0.35, tall * 0.35, tall * 0.6 * w / thumb, tall * 0.6)),
                ..Default::default()
            };
            draw_texture_ex(&layer.texture, at.x, at.y, if open { WHITE } else { DARKGRAY }, params);
        }
        view.block(x, y + thumb, w, h - thumb, fade(INK, 0.92));
        let name = format!("{}. {}", i + 1, INFO[i].name);
        view.left(&name, x + 7.0, y + 67.0, 18.0, if open { CREAM } else { GRAY });
        match (&game.save.records()[i], open) {
            (Some(r), _) => {
                view.left(
                    &format!("{}   {}", r.score, clock(r.time as f32 / 10.0)),
                    x + 7.0,
                    y + 84.0,
                    16.0,
                    fade(CREAM, 0.8),
                );
                view.right(
                    &RANKS[r.rank as usize].to_string(),
                    x + w - 8.0,
                    y + 86.0,
                    34.0,
                    rank_color(r.rank as usize),
                );
                for k in (0..SCROLLS).filter(|k| r.scrolls >> k & 1 == 1) {
                    let at = view.on(x + 6.0 + k as f32 * 18.0, y + 5.0);
                    view.picture(&view.assets.props.scroll, at, Vec2::splat(17.0 * view.scale), WHITE);
                }
            }
            (None, true) => view.left("Not finished yet", x + 7.0, y + 84.0, 16.0, fade(CREAM, 0.6)),
            (None, false) => view.left("Locked", x + 7.0, y + 84.0, 16.0, GRAY),
        }
        if game.cursor == i {
            view.panel(x - 2.0, y - 2.0, w + 4.0, h + 4.0, BLANK, GOLD);
        }
    }
    if !view.touch {
        footer(view, controls, true);
    }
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

pub enum SettingsChoice {
    Leave,
    Keys,
}

pub fn settings(view: &View, game: &mut Game, controls: &Controls) -> Option<SettingsChoice> {
    dusk(view, get_time() as f32, None);
    dim(view, 0.65);
    // Fingers need the room for larger rows.
    let (title, hint, top) = if view.touch { (0.13, 0.205, 0.23) } else { (0.22, 0.29, 0.32) };
    view.title("Settings", view.size.y * title);
    let bar = |v: u32| format!("{}{}", "|".repeat(v as usize), ".".repeat(10 - v as usize));
    let save = &game.save;
    let mut rows = vec![
        format!("Music  {}", bar(save.music)),
        format!("Sounds  {}", bar(save.effects)),
        format!("Screen shake: {}", if save.shake { "on" } else { "off" }),
        format!("Difficulty: {}", save.difficulty.name()),
        "Keys".to_string(),
        "Back".to_string(),
    ];
    if view.touch {
        rows.remove(4);
    }
    let mut nav = controls.nav;
    let x = view.size.x / 2.0;
    // Clicking the left half of a row turns it down, the right half up.
    let lower = nav.click && nav.point.is_some_and(|p| p.x < view.on(x, 0.0).x);
    nav.confirm |= nav.left || nav.right;
    let picked = list(view, nav, &mut game.cursor, &rows, x, view.size.y * top);
    let picked = picked.map(|row| if view.touch && row == 4 { 5 } else { row });
    let note = match (game.cursor, view.touch) {
        (3, _) => "Applies from the next level you start. Each has its own records",
        (0 | 1, true) => "Tap the left side for less, the right side for more",
        (0 | 1, false) => "Left for less, Right for more",
        _ => "",
    };
    view.centred(note, x, view.size.y * hint, 17.0, fade(CREAM, 0.7));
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
        Some(_) if nav.left || nav.right => return None,
        Some(4) => return Some(SettingsChoice::Keys),
        Some(_) => return Some(SettingsChoice::Leave),
        None => return nav.back.then_some(SettingsChoice::Leave),
    }
    game.save.store();
    nav.back.then_some(SettingsChoice::Leave)
}

/// Returns true to leave. `game.cursor` counts places from left to right, then the two rows below.
pub fn keys(view: &View, game: &mut Game, controls: &Controls) -> bool {
    dusk(view, get_time() as f32, None);
    dim(view, 0.72);
    view.title("Keys", 40.0);
    const PLACES: usize = ACTIONS.len() * CHOICES;
    let mut nav = controls.nav;
    if let Some(place) = game.binding {
        // The next key goes into the chosen place, whatever it does in menus.
        nav = Nav::default();
        if controls.nav.click || controls.typed == Some(KeyCode::Escape) {
            game.binding = None;
        } else if let Some(key) = controls.typed {
            game.binding = None;
            game.refused = !game.save.keys.choose(place / CHOICES, place % CHOICES, key);
            game.save.store();
        }
    }
    let row =
        |cursor: usize| if cursor < PLACES { cursor / CHOICES } else { ACTIONS.len() + cursor - PLACES };
    let rows = ACTIONS.len() + 2;
    if nav.up || nav.down {
        let next = (row(game.cursor) + if nav.down { 1 } else { rows - 1 }) % rows;
        let col = if game.cursor < PLACES { game.cursor % CHOICES } else { 0 };
        game.cursor = if next < ACTIONS.len() { next * CHOICES + col } else { PLACES + next - ACTIONS.len() };
    }
    if game.cursor < PLACES && (nav.left || nav.right) {
        let col = (game.cursor + if nav.right { 1 } else { CHOICES - 1 }) % CHOICES;
        game.cursor = game.cursor / CHOICES * CHOICES + col;
    }
    let mut picked = nav.confirm.then_some(game.cursor);
    let left = view.size.x / 2.0 - 235.0;
    let top = 62.0 + (view.size.y - 384.0) / 3.0;
    let high = 25.0;
    let place = |i: usize| {
        if i < PLACES {
            Rect::new(
                left + 140.0 + (i % CHOICES) as f32 * 112.0,
                top + (i / CHOICES) as f32 * high,
                106.0,
                21.0,
            )
        } else {
            let y = top + ACTIONS.len() as f32 * high + 6.0 + (i - PLACES) as f32 * high;
            Rect::new(view.size.x / 2.0 - 90.0, y, 180.0, 21.0)
        }
    };
    for (i, name) in ACTIONS.iter().enumerate() {
        view.left(name, left, top + i as f32 * high + 16.0, 20.0, CREAM);
    }
    for i in 0..PLACES + 2 {
        let r = place(i);
        let at = view.on(r.x, r.y);
        let area = Rect::new(at.x, at.y, r.w * view.scale, r.h * view.scale);
        if nav.point.is_some_and(|p| area.contains(p)) {
            game.cursor = i;
            if nav.click {
                picked = Some(i);
            }
        }
        let chosen = game.cursor == i;
        let waiting = game.binding == Some(i);
        let color = if chosen { fade(RED, 0.85) } else { fade(INK, 0.6) };
        view.panel(r.x, r.y, r.w, r.h, color, if waiting { GOLD } else { fade(CREAM, 0.35) });
        let text = match i {
            _ if waiting => "Press a key",
            i if i < PLACES => game.save.keys.name(i / CHOICES, i % CHOICES),
            i if i == PLACES => "Back to the usual keys",
            _ => "Done",
        };
        view.centred(text, r.x + r.w / 2.0, r.y + 15.0, 18.0, if chosen { WHITE } else { CREAM });
    }
    let note = if game.binding.is_some() {
        "Esc to keep the old key"
    } else if game.refused {
        "That key cannot be used here. Enter, Esc, P, M and F keep their own jobs"
    } else {
        "A key that is already in use swaps places"
    };
    view.centred(note, view.size.x / 2.0, view.size.y - 26.0, 17.0, fade(CREAM, 0.8));
    footer(view, controls, true);
    match picked {
        Some(i) if i < PLACES => {
            game.binding = Some(i);
            game.refused = false;
        }
        Some(i) if i == PLACES => {
            game.save.keys = Keys::default();
            game.save.store();
        }
        Some(_) => return true,
        None => {}
    }
    nav.back
}

/// Scrolls found so far, a page for each level. Returns true to leave.
pub fn diary(view: &View, game: &mut Game, controls: &Controls) -> bool {
    dusk(view, get_time() as f32, None);
    dim(view, 0.72);
    view.title("Kage's diary", 44.0);
    let nav = controls.nav;
    let forward = nav.right || nav.down || nav.confirm || nav.click;
    game.cursor =
        (game.cursor + if forward { 1 } else { (nav.left || nav.up) as usize * (LEVELS - 1) }) % LEVELS;
    let (x, top) = (view.size.x / 2.0, 92.0 + (view.size.y - 384.0) / 3.0);
    let found = game.save.scrolls(game.cursor);
    view.centred(&format!("{}. {}", game.cursor + 1, INFO[game.cursor].name), x, top, 28.0, GOLD);
    for (i, text) in INFO[game.cursor].scrolls.iter().enumerate() {
        let y = top + 22.0 + i as f32 * 66.0;
        let known = found >> i & 1 == 1;
        view.block(x - 230.0, y, 460.0, 58.0, fade(INK, 0.6));
        let tint = if known { WHITE } else { Color::new(0.0, 0.0, 0.0, 0.5) };
        view.picture(
            &view.assets.props.scroll,
            view.on(x - 220.0, y + 17.0),
            Vec2::splat(24.0 * view.scale),
            tint,
        );
        let lines = view.wrap(if known { text } else { "Not found yet" }, 19.0, 400.0);
        let first = y + 35.0 - (lines.len() - 1) as f32 * 10.0;
        for (k, line) in lines.iter().enumerate() {
            let color = fade(CREAM, if known { 1.0 } else { 0.5 });
            view.left(line, x - 184.0, first + k as f32 * 20.0, 19.0, color);
        }
    }
    let all = LEVELS * SCROLLS;
    let text =
        format!("Page {} of {LEVELS}     {} of {all} scrolls", game.cursor + 1, game.save.scrolls_found());
    view.centred(&text, x, view.size.y - 30.0, 18.0, CREAM);
    footer(view, controls, true);
    // The button lies under the finger that turns pages.
    back(view, Nav { click: nav.click && nav.point.is_some_and(|p| p.y < view.on(0.0, 60.0).y), ..nav })
}

/// Lines of the story, one after another. Returns true once they are read.
fn telling(view: &View, game: &mut Game, controls: &Controls, lines: &[&str]) -> bool {
    const PAUSE: f32 = 1.5;
    dusk(view, get_time() as f32, None);
    dim(view, 0.72);
    let x = view.size.x / 2.0;
    let mut y = view.size.y / 2.0 - lines.len() as f32 * 19.0;
    for (i, line) in lines.iter().enumerate() {
        let shown = (game.since - 0.3 - i as f32 * PAUSE).clamp(0.0, 1.0);
        for part in view.wrap(line, 23.0, view.size.x - 60.0) {
            view.centred(&part, x, y, 23.0, fade(if i + 1 == lines.len() { GOLD } else { CREAM }, shown));
            y += 24.0;
        }
        y += 16.0;
    }
    let end = lines.len() as f32 * PAUSE;
    if game.since > 0.5 {
        go_on(view, controls);
    }
    if !controls.nav.any() || game.since < 0.3 {
        return false;
    }
    // The first press shows everything, the next one moves on.
    let read = game.since > end;
    game.since = game.since.max(end + 0.01);
    read
}

pub fn opening(view: &View, game: &mut Game, controls: &Controls) -> bool {
    telling(view, game, controls, &OPENING)
}

pub fn ending(view: &View, game: &mut Game, controls: &Controls) -> bool {
    telling(view, game, controls, &ENDING)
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
    let x = view.size.x / 2.0 - 250.0;
    let top = 76.0 + (view.size.y - 384.0) / 3.0;
    for (i, (button, text)) in rows.iter().enumerate() {
        let y = top + i as f32 * 26.0;
        view.left(&controls.explain(button), x, y, 20.0, GOLD);
        view.left(text, x + 170.0, y, 20.0, CREAM);
    }
    let y = top + rows.len() as f32 * 26.0 + 10.0;
    view.left("Red flashes cannot be blocked: dash away. Shrines restore your health.", x, y, 18.0, CREAM);
    view.left(
        "Beat every enemy before a red seal to open it. Each level hides three scrolls.",
        x,
        y + 22.0,
        18.0,
        CREAM,
    );
    if controls.device == Device::Keyboard {
        view.left(
            "P pause    M mute    F full screen    Change keys in Settings    Gamepads work too",
            x,
            y + 48.0,
            18.0,
            fade(CREAM, 0.7),
        );
    } else if view.touch {
        let text = "No sound? Turn off silent mode on your phone.";
        view.left(text, x, y + 48.0, 18.0, fade(CREAM, 0.7));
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
    FullScreen,
}

pub fn paused(view: &View, game: &mut Game, controls: &Controls) -> Option<PauseChoice> {
    dim(view, 0.65);
    let (title, top) = if view.touch { (0.16, 0.25) } else { (0.24, 0.33) };
    view.title("Paused", view.size.y * title);
    let rows = ["Resume", "Restart level", "Settings", "How to play", "Leave level"].map(String::from);
    let (x, top) = (view.size.x / 2.0, view.size.y * top);
    let picked = list(view, controls.nav, &mut game.cursor, &rows, x, top);
    footer(view, controls, true);
    if controls.nav.back {
        return Some(PauseChoice::Resume);
    }
    if full_screen_button(view, controls.nav) {
        return Some(PauseChoice::FullScreen);
    }
    Some(match picked? {
        0 => PauseChoice::Resume,
        1 => PauseChoice::Restart,
        2 => PauseChoice::Settings,
        3 => PauseChoice::Help,
        _ => PauseChoice::Leave,
    })
}

/// The level's name and what is going on there. Returns true to start.
pub fn card(view: &View, game: &Game, controls: &Controls) -> bool {
    let number = game.world.number;
    let shown = (game.since * 4.0).min(1.0);
    view.cover(INK);
    let (x, y) = (view.size.x / 2.0, view.size.y * 0.40);
    let above = if number == FLAME { "Prototype".into() } else { format!("Level {number}") };
    view.centred(&above, x, y - 40.0, 24.0, fade(GOLD, shown));
    view.centred(INFO[number - 1].name, x, y, 50.0, fade(CREAM, shown));
    view.block(x - 90.0, y + 14.0, 180.0 * shown, 2.0, RED);
    if game.brief {
        return game.since > 1.2;
    }
    let mut line_y = y + 52.0;
    for (i, line) in INFO[number - 1].story.iter().enumerate() {
        let shown = ((game.since - 0.5 - i as f32 * 0.8) * 2.0).clamp(0.0, 1.0);
        for part in view.wrap(line, 21.0, view.size.x - 40.0) {
            view.centred(&part, x, line_y, 21.0, fade(CREAM, shown * 0.9));
            line_y += 26.0;
        }
    }
    go_on(view, controls);
    game.since > 7.0 || game.since > 0.4 && controls.nav.any()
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
    view.centred(text, view.size.x / 2.0, view.clear.bottom() - 9.0, 20.0, GOLD);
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
        ("Scrolls", format!("{} of {SCROLLS}", world.scrolls_found()), world.scrolls_found() == SCROLLS),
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
pub fn victory(view: &View, game: &Game, controls: &Controls) -> bool {
    let time = get_time() as f32;
    dusk(view, time, Some(Pose::Walk));
    let save = &game.save;
    let x = view.size.x * 0.62;
    let left = x - 130.0;
    view.block(left - 14.0, 12.0, 288.0, view.size.y - 40.0, fade(INK, 0.6));
    view.centred("VICTORY", x, 54.0, 52.0, GOLD);
    view.centred(&format!("{} path", save.difficulty.name()), x, 74.0, 18.0, CREAM);
    for (i, record) in save.records().iter().enumerate() {
        let y = 100.0 + i as f32 * 23.0;
        view.left(INFO[i].name, left, y, 19.0, CREAM);
        if let Some(r) = record {
            let rank = r.rank as usize;
            view.right(&r.score.to_string(), left + 210.0, y, 19.0, fade(CREAM, 0.85));
            view.right(&RANKS[rank].to_string(), left + 250.0, y, 24.0, rank_color(rank));
        }
    }
    view.centred(&format!("Total {}", save.total()), x, 320.0, 26.0, GOLD);
    let all = LEVELS * SCROLLS;
    view.centred(&format!("{} of {all} scrolls found", save.scrolls_found()), x, 341.0, 18.0, CREAM);
    go_on(view, controls);
    game.since > 1.0 && controls.nav.any()
}
