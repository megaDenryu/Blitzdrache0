//! @explain @purpose 粗い格子点の添字: 遠景の粗い格子(25メートル刻み)の中で格子点を1つ指す、東と南の整数の対である。
//!
//! 高さ場の `格子点の添字` と別の型にするのは、粗い格子の格子点は高さ場の格子点を細分数で割ったものであり、
//! 同じ型で受けると細分数を掛けずに渡す取り違えを型が通すからである。東と南を同じ `u32` の引数で並べると取り違えても型が通るため、
//! 位置の引数のコンストラクタを持たせず、既定の値(東も南も0)から名前付きの `with〜` で1つずつ置き換えて作る。

/// @explain 粗い格子の中で格子点を1つ指す、東と南の整数の対。既定の値は東も南も0の格子点である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct 粗い格子点の添字 {
    東添字: u32,
    南添字: u32,
}

impl 粗い格子点の添字 {
    #[must_use]
    pub(super) const fn with東添字(self, 東添字: u32) -> Self {
        Self { 東添字, ..self }
    }

    #[must_use]
    pub(super) const fn with南添字(self, 南添字: u32) -> Self {
        Self { 南添字, ..self }
    }

    pub(super) fn 東添字(&self) -> u32 {
        self.東添字
    }

    pub(super) fn 南添字(&self) -> u32 {
        self.南添字
    }
}
