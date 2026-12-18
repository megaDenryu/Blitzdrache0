//! @explain チャンクの北西の角から測った単精度の位置を作れなかったときの失敗。

/// @explain チャンクの北西の角から測った単精度の位置の生成Errorとは、東か南へ測った長さが有限でないか負だった失敗のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("チャンクの北西の角から測った長さは、有限で0以上でなければならない")]
pub struct チャンクの北西の角から測った単精度の位置の生成Error;
