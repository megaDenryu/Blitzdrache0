//! 見せる物の名前と見せる欄の名前の組。書き込みの命令の書き込み先であり、エラーが指す欄であり、エディターが欄を区別する識別子でもある。

use crate::見せる物def::見せる物の名前;

use super::見せる欄の名前;

/// 見せる物1つと、その物の中の見せる欄1つを指す組。2つの名前は必ず揃って現れるため、1つの値にする。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 見せる欄の指し先 {
    物の名前: 見せる物の名前,
    欄の名前: 見せる欄の名前,
}

impl blitz_design::M不変Data for 見せる欄の指し先 {}
impl blitz_design::MValueObject for 見せる欄の指し先 {}

impl 見せる欄の指し先 {
    /// 見せる物の名前と、その物の中の見せる欄の名前から組を作る。
    pub fn from物の名前と欄の名前(物の名前: 見せる物の名前, 欄の名前: 見せる欄の名前) -> Self {
        Self { 物の名前, 欄の名前 }
    }

    /// 指す見せる物の名前を貸す。
    pub fn 物の名前(&self) -> &見せる物の名前 {
        &self.物の名前
    }

    /// 指す見せる欄の名前を貸す。
    pub fn 欄の名前(&self) -> &見せる欄の名前 {
        &self.欄の名前
    }
}
