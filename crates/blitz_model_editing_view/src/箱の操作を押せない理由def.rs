//! 箱の操作を押せない理由: 手作業の箱の欄の操作のボタンを押せないときに、同じ行へ出す理由。
//! 理由は2つあり、押すために選ぶ領域の要素を選んでいないことと、欄の値がコアの設定にできないこと(コアの生成の口が断った理由をそのまま持つ)である。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::要素の領域;

use crate::欄の確定errordef::欄の確定Error;
use crate::要素の領域の表記::領域の表記;

/// 箱の操作を押せない理由とは、手作業の箱の欄の操作のボタンを押せないときの、要素を選んでいないことか、欄の値が使えないことのどちらかの理由のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 箱の操作を押せない理由 {
    /// 押すために選ぶ領域の要素を、1つも選んでいない。
    要素を選んでいない {
        /// 1つ以上選ぶ必要がある領域。
        必要な領域: 要素の領域,
    },
    /// 欄の値が、コアの設定にできない。
    欄の値が使えない(欄の確定Error),
}

impl M不変Data for 箱の操作を押せない理由 {}
impl MValueObject for 箱の操作を押せない理由 {}

impl fmt::Display for 箱の操作を押せない理由 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::要素を選んでいない { 必要な領域 } => write!(f, "{}を1つ以上選んでください", 領域の表記(*必要な領域)),
            Self::欄の値が使えない(誤り) => write!(f, "{誤り}"),
        }
    }
}

impl From<欄の確定Error> for 箱の操作を押せない理由 {
    fn from(誤り: 欄の確定Error) -> Self {
        Self::欄の値が使えない(誤り)
    }
}
