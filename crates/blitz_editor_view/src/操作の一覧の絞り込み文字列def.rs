//! 操作の一覧の絞り込み文字列: 全部の機能の一覧の絞り込みの欄に利用者が入れた文字列と、行の名前がその文字列を含むかの判定。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「2.2 すべての機能とツールバー」の「一覧の中身」。

use blitz_design::{MValueObject, M不変Data};

/// 操作の一覧の絞り込みとは、全部の機能の一覧の絞り込みの欄に利用者が入れた文字列のことである。空なら全部の行を出す。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct 操作の一覧の絞り込み文字列(String);

impl M不変Data for 操作の一覧の絞り込み文字列 {}
impl MValueObject for 操作の一覧の絞り込み文字列 {}

impl 操作の一覧の絞り込み文字列 {
    /// 絞り込みの欄に入れた文字列から作る。
    pub fn from文字列(文字列: String) -> Self {
        Self(文字列)
    }

    /// 絞り込みの欄に出す文字列。
    pub fn 表記(&self) -> &str {
        &self.0
    }

    /// 名前が絞り込みの文字列を含み、合致するか。大文字と小文字は区別する。絞り込みの文字列が空なら、どの名前も合致する。
    pub fn 合致するか(&self, 名前: &str) -> bool {
        名前.contains(self.0.as_str())
    }

    /// 名前か添え書きのどちらかが絞り込みの文字列を含み、合致するか。添え書きを持たない行は、名前だけで判定する。
    pub fn 名前か添え書きに合致するか(&self, 名前: &str, 添え書き: Option<&str>) -> bool {
        self.合致するか(名前) || 添え書き.is_some_and(|添え書き| self.合致するか(添え書き))
    }
}
