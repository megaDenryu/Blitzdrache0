//! @explain @purpose @see 層の差し込み位置: 並べ替えのドラッグで、ドラッグした層をドロップできる、操作の層の列の隙間1つ。
//! 差し込み位置から動かした後の添字を計算する(`calc動かした後の添字`)のは、この型だけである。画面の上では上の層から下へ並び、コアの層を動かすコマンドの添字は動かす層が抜けた後の列で数えるため、2つの向きの違いをここで吸収する。
//! 参照: `_doc/設計/モデル編集のパネルの層の並べ替えと見せ方/任務B1の設計.md` の判断B1-2。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::操作の層の添字;

/// @proof 層の差し込み位置とは、操作の層の列の隙間のうち、ドラッグした層をドロップして差し込める1つのことである。隙間の番号 p は、添字 p-1 の層と添字 p の層のあいだの隙間を指す。p が 0 なら元の形の層と添字 0 の層のあいだであり、p が操作の層の数なら一番上の層の上である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 層の差し込み位置(usize);

impl M不変Data for 層の差し込み位置 {}
impl MValueObject for 層の差し込み位置 {}

impl 層の差し込み位置 {
    /// @explain 元の形の層のすぐ上の隙間(操作の層の列の先頭の下)。
    pub(crate) const fn 元の形の真上() -> Self {
        Self(0)
    }

    pub(crate) fn 操作の層の真上(添字: 操作の層の添字) -> Self {
        Self(添字.添字() + 1)
    }

    /// @explain @contract 動かす前の添字の層をこの隙間へ動かした後の、操作の層の列での添字を計算する。層のすぐ上かすぐ下の隙間(動かしても位置が変わらない)と、列の外の隙間なら None を返す。
    pub(crate) fn calc動かした後の添字(self, 動かす前の添字: 操作の層の添字, 操作の層の数: usize) -> Option<操作の層の添字> {
        let 動かす前 = 動かす前の添字.添字();
        if self.0 > 操作の層の数 || self.0 == 動かす前 || self.0 == 動かす前 + 1 {
            return None;
        }
        let 移動先の添字 = if self.0 > 動かす前 { self.0.checked_sub(1)? } else { self.0 };
        Some(操作の層の添字::from添字(移動先の添字))
    }
}
