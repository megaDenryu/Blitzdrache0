//! @explain 名前付きの画像: モデルの名前付きの画像Mapの1枚。名前と画像の組であり、名前付きの画像Mapが画像ごとに `Arc` で共有して持つ。

use blitz_design::M共有される不変Data;

use super::{画像, 画像の名前};

/// @explain 名前付きの画像とは、モデルの名前付きの画像Mapの1枚であり、利用者が付けた名前と画像の組のことである。
/// 名前付きの画像Mapは画像ごとに `Arc` で持ち、ストロークの確定は変えた1枚の `Arc` だけを新しくして、ほかの画像の `Arc` を共有する。
#[derive(Debug, PartialEq)]
pub struct 名前付きの画像 {
    名前: 画像の名前,
    画像: 画像,
}

impl M共有される不変Data for 名前付きの画像 {}

impl 名前付きの画像 {
    pub fn from名前と画像(名前: 画像の名前, 画像: 画像) -> Self {
        Self { 名前, 画像 }
    }

    pub fn 名前(&self) -> &画像の名前 {
        &self.名前
    }

    pub fn 画像(&self) -> &画像 {
        &self.画像
    }
}
