//! @explain 場所の名前: 人物の居場所を指す名前。

use blitz_design::{MValueObject, M不変Data};

use crate::{文字列の生成Error, 空でない文字列};

/// @proof 場所の名前とは、人物の居場所を指す、空でも空白だけでもない文字列のことである。座標ではない。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 場所の名前 {
    本体: 空でない文字列,
}

impl M不変Data for 場所の名前 {}
impl MValueObject for 場所の名前 {}

impl 場所の名前 {
    /// @explain 文字列から作る。空か空白だけなら断る。
    pub fn try_new(文字列: String) -> Result<Self, 文字列の生成Error> {
        Ok(Self {
            本体: 空でない文字列::try_new(文字列)?
        })
    }

    pub fn 文字列(&self) -> &str {
        self.本体.文字列()
    }
}
