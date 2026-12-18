//! @explain 提示画像の中の物理画素の位置。提示画像の左上の角を(0, 0)とし、横は右へ、縦は下へ数える。
//! シーンを描く矩形の原点がこの型を持つ。

/// @explain 提示画像の中の物理画素の位置。左上の角を(0, 0)とし、横は右へ、縦は下へ増える。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 提示画像の中の物理画素の位置 {
    横: u32,
    縦: u32,
}

impl 提示画像の中の物理画素の位置 {
    pub fn 左上の角() -> Self {
        Self { 横: 0, 縦: 0 }
    }

    /// @explain 横の位置だけを置き換えた位置。横と縦を位置の引数で並べて受けないのは、同じ型の2つを取り違えても型が通るためである。
    #[must_use]
    pub fn 横の位置を置き換える(self, 横: u32) -> Self {
        Self { 横, ..self }
    }

    #[must_use]
    pub fn 縦の位置を置き換える(self, 縦: u32) -> Self {
        Self { 縦, ..self }
    }

    /// @explain 左端から右へ数えた物理画素の数。
    pub fn 横(&self) -> u32 {
        self.横
    }

    /// @explain 上端から下へ数えた物理画素の数。
    pub fn 縦(&self) -> u32 {
        self.縦
    }
}
