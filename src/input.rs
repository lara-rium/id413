use esp_hal::gpio::{Input, InputConfig, InputPin, Pull};
use esp_hal::time::{Duration, Instant};
use rotary_encoder_embedded::standard::StandardMode;
use rotary_encoder_embedded::{Direction, RotaryEncoder};

#[derive(Eq, PartialEq)]
pub enum Kind {
    Key,
    KeyHold,
    Left,
    None,
    Right,
}

enum KeyState {
    Pressed(Instant),
    Released,
    WaitForRelease,
}

pub struct Inputs {
    key: Input<'static>,
    key_state: KeyState,
    rotary: RotaryEncoder<StandardMode, Input<'static>, Input<'static>>,
}

impl Inputs {
    pub fn new<T, U, V>(rotary_left: T, rotary_right: U, key: V) -> Self
    where
        T: InputPin + 'static,
        U: InputPin + 'static,
        V: InputPin + 'static,
    {
        let config = InputConfig::default().with_pull(Pull::Up);

        Self {
            rotary: RotaryEncoder::new(
                Input::new(rotary_left, config),
                Input::new(rotary_right, config),
            )
            .into_standard_mode(),
            key: Input::new(key, config),
            key_state: KeyState::Released,
        }
    }

    pub fn pressed(&mut self) -> Kind {
        let is_key_pressed = self.key.is_low();

        if is_key_pressed && matches!(self.key_state, KeyState::Released) {
            self.key_state = KeyState::Pressed(Instant::now());
        }

        if let KeyState::Pressed(pressed_at) = self.key_state
            && pressed_at.elapsed() >= Duration::from_millis(500)
        {
            self.key_state = KeyState::WaitForRelease;
            return Kind::KeyHold;
        }

        if !is_key_pressed && let KeyState::Pressed(_) = self.key_state {
            self.key_state = KeyState::Released;
            return Kind::Key;
        }

        if !is_key_pressed {
            self.key_state = KeyState::Released;
        }

        match self.rotary.update() {
            Direction::Clockwise => Kind::Right,
            Direction::Anticlockwise => Kind::Left,
            Direction::None => Kind::None,
        }
    }
}
