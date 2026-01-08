use enigo::{Enigo, Keyboard, Mouse, Settings};

use super::*;

pub enum TowerEnigo {
    Backend(EnigoBackend),
    Frontend(Enigo),
}
impl TowerEnigo {
    pub fn new_backend(pid: u32) -> Self {
        Self::Backend(EnigoBackend::new(pid))
    }
    pub fn new_frontend() -> Self {
        Self::Frontend(Enigo::new(&Settings::default()).unwrap())
    }
    pub fn backend(&mut self) -> Option<&mut EnigoBackend> {
        match self {
            Self::Backend(enigo) => Some(enigo),
            _ => None,
        }
    }
    pub fn frontend(&mut self) -> Option<&mut Enigo> {
        match self {
            Self::Frontend(enigo) => Some(enigo),
            _ => None,
        }
    }
}
impl Mouse for TowerEnigo {
    fn button(
        &mut self,
        button: enigo::Button,
        direction: enigo::Direction,
    ) -> enigo::InputResult<()> {
        match self {
            Self::Backend(enigo) => enigo.button(button, direction),
            Self::Frontend(enigo) => enigo.button(button, direction),
        }
    }

    fn move_mouse(
        &mut self,
        x: i32,
        y: i32,
        coordinate: enigo::Coordinate,
    ) -> enigo::InputResult<()> {
        match self {
            Self::Backend(enigo) => enigo.move_mouse(x, y, coordinate),
            Self::Frontend(enigo) => enigo.move_mouse(x, y, coordinate),
        }
    }

    fn scroll(&mut self, length: i32, axis: enigo::Axis) -> enigo::InputResult<()> {
        match self {
            Self::Backend(enigo) => enigo.scroll(length, axis),
            Self::Frontend(enigo) => enigo.scroll(length, axis),
        }
    }

    fn main_display(&self) -> enigo::InputResult<(i32, i32)> {
        match self {
            Self::Backend(enigo) => enigo.main_display(),
            Self::Frontend(enigo) => enigo.main_display(),
        }
    }

    fn location(&self) -> enigo::InputResult<(i32, i32)> {
        match self {
            Self::Backend(enigo) => enigo.location(),
            Self::Frontend(enigo) => enigo.location(),
        }
    }
}

impl Keyboard for TowerEnigo {
    fn fast_text(&mut self, text: &str) -> enigo::InputResult<Option<()>> {
        match self {
            Self::Backend(enigo) => enigo.fast_text(text),
            Self::Frontend(enigo) => enigo.fast_text(text),
        }
    }

    fn key(&mut self, key: enigo::Key, direction: enigo::Direction) -> enigo::InputResult<()> {
        match self {
            Self::Backend(enigo) => enigo.key(key, direction),
            Self::Frontend(enigo) => enigo.key(key, direction),
        }
    }

    fn raw(&mut self, keycode: u16, direction: enigo::Direction) -> enigo::InputResult<()> {
        match self {
            Self::Backend(enigo) => enigo.raw(keycode, direction),
            Self::Frontend(enigo) => enigo.raw(keycode, direction),
        }
    }
}
