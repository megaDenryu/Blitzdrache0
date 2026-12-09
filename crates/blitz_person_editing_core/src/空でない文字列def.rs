//! 空でない文字列: 設定・口調・台詞のように、空でなければ何を書いてもよい人物定義の文章。

use blitz_design::{MValueObject, M不変Data};

use crate::文字列の生成Error;

/// 空でない文字列とは、空でも空白(全角を含む Unicode の空白)だけでもない、改行を含んでよい文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 空でない文字列 {
    文字列: String,
}

impl M不変Data for 空でない文字列 {}
impl MValueObject for 空でない文字列 {}

impl 空でない文字列 {
    /// 文字列から作る。空か空白だけなら断る。
    pub fn try_new(文字列: String) -> Result<Self, 文字列の生成Error> {
        if 文字列.trim().is_empty() {
            return Err(文字列の生成Error::空か空白だけである);
        }
        Ok(Self { 文字列 })
    }

    /// 文字列。
    pub fn 文字列(&self) -> &str {
        &self.文字列
    }
}
