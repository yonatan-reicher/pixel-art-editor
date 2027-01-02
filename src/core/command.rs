use crate::core::value::{Value, ValueType};
use jrrs::direction::Direction;

/// Commands represent computations done within the context of the editor state. More specifically,
/// they are like functions from some input value to some output value, that can read and write to
/// the editor state and also cause some other side effects (such as early return or throwing).
#[derive(
    Clone,
    Default,
    Debug,
    PartialEq,
    Eq,
    Hash,
    derive_more::From,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum Command {
    // --- simple ---
    #[default]
    Nop,
    Value(Value),
    // --- control flow ---
    Return,
    Err,
    // --- input ---
    PushUserInput,
    WaitForUserInput(ValueType),
    // --- edit ---
    Place,
    SetChar,
    SetColor,
    Move(Direction),
    Normal,
    Insert,
    Quit,
}

#[derive(Clone)]
pub enum Result {
    Continue(Value),
    Return(Value),
    Reschedule(Reschedule),
}

#[derive(Clone, Debug)]
pub enum Reschedule {
    OnInput(ValueType),
}
