//! 描画束の追加の指定: 束を足す出どころと、足す束のIDと、束の影の出し方の組。束を追加するメソッドが転送係・フレーム構成・描画シーン素材と並べて受けるため、3つを1つの値に束ねる。
//! 3つは別の型であり取り違えは型が止めるが、引数の数が5を超えるのを避けるために組にする。

use crate::draw_bundle_id::{描画束ID, 描画束の出どころID};
use crate::描画束の影の出し方;

/// どの出どころへ、どのIDの束を、どの影の出し方で足すかの指定。
#[derive(Clone, Copy)]
pub(in crate::renderer) struct 描画束の追加の指定 {
    出どころ: 描画束の出どころID,
    id: 描画束ID,
    影の出し方: 描画束の影の出し方,
}

impl 描画束の追加の指定 {
    pub(in crate::renderer) fn new(出どころ: 描画束の出どころID, id: 描画束ID, 影の出し方: 描画束の影の出し方) -> Self {
        Self { 出どころ, id, 影の出し方 }
    }

    pub(in crate::renderer) fn 出どころ(&self) -> 描画束の出どころID {
        self.出どころ
    }

    pub(in crate::renderer) fn id(&self) -> 描画束ID {
        self.id
    }

    pub(in crate::renderer) fn 影の出し方(&self) -> 描画束の影の出し方 {
        self.影の出し方
    }
}
