//! @explain この描画の描き方: 描画1回が、描くだけか、描いて提示画像も読み戻すかの区別。描く経路(シーンビューを描く工程とウインドウごとの描画入力の振り分け)と、開発用の起動の描く前の指定が使う。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum この描画の描き方 {
    描くだけ,
    描いて提示画像を読み戻す,
}

impl M不変Data for この描画の描き方 {}
impl MValueObject for この描画の描き方 {}
