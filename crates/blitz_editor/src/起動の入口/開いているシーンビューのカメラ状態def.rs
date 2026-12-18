//! @explain 描画開始前に読む、開いているシーンビューの番号と、そのシーンビューのカメラ状態。

use blitz_design::{M不変Data, M観測結果};
use blitz_editor_view::シーンビューの番号;

use super::シーンビューのカメラ状態def::シーンビューのカメラ状態;
use crate::シーンビューdef::シーンビュー;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 開いているシーンビューのカメラ状態 {
    番号: シーンビューの番号,
    カメラ状態: シーンビューのカメラ状態,
}

impl M不変Data for 開いているシーンビューのカメラ状態 {}
impl M観測結果 for 開いているシーンビューのカメラ状態 {}

impl 開いているシーンビューのカメラ状態 {
    pub(super) fn from番号とシーンビュー(番号: シーンビューの番号, シーンビュー: &シーンビュー) -> Self {
        Self {
            番号,
            カメラ状態: シーンビューのカメラ状態::fromシーンビュー(シーンビュー),
        }
    }

    pub fn 番号(&self) -> シーンビューの番号 {
        self.番号
    }

    pub fn カメラ状態(&self) -> シーンビューのカメラ状態 {
        self.カメラ状態
    }
}
