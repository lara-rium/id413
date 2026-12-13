use debounce_button_eng::{Button, ButtonConfig};
use esp_hal::gpio::{Input, InputConfig, InputPin, Pull};
use esp_hal::time::Instant;
use rotary_encoder_embedded::standard::StandardMode;
use rotary_encoder_embedded::{Direction, RotaryEncoder};

pub struct Inputs {
    key: Button<Input<'static>>,
    rotary: RotaryEncoder<StandardMode, Input<'static>, Input<'static>>,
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
    let input_config = InputConfig::default().with_pull(Pull::Up);
    let button_config = ButtonConfig::default().with_double_click_ms(0);

    Inputs {
        key: Button::with_config(Input::new(key, input_config), button_config),
        rotary: RotaryEncoder::new(
            Input::new(rotary_left, input_config),
            Input::new(rotary_right, input_config),
        )
        .into_standard_mode(),
    }
}

pub fn key_pin(inputs: &mut Inputs) -> &mut Input<'static> {
    inputs.key.pin_mut()
}

pub fn read(inputs: &mut Inputs) -> Kind {
    let Ok(key_update) = inputs
        .key
        .update(Instant::now().duration_since_epoch().as_millis());

    if key_update.events.hold {
        return Kind::KeyHold;
    }

    if key_update.events.click {
        return Kind::Key;
    }

    match inputs.rotary.update() {
        Direction::Clockwise => Kind::Right,
        Direction::Anticlockwise => Kind::Left,
        Direction::None => Kind::None,
    }
}
