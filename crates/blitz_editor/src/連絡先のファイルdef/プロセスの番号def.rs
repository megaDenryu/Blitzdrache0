//! プロセスの番号。OS が動いているプロセスを見分ける番号。エディターの連絡先とランチャーの連絡先が共有する。

use blitz_design::{MValueObject, M不変Data};

/// プロセスの番号とは、OS が動いているプロセスを1つずつ見分ける番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct プロセスの番号(u32);

impl M不変Data for プロセスの番号 {}
impl MValueObject for プロセスの番号 {}

impl プロセスの番号 {
    /// このプロセスの番号。
    pub(crate) fn new() -> Self {
        Self(std::process::id())
    }

    /// 保存した番号から作る。
    pub(crate) fn from保存した番号(番号: u32) -> Self {
        Self(番号)
    }

    /// 保存するときの番号。
    pub(crate) fn 番号(&self) -> u32 {
        self.0
    }
}
