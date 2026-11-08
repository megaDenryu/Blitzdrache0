//! 編集ファイルの取得の返事。ブラウザは表示用の素データで画面を作り、基準で次の書き込みの要求を送る。ファイルの名前は、保存先の最後の成分からブラウザが導く。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{基準と保存の状態, プロジェクトフォルダーからの相対パスの表記, 道具の種類の名前};

/// 編集ファイルの取得の返事とは、開いている編集ファイル1つの、基準と保存の状態・道具の種類・保存先・道具の通信の変換が作った表示用の素データの組のことである。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 編集ファイルの取得の返事 {
    基準と保存の状態: 基準と保存の状態,
    道具の種類: 道具の種類の名前,
    保存先: プロジェクトフォルダーからの相対パスの表記,
    #[cfg_attr(feature = "typescript", ts(type = "unknown"))]
    表示用の素データ: serde_json::Value,
}

impl M不変Data for 編集ファイルの取得の返事 {}
impl MValueObject for 編集ファイルの取得の返事 {}

impl 編集ファイルの取得の返事 {
    pub(crate) fn new(基準と保存の状態: 基準と保存の状態, 道具の種類: 道具の種類の名前, 保存先: プロジェクトフォルダーからの相対パスの表記, 表示用の素データ: serde_json::Value) -> Self {
        Self {
            基準と保存の状態,
            道具の種類,
            保存先,
            表示用の素データ,
        }
    }

    /// 開いている編集ファイルの今の基準と保存の状態。
    pub fn 基準と保存の状態(&self) -> &基準と保存の状態 {
        &self.基準と保存の状態
    }

    /// 道具の通信の変換が作った表示用の素データ。
    pub fn 表示用の素データ(&self) -> &serde_json::Value {
        &self.表示用の素データ
    }
}
