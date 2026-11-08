//! 開く・新しく作るの要求が送る、道具の種類と保存先の組。保存先は確かめる前の表記であり、要求の受け手が道具の拡張子で確かめる。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{プロジェクトフォルダーからの相対パスの表記, 道具の種類の名前};

/// 道具と保存先の指定とは、開く・新しく作るの要求が送る、道具の種類の名前と、プロジェクトフォルダーからの相対パスの表記の組のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 道具と保存先の指定 {
    道具の種類: 道具の種類の名前,
    保存先: プロジェクトフォルダーからの相対パスの表記,
}

impl M不変Data for 道具と保存先の指定 {}
impl MValueObject for 道具と保存先の指定 {}

impl 道具と保存先の指定 {
    /// 道具の種類の名前と保存先の表記から作る。
    pub fn new(道具の種類: 道具の種類の名前, 保存先: プロジェクトフォルダーからの相対パスの表記) -> Self {
        Self { 道具の種類, 保存先 }
    }

    pub(crate) fn 道具の種類(&self) -> &道具の種類の名前 {
        &self.道具の種類
    }

    pub(crate) fn 保存先(&self) -> &プロジェクトフォルダーからの相対パスの表記 {
        &self.保存先
    }
}
