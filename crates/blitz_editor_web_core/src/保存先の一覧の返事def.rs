//! 保存先の一覧の返事。シェルのエクスプローラーが、道具ごとに、プロジェクト置き場の中の保存先を並べる。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{置き場からの相対パスの表記, 道具の種類の名前};

/// 保存先の一覧の返事とは、プロジェクト置き場が決まっていないことか、登録した道具ごとの保存先の一覧のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "結果")]
pub enum 保存先の一覧の返事 {
    /// プロジェクト置き場が決まっていないため、並べる保存先が無い。
    置き場が決まっていない,
    /// 登録した道具ごとの保存先の一覧。
    一覧 {
        /// 道具を登録した順の、道具ごとの保存先の一覧。
        道具ごと: Vec<道具ごとの保存先の一覧>,
    },
}

impl M不変Data for 保存先の一覧の返事 {}
impl MValueObject for 保存先の一覧の返事 {}

impl 保存先の一覧の返事 {
    /// 道具ごとの保存先の一覧。置き場が決まっていなければ無い。
    pub fn 道具ごと(&self) -> Option<&[道具ごとの保存先の一覧]> {
        match self {
            Self::置き場が決まっていない => None,
            Self::一覧 { 道具ごと } => Some(道具ごと),
        }
    }
}

/// 道具ごとの保存先の一覧とは、1つの道具について、プロジェクト置き場の下の、その道具の拡張子で終わるファイルを、置き場からの相対パスの順に並べたもののことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 道具ごとの保存先の一覧 {
    道具の種類: 道具の種類の名前,
    保存先の一覧: Vec<置き場からの相対パスの表記>,
}

impl M不変Data for 道具ごとの保存先の一覧 {}
impl MValueObject for 道具ごとの保存先の一覧 {}

impl 道具ごとの保存先の一覧 {
    pub(crate) fn new(道具の種類: 道具の種類の名前, 保存先の一覧: Vec<置き場からの相対パスの表記>) -> Self {
        Self { 道具の種類, 保存先の一覧 }
    }

    /// 道具の種類の名前。
    pub fn 道具の種類(&self) -> &道具の種類の名前 {
        &self.道具の種類
    }

    /// 保存先の、置き場からの相対パスの表記の並び。
    pub fn 保存先の一覧(&self) -> &[置き場からの相対パスの表記] {
        &self.保存先の一覧
    }
}
