//! @explain 要素の生成操作: 要素を作った操作が属する層と、手動編集の層の中の何番目の操作か。

use blitz_design::{MValueObject, M不変Data};

use crate::{層の識別子, 箱の中の操作の番号};

/// @explain @purpose 要素の生成操作とは、要素を作った操作を指す値のことである。操作が属する層の識別子と、手動編集の層の中の操作なら、その箱の中の操作の番号を持つ。
/// 箱の中で2回の押し出しで同じ元の要素と同じ役から要素を作っても、箱の中の操作の番号が違うので、識別子が重ならない。単独の操作の層と元の形の層は、箱の中の操作の番号を持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 要素の生成操作 {
    層: 層の識別子,
    箱の中の操作の番号: Option<箱の中の操作の番号>,
}

impl M不変Data for 要素の生成操作 {}
impl MValueObject for 要素の生成操作 {}

impl 要素の生成操作 {
    /// @explain 層の識別子から、その層の操作を指す値を作る。箱の中の操作の番号は無い。元の形の層と単独の操作の層が使う。
    pub fn from層(層: 層の識別子) -> Self {
        Self { 層, 箱の中の操作の番号: None }
    }

    pub fn from箱の中の操作(層: 層の識別子, 番号: 箱の中の操作の番号) -> Self {
        Self {
            層, 箱の中の操作の番号: Some(番号)
        }
    }

    pub fn 層(&self) -> 層の識別子 {
        self.層
    }

    /// @explain 手動編集の層の中の操作なら、その操作の番号を返す。単独の操作の層と元の形の層では `None` を返す。
    pub fn 箱の中の操作の番号(&self) -> Option<箱の中の操作の番号> {
        self.箱の中の操作の番号
    }
}
