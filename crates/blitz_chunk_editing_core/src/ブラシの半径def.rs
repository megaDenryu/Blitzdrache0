//! ブラシが押し当てた場所から高さを変える範囲の半径。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::ブラシの半径を変える向き;

/// ブラシの半径とは、ブラシが押し当てた場所から高さを変える範囲の半径のことであり、正の有限値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ブラシの半径(メートル);

impl M不変Data for ブラシの半径 {}
impl MValueObject for ブラシの半径 {}

impl ブラシの半径 {
    /// 長さが正の有限値であることを検査してブラシの半径を作る。
    pub fn try_new(長さ: メートル) -> Result<Self, ブラシの半径の生成Error> {
        if !長さ.値().is_finite() || 長さ.値() <= 0.0 {
            return Err(ブラシの半径の生成Error::正の有限値でない { 長さ });
        }
        Ok(Self(長さ))
    }

    /// 半径の長さ。
    pub fn 長さ(&self) -> メートル {
        self.0
    }

    /// 今の長さを、指定された向きへ刻みだけ変えた長さ。正の有限値になるとは限らないため、ブラシの半径でなく長さで返す(呼び出し側がつまみの範囲へ収める)。
    pub fn 刻んだ長さ(&self, 刻み: メートル, 向き: ブラシの半径を変える向き) -> メートル {
        match 向き {
            ブラシの半径を変える向き::小さくする => self.0 - 刻み,
            ブラシの半径を変える向き::大きくする => self.0 + 刻み,
        }
    }
}

/// ブラシの半径の生成Errorとは、渡した長さがブラシの半径として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum ブラシの半径の生成Error {
    /// 半径が0以下か有限でない。
    #[error("ブラシの半径{長さ:?}が正の有限値でない")]
    正の有限値でない {
        /// 渡した長さ。
        長さ: メートル,
    },
}

impl M不変Data for ブラシの半径の生成Error {}
impl MValueObject for ブラシの半径の生成Error {}
