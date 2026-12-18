//! @explain @purpose 履歴の項目へ付ける通し番号。開いている編集ファイルが項目を積むたびに1つずつ進め、取り消しとやり直しで別の型へ移る項目を同じ項目として追跡する。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// @explain 履歴の通し番号とは、開いている編集ファイルが履歴の項目を積むたびに1つずつ進めて項目へ付ける番号のことである。やり直しは項目の番号を変えない。
/// 履歴の項目は取り消しとやり直しで別の型へ移りながらこの番号で同じ項目として追跡されるため、番号は項目の識別子である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 履歴の通し番号(u64);

impl M不変Data for 履歴の通し番号 {}
impl MValueObject for 履歴の通し番号 {}
impl MEntityIdentifier for 履歴の通し番号 {}

impl 履歴の通し番号 {
    pub(crate) const fn 最初の番号() -> Self {
        Self(0)
    }

    pub(crate) fn 次の番号(self) -> Self {
        match self.0.checked_add(1) {
            Some(次) => Self(次),
            None => panic!("履歴の通し番号が u64 の上限に達した。1つのファイルで 2 の 64 乗回の操作を積むことは起きないという前提が破れた"),
        }
    }
}
