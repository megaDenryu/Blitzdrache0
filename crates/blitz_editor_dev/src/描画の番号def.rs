//! 描画の番号: 決まった回数を描く起動(画面の自動テストなど)が、予定された描画のうち何番目の描画かを表す、0から数えた番号。
//!
//! 番号と回数(`描く回数`・手順の表が要る描画の数など)は別の量であり、番号どうしの比較と、番号を回数だけ進めることだけが意味を持つ。生の数との取り違えを型で止めるため、番号を `u32` のまま渡さない。

use blitz_design::{MValueObject, M不変Data};

/// 描画の番号とは、決まった回数を描く起動が描く描画のうち、0から数えた何番目の描画かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 描画の番号 {
    番号: u32,
}

impl M不変Data for 描画の番号 {}
impl MValueObject for 描画の番号 {}

impl 描画の番号 {
    /// 最初の描画の番号。
    pub(crate) const 最初: Self = Self { 番号: 0 };

    /// 0から数えた番号から作る。定数の表を書くときと、外の値を読む境目で使う。
    pub(crate) const fn from番号(番号: u32) -> Self {
        Self { 番号 }
    }

    /// 次の描画の番号。
    pub(crate) const fn 次(self) -> Self {
        Self { 番号: self.番号 + 1 }
    }

    /// 指定した描画の数だけ先の描画の番号。
    pub(crate) const fn 描画の数だけ先の番号(self, 描画の数: u32) -> Self {
        Self { 番号: self.番号 + 描画の数 }
    }

    /// この番号の描画を含めて、最初の描画から数えた描画の数。
    pub(crate) const fn この描画を含めた描画数(self) -> u32 {
        self.番号 + 1
    }

    /// 基点の描画から数えて、この描画が何回あとか。基点より前なら `None` を返す。
    pub(crate) fn 基点から数えた描画の数(self, 基点: Self) -> Option<u32> {
        self.番号.checked_sub(基点.番号)
    }

    /// 回数と比較するために、0から数えた番号の値を `u32` で返す。描く回数と比べる所だけで使う。
    pub(crate) const fn 番号の値(self) -> u32 {
        self.番号
    }
}
