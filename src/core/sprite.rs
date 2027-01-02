// ------ Rgb --------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const fn to_crossterm_color(self) -> crossterm::style::Color {
        crossterm::style::Color::Rgb {
            r: self.r,
            g: self.g,
            b: self.b,
        }
    }
}

#[rustfmt::skip]
impl Rgb {
    pub const BLACK: Self   = Self::new(   0,   0,   0 );
    pub const WHITE: Self   = Self::new( 255, 255, 255 );
    pub const RED: Self     = Self::new( 255,   0,   0 );
    pub const GREEN: Self   = Self::new(   0, 255,   0 );
    pub const BLUE: Self    = Self::new(   0,   0, 255 );
}

impl From<Rgb> for crossterm::style::Color {
    fn from(rgb: Rgb) -> Self {
        Rgb::to_crossterm_color(rgb)
    }
}

// ------ Color ------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, derive_more::From, serde::Serialize, serde::Deserialize)]
pub enum Color {
    #[from]
    Rgb(Rgb),
}

impl Default for Color {
    fn default() -> Self {
        Rgb::BLACK.into()
    }
}

// ------ Tixel ------------------------------------------------------------------------------------

/// A text pixel!
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Tixel {
    pub char: char,
    pub color: Color,
}

impl Tixel {
    pub const EMPTY: Self = Self {
        char: ' ',
        color: Color::Rgb(Rgb::BLACK),
    };
}

// ------ Sprite -----------------------------------------------------------------------------------

#[derive(Clone, Default)]
pub struct Sprite {
    pub width: u16,
    pub height: u16,
    tixels: Vec<Tixel>,
}

impl Sprite {
    pub fn get_tixel(&self, x: u16, y: u16) -> Tixel {
        self.get_index(x, y)
            .and_then(|i| self.tixels.get(i))
            .cloned()
            .unwrap_or(Tixel::EMPTY)
    }

    fn get_index(&self, x: u16, y: u16) -> Option<usize> {
        if x < self.width && y < self.height {
            Some(x as usize + y as usize * self.width as usize)
        } else { None }
    }

    pub fn set_tixel(&mut self, x: u16, y: u16, t: Tixel) {
        self.resize_to_have_coordinate(x, y);
        self.set_existing_tixel(x, y, t);
    }

    fn set_existing_tixel(&mut self, x: u16, y: u16, t: Tixel) {
        let index = self.get_index(x, y).unwrap();
        self.tixels[index] = t;
    }

    fn resize_to_have_coordinate(&mut self, x: u16, y: u16) {
        if x < self.width && y < self.height {
            return;
        }
        let new_width = self.width.max(x + 1);
        let new_height = self.height.max(y + 1);
        let new_tixel_count = new_width as usize * new_height as usize;
        let new_vec = Vec::from_fn(new_tixel_count, |i| {
            let curr_x = (i % new_width as usize) as u16;
            let curr_y = (i / new_width as usize) as u16;
            self.get_tixel(curr_x, curr_y)
        });
        *self = Sprite {
            width: new_width,
            height: new_height,
            tixels: new_vec,
        };
    }
}
