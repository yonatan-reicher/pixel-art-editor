use crate::utils::direction::Direction;

#[derive(Clone, Default, Debug, PartialEq, Eq, Hash)]
pub enum Command {
    #[default]
    Nop,
    Place,
    Move(Direction),
    Quit,
}
