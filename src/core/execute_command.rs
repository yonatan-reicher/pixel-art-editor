use crate::core::{
    command::Command,
    sprite::{Color, Tixel},
    state::EditorState,
    value::Value,
};
use jrrs::vector::I16Vec2;

#[derive(Debug)]
pub enum RunCommandResult {
    Ok(Value),
    Quit,
    Err,
    WaitForInput,
}

impl Default for RunCommandResult {
    fn default() -> Self {
        Self::Ok(Value::Null)
    }
}

impl Command {
    #[allow(dead_code)]
    pub fn and_then(self, other: Self) -> Self {
        vec![self, other].into()
    }

    pub fn run(self, state: &mut EditorState, input: Value) -> RunCommandResult {
        log::trace!(input:serde; "run");
        self.run_with_cont(state, input, [])
    }

    pub fn run_all(
        commands: impl IntoIterator<Item = Command>,
        state: &mut EditorState,
        input: Value,
    ) -> RunCommandResult {
        let mut commands = commands.into_iter();
        match commands.next() {
            None => RunCommandResult::Ok(input),
            Some(command) => command.run_with_cont(state, input, commands),
        }
    }

    fn run_with_cont(
        self,
        state: &mut EditorState,
        input: Value,
        cont: impl IntoIterator<Item = Command>,
    ) -> RunCommandResult {
        log::trace!(input:serde; "run_with_cont");
        use RunCommandResult::*;
        match self {
            Self::Err => Err,
            Self::Return => Ok(input),
            Self::Nop => Self::run_all(cont, state, input),
            Self::Place => {
                state.sprite.set_tixel(
                    *state.cursor.pos.x(),
                    *state.cursor.pos.y(),
                    Tixel {
                        char: state.char,
                        color: state.color,
                    },
                );
                Self::run_all(cont, state, input)
            }
            Self::Move(direction) => {
                state
                    .cursor
                    .pos
                    .as_mut()
                    .map2(I16Vec2::from_direction(direction), |a, b| {
                        *a = a.saturating_add_signed(b)
                    });
                Self::run_all(cont, state, input)
            }
            Self::Quit => Quit,
            Self::SetChar => {
                let Value::Char(ch) = input else {
                    return Err;
                };
                state.char = ch;
                Self::run_all(cont, state, input)
            }
            Self::SetColor => {
                let Value::Rgb(rgb) = input else {
                    return Err;
                };
                state.color = Color::Rgb(rgb);
                Self::run_all(cont, state, input)
            }
            Self::Insert => {
                state.enter_insert_mode();
                Self::run_all(cont, state, input)
            }
            Self::Normal => {
                state.enter_normal_mode();
                Self::run_all(cont, state, input)
            }
            Self::WaitForUserInput(input_type) => {
                state.enter_input_mode(
                    input_type.clone(),
                    Self::Compound(cont.into_iter().collect()),
                );
                WaitForInput
            }
            Self::Compound(commands) => Self::run_all(commands, state, input),
            Self::Char(c) => Self::run_all(cont, state, Value::Char(c)),
            Self::Rgb(rgb) => Self::run_all(cont, state, Value::Rgb(rgb)),
            Self::PushUserInput => state.push_user_input(input.clone()).run_with_cont(state, input, cont),
        }
    }
}
