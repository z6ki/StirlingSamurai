use macroquad::prelude::*;
use stirling_samurai::world::Input;

#[derive(Clone, Copy, PartialEq)]
pub enum Button {
    Left,
    Right,
    Jump,
    Attack,
    Block,
    Pause,
}

pub const BUTTONS: [Button; 6] = [
    Button::Left,
    Button::Right,
    Button::Jump,
    Button::Attack,
    Button::Block,
    Button::Pause,
];

impl Button {
    /// Centre and radius in screen pixels.
    pub fn place(self) -> (Vec2, f32) {
        let (w, h) = (screen_width(), screen_height());
        let r = (w.min(h) * 0.095).clamp(26.0, 48.0);
        let base = h - r * 1.5;
        let at = match self {
            Button::Left => vec2(r * 1.5, base),
            Button::Right => vec2(r * 4.0, base),
            Button::Jump => vec2(w - r * 1.5, base - r * 0.9),
            Button::Attack => vec2(w - r * 3.8, base),
            Button::Block => vec2(w - r * 3.3, base - r * 2.4),
            Button::Pause => vec2(w / 2.0, r * 0.95),
        };
        (at, if self == Button::Pause { r * 0.6 } else { r })
    }
}

#[derive(Default)]
pub struct Controls {
    pub input: Input,
    pub pause: bool,
    pub confirm: bool,
    pub mute: bool,
    /// On for touch screens and after any touch; shows the on-screen buttons.
    pub touch: bool,
    held: Vec<Button>,
}

impl Controls {
    pub fn is_held(&self, button: Button) -> bool {
        self.held.contains(&button)
    }

    pub fn read(&mut self, playing: bool) {
        let touches = touches();
        let tapped = touches.iter().any(|t| t.phase == TouchPhase::Started);
        self.touch |= tapped;

        let before = std::mem::take(&mut self.held);
        if playing {
            let dpi = screen_dpi_scale();
            for t in &touches {
                if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                    continue;
                }
                let nearest = BUTTONS
                    .into_iter()
                    .map(|b| {
                        let (at, r) = b.place();
                        (b, at.distance(t.position / dpi) / r)
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((button, reach)) = nearest {
                    if reach < 1.35 {
                        self.held.push(button);
                    }
                }
            }
        }
        let fresh = |b: Button| self.held.contains(&b) && !before.contains(&b);
        let held = |b: Button| self.held.contains(&b);

        self.input = Input {
            left: is_key_down(KeyCode::Left) || held(Button::Left),
            right: is_key_down(KeyCode::Right) || held(Button::Right),
            jump: is_key_down(KeyCode::Up) || is_key_down(KeyCode::Space) || held(Button::Jump),
            jump_pressed: is_key_pressed(KeyCode::Up)
                || is_key_pressed(KeyCode::Space)
                || fresh(Button::Jump),
            attack_pressed: is_key_pressed(KeyCode::A) || fresh(Button::Attack),
            block: is_key_down(KeyCode::D) || held(Button::Block),
        };
        self.pause =
            is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) || fresh(Button::Pause);
        self.mute = is_key_pressed(KeyCode::M);
        self.confirm = tapped
            || is_mouse_button_pressed(MouseButton::Left)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space);
    }
}
