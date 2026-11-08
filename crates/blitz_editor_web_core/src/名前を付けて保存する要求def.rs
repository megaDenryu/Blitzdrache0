//! 基準と新しい保存先を運ぶ要求。
use crate::{基準, プロジェクトフォルダーからの相対パスの表記};
use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// 名前を付けて保存する要求とは、照合する基準と新しい保存先の表記の組のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 名前を付けて保存する要求 {
    基準: 基準,
    保存先: プロジェクトフォルダーからの相対パスの表記,
}
impl M不変Data for 名前を付けて保存する要求 {}
impl MValueObject for 名前を付けて保存する要求 {}
impl 名前を付けて保存する要求 {
    /// 基準と新しい保存先から作る。
    pub fn new(基準: 基準, 保存先: プロジェクトフォルダーからの相対パスの表記) -> Self {
        Self { 基準, 保存先 }
    }
    /// 照合する基準。
    pub fn 基準(&self) -> &基準 {
        &self.基準
    }
    /// 新しい保存先。
    pub fn 保存先(&self) -> &プロジェクトフォルダーからの相対パスの表記 {
        &self.保存先
    }
}
