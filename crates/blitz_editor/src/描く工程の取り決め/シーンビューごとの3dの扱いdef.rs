//! @explain シーンビューの番号と、その描画の3Dの扱いを一緒に運ぶ契約の値。
use crate::シーンビューdef::この描画の3Dの扱い;
use blitz_editor_view::シーンビューの番号;

/// @proof @purpose シーンビューごとの3Dの扱いとは、描く並びの1枚のシーンビューの番号と、そのシーンビューのこの描画の3Dの扱いの組のことである。1回の描画のあいだだけ持つ作業の値であるため、設計解釈マーカーを付けない。
#[derive(Debug, Clone, Copy)]
pub(crate) struct シーンビューごとの3Dの扱い {
    番号: シーンビューの番号,
    扱い: この描画の3Dの扱い,
}

impl シーンビューごとの3Dの扱い {
    pub(crate) fn new(番号: シーンビューの番号, 扱い: この描画の3Dの扱い) -> Self {
        Self { 番号, 扱い }
    }
    pub(super) fn 番号(&self) -> シーンビューの番号 {
        self.番号
    }
    pub(super) fn 扱い(&self) -> この描画の3Dの扱い {
        self.扱い
    }
}
