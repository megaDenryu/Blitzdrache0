//! 進行の定義のファイル: 進行の定義を、保存できるファイルとして包む型。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::進行の定義;

/// 進行の定義のファイルとは、進行の定義のファイル(`進行/進行の定義.json`)の中身を、層3の `保存できるファイル` として扱うために進行の定義を包んだ型のことである。
/// `保存できるファイル` は、`blitz_progress` の型へ直接は実装できない(孤児の規則)ので、このクレートの型で包む。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct 進行の定義のファイル {
    定義: 進行の定義,
}

impl M不変Data for 進行の定義のファイル {}
impl MValueObject for 進行の定義のファイル {}

impl 進行の定義のファイル {
    /// 進行の定義から作る。
    pub fn new(定義: 進行の定義) -> Self {
        Self { 定義 }
    }

    /// 包んだ進行の定義。
    pub fn 定義(&self) -> &進行の定義 {
        &self.定義
    }

    /// 包んだ進行の定義を、コピーせずに取り出す。
    pub fn into定義(self) -> 進行の定義 {
        self.定義
    }
}
