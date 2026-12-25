use crate::core::sprite::{Color, Tixel};
use crossterm::{
    execute, queue,
    style::{Attributes, ContentStyle, PrintStyledContent, StyledContent},
};
use std::io::{self, stdout};

pub fn draw(tixels: &[Tixel]) -> io::Result<()> {
    let (w, h) = crossterm::terminal::size()?;
    for y in 0..h {
        queue!(stdout(), crossterm::cursor::MoveTo(0, h - y))?;
        for x in 0..w {
            let t = &tixels[x as usize + y as usize * w as usize];
            queue_draw_tixel(t)?;
        }
    }
    execute!(stdout())?;
    Ok(())
}

fn queue_draw_tixel(t: &Tixel) -> io::Result<()> {
    queue!(
        stdout(),
        PrintStyledContent(StyledContent::new(
            match t.color {
                Color::Rgb(rgb) => ContentStyle {
                    foreground_color: Some(rgb.to_crossterm_color()),
                    background_color: None,
                    underline_color: None,
                    attributes: Attributes::none(),
                },
            },
            t.char,
        ))
    )?;
    Ok(())
}
