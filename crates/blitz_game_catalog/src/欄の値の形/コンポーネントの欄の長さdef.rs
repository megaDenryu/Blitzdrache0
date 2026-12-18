//! @explain @coupled コンポーネントの欄の長さ: 欄の値のうち長さの値。単位はメートルであり、有限の数値だけを持つ。UIの欄で表示用の単位へ変換するのは層5の役割である。
//! 注意: この型の形を変えたら、プレハブの開発バージョンと目録の開発バージョンの両方を上げる(契約B4)。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use super::有限の実数def::有限の実数;
use crate::{有限の実数の生成Error, 範囲の端と比べる数};

/// @explain コンポーネントの欄の長さとは、欄の値のうち、メートルで測った有限の長さのことである。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct コンポーネントの欄の長さ(有限の実数);

impl M不変Data for コンポーネントの欄の長さ {}
impl MValueObject for コンポーネントの欄の長さ {}

impl コンポーネントの欄の長さ {
    /// @explain メートルの数値から作る。非数(NaN)か無限大ならエラーを返す。
    pub fn try_fromメートル(メートル: f64) -> Result<Self, 有限の実数の生成Error> {
        有限の実数::try_from実数(メートル).map(Self)
    }

    pub fn メートル(&self) -> f64 {
        self.0.値()
    }
}

// @explain @purpose 範囲の端とは、単精度の丸め誤差の範囲内の差を同じ長さとみなして比べる。ゲームの欄の型が単精度で持つ既定値を、属性に書いた端と同じ数として通すためである。
impl 範囲の端と比べる数 for コンポーネントの欄の長さ {
    fn 下限以上か(self, 下限: Self) -> bool {
        self.0.単精度の丸め誤差を許して以上か(下限.0)
    }

    fn 上限以下か(self, 上限: Self) -> bool {
        self.0.単精度の丸め誤差を許して以下か(上限.0)
    }
}
