//! @explain @see 開いているファイルの管理の、移った先を探して保存先を替える入口が、渡された開いているファイルごとに返す値。どの開いているファイルの結果かと、結果の区別の組である。
//! 参照: `_doc/設計/ファイルの識別子と参照とプロジェクトフォルダーの決まりの実装の設計.md` の節6 の契約4。

use blitz_design::{MValueObject, M不変Data};

use crate::{移った先を探したResult, 開いている編集ファイルの識別子};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 移った先を探した結果 {
    識別子: 開いている編集ファイルの識別子,
    結果: 移った先を探したResult,
}

impl M不変Data for 移った先を探した結果 {}
impl MValueObject for 移った先を探した結果 {}

impl 移った先を探した結果 {
    pub(crate) fn from識別子と結果(識別子: 開いている編集ファイルの識別子, 結果: 移った先を探したResult) -> Self {
        Self { 識別子, 結果 }
    }

    pub fn 識別子(&self) -> 開いている編集ファイルの識別子 {
        self.識別子
    }

    pub fn 結果(&self) -> &移った先を探したResult {
        &self.結果
    }
}
