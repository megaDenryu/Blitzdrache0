//! @explain @contract @see 次の履歴の項目: 編集中のタブのファイル(層6が決める、キーとメニューが効くファイル)で次に戻せる操作の名前と、その有無から導く可否。名前は操作の名前だけであり、ファイルの名前は埋めない。行とボタンへファイルの名前を添えるのは、編集中のタブのファイルの名前と組にした `編集中のタブのファイルの情報` を読む層4である(説明書「2.2 すべての機能とツールバー」「6.4 取り消しとやり直し」)。
use crate::履歴の操作;
#[path = "次の履歴の項目def/履歴の操作の名前def.rs"]
mod 履歴の操作の名前def;
use blitz_design::{MValueObject, M不変Data};
pub use 履歴の操作の名前def::履歴の操作の名前;

/// @explain 次の履歴の項目とは、編集中のタブのファイルで次に取り消す操作とやり直す操作の名前の組のことである。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 次の履歴の項目 {
    取り消す操作の名前: Option<履歴の操作の名前>,
    やり直す操作の名前: Option<履歴の操作の名前>,
}
impl M不変Data for 次の履歴の項目 {}
impl MValueObject for 次の履歴の項目 {}
impl 次の履歴の項目 {
    /// @contract 項目は両方の操作の名前を受ける。名前が無い操作は戻せない。
    pub fn new(取り消す操作の名前: Option<履歴の操作の名前>, やり直す操作の名前: Option<履歴の操作の名前>) -> Self {
        Self {
            取り消す操作の名前, やり直す操作の名前
        }
    }
    pub fn 操作の名前(&self, 操作: 履歴の操作) -> Option<&履歴の操作の名前> {
        match 操作 {
            履歴の操作::取り消す => self.取り消す操作の名前.as_ref(),
            履歴の操作::やり直す => self.やり直す操作の名前.as_ref(),
        }
    }
    /// @explain 指定した操作の表示用の名前の表記を返す。戻せない操作なら無い。
    pub fn 操作の表記(&self, 操作: 履歴の操作) -> Option<&str> {
        self.操作の名前(操作).map(履歴の操作の名前::表記)
    }
    pub fn 取り消せるか(&self) -> bool {
        self.取り消す操作の名前.is_some()
    }
    pub fn やり直せるか(&self) -> bool {
        self.やり直す操作の名前.is_some()
    }
}
