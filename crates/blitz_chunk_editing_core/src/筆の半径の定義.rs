//! 筆が押し当てた場所から高さを変える範囲の半径。

use blitz_design::{M不変データ, M値オブジェクト};
use blitz_math::メートル;

/// 筆の半径とは、筆が押し当てた場所から高さを変える範囲の半径のことであり、正の有限値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 筆の半径(メートル);

impl M不変データ for 筆の半径 {}
impl M値オブジェクト for 筆の半径 {}

impl 筆の半径 {
    /// 長さが正の有限値であることを確かめて筆の半径を作る。
    pub fn 生成する(長さ: メートル) -> Result<Self, 筆の半径の失敗> {
        if !長さ.値().is_finite() || 長さ.値() <= 0.0 {
            return Err(筆の半径の失敗::正の有限値でない { 長さ });
        }
        Ok(Self(長さ))
    }

    /// 半径の長さ。
    pub fn 長さ(&self) -> メートル {
        self.0
    }
}

/// 筆の半径の失敗とは、渡した長さが筆の半径として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 筆の半径の失敗 {
    /// 半径が0以下か有限でない。
    #[error("筆の半径{長さ:?}が正の有限値でない")]
    正の有限値でない {
        /// 渡した長さ。
        長さ: メートル,
    },
}

impl M不変データ for 筆の半径の失敗 {}
impl M値オブジェクト for 筆の半径の失敗 {}
