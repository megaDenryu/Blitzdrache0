//! プロジェクト置き場の下を1回たどって見つけた保存先と、読めずに飛ばした項目の数。外の層(Web の契約)が、これをファイルの種類の拡張子で振り分けて保存先の一覧にする。

use crate::{ファイルの拡張子, 置き場からの相対パス};
use blitz_design::{MValueObject, M不変Data};

/// 保存先の検索結果とは、プロジェクト置き場の下で見つけた、探した拡張子のどれかで終わる保存先の、置き場からの相対パスの順の並びと、読めずに飛ばした項目の数の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 保存先の検索結果 {
    保存先list: Vec<置き場からの相対パス>,
    読めずに飛ばした項目の数: usize,
}

impl M不変Data for 保存先の検索結果 {}
impl MValueObject for 保存先の検索結果 {}

impl 保存先の検索結果 {
    pub(crate) fn from保存先listと読めずに飛ばした項目の数(保存先list: Vec<置き場からの相対パス>, 読めずに飛ばした項目の数: usize) -> Self {
        Self {
            保存先list, 読めずに飛ばした項目の数
        }
    }

    /// 見つけた保存先のうち、その拡張子で終わるもの。
    pub fn iter拡張子の保存先<'検索結果>(&'検索結果 self, 拡張子: &'検索結果 ファイルの拡張子) -> impl Iterator<Item = &'検索結果 置き場からの相対パス> {
        self.保存先list.iter().filter(move |保存先| 保存先.拡張子で終わるか(拡張子))
    }

    /// 読めずに飛ばしたディレクトリと、実体を確かめられなかったファイルの数。
    pub fn 読めずに飛ばした項目の数(&self) -> usize {
        self.読めずに飛ばした項目の数
    }
}
