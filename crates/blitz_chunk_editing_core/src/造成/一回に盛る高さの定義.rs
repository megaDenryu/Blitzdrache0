//! 盛る押し当てで中心の格子点へ足す高さ。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// 一回に盛る高さとは、盛る押し当てで中心の格子点へ足す高さのことであり、0以上の有限値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 一回に盛る高さ {
    高さ: メートル,
}

impl M不変Data for 一回に盛る高さ {}
impl MValueObject for 一回に盛る高さ {}

impl 一回に盛る高さ {
    /// 高さが0以上の有限値であることを確かめて作る。
    pub fn try_new(高さ: メートル) -> Result<Self, 一回に盛る高さの生成Error> {
        if !高さ.値().is_finite() {
            return Err(一回に盛る高さの生成Error::有限値でない { 高さ });
        }
        if 高さ.値() < 0.0 {
            return Err(一回に盛る高さの生成Error::負の高さである { 高さ });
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
pub enum 一回に盛る高さの生成Error {
    /// 盛る高さが負である。
    #[error("一回に盛る高さ{高さ:?}が負である")]
    負の高さである {
        /// 渡した高さ。
        高さ: メートル,
    },
    /// 盛る高さが有限でない。
    #[error("一回に盛る高さ{高さ:?}が有限値でない")]
    有限値でない {
        /// 渡した高さ。
        高さ: メートル,
    },
}

impl M不変Data for 一回に盛る高さの生成Error {}
impl MValueObject for 一回に盛る高さの生成Error {}
