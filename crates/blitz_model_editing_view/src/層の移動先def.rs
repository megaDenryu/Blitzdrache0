//! @explain @purpose @see 層の移動先: 層をどこへ動かすかの指し方。ドラッグしてドロップした差し込み先の枠が指す差し込み位置か、選んだ層の欄のボタンの向きである。
//! どちらも、動かす層の今の添字と操作の層の数から、コアの層を動かすコマンドが取る添字を計算する。計算するのは変更を当てるときであり、描いたときの添字は持ち越さない。描いてから当てるまでに、層が増減しているかもしれないためである。
//! 参照: `_doc/設計/モデル編集のパネルの層の並べ替えと見せ方/任務B1の設計.md` の判断B1-2。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::操作の層の添字;

use crate::層の差し込み位置def::層の差し込み位置;
use crate::層を動かす向きkind::層を動かす向きKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 層の移動先 {
    /// @explain 行の間の差し込み先の枠へドロップした。
    差し込み位置(層の差し込み位置),
    /// @explain 選んだ層の欄のボタンを押した。
    向き(層を動かす向きKind),
}

impl M不変Data for 層の移動先 {}
impl MValueObject for 層の移動先 {}

impl 層の移動先 {
    /// @explain 動かす前の添字の層をこの移動先へ動かした後の、操作の層の列での添字を計算する。動かしても位置が変わらないなら None を返す。
    pub(crate) fn calc動かした後の添字(self, 動かす前の添字: 操作の層の添字, 操作の層の数: usize) -> Option<操作の層の添字> {
        match self {
            Self::差し込み位置(位置) => 位置.calc動かした後の添字(動かす前の添字, 操作の層の数),
            Self::向き(向き) => 向き.calc動かした後の添字(動かす前の添字, 操作の層の数),
        }
    }
}
