//! 操作の履歴の中の位置。位置は添字でなく履歴の項目の通し番号で持つ。添字は上限で古い項目を捨てるたびにずれるためである。

use blitz_design::{M不変データ, M値オブジェクト};

/// 履歴の通し番号とは、開いた編集文書が履歴の項目を積むたびに1つずつ進めて項目へ付ける番号のことである。やり直しは項目の番号を変えない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 履歴の通し番号(u64);

impl M不変データ for 履歴の通し番号 {}
impl M値オブジェクト for 履歴の通し番号 {}

impl 履歴の通し番号 {
    pub(crate) const fn 最初の番号() -> Self {
        Self(0)
    }

    pub(crate) fn 次の番号(self) -> Self {
        match self.0.checked_add(1) {
            Some(次) => Self(次),
            None => panic!("履歴の通し番号が u64 の上限に達した。1つの文書で 2 の 64 乗回の操作を積むことは起きないという前提が破れた"),
        }
    }
}

/// 履歴の位置とは、開いた編集文書の内容が、開いた時点のままか、どの通し番号の項目まで適用した内容かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 履歴の位置 {
    /// 文書を開いた時点の内容。
    開いた時点,
    /// その通し番号の項目まで適用した内容。
    項目まで適用した(履歴の通し番号),
}

impl M不変データ for 履歴の位置 {}
impl M値オブジェクト for 履歴の位置 {}
