use esp_hal::gpio::{Input, InputConfig, InputPin, Pull};

pub struct Buttons {
    pub undo_clock: Input<'static>,
    pub update_clock: Input<'static>,
    pub wake_screen: Input<'static>,
}

impl Buttons {
    pub fn new<T, U, V>(undo_clock: T, update_clock: U, wake_screen: V) -> Self
    where
        T: InputPin + 'static,
        U: InputPin + 'static,
        V: InputPin + 'static,
    {
        let config = InputConfig::default().with_pull(Pull::Up);

        Self {
            undo_clock: Input::new(undo_clock, config),
            update_clock: Input::new(update_clock, config),
            wake_screen: Input::new(wake_screen, config),
        }
    }
}
