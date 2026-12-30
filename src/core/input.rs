//! Defines how we react to input.

use crate::core::{
    command::Command,
    event::{KeyCode, KeyEvent},
    sprite::Rgb,
    state::{EditorState, Mode},
    value::ValueType,
};
use jrrs::direction::Direction;
use std::cell::LazyCell;

thread_local! {
    #[rustfmt::skip]
    static NORMAL_MAPPINGS: LazyCell<Vec<(KeyEvent, Command)>> = LazyCell::new(|| vec![
        // quit
        (KeyEvent::from_char('c').with_ctrl(),  Command::Quit),
        // insert
        (KeyEvent::from_char('i'),              Command::Insert),
        // place
        (KeyEvent::from_char('p'),              Command::Place),
        // set char
        (KeyEvent::from_char('s'),              vec![Command::WaitForUserInput(ValueType::Char), Command::SetChar].into()),
        // set color
        (KeyEvent::from_char('w'),              vec![Command::Rgb(Rgb::WHITE), Command::SetColor].into()),
        (KeyEvent::from_char('b'),              vec![Command::Rgb(Rgb::BLACK), Command::SetColor].into()),
        (KeyEvent::from_char('r'),              vec![Command::Rgb(Rgb::RED), Command::SetColor].into()),
        (KeyEvent::from_char('g'),              vec![Command::Rgb(Rgb::GREEN), Command::SetColor].into()),
        (KeyEvent::from_char('B'),              vec![Command::Rgb(Rgb::BLUE), Command::SetColor].into()),
        // move
        (KeyEvent::from_char('h'),              Command::Move(Direction::Left)),
        (KeyEvent::from_char('l'),              Command::Move(Direction::Right)),
        (KeyEvent::from_char('k'),              Command::Move(Direction::Up)),
        (KeyEvent::from_char('j'),              Command::Move(Direction::Down)),
    ]);

    #[rustfmt::skip]
    static INSERT_MAPPINGS: LazyCell<Vec<(KeyEvent, Command)>> = LazyCell::new(|| vec![
        // normal
        (KeyEvent::from_code(KeyCode::Esc),     Command::Normal),

        (KeyEvent::from_char('S'),              vec![Command::Char('█'), Command::SetChar].into()),
        (KeyEvent::from_char('s'),              vec![Command::Char(' '), Command::SetChar].into()),
        // set color
        (KeyEvent::from_char('w'),              vec![Command::Rgb(Rgb::WHITE), Command::SetColor].into()),
        (KeyEvent::from_char('b'),              vec![Command::Rgb(Rgb::BLACK), Command::SetColor].into()),
        (KeyEvent::from_char('r'),              vec![Command::Rgb(Rgb::RED), Command::SetColor].into()),
        (KeyEvent::from_char('g'),              vec![Command::Rgb(Rgb::GREEN), Command::SetColor].into()),
        (KeyEvent::from_char('B'),              vec![Command::Rgb(Rgb::BLUE), Command::SetColor].into()),
        // move
        (KeyEvent::from_char('h'),              vec![Command::Place, Command::Move(Direction::Left)].into()),
        (KeyEvent::from_char('l'),              vec![Command::Place, Command::Move(Direction::Right)].into()),
        (KeyEvent::from_char('k'),              vec![Command::Place, Command::Move(Direction::Up)].into()),
        (KeyEvent::from_char('j'),              vec![Command::Place, Command::Move(Direction::Down)].into()),
    ]);
}

pub fn parse_input(state: &EditorState, key_event: &KeyEvent) -> Command {
    match state.mode() {
        Mode::Normal => NORMAL_MAPPINGS.with(|m| do_mappings(m, key_event)),
        Mode::Insert => INSERT_MAPPINGS.with(|m| do_mappings(m, key_event)),
        Mode::Input { input_type, .. } => match input_type {
            ValueType::Null => char_input_mode(key_event),
            ValueType::Char => char_input_mode(key_event),
            ValueType::Rgb => rgb_input_mode(key_event),
        },
    }
}

fn do_mappings(mappings: &[(KeyEvent, Command)], key_event: &KeyEvent) -> Command {
    for (k, c) in mappings {
        if k == key_event {
            return c.clone();
        }
    }
    Command::Nop
}

fn char_input_mode(key_event: &KeyEvent) -> Command {
    if let KeyCode::Char(c) = key_event.code {
        vec![Command::Char(c), Command::PushUserInput].into()
    } else {
        Command::Nop
    }
}

fn rgb_input_mode(key_event: &KeyEvent) -> Command {
    let color = match key_event.code {
        KeyCode::Char('w') => Rgb::WHITE,
        KeyCode::Char('B') => Rgb::BLACK,
        KeyCode::Char('r') => Rgb::RED,
        KeyCode::Char('g') => Rgb::GREEN,
        KeyCode::Char('b') => Rgb::BLUE,
        _ => return Command::Nop,
    };
    vec![Command::Rgb(color), Command::PushUserInput].into()
}
