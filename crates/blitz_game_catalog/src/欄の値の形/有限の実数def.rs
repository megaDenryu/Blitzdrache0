//! 有限の実数: コンポーネントの欄の長さとコンポーネントの欄の角度の中身にする、非数でも無限でもない倍精度の数。有限であることを、この型の1か所で守る。
//! ファイルから読むときも、同じ作り方を通す(serde の try_from)。
//! 注意: この型の形を変えたら、プレハブの開発バージョンと目録の開発バージョンの両方を上げる(契約B4)。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::有限の実数の生成Error;

// 有限の実数とは、非数でも無限でもない倍精度の数のことである。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "f64")]
pub(crate) struct 有限の実数(f64);

impl M不変Data for 有限の実数 {}
impl MValueObject for 有限の実数 {}

impl 有限の実数 {
    // 倍精度の数から作る。非数か無限なら拒む。
    pub(crate) fn try_from実数(実数: f64) -> Result<Self, 有限の実数の生成Error> {
        if !実数.is_finite() {
            return Err(有限の実数の生成Error::from有限でない実数(実数));
        }
        Ok(Self(実数))
    }

    // 中身の数。
    pub(crate) fn 値(&self) -> f64 {
        self.0
    }
}

impl TryFrom<f64> for 有限の実数 {
    type Error = 有限の実数の生成Error;

    fn try_from(実数: f64) -> Result<Self, Self::Error> {
        Self::try_from実数(実数)
    }
}
