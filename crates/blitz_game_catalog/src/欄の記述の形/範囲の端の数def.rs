//! 範囲の端の数: derive の属性に書いた、欄の範囲の下限か上限の数。整数で書いたか、小数で書いたかを分けて持つ。
//! 属性を読む手続きマクロは欄の型を知らないので、どの種類の欄へ置くかは `欄の値の記述` が決める。長さはメートル、角度はラジアン、番号は0以上の整数として読む。

use blitz_design::{MValueObject, M不変Data};

use crate::{コンポーネントの欄の番号, コンポーネントの欄の角度, コンポーネントの欄の長さ, 欄の値の記述の置き換えError};

/// 範囲の端の数とは、derive の属性に書いた範囲の下限か上限の数のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 範囲の端の数 {
    /// 整数で書いた数。
    整数(i32),
    /// 小数で書いた数。
    実数(f64),
}

impl M不変Data for 範囲の端の数 {}
impl MValueObject for 範囲の端の数 {}

impl 範囲の端の数 {
    // 長さの欄の範囲の端として読む。単位はメートル。
    pub(crate) fn try_intoコンポーネントの欄の長さ(self) -> Result<コンポーネントの欄の長さ, 欄の値の記述の置き換えError> {
        コンポーネントの欄の長さ::try_fromメートル(self.into実数()).map_err(欄の値の記述の置き換えError::範囲の端が有限でない)
    }

    // 角度の欄の範囲の端として読む。単位はラジアン。
    pub(crate) fn try_intoコンポーネントの欄の角度(self) -> Result<コンポーネントの欄の角度, 欄の値の記述の置き換えError> {
        コンポーネントの欄の角度::try_fromラジアン(self.into実数()).map_err(欄の値の記述の置き換えError::範囲の端が有限でない)
    }

    // 番号の欄の範囲の端として読む。0以上の整数だけを受ける。
    pub(crate) fn try_intoコンポーネントの欄の番号(self) -> Result<コンポーネントの欄の番号, 欄の値の記述の置き換えError> {
        match self {
            Self::整数(整数) => u32::try_from(整数).map(コンポーネントの欄の番号::from番号).map_err(|_| 欄の値の記述の置き換えError::番号の範囲の端が負である(整数)),
            Self::実数(実数) => Err(欄の値の記述の置き換えError::番号の範囲の端が整数でない(実数)),
        }
    }

    // 書いた数を倍精度の数として読む。
    fn into実数(self) -> f64 {
        match self {
            Self::整数(整数) => f64::from(整数),
            Self::実数(実数) => 実数,
        }
    }
}
