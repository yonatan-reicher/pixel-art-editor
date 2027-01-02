use crate::core::{
    command::{self, Command, Reschedule},
    sprite::{Color, Rgb, Sprite, Tixel},
    task::{self, Task},
    value::{Value, ValueType},
};
use jrrs::vector::{I16Vec2, U16Vec2};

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
        on_input: Task,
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
    should_quit: bool,
    had_error: bool,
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
            should_quit: false,
            had_error: false,
        }
    }
}

impl EditorState {
    // --- mode ---

    pub fn mode(&self) -> &Mode {
        &self.mode
    }

    #[rustfmt::skip]    pub fn enter_normal_mode(&mut self) { self.mode = Mode::Normal; self.on_set_mode(); }
    #[rustfmt::skip]    pub fn enter_insert_mode(&mut self) { self.mode = Mode::Insert; self.on_set_mode(); }

    pub fn enter_input_mode(&mut self, input_type: ValueType, on_input: Task) {
        let previous_mode = Box::new(std::mem::take(&mut self.mode));
        self.mode = Mode::Input {
            input_type,
            on_input,
            previous_mode,
        };
        self.on_set_mode();
    }

    fn pop_input_mode(&mut self) -> Option<(ValueType, Task)> {
        match self.mode {
            Mode::Input { .. } => match std::mem::take(&mut self.mode) {
                Mode::Input {
                    input_type,
                    on_input,
                    previous_mode,
                } => {
                    self.mode = *previous_mode;
                    self.on_set_mode();
                    Some((input_type, on_input))
                }
                _ => unreachable!(),
            },
            _ => None,
        }
    }

    fn on_set_mode(&self) {
        let mode = &self.mode;
        log::info!(mode:debug; "set mode");
    }

    // --- user input ---

    pub fn push_user_input(&mut self, input: Value) {
        log::trace!(input:serde; "push_user_input");
        match self.pop_input_mode() {
            Some((input_type, mut on_input)) if input.get_type() == input_type => {
                on_input.set_value(input);
                self.run_task(on_input)
            }
            Some(..) => {
                self.run_command(Command::Err, Value::Null);
            }
            None => self.user_input_stack.push(input),
        }
    }

    // --- tasks ---

    pub fn spawn_task(&mut self, input: Value, commands: Vec<Command>) {
        let task = Task::new(input, commands);
        log::trace!(task:serde; "spawn_task");
        self.run_task(task);
    }

    fn run_task(&mut self, mut task: Task) {
        log::trace!(task:serde; "run_task");
        match task.run(self) {
            task::Result::Done => (),
            task::Result::Reschedule(reschedule) => self.schedule_task(reschedule, task),
        }
    }

    fn schedule_task(&mut self, reschedule: Reschedule, task: Task) {
        log::info!(task:serde; "schedule_task");
        match reschedule {
            Reschedule::OnInput(input_type) => {
                self.enter_input_mode(input_type, task);
            }
        }
    }

    // --- run command ---

    pub fn run_command(&mut self, command: Command, input: Value) -> command::Result {
        log::trace!(command:serde, input:serde; "run_command");
        use command::Reschedule::OnInput;
        use command::Result::{Continue, Reschedule, Return};
        if self.should_quit || self.had_error {
            return Return(Value::Null);
        }
        match command {
            Command::Nop => Continue(input),
            Command::Value(value) => Continue(value),
            Command::Return => Return(input),
            Command::Err => {
                self.had_error = true;
                Return(Value::Null)
            }
            Command::PushUserInput => {
                self.push_user_input(input.clone());
                Continue(input)
            }
            Command::WaitForUserInput(value_type) => Reschedule(OnInput(value_type)),
            Command::Place => {
                self.sprite.set_tixel(
                    *self.cursor.pos.x(),
                    *self.cursor.pos.y(),
                    Tixel {
                        char: self.char,
                        color: self.color,
                    },
                );
                Continue(input)
            }
            Command::SetChar => {
                let Value::Char(ch) = input else {
                    return self.run_command(Command::Err, input);
                };
                self.char = ch;
                Continue(input)
            }
            Command::SetColor => {
                let Value::Rgb(rgb) = input else {
                    return self.run_command(Command::Err, input);
                };
                self.color = rgb.into();
                Continue(input)
            }
            Command::Move(direction) => {
                self.cursor
                    .pos
                    .as_mut()
                    .map2(I16Vec2::from_direction(direction), |a, b| {
                        *a = a.saturating_add_signed(b)
                    });
                Continue(input)
            }
            Command::Normal => {
                self.enter_normal_mode();
                Continue(input)
            }
            Command::Insert => {
                self.enter_insert_mode();
                Continue(input)
            }
            Command::Quit => {
                self.should_quit = true;
                Return(Value::Null)
            }
        }
    }

    // --- flags ---

    pub const fn had_error(&self) -> bool {
        self.had_error
    }

    pub const fn should_quit(&self) -> bool {
        self.should_quit
    }
}
