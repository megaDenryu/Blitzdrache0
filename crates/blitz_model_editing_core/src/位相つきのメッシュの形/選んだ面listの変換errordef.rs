//! 選んだ面listの変換Error: メッシュが持つ選択を、選んだ面の識別子の列へ変換できない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::要素の領域;

/// 選んだ面listの変換Errorとは、メッシュが持つ選択を、選んだ面の識別子の列へ変換できない理由のことである。選択が面でない領域にあると、どの面を選んだかが決まらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum 選んだ面listの変換Error {
    /// 選択が面でない領域(頂点か辺)にある。
    #[error("選択が面の領域でなく、{選択の領域:?}の領域にある")]
    選択が面の領域でない {
        /// 選択がある領域。
        選択の領域: 要素の領域,
    },
}

impl M不変Data for 選んだ面listの変換Error {}
impl MValueObject for 選んだ面listの変換Error {}
