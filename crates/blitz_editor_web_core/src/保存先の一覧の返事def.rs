//! 保存先の一覧の返事。シェルのエクスプローラーが、道具ごとに、プロジェクトフォルダーの中の保存先を並べる。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{プロジェクトフォルダーからの相対パスの表記, 拡張子の表記, 道具の種類の名前};

/// 保存先の一覧の返事とは、プロジェクトフォルダーが決まっていないことか、登録した道具ごとの保存先の並びと読めずに飛ばした項目の数のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "結果")]
pub enum 保存先の一覧の返事 {
    /// プロジェクトフォルダーが決まっていないため、並べる保存先が無い。
    プロジェクトフォルダーが決まっていない,
    /// 登録した道具ごとの保存先の並び。
    一覧 {
        /// 道具を登録した順の、道具ごとの保存先の並び。
        道具ごと: Vec<道具の保存先List>,
        /// 読めずに飛ばしたディレクトリと、実体を確かめられなかったファイルの数。0 でなければ、並びに出ていない保存先がありうる。
        読めずに飛ばした項目の数: usize,
    },
}

impl M不変Data for 保存先の一覧の返事 {}
impl MValueObject for 保存先の一覧の返事 {}

impl 保存先の一覧の返事 {
    /// 道具ごとの保存先の並び。プロジェクトフォルダーが決まっていなければ無い。
    pub fn 道具ごと(&self) -> Option<&[道具の保存先List]> {
        match self {
            Self::プロジェクトフォルダーが決まっていない => None,
            Self::一覧 { 道具ごと, .. } => Some(道具ごと),
        }
    }

    /// 読めずに飛ばした項目の数。プロジェクトフォルダーが決まっていなければ無い。
    pub fn 読めずに飛ばした項目の数(&self) -> Option<usize> {
        match self {
            Self::プロジェクトフォルダーが決まっていない => None,
            Self::一覧 { 読めずに飛ばした項目の数, .. } => Some(*読めずに飛ばした項目の数),
        }
    }
}

/// 道具の保存先Listとは、1つの道具について、その道具の拡張子と、プロジェクトフォルダーの下の、その拡張子で終わるファイルを、プロジェクトフォルダーからの相対パスの順に並べたもののことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 道具の保存先List {
    道具の種類: 道具の種類の名前,
    拡張子: 拡張子の表記, // シェルの「新しく作る」が保存先の名前へ付ける
    保存先list: Vec<プロジェクトフォルダーからの相対パスの表記>,
}

impl M不変Data for 道具の保存先List {}
impl MValueObject for 道具の保存先List {}

impl 道具の保存先List {
    pub(crate) fn new(道具の種類: 道具の種類の名前, 拡張子: 拡張子の表記, 保存先list: Vec<プロジェクトフォルダーからの相対パスの表記>) -> Self {
        Self { 道具の種類, 拡張子, 保存先list }
    }

    /// 道具の種類の名前。
    pub fn 道具の種類(&self) -> &道具の種類の名前 {
        &self.道具の種類
    }

    /// 道具の編集ファイルの拡張子の、点を除いた表記。
    pub fn 拡張子(&self) -> &拡張子の表記 {
        &self.拡張子
    }

    /// 保存先の、プロジェクトフォルダーからの相対パスの表記の並び。
    pub fn 保存先list(&self) -> &[プロジェクトフォルダーからの相対パスの表記] {
        &self.保存先list
    }
}
