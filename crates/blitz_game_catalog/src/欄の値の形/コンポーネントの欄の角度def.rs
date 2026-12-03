//! コンポーネントの欄の角度: 欄の値のうち角度の値。単位はラジアンであり、有限の数だけを持つ。欄で度へ直して見せるのは層5である(契約B1)。
//! 注意: この型の形を変えたら、プレハブの開発バージョンと目録の開発バージョンの両方を上げる(契約B4)。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use super::有限の実数def::有限の実数;
use crate::{有限の実数の生成Error, 範囲の端と比べる数};

/// コンポーネントの欄の角度とは、欄の値のうち、ラジアンで測った有限の角度のことである。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct コンポーネントの欄の角度(有限の実数);

impl M不変Data for コンポーネントの欄の角度 {}
impl MValueObject for コンポーネントの欄の角度 {}

impl コンポーネントの欄の角度 {
    /// ラジアンの数から作る。非数か無限なら拒む。
    pub fn try_fromラジアン(ラジアン: f64) -> Result<Self, 有限の実数の生成Error> {
        有限の実数::try_from実数(ラジアン).map(Self)
    }

    /// 角度をラジアンで測った数。
    pub fn ラジアン(&self) -> f64 {
        self.0.値()
    }
}

// 範囲の端とは、単精度の丸めの幅の差を同じ角度とみなして比べる。ゲームの欄の型が単精度で持つ既定値を、属性に書いた端と同じ数として通すためである。
impl 範囲の端と比べる数 for コンポーネントの欄の角度 {
    fn 下限以上か(self, 下限: Self) -> bool {
        self.0.単精度の丸めの幅で以上か(下限.0)
    }

    fn 上限以下か(self, 上限: Self) -> bool {
        self.0.単精度の丸めの幅で以下か(上限.0)
    }
}
