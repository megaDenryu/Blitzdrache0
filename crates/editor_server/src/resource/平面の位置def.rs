//! @explain @rejected @purpose @see 平面の位置の型契約。見下ろし図の上で等高線の頂点が使う、チャンク中心を原点とするメートル単位の点である。
//! `位置3次元`と別の型にするのは、見下ろし図が高さを持たない面であり、高さは等高線が1本ぶんまとめて持つためである。
//! 参照: `_doc/設計/見下ろし図による地形編集.md`「語彙」

use serde::{Deserialize, Serialize};

use super::数値の確認::check有限であること;
use super::検証error::資源の確認Error;

/// @proof 平面の位置とは、チャンク中心を原点とする見下ろし図の上のメートル単位の1点のことである。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 平面の位置 {
    pub x: f64,
    pub z: f64,
}

impl 平面の位置 {
    pub fn check(&self) -> Result<(), 資源の確認Error> {
        check有限であること("平面の位置.x", self.x)?;
        check有限であること("平面の位置.z", self.z)?;
        Ok(())
    }
}
