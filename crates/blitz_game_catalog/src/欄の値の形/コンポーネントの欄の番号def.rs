//! @explain @coupled コンポーネントの欄の番号: 欄の値のうち、0から始まる番号の値。
//! 注意: この型の形を変えたら、プレハブの開発バージョンと目録の開発バージョンの両方を上げる(契約B4)。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::範囲の端と比べる数;

/// @explain コンポーネントの欄の番号とは、欄の値のうち、0から始まる番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct コンポーネントの欄の番号(u32);

impl M不変Data for コンポーネントの欄の番号 {}
impl MValueObject for コンポーネントの欄の番号 {}

impl コンポーネントの欄の番号 {
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(&self) -> u32 {
        self.0
    }
}

// @explain 番号は整数なので、範囲の端とそのまま比べる。
impl 範囲の端と比べる数 for コンポーネントの欄の番号 {
    fn 下限以上か(self, 下限: Self) -> bool {
        self >= 下限
    }

    fn 上限以下か(self, 上限: Self) -> bool {
        self <= 上限
    }
}
