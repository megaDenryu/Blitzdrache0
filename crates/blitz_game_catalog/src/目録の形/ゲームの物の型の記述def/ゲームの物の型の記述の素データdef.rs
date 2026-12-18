//! @explain @purpose @contract ゲームの物の型の記述の素データ: 目録のファイルに書く、ゲームの物の型の記述の形。書き出すときはゲームの物の型の記述を分解して受け取るため、記述にフィールドを足すと、ここで変換漏れがコンパイルエラーになる。
//! 読み込むときは、ゲームの物の型の記述の生成処理を通して、欄の名前と旧名が重ならないことを改めて検査する。
//! 注意: この形を変えたら、目録の開発バージョンを上げる。

use serde::{Deserialize, Serialize};

use super::ゲームの物の型の記述;
use crate::{ゲームの物のtraitの不変の識別子, ゲームの物の型の不変の識別子, ゲームの物の型の欄, 型とコンポーネントの記述の生成Error, 型の名前};

// @proof ゲームの物の型の記述の素データとは、目録のファイルに書く、ゲームの物の型1つの不変の識別子と名前と欄の列の形のことである。
#[derive(Serialize, Deserialize)]
pub(crate) struct ゲームの物の型の記述の素データ {
    識別子: ゲームの物の型の不変の識別子,
    名前: 型の名前,
    欄list: Vec<ゲームの物の型の欄>,
    実装するtraitの識別子list: Vec<ゲームの物のtraitの不変の識別子>,
}

impl ゲームの物の型の記述の素データ {
    // @explain ゲームの物の型の記述から、ファイルに書く形を作る。
    pub(crate) fn from記述(記述: &ゲームの物の型の記述) -> Self {
        let ゲームの物の型の記述 {
            識別子,
            名前,
            欄list,
            実装するtraitの識別子list,
        } = 記述;
        Self {
            識別子: 識別子.clone(),
            名前: 名前.clone(),
            欄list: 欄list.clone(),
            実装するtraitの識別子list: 実装するtraitの識別子list.clone(),
        }
    }

    // @explain ファイルから読んだ形を、ゲームの物の型の記述の生成処理を通してゲームの物の型の記述にする。
    pub(crate) fn try_into記述(self) -> Result<ゲームの物の型の記述, 型とコンポーネントの記述の生成Error> {
        let Self {
            識別子,
            名前,
            欄list,
            実装するtraitの識別子list,
        } = self;
        ゲームの物の型の記述::try_from識別子と名前と欄list(識別子, 名前, 欄list, 実装するtraitの識別子list)
    }
}
