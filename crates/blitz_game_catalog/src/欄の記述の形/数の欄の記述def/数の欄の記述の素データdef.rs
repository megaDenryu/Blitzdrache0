//! @explain @purpose @contract @coupled 数の欄の記述の素データ: 目録のファイルに書く、数の欄の記述の形。書き出すときは `数の欄の記述` を分解して受け取るため、`数の欄の記述` にフィールドを足すと、ここで変換漏れがコンパイルエラーになる。
//! 読み込むときは、既定値から範囲を設定し直して、下限が上限以下であることと、既定値が範囲に入ることを改めて検査する。
//! 注意: この形を変えたら、目録の開発バージョンを上げる。

use serde::{Deserialize, Serialize};

use super::数の欄の記述;
use crate::{欄の値の記述の置き換えError, 範囲の端と比べる数};

// @explain 数の欄の記述の素データとは、目録のファイルに書く、数の欄1つの既定値と下限と上限の形のことである。
#[derive(Serialize, Deserialize)]
pub(crate) struct 数の欄の記述の素データ<数> {
    既定値: 数,
    下限: Option<数>,
    上限: Option<数>,
}

impl<数: 範囲の端と比べる数> 数の欄の記述の素データ<数> {
    // @explain 数の欄の記述から、ファイルに書く形を作る。
    pub(crate) fn from記述(記述: &数の欄の記述<数>) -> Self {
        let 数の欄の記述 { 既定値, 下限, 上限 } = *記述;
        Self { 既定値, 下限, 上限 }
    }

    // @explain ファイルから読み込んだ形を、既定値から範囲を設定し直して数の欄の記述にする。下限が上限を超えるか、既定値が範囲の外ならエラーを返す。
    pub(crate) fn try_into記述(self) -> Result<数の欄の記述<数>, 欄の値の記述の置き換えError> {
        let Self { 既定値, 下限, 上限 } = self;
        let 記述 = 数の欄の記述::from既定値(既定値);
        let 記述 = match 下限 {
            Some(下限) => 記述.try_with下限(下限)?,
            None => 記述,
        };
        match 上限 {
            Some(上限) => 記述.try_with上限(上限),
            None => Ok(記述),
        }
    }
}
