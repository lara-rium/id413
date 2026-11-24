use esp_hal::gpio::{Input, InputConfig, InputPin, Pull};
use rotary_encoder_embedded::RotaryEncoder;
use rotary_encoder_embedded::standard::StandardMode;

pub struct Buttons {
    pub clock: Input<'static>,
    pub rotary: RotaryEncoder<StandardMode, Input<'static>, Input<'static>>,
    pub menu: Input<'static>,
    pub power: Input<'static>,
}

impl Buttons {
    pub fn new<T, U, V, W, X>(clock: T, rotary_left: U, rotary_right: V, menu: W, power: X) -> Self
    where
        T: InputPin + 'static,
        U: InputPin + 'static,
        V: InputPin + 'static,
        W: InputPin + 'static,
        X: InputPin + 'static,
    {
        let config = InputConfig::default().with_pull(Pull::Up);

        Self {
            clock: Input::new(clock, config),
            rotary: RotaryEncoder::new(
                Input::new(rotary_left, config),
                Input::new(rotary_right, config),
            )
            .into_standard_mode(),
            menu: Input::new(menu, config),
            power: Input::new(power, config),
        }
    }
}
