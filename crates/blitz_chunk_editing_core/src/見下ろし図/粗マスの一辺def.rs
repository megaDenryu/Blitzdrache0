//! 粗マスの一辺が高さ格子の升目をいくつ束ねるか。

use blitz_design::{MValueObject, M不変Data};

/// 粗マスの一辺とは、粗マスの一辺が束ねる高さ格子の升目の数のことであり、1以上である。新しい下書きは8である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 粗マスの一辺(u16);

impl M不変Data for 粗マスの一辺 {}
impl MValueObject for 粗マスの一辺 {}

impl 粗マスの一辺 {
    /// 新しい下書きの粗マスの一辺(升目8つ)。
    pub const fn 新しい下書きの一辺() -> Self {
        Self(8)
    }

    /// 升目の数が1以上であることを確かめて粗マスの一辺を作る。格子の升目の数を割り切るかは、計算のときに格子の寸法と合わせて確かめる。
    pub fn try_from升目の数(升目の数: u16) -> Result<Self, 粗マスの一辺の生成Error> {
        if 升目の数 == 0 {
            return Err(粗マスの一辺の生成Error::升目の数が0);
        }
        Ok(Self(升目の数))
    }

    /// 一辺が束ねる升目の数。
    pub fn 升目の数(&self) -> u16 {
        self.0
    }
}

/// 粗マスの一辺の失敗とは、渡した升目の数が粗マスの一辺として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 粗マスの一辺の生成Error {
    /// 升目の数が0である。
    #[error("粗マスの一辺の升目の数が0である")]
    升目の数が0,
}

impl M不変Data for 粗マスの一辺の生成Error {}
impl MValueObject for 粗マスの一辺の生成Error {}
