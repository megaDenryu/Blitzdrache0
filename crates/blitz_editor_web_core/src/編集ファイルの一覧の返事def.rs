//! 編集ファイルの一覧の返事。シェルのファイルタブが、開いている編集ファイルを起動の印とともに並べる。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{プロジェクトフォルダーからの相対パスの表記, 編集ファイルの更新番号の値, 起動の印, 道具の種類の名前, 開いている編集ファイルの識別子の番号};

/// 編集ファイルの一覧の返事とは、今の起動の印と、Web の道具の開いている編集ファイルを開いた順に並べたもののことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 編集ファイルの一覧の返事 {
    起動の印: 起動の印,
    編集ファイルの一覧: Vec<編集ファイルの一覧の項目>,
}

impl M不変Data for 編集ファイルの一覧の返事 {}
impl MValueObject for 編集ファイルの一覧の返事 {}

impl 編集ファイルの一覧の返事 {
    pub(crate) fn new(起動の印: 起動の印, 編集ファイルの一覧: Vec<編集ファイルの一覧の項目>) -> Self {
        Self { 起動の印, 編集ファイルの一覧 }
    }

    /// 今の起動の印。
    pub fn 起動の印(&self) -> &起動の印 {
        &self.起動の印
    }

    /// 開いた順の、開いている編集ファイルの項目の並び。
    pub fn 編集ファイルの一覧(&self) -> &[編集ファイルの一覧の項目] {
        &self.編集ファイルの一覧
    }
}

/// 編集ファイルの一覧の項目とは、開いている編集ファイル1つの、識別子・道具の種類・保存先・版・保存済みかの組のことである。ファイルの名前は、保存先の最後の成分からブラウザが導く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 編集ファイルの一覧の項目 {
    識別子: 開いている編集ファイルの識別子の番号,
    道具の種類: 道具の種類の名前,
    保存先: プロジェクトフォルダーからの相対パスの表記,
    版: 編集ファイルの更新番号の値,
    保存済みか: bool,
}

impl M不変Data for 編集ファイルの一覧の項目 {}
impl MValueObject for 編集ファイルの一覧の項目 {}

impl 編集ファイルの一覧の項目 {
    pub(crate) fn new(
        識別子: 開いている編集ファイルの識別子の番号, 道具の種類: 道具の種類の名前, 保存先: プロジェクトフォルダーからの相対パスの表記, 版: 編集ファイルの更新番号の値, 保存済みか: bool
    ) -> Self {
        Self {
            識別子, 道具の種類, 保存先, 版, 保存済みか
        }
    }

    /// 開いている編集ファイルの識別子の番号。
    pub fn 識別子(&self) -> 開いている編集ファイルの識別子の番号 {
        self.識別子
    }

    /// 編集ファイルの更新番号の値。
    pub fn 版(&self) -> 編集ファイルの更新番号の値 {
        self.版
    }

    /// 今の内容が保存した内容と同じか。
    pub fn 保存済みか(&self) -> bool {
        self.保存済みか
    }
}
