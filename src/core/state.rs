use crate::core::{
    command::Command,
    sprite::{Color, Rgb, Sprite},
    value::{Value, ValueType},
};
use jrrs::vector::U16Vec2;

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct CursorState {
    pub pos: U16Vec2,
}

#[derive(derive_more::Debug, Default)]
pub enum Mode {
    /// Executing commands and shit.
    #[default]
    Normal,
    /// A mode specialized for setting tixels.
    Insert,
    /// A sub-mode for when waiting for input.
    Input {
        input_type: ValueType,
        on_input: Command,
        previous_mode: Box<Mode>,
    },
}

pub struct EditorState {
    pub sprite: Sprite,
    pub cursor: CursorState,
    pub color: Color,
    pub char: char,
    mode: Mode,
    user_input_stack: Vec<Value>,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            sprite: Default::default(),
            cursor: Default::default(),
            color: Color::Rgb(Rgb::WHITE),
            char: '█',
            mode: Mode::Normal,
            user_input_stack: vec![],
        }
    }
}

impl EditorState {
    #[allow(dead_code)]
    #[rustfmt::skip]    pub const fn is_in_normal_mode(&self) -> bool { matches!(self.mode, Mode::Normal) }
    #[allow(dead_code)]
    #[rustfmt::skip]    pub const fn is_in_insert_mode(&self) -> bool { matches!(self.mode, Mode::Insert) }

    pub fn is_in_input_mode(&self) -> bool {
        matches!(&self.mode, Mode::Input { .. })
    }

    pub fn mode(&self) -> &Mode {
        &self.mode
    }

    #[rustfmt::skip]    pub fn enter_normal_mode(&mut self) { self.mode = Mode::Normal; self.on_set_mode(); }
    #[rustfmt::skip]    pub fn enter_insert_mode(&mut self) { self.mode = Mode::Insert; self.on_set_mode(); }

    pub fn enter_input_mode(&mut self, input_type: ValueType, on_input: Command) {
        let previous_mode = Box::new(std::mem::take(&mut self.mode));
        self.mode = Mode::Input {
            input_type,
            on_input,
            previous_mode,
        };
        self.on_set_mode();
    }

    fn on_set_mode(&self) {
        let mode = &self.mode;
        log::info!(mode:debug; "set mode");
    }

    // --- user input ---

    /// Returns a command that should run in response.
    pub fn push_user_input(&mut self, input: Value) -> Command {
        log::trace!(input:serde; "push_user_input");
        if self.is_in_input_mode() {
            let Mode::Input {
                input_type,
                on_input,
                previous_mode,
            } = std::mem::take(&mut self.mode)
            else {
                unreachable!()
            };
            self.mode = *previous_mode;
            self.on_set_mode();
            if input.get_type() != input_type {
                Command::Err
            } else {
                on_input
            }
        } else {
            self.user_input_stack.push(input);
            Command::Nop
        }
    }
}
