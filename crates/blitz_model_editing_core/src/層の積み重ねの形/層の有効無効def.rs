//! @explain 層の有効無効: 操作の層を積み重ねの計算で適用するか、入力をそのまま上へ渡すか。

use blitz_design::{MValueObject, M不変Data};

/// @explain @purpose @see 層の有効無効とは、操作の層を積み重ねの計算で適用するか(有効)、適用せずに入力をそのまま上へ渡すか(無効)の、人が層ごとに付ける札のことである。既定は有効である。
/// 「切る」と呼ばないのは、形を作る道具では「切る」が面を切る操作と読めるためである。ビューと書き出しで分けず1種類にする(`_doc/設計/モデル編集のパネルの層の並べ替えと見せ方/任務A1の設計.md` の判断A1-2)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum 層の有効無効 {
    /// @explain 積み重ねの計算で、この層の操作を適用する。
    #[default]
    有効,
    /// @explain 積み重ねの計算で、この層の操作を適用せず、入力をそのまま上へ渡す。
    無効,
}

impl M不変Data for 層の有効無効 {}
impl MValueObject for 層の有効無効 {}
