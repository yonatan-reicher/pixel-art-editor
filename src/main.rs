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
use jrrs::vector::U16Vec2;
// our
use crate::core::{
    event::Event, execute_command::RunCommandResult, input::parse_input, render::Renderer,
    state::EditorState, value::Value,
};
use crate::front::{draw::draw, event_stream::EventStream, logger};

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
        let mut renderer = Renderer::default();
        'main_loop: loop {
            queue!(stdout(), Clear(crossterm::terminal::ClearType::All))?;
            let size = crossterm::terminal::size()?;
            let size = U16Vec2::from([size.0, size.1]);
            renderer.resize(size);
            renderer.clear();
            let offset = U16Vec2::from([2, 2]);
            renderer.render_sprite(&state.sprite, offset, size - offset, [0, 0].into());
            *renderer.tixel_mut(state.cursor.pos + offset) = crate::core::sprite::Tixel {
                char: '■',
                color: crate::core::sprite::Color::Rgb(crate::core::sprite::Rgb::new(
                    255, 255, 255,
                )),
            };
            draw(renderer.tixels())?;
            queue!(stdout(), cursor::Hide)?;
            execute!(stdout())?;
            match event_stream.next() {
                Event::KeyPress(key_event) => {
                    let command = parse_input(&state, &key_event);
                    log::info!(command:serde; "Executing command");
                    match command.run(&mut state, Value::Null) {
                        RunCommandResult::Ok(Value::Null) => (),
                        RunCommandResult::Ok(v) => println!("{v}"),
                        RunCommandResult::Quit => break 'main_loop,
                        RunCommandResult::Err => println!("err"),
                        RunCommandResult::WaitForInput => (),
                    }
                }
                Event::Err(err) => Err(err)?,
            }
        }
        event_stream.close();
        Ok(())
    })
}
