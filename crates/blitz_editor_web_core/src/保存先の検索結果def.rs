//! プロジェクト置き場の下を1回たどって見つけた保存先と、読めずに飛ばした項目の数。登録簿とプロジェクト置き場が、これを道具の拡張子で振り分けて保存先の一覧の返事にする。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::ファイルの拡張子;

use crate::置き場からの相対パス;

// 登録した道具のどれかの拡張子で終わる保存先の、置き場からの相対パスの順の並びと、読めずに飛ばした項目の数の組。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 保存先の検索結果 {
    保存先list: Vec<置き場からの相対パス>,
    読めずに飛ばした項目の数: usize,
}

impl M不変Data for 保存先の検索結果 {}
impl MValueObject for 保存先の検索結果 {}

impl 保存先の検索結果 {
    pub(crate) fn new(保存先list: Vec<置き場からの相対パス>, 読めずに飛ばした項目の数: usize) -> Self {
        Self {
            保存先list, 読めずに飛ばした項目の数
        }
    }

    // 見つけた保存先のうち、その拡張子で終わるもの。
    pub(crate) fn iter拡張子の保存先<'検索結果>(&'検索結果 self, 拡張子: &'検索結果 ファイルの拡張子) -> impl Iterator<Item = &'検索結果 置き場からの相対パス> {
        self.保存先list.iter().filter(move |保存先| 保存先.拡張子で終わるか(拡張子))
    }

    pub(crate) fn 読めずに飛ばした項目の数(&self) -> usize {
        self.読めずに飛ばした項目の数
    }
}
