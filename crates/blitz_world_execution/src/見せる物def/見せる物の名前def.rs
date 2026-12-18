//! @contract 見せる物を指す、空でない所有する名前。ゲームのDLLの中の文字列を借りない。

use crate::見せる名前の生成error::見せる名前の生成Error;

/// @contract 見せる物を指す、空でない所有する名前。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 見せる物の名前 {
    名前: String,
}

impl blitz_design::M不変Data for 見せる物の名前 {}
impl blitz_design::MValueObject for 見せる物の名前 {}

impl 見せる物の名前 {
    /// @contract 所有する文字列から名前を作る。空の文字列は断る。
    pub fn try_from文字列(名前: String) -> Result<Self, 見せる名前の生成Error> {
        if 名前.is_empty() {
            return Err(見せる名前の生成Error::空の名前);
        }
        Ok(Self { 名前 })
    }

    /// @explain 表示と照合に使う名前を貸す。
    pub fn 名前(&self) -> &str {
        &self.名前
    }
}
