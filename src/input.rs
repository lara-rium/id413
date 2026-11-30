use esp_hal::gpio::{Input, InputConfig, InputPin, Pull};
use esp_hal::time::{Duration, Instant};
use rotary_encoder_embedded::standard::StandardMode;
use rotary_encoder_embedded::{Direction, RotaryEncoder};

pub struct Inputs {
    key: Input<'static>,
    key_state: KeyState,
    rotary: RotaryEncoder<StandardMode, Input<'static>, Input<'static>>,
}

enum KeyState {
    Pressed(Instant),
    Released,
    WaitForRelease,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Kind {
    Key,
    KeyHold,
    Left,
    // TODO: remove this, use option once
    None,
    Right,
}

#[must_use]
pub fn init<T, U, V>(rotary_left: T, rotary_right: U, key: V) -> Inputs
where
    T: InputPin + 'static,
    U: InputPin + 'static,
    V: InputPin + 'static,
{
    let config = InputConfig::default().with_pull(Pull::Up);

    Inputs {
        key: Input::new(key, config),
        key_state: KeyState::Released,
        rotary: RotaryEncoder::new(
            Input::new(rotary_left, config),
            Input::new(rotary_right, config),
        )
        .into_standard_mode(),
    }
}

pub fn read(inputs: &mut Inputs) -> Kind {
    let is_key_pressed = inputs.key.is_low();

    if is_key_pressed && matches!(inputs.key_state, KeyState::Released) {
        inputs.key_state = KeyState::Pressed(Instant::now());
    }

    if let KeyState::Pressed(pressed_at) = inputs.key_state
        && pressed_at.elapsed() >= Duration::from_millis(500)
    {
        inputs.key_state = KeyState::WaitForRelease;
        return Kind::KeyHold;
    }

    if !is_key_pressed && let KeyState::Pressed(_) = inputs.key_state {
        inputs.key_state = KeyState::Released;
        return Kind::Key;
    }

    if !is_key_pressed {
        inputs.key_state = KeyState::Released;
    }

    match inputs.rotary.update() {
        Direction::Clockwise => Kind::Right,
        Direction::Anticlockwise => Kind::Left,
        Direction::None => Kind::None,
    }
}
