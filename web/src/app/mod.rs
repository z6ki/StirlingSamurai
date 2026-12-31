mod assets;
mod controls;
mod effects;
mod view;

use assets::Assets;
use controls::Controls;
use effects::Effects;
use macroquad::prelude::*;
use stirling_samurai::world::{Input, Kind, World, LEVELS, MAX_HEALTH, STEP};
use view::View;

extern "C" {
    fn best_score_load() -> u32;
    fn best_score_save(score: u32);
    fn page_hidden() -> u32;
    fn game_ready();
    fn touch_screen() -> u32;
}

pub fn window() -> Conf {
    Conf {
        window_title: "Stirling Samurai".into(),
        high_dpi: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Title,
    Playing,
    Paused,
    GameOver,
    Victory,
}

pub struct Game {
    pub screen: Screen,
    pub world: World,
    pub effects: Effects,
    /// Score from finished levels.
    pub banked: u32,
    pub coins: u32,
    pub best: u32,
    pub new_best: bool,
    /// Seconds since the current screen or level began, for fades and banners.
    pub since: f32,
    /// Counts up once the level is finished, while the picture fades out.
    pub leaving: Option<f32>,
    freeze: f32,
    spare: f32,
}

pub const FADE: f32 = 0.6;
const DEATH_PAUSE: f32 = 2.6;

impl Game {
    fn new() -> Self {
        Self {
            screen: Screen::Title,
            world: World::new(1, MAX_HEALTH),
            effects: Effects::default(),
            banked: 0,
            coins: 0,
            best: unsafe { best_score_load() },
            new_best: false,
            since: 0.0,
            leaving: None,
            freeze: 0.0,
            spare: 0.0,
        }
    }

    pub fn score(&self) -> u32 {
        self.banked + self.world.score()
    }

    fn show(&mut self, screen: Screen) {
        self.screen = screen;
        self.since = 0.0;
    }

    fn start_level(&mut self, number: usize) {
        self.world = World::new(number, MAX_HEALTH);
        self.effects = Effects::default();
        self.leaving = None;
        self.show(Screen::Playing);
    }

    fn start_game(&mut self) {
        self.banked = 0;
        self.coins = 0;
        self.new_best = false;
        self.start_level(1);
    }

    fn update(&mut self, input: Input, dt: f32, assets: &mut Assets) {
        self.effects.update(dt);
        if let Some(t) = &mut self.leaving {
            *t += dt;
            if *t > FADE {
                self.finish_level();
            }
            return;
        }
        if self.freeze > 0.0 {
            self.freeze -= dt;
            return;
        }

        self.spare += dt;
        let mut input = input;
        while self.spare >= STEP {
            self.spare -= STEP;
            self.world.step(input);
            input.jump_pressed = false;
            input.attack_pressed = false;
        }
        for event in std::mem::take(&mut self.world.events) {
            assets.play(event.kind);
            self.effects.show(event);
            match event.kind {
                Kind::WolfHit | Kind::Blocked => self.freeze = 0.05,
                Kind::WolfDead | Kind::Hurt => self.freeze = 0.08,
                _ => {}
            }
        }
        if self.world.finished {
            self.leaving = Some(0.0);
        } else if self.world.player.dead.is_some_and(|t| t > DEATH_PAUSE) {
            self.show(Screen::GameOver);
        }
    }

    fn finish_level(&mut self) {
        self.banked += self.world.score() + self.world.player.health as u32 * 100;
        self.coins += self.world.coins_taken;
        if self.world.number < LEVELS {
            self.start_level(self.world.number + 1);
            return;
        }
        self.world.coins_taken = 0;
        self.world.wolves_slain = 0;
        self.new_best = self.banked > self.best;
        if self.new_best {
            self.best = self.banked;
            unsafe { best_score_save(self.best) };
        }
        self.leaving = None;
        self.show(Screen::Victory);
    }
}

pub async fn run() {
    let mut assets = Assets::load().await;
    let mut controls = Controls::default();
    controls.touch = unsafe { touch_screen() } != 0;
    let mut game = Game::new();
    unsafe { game_ready() };

    loop {
        let dt = get_frame_time().min(0.1);
        game.since += dt;
        controls.read(game.screen == Screen::Playing);

        if controls.mute {
            assets.toggle_mute();
        }
        match game.screen {
            Screen::Playing if controls.pause || unsafe { page_hidden() } != 0 => {
                game.screen = Screen::Paused;
            }
            Screen::Playing => game.update(controls.input, dt, &mut assets),
            Screen::Paused if controls.confirm || controls.pause => game.screen = Screen::Playing,
            Screen::Title if controls.confirm => {
                assets.start_music();
                game.start_game();
            }
            Screen::GameOver if controls.confirm => game.start_level(game.world.number),
            // A short wait stops a held attack key from skipping the result.
            Screen::Victory if controls.confirm && game.since > 0.8 => game.start_game(),
            _ => {}
        }

        View::new(&game).draw(&game, &assets, &controls);
        next_frame().await;
    }
}
