//! @explain @coupled 高さ場の格子の寸法。格子はチャンクの中心を原点にした正方形を、東と南へ同じ数の格子点で区切る(ブラウザ版の `高さ場.ts` と同じ取り方)。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// @proof @contract 高さ場の格子の寸法とは、高さ場の1辺あたりの格子点の数と、チャンクの1辺の長さの組のことである。格子点の数は2以上、1辺の長さは正の有限値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 高さ場の格子の寸法 {
    一辺の格子点の数: u16,
    一辺の長さ: メートル,
}

impl M不変Data for 高さ場の格子の寸法 {}
impl MValueObject for 高さ場の格子の寸法 {}

impl 高さ場の格子の寸法 {
    /// @contract @explain 格子点の数が2以上で、1辺の長さが正の有限値であることを検査して寸法を作る。
    pub fn try_new(一辺の格子点の数: u16, 一辺の長さ: メートル) -> Result<Self, 高さ場の格子の寸法の生成Error> {
        if 一辺の格子点の数 < 2 {
            return Err(高さ場の格子の寸法の生成Error::格子点が2つ未満 { 一辺の格子点の数 });
        }
        if !一辺の長さ.値().is_finite() || 一辺の長さ.値() <= 0.0 {
            return Err(高さ場の格子の寸法の生成Error::一辺の長さが正の有限値でない { 一辺の長さ });
        }
        Ok(Self { 一辺の格子点の数, 一辺の長さ })
    }

    pub fn 一辺の格子点の数(&self) -> u16 {
        self.一辺の格子点の数
    }

    pub fn 一辺の長さ(&self) -> メートル {
        self.一辺の長さ
    }

    pub fn 格子点の総数(&self) -> usize {
        usize::from(self.一辺の格子点の数) * usize::from(self.一辺の格子点の数)
    }

    // @explain @coupled 隣り合う格子点の間隔を倍精度で求める。ブラシの計算はブラウザ版と同じく倍精度で行う。
    pub(crate) fn 倍精度の格子間隔(&self) -> f64 {
        f64::from(self.一辺の長さ.値()) / (f64::from(self.一辺の格子点の数) - 1.0)
    }

    // @explain チャンクの中心を原点にした、格子の端の座標(1辺の長さの半分)を倍精度で求める。
    pub(crate) fn 倍精度の一辺の半分の長さ(&self) -> f64 {
        f64::from(self.一辺の長さ.値()) / 2.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 高さ場の格子の寸法の生成Error {
    /// @purpose @contract 格子点が1辺に2つ未満では、格子間隔が決まらない。
    #[error("1辺の格子点の数{一辺の格子点の数}が2未満である")]
    格子点が2つ未満 {
        一辺の格子点の数: u16,
    },
    #[error("1辺の長さ{一辺の長さ:?}が正の有限値でない")]
    一辺の長さが正の有限値でない {
        一辺の長さ: メートル,
    },
}

impl M不変Data for 高さ場の格子の寸法の生成Error {}
impl MValueObject for 高さ場の格子の寸法の生成Error {}
