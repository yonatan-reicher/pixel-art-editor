use crate::core::{
    command::Command,
    sprite::{Color, Rgb, Tixel},
    state::EditorState,
};
use crate::utils::vector::{self, Vector};

#[derive(Clone, Debug)]
pub enum ExecuteResult {
    Nothing,
    Quit,
}

impl EditorState {
    pub fn execute(&mut self, command: &Command) -> ExecuteResult {
        use ExecuteResult::{Nothing, Quit};
        match command {
            Command::Nop => (),
            Command::Place => self.sprite.set_tixel(
                clamp_to_u16(self.cursor.pos.0),
                clamp_to_u16(self.cursor.pos.1),
                Tixel {
                    char: '█',
                    color: Color::Rgb(Rgb::new(240, 30, 20)),
                },
            ),
            Command::Move(direction) => {
                self.cursor.pos += Vector::from_direction(*direction);
            }
            Command::Quit => return Quit,
        }
        Nothing
    }
}

// ------ Helpers ----------------------------------------------------------------------------------

fn clamp_to_u16(i: vector::I) -> u16 {
    if i < 0 {
        0
    } else if i > u16::MAX as vector::I {
        u16::MAX
    } else {
        i as u16
    }
}
