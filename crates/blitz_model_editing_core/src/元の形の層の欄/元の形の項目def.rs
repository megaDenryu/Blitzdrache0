//! @explain 元の形の項目: 元の形の層の欄1つを見分ける値。形ごとの項目を選択肢に持つ。

use std::borrow::Cow;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;

use crate::{円柱の項目, 平面の項目, 球の項目, 箱の項目};

/// @proof @purpose 元の形の項目とは、元の形の層の欄に並べる項目(形の大きさか分割数)1つを、形と、その形の中の項目の組で見分ける値のことである。等値比較ができ、コピーの負荷も小さいため、画面の欄の識別子の中に入れられる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 元の形の項目 {
    箱(箱の項目),
    円柱(円柱の項目),
    球(球の項目),
    平面(平面の項目),
}

impl M不変Data for 元の形の項目 {}
impl MValueObject for 元の形の項目 {}

impl 元の形の項目 {
    /// @explain @contract 項目の名前(「幅」「半径」「周の分割数」「x の分割数」など)。長さの項目は軸の字を含まず、箱と平面の分割数の項目は軸の字を頭に含む。
    pub fn 名前(&self) -> Cow<'static, str> {
        match self {
            Self::箱(項目) => 項目.名前(),
            Self::円柱(項目) => Cow::Borrowed(項目.名前()),
            Self::球(項目) => Cow::Borrowed(項目.名前()),
            Self::平面(項目) => 項目.名前(),
        }
    }

    /// @contract @explain 項目の名前に軸の字を添えるときの軸。向きを持つ長さの項目だけが持つ。半径・分割数のように向きを持たない項目は無い。
    pub fn 軸(&self) -> Option<座標軸> {
        match self {
            Self::箱(項目) => 項目.軸(),
            Self::円柱(項目) => 項目.軸(),
            Self::球(_) => None,
            Self::平面(項目) => 項目.軸(),
        }
    }
}
