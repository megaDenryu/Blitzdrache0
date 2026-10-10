//! 削る量の符号と有限性を生成で検査する。
use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// 一回に削る高さとは、削る押し当てが中心で引く、0以上の有限の高さである。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct 一回に削る高さ(メートル);
impl M不変Data for 一回に削る高さ {}
impl MValueObject for 一回に削る高さ {}
impl 一回に削る高さ {
    /// 量が0以上の有限値であることを確かめる。
    pub fn try_new(高さ: メートル) -> Result<Self, 一回に削る高さの生成Error> {
        if !高さ.値().is_finite() || 高さ.値() < 0.0 {
            return Err(一回に削る高さの生成Error::負か有限値でない { 高さ });
        }
        Ok(Self(高さ))
    }
    /// 中心で引く高さ。
    pub fn 高さ(&self) -> メートル {
        self.0
    }
}
/// 一回に削る高さの失敗とは、渡した量が負か有限でない理由である。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 一回に削る高さの生成Error {
    /// 量が負か有限でない。
    #[error("一回に削る高さ{高さ:?}が負か有限値でない")]
    負か有限値でない {
        /// 渡した高さ。
        高さ: メートル,
    },
}
impl M不変Data for 一回に削る高さの生成Error {}
impl MValueObject for 一回に削る高さの生成Error {}
