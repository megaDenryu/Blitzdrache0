//! 部品の状態。

use blitz_design::{MValueObject, M不変Data};

/// 部品の状態とは、乗っている・押している・選ばれている・入力中・使えないの5つの、重なりうる状態のことである。
/// 何も立っていない状態を `Default` で作り、`with〜` で1つずつ立てる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct 部品の状態 {
    乗っているか: bool,
    押しているか: bool,
    選ばれているか: bool,
    入力中か: bool,
    使えないか: bool,
}

impl M不変Data for 部品の状態 {}
impl MValueObject for 部品の状態 {}

impl 部品の状態 {
    /// ポインタが乗っているかを替えた状態。
    #[must_use]
    pub const fn with乗っている(self, 乗っているか: bool) -> Self {
        Self { 乗っているか, ..self }
    }

    /// 押しているかを替えた状態。
    #[must_use]
    pub const fn with押している(self, 押しているか: bool) -> Self {
        Self { 押しているか, ..self }
    }

    /// 選ばれているかを替えた状態。
    #[must_use]
    pub const fn with選ばれている(self, 選ばれているか: bool) -> Self {
        Self { 選ばれているか, ..self }
    }

    /// 入力中かを替えた状態。
    #[must_use]
    pub const fn with入力中(self, 入力中か: bool) -> Self {
        Self { 入力中か, ..self }
    }

    /// 使えないかを替えた状態。
    #[must_use]
    pub const fn with使えない(self, 使えないか: bool) -> Self {
        Self { 使えないか, ..self }
    }

    /// ポインタが乗っているか。
    pub const fn 乗っているか(&self) -> bool {
        self.乗っているか
    }

    /// 押しているか。
    pub const fn 押しているか(&self) -> bool {
        self.押しているか
    }

    /// 選ばれているか。
    pub const fn 選ばれているか(&self) -> bool {
        self.選ばれているか
    }

    /// 入力中か。
    pub const fn 入力中か(&self) -> bool {
        self.入力中か
    }

    /// 使えないか。
    pub const fn 使えないか(&self) -> bool {
        self.使えないか
    }
}
