//! 区画の外枠。読み取りで種類とバージョンを確認した内容を、読む側へ渡す。

use super::区画の種類def::区画Kind;

// 区画の外枠とは、読める種類と、その種類のバージョンを確認した内容のバイト列の組のことである。
pub(super) struct 区画の外枠<'内容> {
    種類: 区画Kind,
    内容: &'内容 [u8],
}

impl<'内容> 区画の外枠<'内容> {
    pub(super) fn from確認した種類と内容(種類: 区画Kind, 内容: &'内容 [u8]) -> Self {
        Self { 種類, 内容 }
    }
    pub(super) fn 種類(&self) -> 区画Kind {
        self.種類
    }

    pub(super) fn 内容(&self) -> &'内容 [u8] {
        self.内容
    }
}
