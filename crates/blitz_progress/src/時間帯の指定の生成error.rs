//! 時間帯の指定を作れなかったときの失敗。

use blitz_design::{MValueObject, M不変Data};

/// 時間帯の指定の生成Errorとは、時間帯の番号を1つも持たない「次のどれか」の指定を作ろうとした失敗のことである。どの時間帯にも合わない条件は、どの時間帯でもよい指定と取り違えやすい。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 時間帯の指定の生成Error {
    /// 時間帯の番号が1つも無い。
    #[error("時間帯の指定には、時間帯の番号を1つ以上並べる")]
    番号が1つも無い,
}

impl M不変Data for 時間帯の指定の生成Error {}
impl MValueObject for 時間帯の指定の生成Error {}
