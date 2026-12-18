//! @contract @explain @coupled 有限の実数: コンポーネントの欄の長さとコンポーネントの欄の角度の中身にする、非数(NaN)でも無限大でもない倍精度の実数。有限であることを、この型の1か所で守る。
//! ファイルから読み込むときも同じ確認付きの生成手順を通す(serde の try_from)。
//! 注意: この型の形を変えたら、プレハブの開発バージョンと目録の開発バージョンの両方を上げる(契約B4)。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::有限の実数の生成Error;

// @explain 有限の実数とは、非数(NaN)でも無限大でもない倍精度の実数のことである。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "f64")]
pub(crate) struct 有限の実数(f64);

impl M不変Data for 有限の実数 {}
impl MValueObject for 有限の実数 {}

impl 有限の実数 {
    // @explain 倍精度の実数から作る。非数(NaN)か無限大ならエラーを返す。
    pub(crate) fn try_from実数(実数: f64) -> Result<Self, 有限の実数の生成Error> {
        if !実数.is_finite() {
            return Err(有限の実数の生成Error::from有限でない実数(実数));
        }
        Ok(Self(実数))
    }

    // @explain 中身の数。
    pub(crate) fn 値(&self) -> f64 {
        self.0
    }

    // @explain 相手以上か。相手より小さくても、差が単精度の丸め誤差の範囲内なら同じ数とみなして真を返す。範囲の端との比べ方である(`範囲の端と比べる数`)。
    pub(crate) fn 単精度の丸め誤差を許して以上か(self, 相手: Self) -> bool {
        self.0 >= 相手.0 || self.単精度の丸め誤差の範囲内で同じか(相手)
    }

    // @explain 相手以下か。相手より大きくても、差が単精度の丸め誤差の範囲内なら同じ数とみなして真を返す。
    pub(crate) fn 単精度の丸め誤差を許して以下か(self, 相手: Self) -> bool {
        self.0 <= 相手.0 || self.単精度の丸め誤差の範囲内で同じか(相手)
    }

    // @proof @explain 差が、大きいほうの数の大きさに単精度の機械イプシロン(f32::EPSILON)の2倍を掛けた幅以内か。10進の数を単精度へ丸める差は機械イプシロンの半分以内であり、単精度で度からラジアンへ変えた差を足しても2倍に収まる。
    fn 単精度の丸め誤差の範囲内で同じか(self, 相手: Self) -> bool {
        (self.0 - 相手.0).abs() <= 2.0 * f64::from(f32::EPSILON) * self.0.abs().max(相手.0.abs())
    }
}

impl TryFrom<f64> for 有限の実数 {
    type Error = 有限の実数の生成Error;

    fn try_from(実数: f64) -> Result<Self, Self::Error> {
        Self::try_from実数(実数)
    }
}
