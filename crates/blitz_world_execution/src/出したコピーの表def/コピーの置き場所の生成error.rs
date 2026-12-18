//! @explain コピーの置き場所を作れなかった理由。

use blitz_math::軸ごとの倍率;

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum コピーの置き場所の生成Error {
    #[error("コピーの置き場所の大域の位置が有限でない")]
    位置が有限でない,
    #[error("コピーの置き場所の大きさ {0:?} に、0以下の軸がある")]
    大きさが正でない(軸ごとの倍率),
}
