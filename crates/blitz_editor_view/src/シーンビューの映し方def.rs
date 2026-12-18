//! @explain @purpose @see シーンビューの映し方: 利用者が「透視」「平行」のボタンで選ぶ、シーンビューの映し方の区別(説明書「3.9 シーンビューごとの設定」)。
//! 層4はレンダラーを知らないため、レンダラーの映し方の実行時の値とは別にこの値を持ち、層6が2つを写し合う。

use blitz_design::{MValueObject, M不変Data};

/// @explain シーンビューの映し方とは、シーンビューが遠くの物ほど小さく映すか、奥行きに関係なく同じ大きさで映すかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum シーンビューの映し方Kind {
    /// @explain 遠くの物ほど小さく映す(「透視」のボタン)。
    透視投影,
    /// @explain 奥行きに関係なく物を同じ大きさで映す(「平行」のボタン)。
    平行投影,
}

impl M不変Data for シーンビューの映し方Kind {}
impl MValueObject for シーンビューの映し方Kind {}
