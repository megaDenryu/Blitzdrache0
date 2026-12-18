//! @explain 元の形の項目と今の値: 元の形の層の欄に並べる項目1つと、その今の値の組。

use std::borrow::Cow;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;

use crate::{元の形の項目, 元の形の項目の値};

/// @proof @explain 元の形の項目と今の値とは、元の形の層の欄に並べる項目1つと、その項目の今の値(長さか分割数)の組のことである。値の種類は、今の値の選択肢で分かる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 元の形の項目と今の値 {
    項目: 元の形の項目,
    今の値: 元の形の項目の値,
}

impl M不変Data for 元の形の項目と今の値 {}
impl MValueObject for 元の形の項目と今の値 {}

impl 元の形の項目と今の値 {
    // @coupled @explain 項目と今の値から作る。形ごとの寸法が、自分の項目の列を作るときに使う。
    pub(crate) fn from項目と今の値(項目: 元の形の項目, 今の値: 元の形の項目の値) -> Self {
        Self { 項目, 今の値 }
    }

    pub fn 項目(&self) -> 元の形の項目 {
        self.項目
    }

    pub fn 名前(&self) -> Cow<'static, str> {
        self.項目.名前()
    }

    /// @explain 項目の名前に軸の字を添えるときの軸。
    pub fn 軸(&self) -> Option<座標軸> {
        self.項目.軸()
    }

    pub fn 今の値(&self) -> 元の形の項目の値 {
        self.今の値
    }
}
