//! @explain @purpose シーンビューの視線の光線: 開発用の起動がシーンの3Dを描く前の材料から読む、視線の光線と、その光線を計算したシーンビューの番号の組。
//! 光線を表示中の地面へ当てる材料のメソッドは、この組を受ける。番号と光線を別々に渡すと、光線を計算したのと別のシーンビューの番号を渡せてしまうためである。

use blitz_design::{M不変Data, M観測結果};
use blitz_editor_view::{シーンビューの番号, 視線の光線};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct シーンビューの視線の光線 {
    番号: シーンビューの番号,
    光線: 視線の光線,
}

impl M不変Data for シーンビューの視線の光線 {}
impl M観測結果 for シーンビューの視線の光線 {}

impl シーンビューの視線の光線 {
    pub(crate) fn from番号と光線(番号: シーンビューの番号, 光線: 視線の光線) -> Self {
        Self { 番号, 光線 }
    }

    pub fn 番号(&self) -> シーンビューの番号 {
        self.番号
    }

    pub fn 光線(&self) -> 視線の光線 {
        self.光線
    }
}
