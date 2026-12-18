//! @explain 地形の傾きから材質を求める編集操作の型契約。

use serde::{Deserialize, Serialize};

use crate::resource::チャンクの座標::チャンク座標;

/// @explain 急勾配を岩肌へベイクするとは、対象チャンクの傾斜30度を超える範囲を岩の重みへ
/// 自動で塗り替える操作コマンドのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 急勾配を岩肌へベイクする {
    pub チャンク座標: チャンク座標,
}
