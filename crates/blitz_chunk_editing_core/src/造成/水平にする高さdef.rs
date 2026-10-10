//! 目標高さの有限性を生成で検査する。
use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// 水平にする高さとは、水平にする押し当てが近づける、負値も許す有限の目標高さである。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct 水平にする高さ(メートル);
impl M不変Data for 水平にする高さ {}
impl MValueObject for 水平にする高さ {}
impl 水平にする高さ {
    /// 目標高さが有限値であることを確かめる。
    pub fn try_new(高さ: メートル) -> Result<Self, 水平にする高さの生成Error> {
        if !高さ.値().is_finite() {
            return Err(水平にする高さの生成Error::有限値でない { 高さ });
        }
        Ok(Self(高さ))
    }
    /// 近づける目標高さ。
    pub fn 高さ(&self) -> メートル {
        self.0
    }
}
/// 水平にする高さの失敗とは、渡した高さが有限でない理由である。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 水平にする高さの生成Error {
    /// 目標高さが有限でない。
    #[error("水平にする高さ{高さ:?}が有限値でない")]
    有限値でない {
        /// 渡した高さ。
        高さ: メートル,
    },
}
impl M不変Data for 水平にする高さの生成Error {}
impl MValueObject for 水平にする高さの生成Error {}
