//! 次の履歴の項目: 開いているファイルで次に戻せる操作の名前と、その有無から導く可否。
use crate::履歴の操作;
#[path = "次の履歴の項目の定義/履歴の操作の名前の定義.rs"]
mod 履歴の操作の名前の定義;
use blitz_design::{MValueObject, M不変Data};
pub use 履歴の操作の名前の定義::履歴の操作の名前;

/// 次の履歴の項目とは、開いているファイルで次に取り消す操作とやり直す操作の名前の組のことである。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 次の履歴の項目 {
    取り消す操作の名前: Option<履歴の操作の名前>,
    やり直す操作の名前: Option<履歴の操作の名前>,
}
impl M不変Data for 次の履歴の項目 {}
impl MValueObject for 次の履歴の項目 {}
impl 次の履歴の項目 {
    /// 項目は両方の操作の名前を受ける。名前が無い操作は戻せない。
    pub fn 生成する(取り消す操作の名前: Option<履歴の操作の名前>, やり直す操作の名前: Option<履歴の操作の名前>) -> Self {
        Self {
            取り消す操作の名前, やり直す操作の名前
        }
    }
    /// 項目は指定した操作の表示用の名前を返す。
    pub fn 操作の名前(&self, 操作: 履歴の操作) -> Option<&履歴の操作の名前> {
        match 操作 {
            履歴の操作::取り消す => self.取り消す操作の名前.as_ref(),
            履歴の操作::やり直す => self.やり直す操作の名前.as_ref(),
        }
    }
    /// 項目は取り消す名前の有無から可否を返す。
    pub fn 取り消せるか(&self) -> bool {
        self.取り消す操作の名前.is_some()
    }
    /// 項目はやり直す名前の有無から可否を返す。
    pub fn やり直せるか(&self) -> bool {
        self.やり直す操作の名前.is_some()
    }
}
