//! ランチャーのプロセスの番号。OS が動いているランチャーのプロセスを見分ける番号。

use blitz_design::{MValueObject, M不変Data};

/// ランチャーのプロセスの番号とは、OS が動いているランチャーのプロセスを1つずつ見分ける番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ランチャーのプロセスの番号(u32);

impl M不変Data for ランチャーのプロセスの番号 {}
impl MValueObject for ランチャーのプロセスの番号 {}

impl ランチャーのプロセスの番号 {
    /// このプロセスの番号。
    pub(super) fn new() -> Self {
        Self(std::process::id())
    }

    /// 保存した番号から作る。
    pub(super) fn from保存した番号(番号: u32) -> Self {
        Self(番号)
    }

    /// 保存するときの番号。
    pub(super) fn 番号(&self) -> u32 {
        self.0
    }
}
