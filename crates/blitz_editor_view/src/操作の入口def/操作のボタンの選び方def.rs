//! @explain 操作のボタンの選び方: 操作のボタンが、押すだけのボタンか、選んでいる状態を持つ選べるボタンか、選べるなら今選ばれているかの区別。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 操作のボタンの選び方 {
    /// @explain 押すだけのボタン。取り消し・やり直しなど、選んでいる状態を持たない操作のボタン。
    押すだけ,
    /// @explain 選んでいる状態を持つボタン。編集モードと「地面に沿わせる」と「最終結果まで表示」の操作のボタン。
    選べる {
        選ばれているか: bool,
    },
}

impl M不変Data for 操作のボタンの選び方 {}
impl MValueObject for 操作のボタンの選び方 {}
