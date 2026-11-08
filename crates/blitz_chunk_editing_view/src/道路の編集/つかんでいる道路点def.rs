//! つかんでいる道路点: 道編集のモードで左ボタンを押して目印をつかんだ道路点と、4画素を超えて動かした後の位置。動かした後の組は `動かした道路点` として、移動のコマンドと道路のメッシュの求め直しへ渡す。
//! 動かした位置を Option で持つのは、つかんだ直後から4画素を超えて動かすまでのあいだ、点はまだ動いていないためである。

use blitz_chunk_editing_core::道路の形の計算::道路の制御点;
use blitz_design::{MValueObject, M不変Data};

use super::道路点の指定;

/// つかんでいる道路点とは、左ボタンでつかんだ道路点の指定と、4画素を超えて動かした後の位置(まだ動かしていなければ無い)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct つかんでいる道路点 {
    点の指定: 道路点の指定,
    動かした位置: Option<道路の制御点>,
}

impl M不変Data for つかんでいる道路点 {}
impl MValueObject for つかんでいる道路点 {}

impl つかんでいる道路点 {
    /// つかんだ直後の、まだ動かしていない道路点。
    pub(crate) fn つかんだ直後(点の指定: 道路点の指定) -> Self {
        Self { 点の指定, 動かした位置: None }
    }

    /// つかんでいる道路点の指定。
    pub(crate) fn 点の指定(&self) -> 道路点の指定 {
        self.点の指定
    }

    /// 4画素を超えて動かした後の位置。まだ動かしていなければ無い。
    pub(crate) fn 動かした位置(&self) -> Option<道路の制御点> {
        self.動かした位置
    }

    /// 位置へ動かした値。
    pub(crate) fn 位置へ動かした値(self, 位置: 道路の制御点) -> Self {
        Self { 動かした位置: Some(位置), ..self }
    }

    /// 動かした後なら、点の指定と動かした位置の組。まだ動かしていなければ無い。
    pub(crate) fn 動かした道路点(&self) -> Option<動かした道路点> {
        self.動かした位置.map(|位置| 動かした道路点 { 点の指定: self.点の指定, 位置 })
    }
}

/// 動かした道路点とは、つかんで動かした道路点の指定と、動かした後の位置の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 動かした道路点 {
    点の指定: 道路点の指定,
    位置: 道路の制御点,
}

impl M不変Data for 動かした道路点 {}
impl MValueObject for 動かした道路点 {}

impl 動かした道路点 {
    /// 動かした道路点の指定。
    pub(crate) fn 点の指定(&self) -> 道路点の指定 {
        self.点の指定
    }

    /// 動かした後の位置。
    pub(crate) fn 位置(&self) -> 道路の制御点 {
        self.位置
    }
}
