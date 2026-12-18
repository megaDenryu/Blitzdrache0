//! @explain @see キーフレームの指定: アニメーションクリップの中のキーフレーム1つを、チャンネルの指す先と時刻の組で指す値。キーフレームを消す・動かす・補間Kindを変えるコマンドが、選んだキーフレームを運ぶ。
//! 参照: `_doc/設計/アニメーションクリップのコアの実装の設計.md` の判断B8。

use blitz_design::{MValueObject, M不変Data};

use super::{アニメーションクリップの中の時刻, チャンネルの指す先};

/// @explain @contract キーフレームの指定とは、アニメーションクリップの中のキーフレーム1つを、チャンネルの指す先と時刻の組で指す値のことである。1つのチャンネルの中で時刻は全部違うので、この組でキーフレームが1つに決まる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct キーフレームの指定 {
    指す先: チャンネルの指す先,
    時刻: アニメーションクリップの中の時刻,
}

impl M不変Data for キーフレームの指定 {}
impl MValueObject for キーフレームの指定 {}

impl キーフレームの指定 {
    pub fn from指す先と時刻(指す先: チャンネルの指す先, 時刻: アニメーションクリップの中の時刻) -> Self {
        Self { 指す先, 時刻 }
    }

    pub fn 指す先(&self) -> チャンネルの指す先 {
        self.指す先
    }

    pub fn 時刻(&self) -> アニメーションクリップの中の時刻 {
        self.時刻
    }
}
