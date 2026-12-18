//! @explain 描くシーンビューごとの3Dの扱いを所有し、番号で扱いを検索する。
use super::シーンビューごとの3Dの扱い;
use crate::シーンビューdef::この描画の3Dの扱い;
use blitz_editor_view::シーンビューの番号;

/// @proof @purpose シーンビューごとの3Dの扱いListとは、この描画で判定したシーンビューの番号と3Dの扱いの組を所有する並びのことである。描画中だけの作業の値のため、設計解釈マーカーを付けない。
pub(crate) struct シーンビューごとの3Dの扱いList {
    扱いlist: Vec<シーンビューごとの3Dの扱い>,
}

impl シーンビューごとの3Dの扱いList {
    pub(crate) fn from扱いlist(扱いlist: Vec<シーンビューごとの3Dの扱い>) -> Self {
        Self { 扱いlist }
    }

    /// @contract 前提: 番号のシーンビューは、この描画で扱いを判定した並びにある。
    pub(crate) fn find番号に対応する扱い(&self, 番号: シーンビューの番号) -> この描画の3Dの扱い {
        self.扱いlist
            .iter()
            .find(|扱い| 扱い.番号() == 番号)
            .map(|扱い| 扱い.扱い())
            .unwrap_or_else(|| panic!("描くシーンビュー {番号:?} の3Dの扱いが無い(扱いは描く並びのどのシーンビューにも判定する不変条件が破れた)"))
    }
}
