//! 検査の指摘が見つけた破れを読み手へ説明する文。空の文は読み手に何も伝えないため、生成のときに拒む。

use blitz_design::{MValueObject, M不変Data};

/// 指摘の内容とは、検査の指摘が見つけた破れを読み手へ説明する文のことである。空でない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 指摘の内容 {
    本文: String,
}

impl M不変Data for 指摘の内容 {}
impl MValueObject for 指摘の内容 {}

impl 指摘の内容 {
    /// 文が空でないことを確かめて指摘の内容として包む。
    pub fn try_new(本文: String) -> Result<Self, 指摘の内容の生成Error> {
        if 本文.is_empty() {
            return Err(指摘の内容の生成Error::本文が空である);
        }
        Ok(Self { 本文 })
    }

    /// 指摘の内容の文。
    pub fn 本文(&self) -> &str {
        &self.本文
    }
}

/// 指摘の内容の失敗とは、渡した文が指摘の内容として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 指摘の内容の生成Error {
    /// 空の文は、読み手に何が破れているかを伝えない。
    #[error("指摘の内容の文が空である")]
    本文が空である,
}

impl M不変Data for 指摘の内容の生成Error {}
impl MValueObject for 指摘の内容の生成Error {}
