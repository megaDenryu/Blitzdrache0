//! @explain 骨の配置の生成Error: 根と先と横の向きが、骨の配置の不変条件を破っている理由。

use blitz_design::{MValueObject, M不変Data};

/// @contract @explain 骨の配置の生成Errorとは、渡した根と先と横の向きから骨の配置を作れない理由のことである。骨の配置は、根と先の値が有限で、根と先の距離が下限より大きく、横の向きが長さの軸に直交する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 骨の配置の生成Error {
    /// @contract 根か先の位置が、有限の数値でない。
    #[error("骨の根か先の位置が有限でない")]
    値が有限でない,
    /// @contract 根と先が近すぎて、長さの軸が決まらない。
    #[error("骨の根と先が近すぎる(長さが 1e-6 m 以下である)")]
    根と先が近すぎる,
    #[error("骨の横の向きが長さの軸に直交しない")]
    横の向きが長さの軸に直交しない,
    /// @explain @contract 長さの軸と横の向きから、バインドの回転(右手系の3軸を重ねる回転)が決まらない。横の向きの長さが 1 から外れているときに起こる。
    #[error("骨の長さの軸と横の向きからバインドの回転が決まらない")]
    バインドの回転が決まらない,
}

impl M不変Data for 骨の配置の生成Error {}
impl MValueObject for 骨の配置の生成Error {}
