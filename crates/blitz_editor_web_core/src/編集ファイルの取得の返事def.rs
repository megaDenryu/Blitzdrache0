//! 編集ファイルの取得の返事。ブラウザは表示用の素データで画面を作り、基準で次の書き込みの要求を送る。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{基準, 置き場からの相対パスの表記, 道具の種類の名前};

/// 編集ファイルの取得の返事とは、開いている編集ファイル1つの、基準・道具の種類・名前・保存先・保存済みか・道具の Web 口が作った表示用の素データの組のことである。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct 編集ファイルの取得の返事 {
    基準: 基準,
    道具の種類: 道具の種類の名前,
    名前: String,
    保存先: 置き場からの相対パスの表記,
    保存済みか: bool,
    表示用の素データ: serde_json::Value,
}

impl M不変Data for 編集ファイルの取得の返事 {}
impl MValueObject for 編集ファイルの取得の返事 {}

impl 編集ファイルの取得の返事 {
    pub(crate) fn new(基準: 基準, 道具の種類: 道具の種類の名前, 名前: String, 保存先: 置き場からの相対パスの表記, 保存済みか: bool, 表示用の素データ: serde_json::Value) -> Self {
        Self {
            基準,
            道具の種類,
            名前,
            保存先,
            保存済みか,
            表示用の素データ,
        }
    }

    /// 開いている編集ファイルの今の基準。
    pub fn 基準(&self) -> &基準 {
        &self.基準
    }

    /// 道具の Web 口が作った表示用の素データ。
    pub fn 表示用の素データ(&self) -> &serde_json::Value {
        &self.表示用の素データ
    }
}
