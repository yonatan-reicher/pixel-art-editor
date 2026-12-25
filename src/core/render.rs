use crate::core::sprite::{Sprite, Tixel};
use jrrs::{
    vector::{I16Vec2, U16Vec2},
};

#[derive(Default)]
pub struct Renderer {
    buf: Vec<Tixel>,
    resolution: U16Vec2,
}

impl Renderer {
    pub fn clear(&mut self) {
        self.buf.iter_mut().for_each(|t| *t = Tixel::EMPTY);
    }

    #[rustfmt::skip]    pub fn width(&self) -> u16  { *self.resolution.x() }
    #[rustfmt::skip]    pub fn height(&self) -> u16 { *self.resolution.y() }
    #[rustfmt::skip]    pub fn len(&self) -> usize { self.width() as usize * self.height() as usize }

    pub fn resize(&mut self, new_resolution: U16Vec2) {
        let old_resolution = self.resolution;
        self.resolution = new_resolution;
        let new_len = self.len();
        let new_buf = Vec::from_fn(new_len, |i| {
            let x = i % self.width() as usize;
            assert_ne!(
                self.height(),
                0,
                "should not be 0 because this closure is called on some element, meaning we have more than zero elements"
            );
            let y = i / self.height() as usize;
            if x < *old_resolution.x() as usize && y < *old_resolution.y() as usize {
                self.buf[x + y * *old_resolution.x() as usize]
            } else {
                Tixel::EMPTY
            }
        });
        self.buf = new_buf;
    }

    fn pos_to_index(&self, pos: U16Vec2) -> usize {
        *pos.x() as usize + self.width() as usize * *pos.y() as usize
    }

    pub fn tixel_mut(&mut self, pos: U16Vec2) -> &mut Tixel {
        let i = self.pos_to_index(pos);
        &mut self.buf[i]
    }

    pub fn render_sprite(
        &mut self,
        s: &Sprite,
        bottom_left: U16Vec2,
        top_right: U16Vec2,
        offset: I16Vec2,
    ) {
        let top_right = top_right.map2(self.resolution, u16::min);
        for y in *bottom_left.y()..*top_right.y() {
            for x in *bottom_left.x()..*top_right.x() {
                let Some(sprite_x) = (x - *bottom_left.x()).checked_add_signed(*offset.x()) else {
                    continue;
                };
                let Some(sprite_y) = (y - *bottom_left.y()).checked_add_signed(*offset.y()) else {
                    continue;
                };
                if !(sprite_x < s.width && sprite_y < s.height) {
                    continue;
                }
                let t = &s.tixels[sprite_y as usize * s.width as usize + sprite_x as usize];
                *self.tixel_mut([x, y].into()) = *t;
            }
        }
    }

    pub fn tixels(&self) -> &[Tixel] {
        &self.buf
    }
}
