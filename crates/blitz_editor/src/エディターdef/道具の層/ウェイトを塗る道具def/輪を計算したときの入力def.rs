//! @explain @contract @purpose 輪を計算したときの入力: ブラシの範囲の輪を計算したときの入力(カーソルを通る光線・ブラシの半径・マウスの操作先のシーンビュー)の組。次に輪を計算し直すかを、前の入力と等しいかで決めるために、ブラシの輪の控えが1つ控える。
//! カーソルを通る光線は、カメラの視点とカーソルの位置から決まる値であり、視点が替わるか、カーソルが動くと替わる。値の等しさで比べ、浮動小数の許容値を入れない。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::影響半径;
use blitz_editor_view::{シーンビューの番号, 視線の光線};
use blitz_model_editing_view::シーンビューで扱う形;

use super::super::道具が読むもの;
use super::ブラシの光線の範囲kind::ブラシの光線の範囲Kind;

/// @explain 輪を計算したときの入力とは、輪を計算したときの、カーソルを通る光線(決まらなければ無い)と、ブラシの半径と、マウスの操作先のシーンビュー(無いこともある)の組のことである。
#[derive(Clone, PartialEq)]
pub(super) struct 輪を計算したときの入力 {
    光線: Option<視線の光線>,
    半径: 影響半径,
    操作先: Option<シーンビューの番号>,
}

impl M不変Data for 輪を計算したときの入力 {}
impl MValueObject for 輪を計算したときの入力 {}

impl 輪を計算したときの入力 {
    /// @explain 読むものから、扱う形と、その形へ光線(欄の中)を当てて輪を計算するときの入力を作る。扱う形が無ければ無い。
    pub(super) fn find形とその入力<'借用>(読む: 道具が読むもの<'借用>) -> Option<(シーンビューで扱う形<'借用>, Self)> {
        let 形 = 読む.findシーンビューで扱う形()?;
        let 半径 = 読む.ブラシの設定().半径();
        let 入力 = Self {
            光線: ブラシの光線の範囲Kind::欄の中.calcカーソルを通る光線(読む),
            半径,
            操作先: 読む.操作先(),
        };
        Some((形, 入力))
    }

    pub(super) fn 光線(&self) -> Option<&視線の光線> {
        self.光線.as_ref()
    }

    pub(super) fn 半径(&self) -> 影響半径 {
        self.半径
    }
}
