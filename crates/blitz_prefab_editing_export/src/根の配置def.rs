//! @explain 根の配置: 出現の配置が、出現の木の先行順のたどりの中で、根1つに形の配置を足していく値。形の分類が根の描き方へ分ける。

use crate::形の配置def::形の配置;
use crate::計画の根def::計画の根;

// @proof @contract 根の配置とは、計画の根1つと、その根に属する形の配置を出現の木の先行順に並べた列の組のことである。たどりの中で形の配置を足していく作業の値なので、設計解釈マーカーを付けない。
pub(crate) struct 根の配置 {
    根: 計画の根,
    形の配置list: Vec<形の配置>,
}

impl 根の配置 {
    // @explain 形の配置をまだ持たない根の配置。
    pub(crate) fn from計画の根(根: 計画の根) -> Self {
        Self { 根, 形の配置list: Vec::new() }
    }

    // @explain 形の配置を先行順の末尾に足す。
    pub(crate) fn push形の配置(&mut self, 配置: 形の配置) {
        self.形の配置list.push(配置);
    }

    // @explain 出現の木の先行順に並べた形の配置。
    pub(crate) fn 形の配置list(&self) -> &[形の配置] {
        &self.形の配置list
    }

    // @explain 形の配置を捨てて、計画の根を取り出す。
    pub(crate) fn into計画の根(self) -> 計画の根 {
        self.根
    }
}
