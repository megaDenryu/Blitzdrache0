//! @explain モデルの骨格を編集するコマンドを受け付けられない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::骨の識別子;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum モデルの骨格のコマンドの確認Error {
    /// @contract 足す骨の識別子が、今ある骨か消した骨の識別子と重なる。
    #[error("骨{}を足せない(今ある骨か消した骨の識別子と重なる。消した骨の識別子は使い回さない)", .足す骨.番号())]
    骨の識別子が今ある骨か消した骨と重なる {
        足す骨: 骨の識別子,
    },
    #[error("骨の数が上限{上限}を超えるので、骨を足せない")]
    骨の数が上限を超える {
        上限: usize,
    },
    #[error("骨{}は骨格に無い", .骨.番号())]
    モデルの骨格に無い骨 {
        骨: 骨の識別子,
    },
    #[error("骨{}の親を、自分か子孫の骨{}にはできない", .骨.番号(), .親.番号())]
    骨の親を自分か子孫の骨にした {
        骨: 骨の識別子,
        親: 骨の識別子,
    },
}

impl M不変Data for モデルの骨格のコマンドの確認Error {}
impl MValueObject for モデルの骨格のコマンドの確認Error {}
