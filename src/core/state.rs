use crate::core::sprite::Sprite;
use crate::utils::vector::Vector;

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct CursorState {
    pub pos: Vector,
}

#[derive(Clone, Default)]
pub struct EditorState {
    pub sprite: Sprite,
    pub cursor: CursorState,
}
