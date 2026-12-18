//! @explain @purpose 格子点の添字: 高さ場の格子の中で格子点を1つ指す、東と南の整数の対である。
//!
//! 升目を指す `blitz_collision` の `升目の格子添字` と別の型にするのは、升目の添字は格子の広がりの外を指しうる符号付きの整数であり、
//! 格子点の添字は標本を読み出すための負でない整数だからである。東と南を同じ `u32` の引数で並べると取り違えても型が通るため、
//! 位置の引数のコンストラクタを持たせず、既定の値(東も南も0)から名前付きの `with〜` で1つずつ置き換えて作る。

/// @explain 高さ場の格子の中で格子点を1つ指す、東と南の整数の対。既定の値は東も南も0の格子点である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct 格子点の添字 {
    東添字: u32,
    南添字: u32,
}

impl 格子点の添字 {
    #[must_use]
    pub const fn with東添字(self, 東添字: u32) -> Self {
        Self { 東添字, ..self }
    }

    #[must_use]
    pub const fn with南添字(self, 南添字: u32) -> Self {
        Self { 南添字, ..self }
    }

    pub fn 東添字(&self) -> u32 {
        self.東添字
    }

    pub fn 南添字(&self) -> u32 {
        self.南添字
    }
}
