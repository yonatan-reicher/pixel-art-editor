use crate::core::sprite::{Color, Sprite, Tixel};
use crossterm::{
    cursor, queue,
    style::{self, ContentStyle, PrintStyledContent, StyledContent},
};
use std::io::{self, stdout};

fn get_draw_tixel_command(t: &Tixel) -> impl crossterm::Command {
    PrintStyledContent(StyledContent::new(
        match t.color {
            Color::Rgb(rgb) => ContentStyle {
                foreground_color: Some(rgb.to_crossterm_color()),
                background_color: None,
                underline_color: None,
                attributes: style::Attributes::none(),
            },
        },
        t.char,
    ))
}

pub fn draw_sprite(s: &Sprite, top_left: (u16, u16)) -> io::Result<()> {
    for sprite_y in 0..s.height {
        for sprite_x in 0..s.width {
            let t = &s.tixels[sprite_y as usize * s.width as usize + sprite_x as usize];
            let cursor_y = top_left.1 + sprite_y;
            let cursor_x = top_left.0 + sprite_x;
            queue![
                stdout(),
                cursor::MoveTo(cursor_x, cursor_y),
                get_draw_tixel_command(t),
            ]?;
        }
    }
    Ok(())
}
