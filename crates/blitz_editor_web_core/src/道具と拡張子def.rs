//! 登録した道具1つの、道具の種類の名前と拡張子の組。ブラウザの「新しく作る」が、道具を選ぶ選択肢と、保存先の名前へ付ける拡張子を、登録した道具から決めるために運ぶ。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{拡張子の表記, 道具の種類の名前};

/// 道具と拡張子とは、登録した道具1つの、道具の種類の名前と、その道具の編集ファイルの拡張子の表記の組のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 道具と拡張子 {
    道具の種類: 道具の種類の名前,
    拡張子: 拡張子の表記,
}

impl M不変Data for 道具と拡張子 {}
impl MValueObject for 道具と拡張子 {}

impl 道具と拡張子 {
    pub(crate) fn from道具の種類と拡張子(道具の種類: 道具の種類の名前, 拡張子: 拡張子の表記) -> Self {
        Self { 道具の種類, 拡張子 }
    }

    /// 道具の種類の名前。
    pub fn 道具の種類(&self) -> &道具の種類の名前 {
        &self.道具の種類
    }

    /// 道具の編集ファイルの拡張子の、点を除いた表記。
    pub fn 拡張子(&self) -> &拡張子の表記 {
        &self.拡張子
    }
}
