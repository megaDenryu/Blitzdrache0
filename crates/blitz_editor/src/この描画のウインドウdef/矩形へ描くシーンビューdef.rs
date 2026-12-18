//! @explain @purpose 矩形へ描くシーンビュー: 1回の描画で3Dを描くシーンビューの番号と、そのシーンビューを置いたウインドウの中の、3Dを描く物理画素の矩形の組。
//! 描くシーンビューlistの要素と、レンダラーが読み戻す視点(メインのウインドウの先頭の視点)に置いたシーンビューを、この1つの型で表す。開発用の起動は、読み戻した提示画像のうち判定する矩形と自動露出を読むシーンビューを、この1つの値から読む。番号と矩形を別々に運ぶと、2つが別のシーンビューを指しうるためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::シーンビューの番号;
use blitz_render::シーンを描く矩形;

/// @explain 矩形へ描くシーンビューとは、1回の描画で3Dを描くシーンビューの番号と、そのシーンビューを描く物理画素の矩形の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 矩形へ描くシーンビュー {
    番号: シーンビューの番号,
    矩形: シーンを描く矩形,
}

impl M不変Data for 矩形へ描くシーンビュー {}
impl MValueObject for 矩形へ描くシーンビュー {}

impl 矩形へ描くシーンビュー {
    pub(crate) fn new(番号: シーンビューの番号, 矩形: シーンを描く矩形) -> Self {
        Self { 番号, 矩形 }
    }

    pub(crate) fn 番号(&self) -> シーンビューの番号 {
        self.番号
    }

    pub(crate) fn 矩形(&self) -> シーンを描く矩形 {
        self.矩形
    }
}
