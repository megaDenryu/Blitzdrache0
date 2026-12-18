//! @contract @explain 問い合わせ件数: 1刻みの中で世界の形を尋ねる口へ渡した問いの数。性能予算(1刻み最大7件)と突き合わせる計器の値である。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct 問い合わせ件数(u32);

impl M不変Data for 問い合わせ件数 {}
impl MValueObject for 問い合わせ件数 {}

impl 問い合わせ件数 {
    pub fn zero() -> Self {
        Self(0)
    }

    #[must_use]
    pub fn calc一件数えた件数(self) -> Self {
        Self(self.0.saturating_add(1))
    }

    pub fn 値(self) -> u32 {
        self.0
    }
}
