//! @explain 検証層の有無: 計測したビルドが Vulkan の検証層を有効にしているかの区別。

use blitz_design::{MValueObject, M不変Data};

/// @explain @external @contract 検証層の有無とは、計測したビルドが Vulkan の検証層を有効にしているかの区別のことである。検証層は遅いため、検証層ありで測った時間は性能の要求3の根拠にしない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 検証層の有無 {
    ある,
    無い,
}

impl M不変Data for 検証層の有無 {}
impl MValueObject for 検証層の有無 {}

impl 検証層の有無 {
    /// @explain @coupled このビルドの検証層の有無。レンダラーはデバッグ版だけ検証層を有効にする。
    pub(super) fn fromビルド() -> Self {
        if cfg!(debug_assertions) { Self::ある } else { Self::無い }
    }
}
