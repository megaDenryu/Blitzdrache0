//! @proof @contract 部分木の差し込みError: 取り出した部分木を、識別子を保ったまま形を持たない木へ差し込めない理由。識別子が次に発行する識別子以下かは検査しない。

use blitz_design::{MValueObject, M不変Data};

use crate::ゲームオブジェクトの識別子;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 部分木の差し込みError {
    #[error("差し込む先の親{}が無い", .0.番号())]
    親が無い(ゲームオブジェクトの識別子),
    #[error("ゲームオブジェクト{}は子を持てない", .0.番号())]
    子を持てない親(ゲームオブジェクトの識別子),
    #[error("位置{添字}が、子の数{上限}を超える")]
    位置が範囲の外 {
        添字: usize,
        /// @proof 親の子の数。
        上限: usize,
    },
    #[error("ゲームオブジェクト{}は木の中にすでにある", .0.番号())]
    識別子が重なる(ゲームオブジェクトの識別子),
    #[error("ノードの数が上限{上限}を超える")]
    多すぎる {
        上限: usize,
    },
    #[error("深さが上限{上限}を超える")]
    深すぎる {
        上限: usize,
    },
}

impl M不変Data for 部分木の差し込みError {}
impl MValueObject for 部分木の差し込みError {}
