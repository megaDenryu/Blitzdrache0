//! 混合連立方程式の対称行列の固有値 λ(単精度。試験と計器の専用)。単精度の解の内訳は、固有の向きごとの固有値・
//! 最大の固有値 λ_max・偽の固有値の下限の3つをこの型で持つ。3つとも同じ行列の固有値の尺度に載るため、同じ型で比べてよい。
//! 固有値どうしの比は無次元の相対値であり、生の数で返す。右辺の射影を固有値で割った値は、その向きだけを解いたときの
//! 乗数の増分である(`固有の向きへの右辺の射影`の側が割り算を持つ)。
//! 生の数から作るのは、固有分解が求めた値を内訳へ写す境界だけである。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断13: 静止摩擦は錨からの接線変位を零へ戻す位置拘束であり、クーロン円錐の内側でだけ効く」

#![cfg(test)]

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Div, Mul};

/// 混合連立方程式の対称行列の固有値。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub(in crate::contact) struct 連立方程式の固有値(f32);

impl 連立方程式の固有値 {
    /// 固有分解が求めた固有値を包む。
    pub(in crate::contact) fn 分解の値から生成する(値: f32) -> Self {
        Self(値)
    }

    /// 零より大きいか。正でない向きは解かれず、相対値の分母にもならない。
    pub(in crate::contact) fn 正か(&self) -> bool {
        self.0 > 0.0
    }

    /// 零以下か。
    pub(in crate::contact) fn 正でないか(&self) -> bool {
        self.0 <= 0.0
    }

    /// 全順序で比べる。非数を含んでも順序が決まるため、最大や最小の向きを選ぶときに使う。
    pub(in crate::contact) fn 全順序で比べる(&self, 相手: &Self) -> Ordering {
        self.0.total_cmp(&相手.0)
    }

    /// 生の数。倍精度の参照計算と並べる表や、倍精度で割る計器の境界だけが読む。
    pub(in crate::contact) fn 値(&self) -> f32 {
        self.0
    }
}

/// 固有値どうしの比。無次元の相対値である。
impl Div for 連立方程式の固有値 {
    type Output = f32;

    fn div(self, 分母: Self) -> f32 {
        self.0 / 分母.0
    }
}

/// 固有値に無次元の倍率を掛けた固有値。
impl Mul<f32> for 連立方程式の固有値 {
    type Output = Self;

    fn mul(self, 倍率: f32) -> Self {
        Self(self.0 * 倍率)
    }
}

/// 固有値の並びを最大で割って綴る計器の境界。単精度と倍精度の固有値を同じ道具で読むため、倍精度の生の数へ広げる。
impl From<連立方程式の固有値> for f64 {
    fn from(固有値: 連立方程式の固有値) -> f64 {
        f64::from(固有値.0)
    }
}

/// 計器が報告の行へ書き出す形。生の数の書式をそのまま使う。
impl fmt::LowerExp for 連立方程式の固有値 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerExp::fmt(&self.0, f)
    }
}
