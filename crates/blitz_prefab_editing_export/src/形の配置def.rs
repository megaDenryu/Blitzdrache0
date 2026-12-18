//! @proof 形の配置とは、出現の木を先行順にたどるときに根ごとに並べる、形1つの置き場所のことである。形の分類がこれを描き方に分ける。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変換};

use crate::形の鍵;

// @proof 形の配置とは、根に属する形1つの、形の鍵と、形のローカル空間から根の空間への変換(置き方)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 形の配置 {
    形: 形の鍵,
    置き方: 変換<ローカル, ローカル>,
}

impl M不変Data for 形の配置 {}
impl MValueObject for 形の配置 {}

impl 形の配置 {
    pub(crate) const fn from形と置き方(形: 形の鍵, 置き方: 変換<ローカル, ローカル>) -> Self {
        Self { 形, 置き方 }
    }

    // @explain 置いた形の鍵。
    pub(crate) fn 形(&self) -> 形の鍵 {
        self.形
    }

    // @explain 形のローカル空間から根の空間への変換。
    pub(crate) fn 置き方(&self) -> 変換<ローカル, ローカル> {
        self.置き方
    }
}
