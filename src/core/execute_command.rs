use crate::core::{
    command::Command,
    sprite::{Color, Rgb, Tixel},
    state::EditorState,
};
use jrrs::vector::I16Vec2;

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
                *self.cursor.pos.x(),
                *self.cursor.pos.y(),
                Tixel {
                    char: '█',
                    color: Color::Rgb(Rgb::new(240, 30, 20)),
                },
            ),
            Command::Move(direction) => {
                self.cursor
                    .pos
                    .as_mut()
                    .map2(I16Vec2::from_direction(*direction), |a, b| {
                        *a = a.saturating_add_signed(b)
                    });
            }
            Command::Quit => return Quit,
        }
        Nothing
    }
}
