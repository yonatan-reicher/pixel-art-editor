// 1.
mod utils;
// 2.
/// Concepts related specifically to this application.
mod core;
// 3.
/// Hooking everything together
mod front;

// std
use std::io::{self, stdout};
// dependencies
use crossterm::{cursor, execute, queue, terminal::Clear};
// our
use core::{
    event::{Event, KeyEvent},
    sprite::{Color, Rgb, Tixel},
    state::EditorState,
};
use front::{event_stream::EventStream, render::draw_sprite};
use utils::drop_guard::DropGuard;

pub enum HandleKeyResult {
    Continue,
    Quit,
}

fn handle_key_event(e: &KeyEvent, s: &mut EditorState) -> io::Result<HandleKeyResult> {
    use HandleKeyResult::{Continue, Quit};
    use crossterm::event::KeyCode;

    if should_quit(e) {
        return Ok(Quit);
    }

    if let Some(m) = get_movement(e) {
        s.cursor.x = s.cursor.x.saturating_add_signed(m.0);
        s.cursor.y = s.cursor.y.saturating_add_signed(m.1);
    }

    if should_place_tixel(e) {
        s.sprite.set_tixel(
            s.cursor.x,
            s.cursor.y,
            Tixel {
                char: '█',
                color: Color::Rgb(Rgb::new(240, 30, 20)),
            },
        );
    }

    fn should_quit(e: &KeyEvent) -> bool {
        e.code == KeyCode::Esc || (e.code == KeyCode::Char('c') && e.ctrl)
    }

    fn get_movement(e: &KeyEvent) -> Option<(i16, i16)> {
        match e.code {
            KeyCode::Char('h') => Some((-1, 0)),
            KeyCode::Char('l') => Some((1, 0)),
            KeyCode::Char('k') => Some((0, -1)),
            KeyCode::Char('j') => Some((0, 1)),
            _ => None,
        }
    }

    fn should_place_tixel(e: &KeyEvent) -> bool {
        e.code == KeyCode::Char('p')
    }

    Ok(Continue)
}

fn with_configured_terminal<T>(f: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    // raw mode
    use crossterm::terminal::{disable_raw_mode, enable_raw_mode, is_raw_mode_enabled};
    let was_in_raw_mode = is_raw_mode_enabled()?;
    enable_raw_mode()?;
    let _raw_mode_guard = DropGuard::new(|| {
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
    let _mouse_capture_guard =
        DropGuard::new(|| unwrap_or_log_io_result(execute!(stdout(), DisableMouseCapture)));
    // finally, execute
    f()
}

fn unwrap_or_log_io_result(r: io::Result<()>) {
    match r {
        Ok(ok) => ok,
        Err(e) => log::error!("Error from 'crossterm::terminal::disable_raw_mode()': {e}"),
    }
}

fn main() -> io::Result<()> {
    with_configured_terminal(|| {
        let mut event_stream = EventStream::new();
        let mut state = EditorState::default();
        loop {
            queue!(stdout(), Clear(crossterm::terminal::ClearType::All))?;
            draw_sprite(&state.sprite, (0, 0))?;
            queue!(stdout(), cursor::MoveTo(state.cursor.x, state.cursor.y))?;
            queue!(stdout(), cursor::EnableBlinking)?;
            execute!(stdout())?;
            match event_stream.next() {
                Event::KeyPress(key_event) => match handle_key_event(&key_event, &mut state)? {
                    HandleKeyResult::Continue => (),
                    HandleKeyResult::Quit => break,
                },
                Event::Err(err) => Err(err)?,
            }
        }
        event_stream.close();
        Ok(())
    })
}
