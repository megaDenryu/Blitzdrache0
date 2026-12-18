//! @explain @purpose @coupled コンポーネントの欄の値: ゲームのコンポーネントの欄1つが持つ値。プレハブの値と目録の既定値が同じ型を使う(契約B1)。
//! 保存の形では、選択肢の名前(長さ・角度など)を鍵に持つ JSON になるので、目録が無くても種類が分かる(契約B4)。
//! 注意: この型の形を変えたら、プレハブの開発バージョンと目録の開発バージョンの両方を上げる(契約B4)。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{コンポーネントの欄の値Kind, コンポーネントの欄の番号, コンポーネントの欄の角度, コンポーネントの欄の長さ, 選択肢の名前};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum コンポーネントの欄の値 {
    長さ(コンポーネントの欄の長さ),
    角度(コンポーネントの欄の角度),
    /// @explain 0から始まる番号。
    番号(コンポーネントの欄の番号),
    選択肢(選択肢の名前),
    文(String),
}

impl M不変Data for コンポーネントの欄の値 {}
impl MValueObject for コンポーネントの欄の値 {}

impl コンポーネントの欄の値 {
    pub fn 種類(&self) -> コンポーネントの欄の値Kind {
        match self {
            Self::長さ(_) => コンポーネントの欄の値Kind::長さ,
            Self::角度(_) => コンポーネントの欄の値Kind::角度,
            Self::番号(_) => コンポーネントの欄の値Kind::番号,
            Self::選択肢(_) => コンポーネントの欄の値Kind::選択肢,
            Self::文(_) => コンポーネントの欄の値Kind::文,
        }
    }
}
