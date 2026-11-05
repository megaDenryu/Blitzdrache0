//! クリップとシグナルの種類を名指す名前。何を動かす種類かはこのクレートが知らず、呼ぶ側の登録簿が名前で種類を探す。

use blitz_design::{MValueObject, M不変Data};

/// 種類の名前とは、クリップまたはシグナルがどの種類であるかを名指す、空でない文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 種類の名前(String);

impl M不変Data for 種類の名前 {}
impl MValueObject for 種類の名前 {}

impl 種類の名前 {
    /// 文字列が空でないことを確かめて、種類の名前を作る。種類が無いことは名前の無さ(`Option`)で表し、空の文字列では表さない。
    pub fn try_from文字列(文字列: String) -> Result<Self, 種類の名前の生成Error> {
        if 文字列.is_empty() {
            return Err(種類の名前の生成Error::空である);
        }
        Ok(Self(文字列))
    }

    /// 種類の名前を文字列で読む。
    pub fn 文字列(&self) -> &str {
        &self.0
    }
}

/// 種類の名前の生成Errorとは、渡した文字列が種類の名前として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 種類の名前の生成Error {
    /// 文字列が空である。
    #[error("種類の名前が空である(種類が無いことは名前の無さで表す)")]
    空である,
}

impl M不変Data for 種類の名前の生成Error {}
impl MValueObject for 種類の名前の生成Error {}
