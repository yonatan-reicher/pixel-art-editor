// 1.
/// Concepts related specifically to this application.
mod core;
// 2.
/// Hooking everything together
mod front;

// std
use std::io::{self, stdout};
// dependencies
use crossterm::{cursor, execute, queue, terminal::Clear};
// our
use core::{event::Event, execute_command::ExecuteResult, input::parse_input, state::EditorState};
use front::{event_stream::EventStream, logger, render::draw_sprite};

fn with_configured_terminal<T>(f: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    // raw mode
    use crossterm::terminal::{disable_raw_mode, enable_raw_mode, is_raw_mode_enabled};
    let was_in_raw_mode = is_raw_mode_enabled()?;
    enable_raw_mode()?;
    let _raw_mode_guard = std::mem::DropGuard::new((), |()| {
        // if we really want to ensure this is ran when this program is killed, we should just run
        // it from a different process. That's the only real way.
        if !was_in_raw_mode {
            unwrap_or_log_io_result(disable_raw_mode())
        }
    });
    enable_raw_mode()?;
    // mouse capture
    use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
    execute!(stdout(), EnableMouseCapture)?;
    let _mouse_capture_guard = std::mem::DropGuard::new((), |()| {
        unwrap_or_log_io_result(execute!(stdout(), DisableMouseCapture))
    });
    // finally, execute
    f()
}

fn unwrap_or_log_io_result(r: io::Result<()>) {
    match r {
        Ok(ok) => ok,
        Err(e) => log::error!("Error from 'crossterm::terminal::disable_raw_mode()': {e}"),
    }
}

fn update_panic_hook(new_hook: impl Fn(&std::panic::PanicHookInfo) + 'static + Sync + Send) {
    use std::panic;
    let old_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        new_hook(info);
        old_hook(info);
    }));
}

fn set_log_on_panic() {
    update_panic_hook(|info| {
        let payload = info.payload_as_str();
        let file = info.location().map(|l| l.file());
        let line = info.location().map(|l| l.line());
        let column = info.location().map(|l| l.column());
        let backtrace = std::backtrace::Backtrace::force_capture();
        log::error!(file, line, column, payload; "panic in {file:?}:\n{backtrace}");
    })
}

fn configure_logging() -> io::Result<()> {
    logger::init();
    set_log_on_panic();
    Ok(())
}

fn main() -> io::Result<()> {
    configure_logging()?;
    with_configured_terminal(|| {
        let mut event_stream = EventStream::new();
        let mut state = EditorState::default();
        loop {
            queue!(stdout(), Clear(crossterm::terminal::ClearType::All))?;
            draw_sprite(&state.sprite, (0, 0), (0, 0), [2, 2].into())?;
            queue!(
                stdout(),
                cursor::MoveTo(*state.cursor.pos.x(), *state.cursor.pos.y())
            )?;
            queue!(stdout(), cursor::EnableBlinking)?;
            execute!(stdout())?;
            match event_stream.next() {
                Event::KeyPress(key_event) => {
                    let command = parse_input(&key_event);
                    match state.execute(&command) {
                        ExecuteResult::Nothing => (),
                        ExecuteResult::Quit => break,
                    }
                }
                Event::Err(err) => Err(err)?,
            }
        }
        event_stream.close();
        Ok(())
    })
}
