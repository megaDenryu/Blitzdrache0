//! 検査の指摘の破れを直すために読み手が次にする操作を述べる文。空の文は次の操作を決められない報告になるため、生成のときに拒む。

use blitz_design::{MValueObject, M不変Data};

/// 是正方法とは、検査の指摘の破れを直すために読み手が次にする操作を述べる文のことである。空でない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 是正方法 {
    本文: String,
}

impl M不変Data for 是正方法 {}
impl MValueObject for 是正方法 {}

impl 是正方法 {
    /// 文が空でないことを確かめて是正方法として包む。
    pub fn try_new(本文: String) -> Result<Self, 是正方法の生成Error> {
        if 本文.is_empty() {
            return Err(是正方法の生成Error::本文が空である);
        }
        Ok(Self { 本文 })
    }

    /// 是正方法の文。
    pub fn 本文(&self) -> &str {
        &self.本文
    }
}

/// 是正方法の失敗とは、渡した文が是正方法として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 是正方法の生成Error {
    /// 空の文は、読み手に次の操作を伝えない。
    #[error("是正方法の文が空である")]
    本文が空である,
}

impl M不変Data for 是正方法の生成Error {}
impl MValueObject for 是正方法の生成Error {}
