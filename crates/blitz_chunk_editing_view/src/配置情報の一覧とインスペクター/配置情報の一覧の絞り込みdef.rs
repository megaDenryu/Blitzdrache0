//! @explain @contract @see 配置情報の一覧の絞り込み: 一覧のパネルの絞り込みの欄に利用者が入れた文字列と、行の名前がその文字列を含むかの判定。
//! 絞り込みは表示する行を減らすだけであり、物を探して返す操作ではない。名前は物を探す手がかりにしない(「配置情報の約束」の「最小契約」の6)。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「一覧のパネル」の3。

use blitz_chunk_editing_core::画面に出す名前;
use blitz_design::{MValueObject, M不変Data};

/// @explain 配置情報の一覧の絞り込みとは、一覧のパネルの絞り込みの欄に利用者が入れた文字列のことである。空なら全部の行を出す。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct 配置情報の一覧の絞り込み(String);

impl M不変Data for 配置情報の一覧の絞り込み {}
impl MValueObject for 配置情報の一覧の絞り込み {}

impl 配置情報の一覧の絞り込み {
    pub fn new(文字列: String) -> Self {
        Self(文字列)
    }

    pub fn 表記(&self) -> &str {
        &self.0
    }

    /// @explain 名前が絞り込みの文字列を含むか。大文字と小文字は区別する。絞り込みの文字列が空なら、どの名前も含む。
    pub fn 名前が絞り込みの文字列を含むか(&self, 名前: &画面に出す名前) -> bool {
        名前.表記().contains(self.0.as_str())
    }
}
