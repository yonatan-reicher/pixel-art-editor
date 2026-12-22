//! Defines how we react to input.

use crate::core::{
    command::Command,
    event::{KeyCode, KeyEvent},
};
use crate::utils::direction::Direction;

const MAPPING: &[(KeyEvent, Command)] = &[
    // quit
    (KeyEvent::from_code(KeyCode::Esc), Command::Quit),
    (KeyEvent::from_char('c').with_ctrl(), Command::Quit),
    // place
    (KeyEvent::from_char('p'), Command::Place),
    // move
    (KeyEvent::from_char('h'), Command::Move(Direction::Left)),
    (KeyEvent::from_char('l'), Command::Move(Direction::Right)),
    (KeyEvent::from_char('k'), Command::Move(Direction::Up)),
    (KeyEvent::from_char('j'), Command::Move(Direction::Down)),
];

pub fn parse_input(key_event: &KeyEvent) -> Command {
    for (k, c) in MAPPING {
        if k == key_event {
            return c.clone();
        }
    }
    Command::Nop
}
