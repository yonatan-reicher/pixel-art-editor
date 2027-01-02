use crate::core::{
    command::{self, Command, Reschedule},
    state::EditorState,
    value::Value,
};

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Task {
    value: Value,
    index: usize,
    commands: Vec<Command>,
}

#[derive(Clone, Debug)]
pub enum Result {
    Done,
    Reschedule(Reschedule),
}

impl Task {
    pub const fn new(input: Value, commands: Vec<Command>) -> Self {
        Self {
            value: input,
            index: 0,
            commands,
        }
    }

    pub fn set_value(&mut self, value: Value) {
        self.value = value;
    }

    pub fn run(&mut self, state: &mut EditorState) -> Result {
        let Some(command) = self.next() else {
            return Result::Done;
        };
        match state.run_command(command, std::mem::take(&mut self.value)) {
            command::Result::Continue(new_value) => {
                self.value = new_value;
                self.run(state)
            }
            command::Result::Return(new_value) => {
                self.value = new_value;
                Result::Done
            }
            command::Result::Reschedule(reschedule) => Result::Reschedule(reschedule),
        }
    }

    fn next(&mut self) -> Option<Command> {
        self.commands
            .get_mut(self.index)
            .map(std::mem::take)
            .inspect(|_| self.index += 1)
    }
}
