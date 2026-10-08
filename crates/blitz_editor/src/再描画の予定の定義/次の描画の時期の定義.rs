//! 次の描画の時期: 再描画の予定が、イベントループが眠る前に答える、次に描くのはいつかの区別。

use std::time::Instant;

use blitz_design::{M不変データ, M値オブジェクト, M結果};

/// 次の描画の時期とは、直ちに描くか、ある時刻まで待ってから描くか、描く理由が無いので出来事を待つかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 次の描画の時期 {
    直ちに,
    時刻まで待つ(Instant),
    求めない,
}

impl M不変データ for 次の描画の時期 {}
impl M値オブジェクト for 次の描画の時期 {}
impl M結果 for 次の描画の時期 {}
