//! Keyboard, gamepad and touch, turned into the game's own buttons.
use macroquad::prelude::*;
use stirling_samurai::world::Input;

extern "C" {
    /// One bit per button, in the order of the constants below.
    fn gamepad_buttons() -> u32;
}

const PAD_LEFT: u32 = 1;
const PAD_RIGHT: u32 = 1 << 1;
const PAD_UP: u32 = 1 << 2;
const PAD_DOWN: u32 = 1 << 3;
const PAD_JUMP: u32 = 1 << 4;
const PAD_DASH: u32 = 1 << 5;
const PAD_ATTACK: u32 = 1 << 6;
const PAD_THROW: u32 = 1 << 7;
const PAD_BLOCK: u32 = 1 << 8;
const PAD_SPECIAL: u32 = 1 << 9;
const PAD_PAUSE: u32 = 1 << 10;

#[derive(Clone, Copy, PartialEq)]
pub enum Button {
    Left,
    Right,
    Jump,
    Attack,
    Dash,
    Block,
    Star,
    Special,
    Pause,
}

pub const BUTTONS: [Button; 9] = [
    Button::Left,
    Button::Right,
    Button::Jump,
    Button::Attack,
    Button::Dash,
    Button::Block,
    Button::Star,
    Button::Special,
    Button::Pause,
];

impl Button {
    /// Centre and radius in screen pixels.
    pub fn place(self) -> (Vec2, f32) {
        let (w, h) = (screen_width(), screen_height());
        let r = (w.min(h) * 0.095).clamp(26.0, 48.0);
        let base = h - r * 1.5;
        let at = match self {
            Self::Left => vec2(r * 1.4, base),
            Self::Right => vec2(r * 3.9, base),
            Self::Jump => vec2(w - r * 1.4, base),
            Self::Attack => vec2(w - r * 3.8, base),
            Self::Dash => vec2(w - r * 1.4, base - r * 2.4),
            Self::Block => vec2(w - r * 3.8, base - r * 2.4),
            Self::Star => vec2(w - r * 6.0, base - r * 2.4),
            Self::Special => vec2(w - r * 2.6, base - r * 4.4),
            Self::Pause => vec2(w / 2.0, r * 0.8),
        };
        let size = match self {
            Self::Pause => 0.6,
            Self::Star => 0.8,
            _ => 1.0,
        };
        (at, r * size)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Device {
    Keyboard,
    Gamepad,
    Touch,
}

/// Menu input for one frame.
#[derive(Default, Clone, Copy)]
pub struct Nav {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub confirm: bool,
    pub back: bool,
    /// Where the mouse moved to or clicked, or a finger tapped.
    pub point: Option<Vec2>,
    pub click: bool,
}

impl Nav {
    pub fn any(self) -> bool {
        self.confirm || self.click
    }
}

pub struct Controls {
    pub input: Input,
    pub nav: Nav,
    pub pause: bool,
    pub mute: bool,
    pub device: Device,
    held: Vec<Button>,
    pad: u32,
    mouse: Vec2,
}

impl Controls {
    pub fn new(touch: bool) -> Self {
        // A tap would otherwise also arrive as a mouse click.
        simulate_mouse_with_touch(false);
        Self {
            input: Input::default(),
            nav: Nav::default(),
            pause: false,
            mute: false,
            device: if touch { Device::Touch } else { Device::Keyboard },
            held: Vec::new(),
            pad: 0,
            mouse: Vec2::ZERO,
        }
    }

    pub fn is_held(&self, button: Button) -> bool {
        self.held.contains(&button)
    }

    pub fn touch(&self) -> bool {
        self.device == Device::Touch
    }

    /// Puts this device's button names into a hint.
    pub fn explain(&self, text: &str) -> String {
        let names = match self.device {
            Device::Keyboard => ["Arrows", "Up or Space", "A", "Shift", "S", "D", "W"],
            Device::Gamepad => ["Stick", "A", "X", "B", "Y", "a shoulder button", "a trigger"],
            Device::Touch => ["Arrows", "JUMP", "HIT", "DASH", "STAR", "BLOCK", "SPIRIT"],
        };
        ["{move}", "{jump}", "{attack}", "{dash}", "{throw}", "{block}", "{special}"]
            .iter()
            .zip(names)
            .fold(text.to_string(), |text, (from, to)| text.replace(from, to))
    }

    fn touched(&self) -> Vec<Button> {
        let dpi = screen_dpi_scale();
        let down = |t: &&Touch| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled);
        let reach = |b: Button, t: &Touch| {
            let (at, r) = b.place();
            at.distance(t.position / dpi) / r
        };
        touches()
            .iter()
            .filter(down)
            .filter_map(|t| {
                let nearest = BUTTONS.into_iter().min_by(|a, b| reach(*a, t).total_cmp(&reach(*b, t)))?;
                (reach(nearest, t) < 1.4).then_some(nearest)
            })
            .collect()
    }

    pub fn read(&mut self, playing: bool) {
        let tap = touches()
            .iter()
            .find(|t| t.phase == TouchPhase::Started)
            .map(|t| t.position / screen_dpi_scale());
        let pad_before = std::mem::replace(&mut self.pad, unsafe { gamepad_buttons() });
        let before = std::mem::take(&mut self.held);
        if playing {
            self.held = self.touched();
        }
        if tap.is_some() {
            self.device = Device::Touch;
        } else if self.pad != pad_before {
            self.device = Device::Gamepad;
        } else if get_last_key_pressed().is_some() {
            self.device = Device::Keyboard;
        }

        let pad = self.pad;
        let fresh = |b: Button| self.held.contains(&b) && !before.contains(&b);
        let held = |b: Button| self.held.contains(&b);
        let pressed = |bit: u32| pad & bit != 0 && pad_before & bit == 0;
        let down = |keys: &[KeyCode]| keys.iter().any(|k| is_key_down(*k));
        let hit = |keys: &[KeyCode]| keys.iter().any(|k| is_key_pressed(*k));

        use KeyCode::*;
        let jump = [Up, Space, Z];
        let dash = [LeftShift, RightShift, Q];
        self.input = Input {
            left: down(&[Left]) || held(Button::Left) || pad & PAD_LEFT != 0,
            right: down(&[Right]) || held(Button::Right) || pad & PAD_RIGHT != 0,
            jump: down(&jump) || held(Button::Jump) || pad & PAD_JUMP != 0,
            block: down(&[D, C]) || held(Button::Block) || pad & PAD_BLOCK != 0,
            jump_pressed: hit(&jump) || fresh(Button::Jump) || pressed(PAD_JUMP),
            attack_pressed: hit(&[A, X]) || fresh(Button::Attack) || pressed(PAD_ATTACK),
            throw_pressed: hit(&[S]) || fresh(Button::Star) || pressed(PAD_THROW),
            dash_pressed: hit(&dash) || fresh(Button::Dash) || pressed(PAD_DASH),
            special_pressed: hit(&[W]) || fresh(Button::Special) || pressed(PAD_SPECIAL),
        };
        self.pause = hit(&[P, Escape]) || fresh(Button::Pause) || pressed(PAD_PAUSE);
        self.mute = hit(&[M]);

        let mouse = Vec2::from(mouse_position());
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let moved = std::mem::replace(&mut self.mouse, mouse) != mouse;
        self.nav = Nav {
            up: hit(&[Up]) || pressed(PAD_UP),
            down: hit(&[Down]) || pressed(PAD_DOWN),
            left: hit(&[Left]) || pressed(PAD_LEFT),
            right: hit(&[Right]) || pressed(PAD_RIGHT),
            confirm: hit(&[Enter, Space, A, Z]) || pressed(PAD_JUMP),
            back: hit(&[Escape, Backspace, P]) || pressed(PAD_DASH) || pressed(PAD_PAUSE),
            point: tap.or((moved || clicked).then_some(mouse)),
            click: tap.is_some() || clicked,
        };
    }
}
