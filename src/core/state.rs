use crate::core::sprite::Sprite;
use jrrs::vector::U16Vec2;

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct CursorState {
    pub pos: U16Vec2,
}

#[derive(Clone, Default)]
pub struct EditorState {
    pub sprite: Sprite,
    pub cursor: CursorState,
}
