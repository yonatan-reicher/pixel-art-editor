use crate::core::sprite::Sprite;

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct CursorState {
    pub x: u16,
    pub y: u16,
}

#[derive(Clone, Default)]
pub struct EditorState {
    pub sprite: Sprite,
    pub cursor: CursorState,
}
