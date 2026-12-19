//! @explain @purpose メインのウインドウを作るときの大きさの決め方。人が編集する起動は OS の既定の大きさで作り、AI が画面を見て確かめる開発用の起動は最大化して作り、寸法をそろえて測る開発用の起動は内側の物理寸法を決めて作る。

use blitz_design::{MValueObject, M不変Data};
use blitz_render::ウインドウ寸法;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum メインのウインドウの最初の大きさKind {
    OSの既定,
    最大化,
    内側の物理寸法(ウインドウ寸法),
}

impl M不変Data for メインのウインドウの最初の大きさKind {}
impl MValueObject for メインのウインドウの最初の大きさKind {}
