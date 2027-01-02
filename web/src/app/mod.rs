mod assets;
mod audio;
mod cast;
mod controls;
mod effects;
mod hud;
mod menus;
mod save;
mod stage;
mod view;

use assets::Assets;
use audio::Audio;
use controls::{Controls, Device};
use effects::Effects;
use macroquad::prelude::*;
use menus::{PauseChoice, SettingsChoice, TitleChoice};
use save::Save;
use stirling_samurai::level::{FLAME, LEVELS};
use stirling_samurai::synth::{Cue, Track};
use stirling_samurai::world::{Difficulty, Input, Kind, World, DEATH_TIME, STEP};
use view::{fade, picture_size, View, INK};

extern "C" {
    fn page_hidden() -> u32;
    fn game_ready();
    fn touch_screen() -> u32;
    /// The order of `FullScreen`.
    #[link_name = "full_screen"]
    fn full_screen_state() -> u32;
    /// Takes effect once the finger or key is up.
    fn switch_full_screen();
    /// Puts the progress into the page's address, which the Home Screen keeps, or takes it out again.
    fn carry_save(on: u32);
}

pub enum FullScreen {
    Impossible,
    Off,
    On,
    /// On iPhones only a page opened from the Home Screen fills the screen.
    FromHome,
}

pub fn full_screen() -> FullScreen {
    match unsafe { full_screen_state() } {
        1 => FullScreen::Off,
        2 => FullScreen::On,
        3 => FullScreen::FromHome,
        _ => FullScreen::Impossible,
    }
}

#[cfg(feature = "replay")]
extern "C" {
    /// Buttons for one step of a recorded run, or -1 to play by hand.
    fn replay_input(step: u32) -> i32;
}

pub fn window() -> Conf {
    Conf { window_title: "Stirling Samurai".into(), high_dpi: true, ..Default::default() }
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Title,
    Difficulty,
    Levels,
    Scrolls,
    Settings,
    Keys,
    Help,
    /// How to add the game to an iPhone's Home Screen.
    Install,
    Opening,
    /// The level's name and a little of the story.
    Card,
    Playing,
    Paused,
    Defeat,
    Result,
    Ending,
    Victory,
}

pub struct Game {
    screen: Screen,
    /// Where settings and help return to.
    back: Screen,
    world: World,
    effects: Effects,
    save: Save,
    /// Highlighted menu row.
    cursor: usize,
    /// Browsers allow sound only after the first key or tap, so the title waits for one.
    woken: bool,
    new_best: bool,
    /// Place in the key settings that waits for a key, and whether the last key was refused.
    binding: Option<usize>,
    refused: bool,
    /// Shows the level card without its story, for a restart.
    brief: bool,
    /// The scroll being read and how long it still shows.
    reading: Option<(usize, f32)>,
    /// Seconds since the current screen began.
    since: f32,
    /// Counts up once the level is finished, while the picture fades out.
    leaving: Option<f32>,
    /// Boss health a moment ago, for the pale part of the bar.
    boss_trail: f32,
    boss_banner: f32,
    touch: bool,
    /// Middle of the picture in the level.
    eye: Vec2,
    /// Height the picture settles on, so that jumping does not swing it up and down.
    footing: f32,
    spare: f32,
    waiting: Input,
    #[cfg(feature = "replay")]
    steps: u32,
}

const FADE: f32 = 0.6;

/// Minutes and seconds.
pub fn clock(seconds: f32) -> String {
    format!("{}:{:04.1}", (seconds / 60.0) as u32, (seconds % 60.0 * 10.0).floor() / 10.0)
}

impl Game {
    fn new() -> Self {
        Self {
            screen: Screen::Title,
            back: Screen::Title,
            world: World::new(1, Difficulty::Samurai),
            effects: Effects::default(),
            save: Save::load(),
            cursor: 0,
            woken: false,
            new_best: false,
            binding: None,
            refused: false,
            brief: false,
            reading: None,
            since: 0.0,
            leaving: None,
            boss_trail: 0.0,
            boss_banner: 0.0,
            touch: false,
            eye: Vec2::ZERO,
            footing: 0.0,
            spare: 0.0,
            waiting: Input::default(),
            #[cfg(feature = "replay")]
            steps: 0,
        }
    }

    fn show(&mut self, screen: Screen) {
        self.screen = screen;
        self.since = 0.0;
        self.cursor = 0;
    }

    fn start_level(&mut self, number: usize, audio: &mut Audio) {
        self.brief = self.screen == Screen::Paused;
        // The boss tune is made while the player is on the way there.
        let tracks = [Track::for_level(number), Track::Boss];
        audio.prepare(&tracks[..if number.is_multiple_of(3) || number == FLAME { 2 } else { 1 }]);
        audio.music(Some(tracks[0]));
        self.world = World::new(number, self.save.difficulty);
        self.reset_view();
        self.show(Screen::Card);
        #[cfg(feature = "replay")]
        {
            self.steps = 0;
        }
    }

    fn reset_view(&mut self) {
        self.effects = Effects::default();
        self.leaving = None;
        self.boss_banner = 0.0;
        self.reading = None;
        self.spare = 0.0;
        self.footing = self.world.player.body.y;
        self.eye = self.target();
    }

    /// Looks a little ahead of the player, and stays inside a boss arena.
    fn target(&self) -> Vec2 {
        let (world, size) = (&self.world, picture_size());
        let p = &world.player;
        let ahead = p.facing * 40.0 + p.body.vx * 0.3;
        let (left, right) = match world.arena.filter(|(a, z)| world.boss_awake && z - a > size.x) {
            Some(arena) => arena,
            None => (0.0, world.level.width()),
        };
        let half = size / 2.0;
        vec2(
            (p.body.x + ahead).clamp(left + half.x, (right - half.x).max(left + half.x)),
            (self.footing - size.y * 0.27).clamp(half.y, (world.level.height() - half.y).max(half.y)),
        )
    }

    fn input(&mut self, input: Input) -> Input {
        #[cfg(feature = "replay")]
        {
            let bits = unsafe { replay_input(self.steps) };
            self.steps += 1;
            if bits >= 0 {
                let on = |i: i32| bits >> i & 1 != 0;
                return Input {
                    left: on(0),
                    right: on(1),
                    jump: on(2),
                    block: on(3),
                    jump_pressed: on(4),
                    attack_pressed: on(5),
                    throw_pressed: on(6),
                    dash_pressed: on(7),
                    special_pressed: on(8),
                };
            }
        }
        input
    }

    fn play(&mut self, mut input: Input, dt: f32, audio: &mut Audio) {
        let pace = self.effects.pace(dt);
        self.effects.update(dt * pace.max(0.25));
        self.boss_banner = (self.boss_banner - dt).max(0.0);
        if let Some(t) = &mut self.leaving {
            *t += dt;
            if *t > FADE {
                self.finish_level(audio);
            }
            return;
        }

        self.spare += dt * pace;
        // A press during a hit stop still counts when the game moves on.
        let waiting = std::mem::take(&mut self.waiting);
        input = input.with_presses(waiting);
        if self.spare < STEP {
            self.waiting = input;
        }
        while self.spare >= STEP {
            self.spare -= STEP;
            let step = self.input(input);
            self.world.step(step);
            input = input.held();
        }
        self.show_events(audio);
        if let Some(place) = self.world.reading.take() {
            self.reading = Some((place, hud::READING));
        }
        self.reading = self.reading.map(|(place, left)| (place, left - dt)).filter(|r| r.1 > 0.0);

        let pose = cast::player_pose(self.world.time, &self.world.player);
        if pace > 0.0 {
            self.effects.follow(&self.world.player, pose, dt * pace);
            self.effects.burn(&self.world.player, dt * pace);
            self.effects.smoulder(&self.world, dt * pace);
        }
        let body = &self.world.player.body;
        self.footing = if body.grounded || body.wall != 0.0 {
            body.y
        } else {
            self.footing.clamp(body.y, body.y + picture_size().y * 0.42)
        };
        let target = self.target();
        let speed = vec2(5.0, if self.world.player.body.vy > 400.0 { 12.0 } else { 6.0 });
        self.eye += (target - self.eye) * (speed * dt).min(Vec2::ONE);
        if let Some(boss) = self.world.boss() {
            let health = boss.health as f32;
            self.boss_trail += (health - self.boss_trail) * (dt * 2.5).min(1.0);
        }

        if self.world.finished {
            self.leaving = Some(0.0);
            audio.music(None);
        } else if self.world.player.dead.is_some_and(|t| t > DEATH_TIME) {
            audio.music(None);
            audio.cue(Cue::Defeat, 0.8);
            self.show(Screen::Defeat);
        }
    }

    fn show_events(&mut self, audio: &mut Audio) {
        let (x, half) = (self.world.player.body.x, picture_size().x / 2.0);
        for event in std::mem::take(&mut self.world.events) {
            let far = ((event.x - x).abs() - half) / 250.0;
            if far < 1.0 {
                audio.play(event.kind, far.max(0.0));
                self.effects.show(event);
                if event.kind == Kind::Special && self.world.player.flame.is_some() {
                    self.effects.flash = fade(effects::FIRE, 0.3);
                    self.effects.rings.iter_mut().for_each(|r| r.color = effects::FIRE);
                }
            }
            match event.kind {
                Kind::BossWakes => {
                    self.boss_banner = 2.6;
                    self.boss_trail = 0.0;
                    audio.music(Some(Track::Boss));
                }
                Kind::BossDown => audio.music(Some(Track::for_level(self.world.number))),
                _ => {}
            }
        }
        for (x, y, amount) in std::mem::take(&mut self.world.numbers) {
            self.effects.damage(x, y, amount);
        }
    }

    fn finish_level(&mut self, audio: &mut Audio) {
        self.new_best = self.save.finish(&self.world);
        audio.cue(Cue::Victory, 0.8);
        self.leaving = None;
        self.show(Screen::Result);
    }

    fn change_full_screen(&mut self) {
        if matches!(full_screen(), FullScreen::FromHome) {
            self.back = self.screen;
            self.show(Screen::Install);
            unsafe { carry_save(1) };
        } else {
            unsafe { switch_full_screen() };
        }
    }

    fn leave(&mut self, audio: &mut Audio) {
        audio.prepare(&[Track::Title]);
        audio.music(Some(Track::Title));
        self.show(Screen::Title);
    }
}

/// One frame of whichever screen is showing.
fn frame(game: &mut Game, assets: &Assets, controls: &Controls, audio: &mut Audio, dt: f32) {
    let before = (game.screen, game.cursor, game.save.music, game.save.effects, game.binding);
    let in_level = matches!(game.screen, Screen::Playing | Screen::Paused | Screen::Defeat | Screen::Result);
    if game.screen == Screen::Playing {
        if (controls.pause || unsafe { page_hidden() } != 0) && game.leaving.is_none() {
            game.show(Screen::Paused);
        } else {
            game.play(controls.input, dt, audio);
        }
    }

    let shake =
        if game.save.shake && game.screen == Screen::Playing { game.effects.shake() } else { Vec2::ZERO };
    let camera = if in_level { game.eye - picture_size() / 2.0 + shake } else { Vec2::ZERO };
    let view = View::new(assets, camera, game.touch);
    clear_background(INK);
    if in_level {
        let burns = game.world.player.flame.is_some() && controls.device == Device::Touch;
        stage::draw(&view, game, &|text| {
            let text = controls.explain(text);
            if burns {
                text.replace("STAR", "SPARK").replace("SPIRIT", "FIRE")
            } else {
                text
            }
        });
    }

    match game.screen {
        Screen::Title => match menus::title(&view, game, controls) {
            Some(TitleChoice::Continue) => game.start_level(game.save.next_level(), audio),
            Some(TitleChoice::Flame) => game.start_level(FLAME, audio),
            Some(TitleChoice::New) => {
                game.show(Screen::Difficulty);
                game.cursor = game.save.difficulty as usize;
            }
            Some(TitleChoice::Levels) => {
                game.show(Screen::Levels);
                game.cursor = game.save.next_level() - 1;
            }
            Some(TitleChoice::Scrolls) => game.show(Screen::Scrolls),
            Some(TitleChoice::Settings) => {
                game.back = Screen::Title;
                game.show(Screen::Settings);
            }
            Some(TitleChoice::Help) => {
                game.back = Screen::Title;
                game.show(Screen::Help);
            }
            Some(TitleChoice::FullScreen) => game.change_full_screen(),
            None if !game.woken && controls.nav.any() => {
                game.woken = true;
                audio.music(Some(Track::Title));
            }
            None => {}
        },
        Screen::Difficulty => match menus::difficulty(&view, game, controls) {
            Some(difficulty) => {
                game.save.difficulty = difficulty;
                game.save.store();
                game.show(Screen::Opening);
            }
            None if menus::back(&view, controls.nav) => game.show(Screen::Title),
            None => {}
        },
        Screen::Levels => match menus::levels(&view, game, controls) {
            Some(number) => game.start_level(number, audio),
            None if menus::back(&view, controls.nav) => game.show(Screen::Title),
            None => {}
        },
        Screen::Scrolls => {
            if menus::diary(&view, game, controls) {
                game.show(Screen::Title);
            }
        }
        Screen::Settings => match menus::settings(&view, game, controls) {
            Some(SettingsChoice::Leave) => game.show(game.back),
            Some(SettingsChoice::Keys) => {
                game.refused = false;
                game.show(Screen::Keys);
            }
            None => {}
        },
        Screen::Keys => {
            if menus::keys(&view, game, controls) {
                game.show(Screen::Settings);
            }
        }
        Screen::Help => {
            if menus::help(&view, controls) {
                game.show(game.back);
            }
        }
        Screen::Install => {
            if menus::install(&view, controls) {
                unsafe { carry_save(0) };
                game.show(game.back);
            }
        }
        Screen::Opening => {
            if menus::opening(&view, game, controls) {
                game.start_level(1, audio);
            }
        }
        Screen::Card => {
            if game.since == 0.0 {
                view.prepare_letters();
            }
            if menus::card(&view, game, controls) {
                game.show(Screen::Playing);
            }
        }
        Screen::Playing => {
            hud::draw(&view, game, audio.muted);
            if let Some((place, left)) = game.reading {
                hud::scroll(&view, game.world.number, place, left);
            }
            let dark = match game.leaving {
                Some(t) => t / FADE,
                None => 1.0 - game.since / FADE,
            };
            view.cover(fade(INK, dark));
        }
        // The key that paused the game must not resume it in the same frame.
        Screen::Paused if game.since == 0.0 => {}
        Screen::Paused => match menus::paused(&view, game, controls) {
            Some(PauseChoice::Resume) => {
                game.show(Screen::Playing);
                game.since = FADE;
            }
            Some(PauseChoice::Restart) => game.start_level(game.world.number, audio),
            Some(PauseChoice::Settings) => {
                game.back = Screen::Paused;
                game.show(Screen::Settings);
            }
            Some(PauseChoice::Help) => {
                game.back = Screen::Paused;
                game.show(Screen::Help);
            }
            Some(PauseChoice::FullScreen) => game.change_full_screen(),
            Some(PauseChoice::Leave) => game.leave(audio),
            None => {}
        },
        Screen::Defeat => match menus::defeat(&view, game, controls) {
            Some(true) => {
                game.world.revive();
                game.reset_view();
                audio.music(Some(Track::for_level(game.world.number)));
                game.show(Screen::Playing);
            }
            Some(false) => game.leave(audio),
            None => {}
        },
        Screen::Result => {
            if menus::result(&view, game, controls) {
                if game.world.number == FLAME {
                    game.leave(audio);
                } else if game.world.number < LEVELS {
                    game.start_level(game.world.number + 1, audio);
                } else {
                    audio.prepare(&[Track::Title]);
                    audio.music(Some(Track::Title));
                    game.show(Screen::Ending);
                }
            }
        }
        Screen::Ending => {
            if menus::ending(&view, game, controls) {
                game.show(Screen::Victory);
            }
        }
        Screen::Victory => {
            if menus::victory(&view, game, controls) {
                game.show(Screen::Title);
            }
        }
    }

    view.bars();
    if controls.touch() && before.0 == Screen::Playing && game.screen == Screen::Playing {
        hud::buttons(&view, game, controls);
    }
    if controls.device == Device::Touch && screen_height() > screen_width() {
        let text = "Turn your phone sideways for a bigger picture";
        let width = view.measure(text, 21.0);
        view.centred(
            text,
            view.size.x / 2.0,
            -14.0,
            (21.0 * view.size.x / width * 0.9).min(21.0),
            fade(effects::CREAM, 0.7),
        );
    }

    let after = (game.screen, game.cursor, game.save.music, game.save.effects, game.binding);
    if before.0 != Screen::Playing && after != before && game.screen != Screen::Defeat {
        audio.cue(if after.0 == before.0 { Cue::Select } else { Cue::Confirm }, 0.4);
    }
}

pub async fn run() {
    let assets = Assets::load();
    let mut audio = Audio::load();
    audio.prepare(&[Track::Title]);
    let mut controls = Controls::new(unsafe { touch_screen() } != 0);
    let mut game = Game::new();
    View::new(&assets, Vec2::ZERO, game.touch).prepare_letters();
    unsafe { game_ready() };

    loop {
        let dt = get_frame_time().min(0.1);
        game.since += dt;
        controls.read(game.screen == Screen::Playing, &game.save.keys);
        game.touch = controls.touch();
        if controls.mute {
            audio.muted = !audio.muted;
        }
        audio.music_volume = game.save.music as f32 * 0.055;
        audio.effects_volume = game.save.effects as f32 * 0.1;
        audio.hushed = game.screen == Screen::Paused;
        audio.update(dt);
        // Music is made a little at a time, faster while nothing moves.
        audio.compose(if game.screen == Screen::Playing { 0.004 } else { 0.012 });
        frame(&mut game, &assets, &controls, &mut audio, dt);
        next_frame().await;
    }
}
