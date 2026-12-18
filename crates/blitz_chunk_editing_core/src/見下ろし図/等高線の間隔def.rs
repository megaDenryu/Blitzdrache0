//! @explain 高さ場から等高線を導くときの、隣り合う等高線の高さの差。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// @explain @contract 等高線の間隔とは、高さ場から等高線を導くときに、この長さの整数倍の高さごとに等高線を引く長さのことであり、正の有限値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 等高線の間隔(メートル);

impl M不変Data for 等高線の間隔 {}
impl MValueObject for 等高線の間隔 {}

impl 等高線の間隔 {
    /// @explain 長さが正の有限値であることを確かめて等高線の間隔を作る。
    pub fn try_new(長さ: メートル) -> Result<Self, 等高線の間隔の生成Error> {
        if !長さ.値().is_finite() || 長さ.値() <= 0.0 {
            return Err(等高線の間隔の生成Error::正の有限値でない { 長さ });
        }
        Ok(Self(長さ))
    }

    pub fn 長さ(&self) -> メートル {
        self.0
    }
}

/// @explain @purpose 等高線の間隔の失敗とは、渡した長さが等高線の間隔として使えない理由のことである。お知らせ欄へ出す「導く間隔が正でない」の文はこの失敗から作る。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 等高線の間隔の生成Error {
    /// @explain 間隔が0以下か有限でない。
    #[error("等高線を導く間隔{長さ:?}が正の有限値でない")]
    正の有限値でない {
        長さ: メートル,
    },
}

impl M不変Data for 等高線の間隔の生成Error {}
impl MValueObject for 等高線の間隔の生成Error {}
