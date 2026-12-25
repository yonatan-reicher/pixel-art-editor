use crate::core::sprite::{Color, Sprite, Tixel};
use crossterm::{
    cursor, queue,
    style::{self, ContentStyle, PrintStyledContent, StyledContent},
};
use jrrs::vector::U16Vec2;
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

pub fn draw_sprite(
    s: &Sprite,
    mut x_range: (u16, u16),
    mut y_range: (u16, u16),
    screen_at: U16Vec2,
) -> io::Result<()> {
    x_range = (x_range.0, x_range.1.min(s.width));
    y_range = (y_range.0, y_range.1.min(s.height));
    for sprite_y in y_range.0..y_range.1 {
        for sprite_x in x_range.0..x_range.1 {
            let t = &s.tixels[sprite_y as usize * s.width as usize + sprite_x as usize];
            let cursor_x = *screen_at.x() + sprite_x;
            let cursor_y = *screen_at.y() + y_range.1 - sprite_y;
            queue![
                stdout(),
                cursor::MoveTo(cursor_x, cursor_y),
                get_draw_tixel_command(t),
            ]?;
        }
    }
    Ok(())
}
