//! @explain プロセスの番号。OS が動いているプロセスを見分ける番号。エディターの連絡先とランチャーの連絡先が共有する。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct プロセスの番号(u32);

impl M不変Data for プロセスの番号 {}
impl MValueObject for プロセスの番号 {}

impl プロセスの番号 {
    pub(crate) fn new() -> Self {
        Self(std::process::id())
    }

    pub(crate) fn from保存した番号(番号: u32) -> Self {
        Self(番号)
    }

    pub(crate) fn 番号(&self) -> u32 {
        self.0
    }
}
