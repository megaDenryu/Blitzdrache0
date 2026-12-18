//! @explain 盛る押し当てで中心の格子点へ足す高さ。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// @explain @contract 一回に盛る高さとは、盛る押し当てで中心の格子点へ足す高さのことであり、0以上の有限値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 一回に盛る高さ {
    高さ: メートル,
}

impl M不変Data for 一回に盛る高さ {}
impl MValueObject for 一回に盛る高さ {}

impl 一回に盛る高さ {
    /// @contract 高さが0以上の有限値であることを検査して作る。
    pub fn try_new(高さ: メートル) -> Result<Self, 一回に盛る高さの生成Error> {
        if !高さ.値().is_finite() {
            return Err(一回に盛る高さの生成Error::有限値でない { 高さ });
        }
        if 高さ.値() < 0.0 {
            return Err(一回に盛る高さの生成Error::負の高さである { 高さ });
        }
        Ok(Self { 高さ })
    }

    pub fn 高さ(&self) -> メートル {
        self.高さ
    }
}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 一回に盛る高さの生成Error {
    #[error("一回に盛る高さ{高さ:?}が負である")]
    負の高さである {
        高さ: メートル,
    },
    #[error("一回に盛る高さ{高さ:?}が有限値でない")]
    有限値でない {
        高さ: メートル,
    },
}

impl M不変Data for 一回に盛る高さの生成Error {}
impl MValueObject for 一回に盛る高さの生成Error {}
