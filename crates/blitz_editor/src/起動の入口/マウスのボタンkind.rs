//! マウスのボタンKind: 開発用の起動が、人がメインのウインドウの上でマウスのボタンを押したり離したりしたときと同じ入力を行わせるときの、押すボタンの区別。winit の型を公開しないため、本体の側で winit のボタンへ写す。

use blitz_design::{MValueObject, M不変Data};
use winit::event::MouseButton;

/// マウスのボタンKindとは、マウスの左のボタン・右のボタン・真ん中のボタンのどれかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum マウスのボタンKind {
    /// 左のボタン。
    左,
    /// 右のボタン。
    右,
    /// 真ん中のボタン(ホイールを押し込むボタン)。
    真ん中,
}

impl M不変Data for マウスのボタンKind {}
impl MValueObject for マウスのボタンKind {}

impl マウスのボタンKind {
    /// 人が同じボタンを操作したときに winit の出来事が持つボタン。
    pub(crate) fn to_winitのボタン(self) -> MouseButton {
        match self {
            Self::左 => MouseButton::Left,
            Self::右 => MouseButton::Right,
            Self::真ん中 => MouseButton::Middle,
        }
    }
}
