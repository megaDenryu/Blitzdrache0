//! @explain @contract @see 等高線の型契約。見下ろし図の下書きが一覧で持つ編集資源であり、線上の高さがその値であるという拘束を表す。
//! 参照: `_doc/設計/見下ろし図による地形編集.md`「語彙」「判断3」

use serde::{Deserialize, Serialize};

use super::平面の位置def::平面の位置;
use super::数値の確認::check有限であること;
use super::検証error::資源の確認Error;

/// @proof @contract @purpose 等高線とは、見下ろし図に描く、1つの高さを持つ折れ線のことである。開いていても閉じていてもよく、
/// 頂点1つだけの等高線は丘の頂を1点で拘束するために使う。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 等高線 {
    pub 高さメートル: f64,
    pub 頂点列: Vec<平面の位置>,
    pub 閉じている: bool,
}

impl 等高線 {
    pub fn check(&self) -> Result<(), 資源の確認Error> {
        check有限であること("等高線.高さメートル", self.高さメートル)?;
        if self.頂点列.is_empty() {
            return Err(資源の確認Error::最小件数を下回る {
                フィールド名: "等高線.頂点列", 値: 0
            });
        }
        for 頂点 in &self.頂点列 {
            頂点.check()?;
        }
        Ok(())
    }
}
