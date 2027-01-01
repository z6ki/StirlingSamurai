//! Keyboard, gamepad and touch, turned into the game's own buttons.
use super::view::clear_area;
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
        let area = clear_area();
        let (x, w) = (area.x, area.right());
        let r = (screen_width().min(screen_height()) * 0.095).clamp(26.0, 48.0);
        let base = area.bottom() - r * 1.2;
        let at = match self {
            Self::Left => vec2(x + r * 1.4, base),
            Self::Right => vec2(x + r * 3.9, base),
            Self::Jump => vec2(w - r * 1.4, base),
            Self::Attack => vec2(w - r * 3.8, base),
            Self::Dash => vec2(w - r * 1.4, base - r * 2.4),
            Self::Block => vec2(w - r * 3.8, base - r * 2.4),
            Self::Star => vec2(w - r * 6.0, base - r * 2.4),
            Self::Special => vec2(w - r * 2.6, base - r * 4.4),
            Self::Pause => vec2(x + area.w / 2.0, area.y + r * 0.8),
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

/// What a key can do, in the order the settings list them.
pub const ACTIONS: [&str; 8] =
    ["Run left", "Run right", "Jump", "Attack", "Block", "Throw a star", "Dash", "Spirit slash"];

/// Keys that can be chosen, and what to call them. A key is saved as its place in this list, so new
/// ones go at the end. Enter, Escape, P, M and F always keep their own jobs. Ctrl, Alt, Tab, slash
/// and quote are left out because browsers act on them.
#[rustfmt::skip]
const NAMES: [(KeyCode, &str); 51] = {
    use KeyCode::*;
    [
        (A, "A"), (B, "B"), (C, "C"), (D, "D"), (E, "E"), (G, "G"), (H, "H"), (I, "I"), (J, "J"),
        (K, "K"), (L, "L"), (N, "N"), (O, "O"), (Q, "Q"), (R, "R"), (S, "S"), (T, "T"), (U, "U"),
        (V, "V"), (W, "W"), (X, "X"), (Y, "Y"), (Z, "Z"), (Key0, "0"), (Key1, "1"), (Key2, "2"),
        (Key3, "3"), (Key4, "4"), (Key5, "5"), (Key6, "6"), (Key7, "7"), (Key8, "8"), (Key9, "9"),
        (Left, "Left"), (Right, "Right"), (Up, "Up"), (Down, "Down"), (Space, "Space"),
        (LeftShift, "Shift"), (RightShift, "Right Shift"), (Comma, "Comma"), (Period, "Period"),
        (Semicolon, "Semicolon"),
        (Kp0, "Pad 0"), (Kp1, "Pad 1"), (Kp2, "Pad 2"), (Kp3, "Pad 3"), (Kp4, "Pad 4"),
        (Kp5, "Pad 5"), (Kp6, "Pad 6"), (KpEnter, "Pad Enter"),
    ]
};

pub const CHOICES: usize = 3;

/// The keys of each action: for the left hand on WASD, for the right hand on the arrows, and a spare.
#[derive(Clone, Copy, PartialEq)]
pub struct Keys([[Option<KeyCode>; CHOICES]; ACTIONS.len()]);

impl Default for Keys {
    fn default() -> Self {
        use KeyCode::*;
        Self([
            [Some(A), Some(Left), None],
            [Some(D), Some(Right), None],
            [Some(W), Some(Up), Some(Space)],
            [Some(J), Some(X), None],
            [Some(K), Some(C), None],
            [Some(L), Some(V), None],
            [Some(LeftShift), Some(Z), Some(RightShift)],
            [Some(E), Some(B), None],
        ])
    }
}

impl Keys {
    /// 0 stands for an empty place.
    pub fn load(get: impl Fn(usize) -> Option<u32>) -> Self {
        let mut keys = Self::default();
        for (i, key) in keys.0.iter_mut().flatten().enumerate() {
            if let Some(saved) = get(i) {
                *key = (saved as usize).checked_sub(1).and_then(|n| NAMES.get(n)).map(|n| n.0);
            }
        }
        keys
    }

    pub fn store(&self, mut set: impl FnMut(usize, u32)) {
        for (i, key) in self.0.iter().flatten().enumerate() {
            let place = NAMES.iter().position(|n| Some(n.0) == *key);
            set(i, place.map_or(0, |n| n as u32 + 1));
        }
    }

    pub fn name(&self, action: usize, choice: usize) -> &'static str {
        NAMES.iter().find(|n| Some(n.0) == self.0[action][choice]).map_or("", |n| n.1)
    }

    /// Puts a key in a place. Whoever had that key gets the old one in return. Returns false when the
    /// key cannot be used.
    pub fn choose(&mut self, action: usize, choice: usize, key: KeyCode) -> bool {
        if NAMES.iter().all(|n| n.0 != key) {
            return false;
        }
        let old = self.0[action][choice];
        let owner = self.0.iter().position(|keys| keys.contains(&Some(key)));
        if let Some(owner) = owner {
            let alone = self.0[owner].iter().flatten().count() == 1;
            if owner != action && alone && old.is_none() {
                return false;
            }
            for place in &mut self.0[owner] {
                if *place == Some(key) {
                    *place = old;
                }
            }
        }
        self.0[action][choice] = Some(key);
        true
    }

    fn down(&self, action: usize) -> bool {
        self.0[action].iter().flatten().any(|k| is_key_down(*k))
    }

    fn hit(&self, action: usize) -> bool {
        self.0[action].iter().flatten().any(|k| is_key_pressed(*k))
    }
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
    /// Any key pressed in this frame.
    pub typed: Option<KeyCode>,
    keys: Keys,
    /// Which of the first two columns of keys was used last, for the hints.
    hand: usize,
    held: Vec<Button>,
    /// Fingers that were already down in the last frame.
    fingers: Vec<u64>,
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
            typed: None,
            keys: Keys::default(),
            hand: 0,
            held: Vec::new(),
            fingers: Vec::new(),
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
        let key = |action: usize| {
            let own = self.keys.name(action, self.hand);
            if own.is_empty() {
                (0..CHOICES).map(|c| self.keys.name(action, c)).find(|n| !n.is_empty()).unwrap_or("")
            } else {
                own
            }
        };
        let names: [String; 7] = match self.device {
            Device::Keyboard => {
                let run = match (key(0), key(1)) {
                    ("Left", "Right") => "Left and Right arrows".to_string(),
                    (left, right) => format!("{left} and {right}"),
                };
                let spare = self.keys.name(2, 2);
                let jump = if spare.is_empty() { key(2).into() } else { format!("{} or {spare}", key(2)) };
                [run, jump, key(3).into(), key(6).into(), key(5).into(), key(4).into(), key(7).into()]
            }
            Device::Gamepad => {
                ["Stick", "A", "X", "B", "Y", "a shoulder button", "a trigger"].map(String::from)
            }
            Device::Touch => ["Arrows", "JUMP", "HIT", "DASH", "STAR", "BLOCK", "SPIRIT"].map(String::from),
        };
        ["{move}", "{jump}", "{attack}", "{dash}", "{throw}", "{block}", "{special}"]
            .iter()
            .zip(names)
            .fold(text.to_string(), |text, (from, to)| text.replace(from, &to))
    }

    /// A finger that came down since the last frame. Its phase does not say so if it has already moved
    /// or lifted again.
    fn is_new(&self, touch: &Touch) -> bool {
        match touch.phase {
            TouchPhase::Started => true,
            TouchPhase::Cancelled => false,
            _ => !self.fingers.contains(&touch.id),
        }
    }

    fn touched(&self) -> Vec<Button> {
        let dpi = screen_dpi_scale();
        let down =
            |t: &&Touch| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) || self.is_new(t);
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

    pub fn read(&mut self, playing: bool, keys: &Keys) {
        self.keys = *keys;
        self.typed = get_last_key_pressed();
        let tap = touches().iter().find(|t| self.is_new(t)).map(|t| t.position / screen_dpi_scale());
        let pad_before = std::mem::replace(&mut self.pad, unsafe { gamepad_buttons() });
        let before = std::mem::take(&mut self.held);
        if playing {
            self.held = self.touched();
        }
        let lifted = |t: &Touch| matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled);
        self.fingers = touches().iter().filter(|t| !lifted(t)).map(|t| t.id).collect();
        if tap.is_some() {
            self.device = Device::Touch;
        } else if self.pad != pad_before {
            self.device = Device::Gamepad;
        } else if self.typed.is_some() {
            self.device = Device::Keyboard;
            for hand in 0..2 {
                if keys.0.iter().any(|k| k[hand].is_some_and(is_key_pressed)) {
                    self.hand = hand;
                }
            }
        }

        let pad = self.pad;
        let fresh = |b: Button| self.held.contains(&b) && !before.contains(&b);
        let held = |b: Button| self.held.contains(&b);
        let pressed = |bit: u32| pad & bit != 0 && pad_before & bit == 0;
        let hit = |keys: &[KeyCode]| keys.iter().any(|k| is_key_pressed(*k));

        use KeyCode::*;
        self.input = Input {
            left: keys.down(0) || held(Button::Left) || pad & PAD_LEFT != 0,
            right: keys.down(1) || held(Button::Right) || pad & PAD_RIGHT != 0,
            jump: keys.down(2) || held(Button::Jump) || pad & PAD_JUMP != 0,
            block: keys.down(4) || held(Button::Block) || pad & PAD_BLOCK != 0,
            jump_pressed: keys.hit(2) || fresh(Button::Jump) || pressed(PAD_JUMP),
            attack_pressed: keys.hit(3) || fresh(Button::Attack) || pressed(PAD_ATTACK),
            throw_pressed: keys.hit(5) || fresh(Button::Star) || pressed(PAD_THROW),
            dash_pressed: keys.hit(6) || fresh(Button::Dash) || pressed(PAD_DASH),
            special_pressed: keys.hit(7) || fresh(Button::Special) || pressed(PAD_SPECIAL),
        };
        self.pause = hit(&[P, Escape]) || fresh(Button::Pause) || pressed(PAD_PAUSE);
        self.mute = hit(&[M]);

        let mouse = Vec2::from(mouse_position());
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let moved = std::mem::replace(&mut self.mouse, mouse) != mouse;
        self.nav = Nav {
            up: hit(&[Up, W]) || pressed(PAD_UP),
            down: hit(&[Down, S]) || pressed(PAD_DOWN),
            left: hit(&[Left, A]) || pressed(PAD_LEFT),
            right: hit(&[Right, D]) || pressed(PAD_RIGHT),
            confirm: hit(&[Enter, KpEnter, Space, J, Z]) || pressed(PAD_JUMP),
            back: hit(&[Escape, Backspace, P]) || pressed(PAD_DASH) || pressed(PAD_PAUSE),
            point: tap.or((moved || clicked).then_some(mouse)),
            click: tap.is_some() || clicked,
        };
    }
}
