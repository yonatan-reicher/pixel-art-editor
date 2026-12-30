use crate::core::{sprite::Rgb, value::ValueType};
use jrrs::direction::Direction;

/// Commands represent computations done within the context of the editor state. More specifically,
/// they are like functions from some input value to some output value, that can read and write to
/// the editor state and also cause some other side effects (such as early return or throwing).
#[derive(Clone, Default, Debug, PartialEq, Eq, Hash, derive_more::From, serde::Serialize, serde::Deserialize)]
pub enum Command {
    // --- input ---
    PushUserInput,
    WaitForUserInput(ValueType),
    // --- constants ---
    Char(char),
    Rgb(Rgb),
    // --- edit ---
    Place,
    SetChar,
    SetColor,
    Move(Direction),
    Normal,
    Insert,
    // --- other ---
    #[default]
    Nop,
    Quit,
    Err,
    #[from]
    Compound(Vec<Command>),
    // --- control flow ---
    Return,
}
