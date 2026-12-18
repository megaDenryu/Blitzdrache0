//! @explain @contract 距離拘束のラグランジュ乗数。1つの拘束が一刻みの反復の間に累積する補正の総量であり、単位はキログラム・メートルである。
//! 逆質量(毎キログラム)を掛けると長さ(メートル)になり、それが自由度へ加える補正の長さである。
//! 寿命は呼び出し側が持つ。物理刻みの開始時に`零()`から始め、反復ごとに更新後の値を次の反復へ渡す(判断5)。

use std::fmt;
use std::ops::{Add, Mul, Sub};

use blitz_math::{キログラムメートル, メートル, 符号付き逆キログラム, 逆キログラム};

use super::倍率def::倍率;

/// @explain キログラム・メートル単位のラグランジュ乗数。符号は任意であり、伸びた距離拘束を縮める向きの補正で負になる。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct ラグランジュ乗数(f32);

impl ラグランジュ乗数 {
    /// @contract 物理刻みの開始時の値。
    pub fn 零() -> Self {
        Self(0.0)
    }

    /// @explain 長さを逆質量で割った量。反復の式のΔλ = (−C − α̃λ) ÷ (有効逆質量 + α̃)がこの形である。
    /// 前提: 逆質量は正である(有効逆質量が0の拘束は射影の前に退化として除かれる)。
    pub fn from長さと逆質量(長さ: メートル, 逆質量: 逆キログラム) -> Self {
        Self(長さ.値() / 逆質量.値())
    }

    /// @explain @contract 区間の中へ切り詰めた乗数。片側拘束(接触の非貫通・可動限界)が乗数の符号と1細分の補正の量を制限するときに使う。
    /// 前提: 下限は上限以下である(逆に渡すと下限を返す)。
    #[must_use]
    pub fn 区間へ収める(self, 下限: Self, 上限: Self) -> Self {
        if self < 下限 {
            return 下限;
        }
        if self > 上限 { 上限 } else { self }
    }

    /// @explain 零で下から抑えた乗数。片側拘束が1細分に詰めた長さを単調に数えるとき、負の増分をこの形で0として扱う。
    #[must_use]
    pub fn 正の部分(self) -> Self {
        if self.0 > 0.0 { self } else { Self(0.0) }
    }

    /// @explain 有限の無次元の倍率を掛けた乗数。同時に更新する方式が増分へ緩和係数を掛けるとき、摩擦が法線の乗数へ係数を掛けるときに使う。
    #[must_use]
    pub fn 倍率を掛ける(self, 倍率: 倍率) -> Self {
        Self(self.0 * 倍率.値())
    }

    /// @explain 3つの成分を持つ乗数のベクトルの大きさ √(x² + y² + z²)。接線の乗数がクーロン円錐の判定に読む(判断13)。
    /// 3つの入力は座標軸の成分として対等であるため、レシーバを持たない関連関数である。
    pub fn calc三成分の大きさ(x: Self, y: Self, z: Self) -> Self {
        Self((x.0 * x.0 + y.0 * y.0 + z.0 * z.0).sqrt())
    }

    /// @explain 姿勢自由度の逆慣性テンソルが腕と向きの外積に掛ける大きさ。単位はこの乗数そのもの(キログラムメートル)である。
    pub fn キログラムメートル(&self) -> キログラムメートル {
        キログラムメートル::new(self.0)
    }

    /// @explain 有効逆質量で割った長さとして既に求まっている実数を乗数として読む(単位はキログラム・メートル)。
    /// 接触点集合の法線の連立方程式は行列を型の内側へ閉じて単位の無い実数で解くため、その結果を型へ戻すメソッドがこれである。
    pub(crate) fn from有効逆質量で割った長さ(値: f32) -> Self {
        Self(値)
    }

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}

impl Add for ラグランジュ乗数 {
    type Output = Self;
    fn add(self, 右辺: Self) -> Self {
        Self(self.0 + 右辺.0)
    }
}

/// @purpose 計器が報告の行へ書き出す形。生の数の書式をそのまま使う。
impl fmt::LowerExp for ラグランジュ乗数 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerExp::fmt(&self.0, f)
    }
}

impl Sub for ラグランジュ乗数 {
    type Output = Self;
    fn sub(self, 右辺: Self) -> Self {
        Self(self.0 - 右辺.0)
    }
}

/// @explain 次元の合成: ラグランジュ乗数 × 逆質量 = 長さ。
impl Mul<逆キログラム> for ラグランジュ乗数 {
    type Output = メートル;
    fn mul(self, 逆質量: 逆キログラム) -> メートル {
        メートル::new(self.0 * 逆質量.値())
    }
}

/// @explain 次元の合成: ラグランジュ乗数 × 符号を持つ逆質量 = 長さ。接触点集合の連立方程式で、行の交差の寄与に他の行の
/// 増分を掛けた量がこれである(その増分がこの行の隔たりを動かす長さ)。
impl Mul<符号付き逆キログラム> for ラグランジュ乗数 {
    type Output = メートル;
    fn mul(self, 交差の寄与: 符号付き逆キログラム) -> メートル {
        メートル::new(self.0 * 交差の寄与.値())
    }
}
