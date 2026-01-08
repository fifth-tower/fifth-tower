use enigo::{
    Axis, Button, Coordinate, Direction, Enigo, InputError, InputResult, Key, Keyboard, Mouse,
    Settings,
};
use tower_winapi::{get_window_info, keyboard::Keyboarder, mouse::Mouser};
use tracing::error;

pub struct EnigoBackend {
    mouser: Mouser,
    keyboarder: Keyboarder,
}

impl EnigoBackend {
    pub fn new(pid: u32) -> Self {
        let mouser = Mouser::new(pid, 0, 0);
        let keyboarder = Keyboarder::new(pid);
        Self { mouser, keyboarder }
    }
    pub fn key_combi(
        &self,
        control_1: Key,
        control_2: Option<Key>,
        key: Option<Key>,
    ) -> InputResult<()> {
        self.keyboarder
            .key_combi(
                control_1.try_into().unwrap(),
                control_2.map(|k| k.try_into().unwrap()),
                key.map(|k| k.try_into().unwrap()),
            )
            .map_err(|err| {
                error!("Failed to send key combination: {}", err);
                InputError::Simulate("Failed to send key combination")
            })
    }
}
impl Mouse for EnigoBackend {
    fn button(&mut self, button: Button, direction: Direction) -> InputResult<()> {
        match (button, direction) {
            (Button::Left, Direction::Press) => self.mouser.lbutton_down().map_err(|err| {
                error!("Failed to press left button: {}", err);
                InputError::Simulate("Failed to press left button")
            }),
            (Button::Left, Direction::Release) => self.mouser.lbutton_up().map_err(|err| {
                error!("Failed to release left button: {}", err);
                InputError::Simulate("Failed to release left button")
            }),
            (Button::Left, Direction::Click) => self.mouser.click().map_err(|err| {
                error!("Failed to click left button: {}", err);
                InputError::Simulate("Failed to click left button")
            }),
            _ => Err(InputError::Simulate("unimplemented button or direction")),
        }
    }

    fn move_mouse(&mut self, x: i32, y: i32, coordinate: Coordinate) -> InputResult<()> {
        match coordinate {
            Coordinate::Rel => self.mouser.move_to(x, y).map_err(|err| {
                error!("Failed to move mouse relative: {}", err);
                InputError::Simulate("Failed to move mouse relative")
            }),
            Coordinate::Abs => {
                let Ok(window_info) = get_window_info(self.mouser.hwnd) else {
                    return Err(InputError::Simulate("Failed to get window info"));
                };
                let (client_x, client_y) = window_info.client_location();
                self.mouser
                    .move_to(x - client_x, y - client_y)
                    .map_err(|err| {
                        error!("Failed to move mouse absolute: {}", err);
                        InputError::Simulate("Failed to move mouse abs")
                    })
            }
        }
    }

    /// With Vertical, a positive length will result in scrolling down and negative ones up.
    /// With Horizontal, a positive length will result in scrolling to the right and negative ones to the left
    fn scroll(&mut self, length: i32, axis: Axis) -> InputResult<()> {
        match axis {
            Axis::Horizontal => self.mouser.scroll_horizontal(length as i16).map_err(|err| {
                error!("Failed to scroll horizontally: {}", err);
                InputError::Simulate("Failed to scroll horizontally")
            }),
            Axis::Vertical => self
                .mouser
                .scroll_vertical(length as i16 * -1)
                .map_err(|err| {
                    error!("Failed to scroll vertically: {}", err);
                    InputError::Simulate("Failed to scroll vertically")
                }),
        }
    }

    fn main_display(&self) -> InputResult<(i32, i32)> {
        Enigo::new(&Settings::default()).unwrap().main_display()
    }

    fn location(&self) -> InputResult<(i32, i32)> {
        Enigo::new(&Settings::default()).unwrap().location()
    }
}

impl Keyboard for EnigoBackend {
    fn fast_text(&mut self, _text: &str) -> InputResult<Option<()>> {
        Ok(None)
    }

    fn text(&mut self, text: &str) -> InputResult<()> {
        self.keyboarder.text(text.to_string()).map_err(|err| {
            error!("Failed to send text: {}", err);
            InputError::Simulate("Failed to send text")
        })
    }
    fn key(&mut self, _key: Key, _direction: Direction) -> InputResult<()> {
        todo!()
    }

    fn raw(&mut self, _keycode: u16, _direction: Direction) -> InputResult<()> {
        todo!()
    }
}
