//! 建物のベイの数: 建物の外形定義が持つ、横と奥に並ぶベイの数と、積んだ階の数。棚の置ける建物のボタンの説明(「表示名(横×奥ベイ・階階)を置く」)に出す。
//! 3つとも同じ整数であるため、位置の引数で作らず、1ベイ四方の1階から名前の付いたメソッドで1つずつ置き換えて作る。

use blitz_design::{MValueObject, M不変Data};

/// 建物のベイの数とは、横に並ぶベイの数と、奥に並ぶベイの数と、階の数の組のことである。どれも1以上である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 建物のベイの数 {
    横: u8,
    奥: u8,
    階: u8,
}

impl M不変Data for 建物のベイの数 {}
impl MValueObject for 建物のベイの数 {}

impl 建物のベイの数 {
    /// 横1・奥1・1階のベイの数。
    pub const fn 一ベイ四方の一階() -> Self {
        Self { 横: 1, 奥: 1, 階: 1 }
    }

    // 階の数を置き換えた値。表の行を組むときだけ使う。前提: 階は1以上である。
    pub(crate) const fn 階を置き換えた値(self, 階: u8) -> Self {
        Self { 階, ..self }
    }

    /// 横に並ぶベイの数。
    pub fn 横(&self) -> u8 {
        self.横
    }

    /// 奥に並ぶベイの数。
    pub fn 奥(&self) -> u8 {
        self.奥
    }

    /// 階の数。
    pub fn 階(&self) -> u8 {
        self.階
    }
}
