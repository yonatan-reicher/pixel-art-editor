//! Defines how we react to input.

use crate::core::{
    command::Command,
    event::{KeyCode, KeyEvent},
    sprite::Rgb,
    state::{EditorState, Mode},
    value::{Value, ValueType},
};
use jrrs::direction::Direction;
use std::cell::LazyCell;

thread_local! {
    #[rustfmt::skip]
    static NORMAL_MAPPINGS: LazyCell<Vec<(KeyEvent, Vec<Command>)>> = LazyCell::new(|| vec![
        // quit
        (KeyEvent::from_char('c').with_ctrl(),  vec![Command::Quit]),
        // insert
        (KeyEvent::from_char('i'),              vec![Command::Insert]),
        // place
        (KeyEvent::from_char('p'),              vec![Command::Place]),
        // set char
        (KeyEvent::from_char('s'),              vec![Command::WaitForUserInput(ValueType::Char), Command::SetChar]),
        // set color
        (KeyEvent::from_char('w'),              vec![Command::Value(Value::Rgb(Rgb::WHITE)), Command::SetColor]),
        (KeyEvent::from_char('b'),              vec![Command::Value(Value::Rgb(Rgb::BLACK)), Command::SetColor]),
        (KeyEvent::from_char('r'),              vec![Command::Value(Value::Rgb(Rgb::RED)), Command::SetColor]),
        (KeyEvent::from_char('g'),              vec![Command::Value(Value::Rgb(Rgb::GREEN)), Command::SetColor]),
        (KeyEvent::from_char('B'),              vec![Command::Value(Value::Rgb(Rgb::BLUE)), Command::SetColor]),
        // move
        (KeyEvent::from_char('h'),              vec![Command::Move(Direction::Left)]),
        (KeyEvent::from_char('l'),              vec![Command::Move(Direction::Right)]),
        (KeyEvent::from_char('k'),              vec![Command::Move(Direction::Up)]),
        (KeyEvent::from_char('j'),              vec![Command::Move(Direction::Down)]),
    ]);

    #[rustfmt::skip]
    static INSERT_MAPPINGS: LazyCell<Vec<(KeyEvent, Vec<Command>)>> = LazyCell::new(|| vec![
        // normal
        (KeyEvent::from_code(KeyCode::Esc),     vec![Command::Normal]),

        (KeyEvent::from_char('S'),              vec![Command::Value(Value::Char('█')), Command::SetChar]),
        (KeyEvent::from_char('s'),              vec![Command::Value(Value::Char(' ')), Command::SetChar]),
        // set color
        (KeyEvent::from_char('w'),              vec![Command::Value(Value::Rgb(Rgb::WHITE)), Command::SetColor]),
        (KeyEvent::from_char('b'),              vec![Command::Value(Value::Rgb(Rgb::BLACK)), Command::SetColor]),
        (KeyEvent::from_char('r'),              vec![Command::Value(Value::Rgb(Rgb::RED)), Command::SetColor]),
        (KeyEvent::from_char('g'),              vec![Command::Value(Value::Rgb(Rgb::GREEN)), Command::SetColor]),
        (KeyEvent::from_char('B'),              vec![Command::Value(Value::Rgb(Rgb::BLUE)), Command::SetColor]),
        // move
        (KeyEvent::from_char('h'),              vec![Command::Place, Command::Move(Direction::Left)]),
        (KeyEvent::from_char('l'),              vec![Command::Place, Command::Move(Direction::Right)]),
        (KeyEvent::from_char('k'),              vec![Command::Place, Command::Move(Direction::Up)]),
        (KeyEvent::from_char('j'),              vec![Command::Place, Command::Move(Direction::Down)]),
    ]);
}

pub fn parse_input(state: &EditorState, key_event: &KeyEvent) -> Vec<Command> {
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

fn do_mappings(mappings: &[(KeyEvent, Vec<Command>)], key_event: &KeyEvent) -> Vec<Command> {
    for (k, c) in mappings {
        if k == key_event {
            return c.clone();
        }
    }
    vec![]
}

fn char_input_mode(key_event: &KeyEvent) -> Vec<Command> {
    if let KeyCode::Char(c) = key_event.code {
        vec![Command::Value(Value::Char(c)), Command::PushUserInput]
    } else {
        vec![]
    }
}

fn rgb_input_mode(key_event: &KeyEvent) -> Vec<Command> {
    let color = match key_event.code {
        KeyCode::Char('w') => Rgb::WHITE,
        KeyCode::Char('B') => Rgb::BLACK,
        KeyCode::Char('r') => Rgb::RED,
        KeyCode::Char('g') => Rgb::GREEN,
        KeyCode::Char('b') => Rgb::BLUE,
        _ => return vec![],
    };
    vec![Command::Value(Value::Rgb(color)), Command::PushUserInput]
}
