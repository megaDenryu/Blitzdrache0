//! @explain @purpose @contract @coupled 選択肢の欄の記述の素データ: 目録のファイルに書く、選択肢の欄の記述の形。書き出すときは `選択肢の欄の記述` を分解して受け取るため、`選択肢の欄の記述` にフィールドを足すと、ここで変換漏れがコンパイルエラーになる。
//! 読み込むときは、選択肢の欄の記述の生成処理を通して、選べる名前が重ならないことと、既定値が選べる名前にあることを改めて検査する。
//! 注意: この形を変えたら、目録の開発バージョンを上げる。

use serde::{Deserialize, Serialize};

use super::選択肢の欄の記述;
use crate::{選択肢の名前, 選択肢の欄の記述の生成Error};

// @explain 選択肢の欄の記述の素データとは、目録のファイルに書く、選択肢の欄1つの既定値と選べる名前の列の形のことである。
#[derive(Serialize, Deserialize)]
pub(crate) struct 選択肢の欄の記述の素データ {
    既定値: 選択肢の名前,
    選べる名前list: Vec<選択肢の名前>,
}

impl 選択肢の欄の記述の素データ {
    // @explain 選択肢の欄の記述から、ファイルに書く形を作る。
    pub(crate) fn from記述(記述: &選択肢の欄の記述) -> Self {
        let 選択肢の欄の記述 { 既定値, 選べる名前list } = 記述;
        Self {
            既定値: 既定値.clone(),
            選べる名前list: 選べる名前list.clone(),
        }
    }

    // @explain ファイルから読んだ形を、選択肢の欄の記述の作り方を通して選択肢の欄の記述にする。
    pub(crate) fn try_into記述(self) -> Result<選択肢の欄の記述, 選択肢の欄の記述の生成Error> {
        let Self { 既定値, 選べる名前list } = self;
        選択肢の欄の記述::try_from既定値と選べる名前list(既定値, 選べる名前list)
    }
}
