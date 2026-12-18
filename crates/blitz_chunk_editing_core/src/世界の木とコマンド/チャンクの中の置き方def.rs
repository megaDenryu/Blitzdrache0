//! @proof チャンクの中の置き方: 大域の置き方から決めた、入るチャンクと、そのチャンクの原点(北西の角)から測ったローカル変換の組。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::ローカル変換;

use crate::チャンク座標;

/// @proof @contract チャンクの中の置き方とは、置く位置が入るチャンクの座標と、そのチャンクの原点から測ったローカル変換の組のことである。ローカルの位置の東と南の成分は、0以上チャンクの一辺より小さい。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct チャンクの中の置き方 {
    チャンク: チャンク座標,
    ローカル変換: ローカル変換,
}

impl M不変Data for チャンクの中の置き方 {}
impl MValueObject for チャンクの中の置き方 {}

impl チャンクの中の置き方 {
    // @contract 大域の置き方の変換だけが作る。前提: ローカルの位置はチャンクの範囲の中にある。
    pub(crate) fn new(チャンク: チャンク座標, ローカル変換: ローカル変換) -> Self {
        Self { チャンク, ローカル変換 }
    }

    pub fn チャンク(&self) -> チャンク座標 {
        self.チャンク
    }

    /// @explain チャンクの原点から測ったローカル変換。
    pub fn ローカル変換(&self) -> ローカル変換 {
        self.ローカル変換
    }
}
