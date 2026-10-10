//! 1つの粗マスに置いた高さと地表材質の層。どちらも置かないことができ、置かない方は生成のときにその粗マスの今の平均を使う。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use super::粗マスの位置def::粗マスの位置;
use crate::地表材質::地表材質の層;

/// 粗マスの塗りとは、1つの粗マスの位置と、そこに置いた高さ(置かないこともある)と層(置かないこともある)の組のことである。高さを置くなら有限である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 粗マスの塗り {
    位置: 粗マスの位置,
    高さ: Option<メートル>,
    層: Option<地表材質の層>,
}

impl M不変Data for 粗マスの塗り {}
impl MValueObject for 粗マスの塗り {}

impl 粗マスの塗り {
    /// 置いた高さが有限であることを確かめて粗マスの塗りを作る。高さも層も置かない塗りは、塗っていない粗マスと同じく今の平均を使う。
    pub fn try_new(位置: 粗マスの位置, 高さ: Option<メートル>, 層: Option<地表材質の層>) -> Result<Self, 粗マスの塗りの生成Error> {
        if let Some(高さ) = 高さ
            && !高さ.値().is_finite()
        {
            return Err(粗マスの塗りの生成Error::高さが有限でない { 高さ });
        }
        Ok(Self { 位置, 高さ, 層 })
    }

    /// 塗った粗マスの位置。
    pub fn 位置(&self) -> 粗マスの位置 {
        self.位置
    }

    /// 置いた高さ。置いていなければ無い。
    pub fn 高さ(&self) -> Option<メートル> {
        self.高さ
    }

    /// 置いた層。置いていなければ無い。
    pub fn 層(&self) -> Option<地表材質の層> {
        self.層
    }
}

/// 粗マスの塗りの失敗とは、渡した高さが粗マスの塗りとして使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 粗マスの塗りの生成Error {
    /// 置いた高さが有限でない。
    #[error("粗マスに置いた高さ{高さ:?}が有限でない")]
    高さが有限でない {
        /// 渡した高さ。
        高さ: メートル,
    },
}

impl M不変Data for 粗マスの塗りの生成Error {}
impl MValueObject for 粗マスの塗りの生成Error {}
