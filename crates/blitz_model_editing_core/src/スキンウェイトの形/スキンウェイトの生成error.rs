//! @explain スキンウェイトの生成Error: 渡した骨の重みの組の列から、スキンウェイトを作れない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::骨の識別子;

/// @explain @contract スキンウェイトの生成Errorとは、渡した骨の重みの組の列から、スキンウェイトを作れない理由のことである。スキンウェイトは、骨が重ならず、重みがどれも 0 より大きく、和が1である。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum スキンウェイトの生成Error {
    #[error("骨{}の重みの組が2つある", .骨.番号())]
    骨が重なっている {
        骨: 骨の識別子,
    },
    #[error("骨の重みが全部0であり、和を1にそろえられない")]
    全部の重みが0,
    /// @explain @contract 0 の重みの組がある。読み込みでは、0 の重みの組を書かない。
    #[error("骨{}の重みが0である", .骨.番号())]
    重みが0の組がある {
        骨: 骨の識別子,
    },
    /// @explain 重みの和が、1 からの許容誤差の範囲外にある。
    #[error("骨の重みの和{和}が1でない")]
    和が1でない {
        和: f32,
    },
}

impl M不変Data for スキンウェイトの生成Error {}
impl MValueObject for スキンウェイトの生成Error {}
