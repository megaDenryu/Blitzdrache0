//! @explain 像の側の失われる値の扱いKind: 層を動かすコマンドが、動かすと像の側の値が元の側の値の鏡で置き換わるとき、断るか、捨てて動かすかを、呼ぶ側が名前で選ぶ区別。

use blitz_design::{MValueObject, M不変Data};

/// @explain @purpose 像の側の失われる値の扱いKindとは、層を鏡像の層の下へ動かす並べ替えで、像の側に持つ値が元の側の値の鏡で置き換わって失われるとき、その並べ替えを断るか、値を捨てて動かすかの区別のことである。
/// 失われる値が無い並べ替えには、どちらを選んでも影響しない。呼ぶ側が何を選んだかを名前で読めるよう、真偽でなく列挙にする。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 像の側の失われる値の扱いKind {
    /// @explain 失われる値があれば、理由を返して動かさない。
    断る,
    捨てて動かす,
}

impl M不変Data for 像の側の失われる値の扱いKind {}
impl MValueObject for 像の側の失われる値の扱いKind {}
