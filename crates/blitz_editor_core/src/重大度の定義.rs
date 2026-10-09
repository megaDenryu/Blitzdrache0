//! 検査の指摘が違反か警告か。保存は違反があっても行い、違反を拒むのはゲームのソースへの書き出しの側である。

use blitz_design::{MValueObject, M不変Data};

/// 重大度とは、検査の指摘が違反か警告かの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 重大度 {
    /// 書き出すとゲームの絵か遊びが壊れることが確定する破れ。
    違反,
    /// 作者が意図していれば成り立つが、確かめてほしい破れ。
    警告,
}

impl M不変Data for 重大度 {}
impl MValueObject for 重大度 {}
