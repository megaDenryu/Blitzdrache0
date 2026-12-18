//! @explain 実行時のチャンク内座標を作れなかったときの失敗。

/// @proof @explain 実行時のチャンク内座標の生成Errorとは、東か南へ測った長さが有限でないか、単精度の範囲を超えていた失敗のことである。
/// チャンクの側(`チャンクの変換Error`)と人物の側(`人物の変換Error`)が、それぞれ自分の選択肢へ包む。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("位置の長さが有限でないか、単精度の範囲を超えている")]
pub(crate) struct 実行時のチャンク内座標の生成Error;
