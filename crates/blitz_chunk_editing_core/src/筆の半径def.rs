//! 筆が押し当てた場所から高さを変える範囲の半径。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::筆の半径を変える向き;

/// 筆の半径とは、筆が押し当てた場所から高さを変える範囲の半径のことであり、正の有限値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 筆の半径(メートル);

impl M不変Data for 筆の半径 {}
impl MValueObject for 筆の半径 {}

impl 筆の半径 {
    /// 長さが正の有限値であることを確かめて筆の半径を作る。
    pub fn try_new(長さ: メートル) -> Result<Self, 筆の半径の生成Error> {
        if !長さ.値().is_finite() || 長さ.値() <= 0.0 {
            return Err(筆の半径の生成Error::正の有限値でない { 長さ });
        }
        Ok(Self(長さ))
    }

    /// 半径の長さ。
    pub fn 長さ(&self) -> メートル {
        self.0
    }

    /// 今の長さを、刻みだけ向きへ変えた長さ。正の有限値になるとは限らないため、筆の半径でなく長さで返す(呼び出し側がつまみの範囲へ収める)。
    pub fn 刻んだ長さ(&self, 刻み: メートル, 向き: 筆の半径を変える向き) -> メートル {
        match 向き {
            筆の半径を変える向き::小さくする => self.0 - 刻み,
            筆の半径を変える向き::大きくする => self.0 + 刻み,
        }
    }
}

/// 筆の半径の失敗とは、渡した長さが筆の半径として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 筆の半径の生成Error {
    /// 半径が0以下か有限でない。
    #[error("筆の半径{長さ:?}が正の有限値でない")]
    正の有限値でない {
        /// 渡した長さ。
        長さ: メートル,
    },
}

impl M不変Data for 筆の半径の生成Error {}
impl MValueObject for 筆の半径の生成Error {}
