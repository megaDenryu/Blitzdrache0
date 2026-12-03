//! コンポーネントの欄の長さ: 欄の値のうち長さの値。単位はメートルであり、有限の数だけを持つ。欄で見せる単位へ直すのは層5である。
//! 注意: この型の形を変えたら、プレハブの開発バージョンと目録の開発バージョンの両方を上げる(契約B4)。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use super::有限の実数def::有限の実数;
use crate::有限の実数の生成Error;

/// コンポーネントの欄の長さとは、欄の値のうち、メートルで測った有限の長さのことである。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct コンポーネントの欄の長さ(有限の実数);

impl M不変Data for コンポーネントの欄の長さ {}
impl MValueObject for コンポーネントの欄の長さ {}

impl コンポーネントの欄の長さ {
    /// メートルの数から作る。非数か無限なら拒む。
    pub fn try_fromメートル(メートル: f64) -> Result<Self, 有限の実数の生成Error> {
        有限の実数::try_from実数(メートル).map(Self)
    }

    /// 長さをメートルで測った数。
    pub fn メートル(&self) -> f64 {
        self.0.値()
    }
}
