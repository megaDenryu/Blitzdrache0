//! 盛る筆が1つの通過点で筆の中心の格子点へ足す高さ。

use blitz_design::{M不変データ, M値オブジェクト};
use blitz_math::メートル;

/// 一回に盛る高さとは、盛る筆が1つの通過点で筆の中心の格子点へ足す高さのことであり、有限値である。負なら削る。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 一回に盛る高さ {
    高さ: メートル,
}

impl M不変データ for 一回に盛る高さ {}
impl M値オブジェクト for 一回に盛る高さ {}

impl 一回に盛る高さ {
    /// 高さが有限値であることを確かめて作る。
    pub fn 生成する(高さ: メートル) -> Result<Self, 一回に盛る高さの失敗> {
        if !高さ.値().is_finite() {
            return Err(一回に盛る高さの失敗::有限値でない { 高さ });
        }
        Ok(Self { 高さ })
    }

    /// 盛る高さ。
    pub fn 高さ(&self) -> メートル {
        self.高さ
    }
}

/// 一回に盛る高さの失敗とは、渡した高さが一回に盛る高さとして使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 一回に盛る高さの失敗 {
    /// 盛る高さが有限でない。
    #[error("一回に盛る高さ{高さ:?}が有限値でない")]
    有限値でない {
        /// 渡した高さ。
        高さ: メートル,
    },
}

impl M不変データ for 一回に盛る高さの失敗 {}
impl M値オブジェクト for 一回に盛る高さの失敗 {}
