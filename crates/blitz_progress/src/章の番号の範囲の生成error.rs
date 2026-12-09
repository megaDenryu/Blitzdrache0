//! 章の番号の範囲を作れなかったときの失敗。

use blitz_design::{MValueObject, M不変Data};

use crate::章の番号;

/// 章の番号の範囲の生成Errorとは、始まりの章が終わりの章より後にある範囲を作ろうとした失敗のことである。その範囲はどの章にも合わず、条件が黙って当たらなくなる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 章の番号の範囲の生成Error {
    /// 始まりの章が終わりの章より後にある。
    #[error("始まりの章(位置 {})が終わりの章(位置 {})より後にある", .始まり.位置(), .終わり.位置())]
    始まりが終わりより後 {
        /// 範囲の始まりの章の番号。
        始まり: 章の番号,
        /// 範囲の終わりの章の番号。
        終わり: 章の番号,
    },
}

impl M不変Data for 章の番号の範囲の生成Error {}
impl MValueObject for 章の番号の範囲の生成Error {}
