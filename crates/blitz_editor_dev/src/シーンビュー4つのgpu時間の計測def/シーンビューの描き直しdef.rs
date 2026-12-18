//! @purpose @explain シーンビューの描き直し: 測った1フレームで、矩形へ描いたシーンビューが4つであり、4つとも3Dを描き直したかの区別。
//!
//! 欄がUIだけを描く選択肢へ落ちたフレームや、残しておいた3Dの絵を使ったフレームは、4つの3Dを描き直す計算コストを含まない。そのフレームを合格側へ数えないために、測る各フレームで確認する。

use blitz_design::{MValueObject, M不変Data};
use blitz_render::視点の3Dの絵の結果;

use super::計測の操作def::計測する見本;

/// @explain シーンビューの描き直しとは、矩形へ描いたシーンビューが4つで4つとも3Dを描き直したか、そうでないかの区別のことである。そうでないときは、矩形へ描いた数と3Dを描き直した数を持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum シーンビューの描き直し {
    シーンビュー4つとも描き直した,
    描き直せなかった { 矩形へ描いた数: usize, 描き直した数: usize },
}

impl M不変Data for シーンビューの描き直し {}
impl MValueObject for シーンビューの描き直し {}

impl シーンビューの描き直し {
    /// @explain 矩形へ描いたシーンビューごとの3Dの絵の結果の列(描いた後の材料が答える)から決める。
    pub(super) fn from矩形ごとの結末(結末list: impl IntoIterator<Item = 視点の3Dの絵の結果>) -> Self {
        let (矩形へ描いた数, 描き直した数) = 結末list.into_iter().fold((0usize, 0usize), |(描いた, 描き直した), 結末| {
            (描いた.saturating_add(1), 描き直した.saturating_add(usize::from(結末 == 視点の3Dの絵の結果::描き直した)))
        });
        let 要る数 = 計測する見本.置くシーンビューの数();
        if 矩形へ描いた数 == 要る数 && 描き直した数 == 要る数 {
            Self::シーンビュー4つとも描き直した
        } else {
            Self::描き直せなかった { 矩形へ描いた数, 描き直した数 }
        }
    }
}
