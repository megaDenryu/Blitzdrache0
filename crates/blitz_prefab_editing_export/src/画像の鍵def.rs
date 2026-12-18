//! @purpose 画像の鍵: 基本色の画像を、実行用のプレハブのテクスチャの表の項目へ1つにまとめる値。画像の識別子はファイルが発行する番号なので、材質の鍵と同じく元のプレハブのアセットの識別子と組にする(設計書の決め7)。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::画像の識別子;
use blitz_prefab_editing_core::アセットの識別子;

// @proof @contract 画像の鍵とは、画像を持つプレハブのアセットの識別子と、そのプレハブの中の画像の識別子の組のことである。大小はアセットの識別子の順、続けて画像の識別子の順であり、基本色のテクスチャの並びをこの順で決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 画像の鍵 {
    アセット: アセットの識別子,
    画像: 画像の識別子,
}

impl M不変Data for 画像の鍵 {}
impl MValueObject for 画像の鍵 {}

impl 画像の鍵 {
    pub(crate) const fn new(アセット: アセットの識別子, 画像: 画像の識別子) -> Self {
        Self { アセット, 画像 }
    }

    // @explain プレハブの中の画像の識別子。
    pub(crate) const fn 画像(&self) -> 画像の識別子 {
        self.画像
    }
}
