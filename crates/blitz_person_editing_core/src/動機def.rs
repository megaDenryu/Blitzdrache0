//! @explain 動機: 人物のプロフィールの欄の1つ。核と、核を変える手の列を持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::{動機の生成Error, 変える手, 空でない文字列};

/// @proof @contract @purpose 動機とは、人物が何のために動くかを、1つの核と、核を場面に応じて変える手の列で書いたもののことである。核は必ず持ち、変える手は0件でもよい。同じ種類の手は2回書けない。ゲームの台本には載らず、書き手が人物を作るときの手がかりである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 動機 {
    核: 空でない文字列,
    変える手list: Vec<変える手>,
}

impl M不変Data for 動機 {}
impl MValueObject for 動機 {}

impl 動機 {
    /// @explain 核と、書いた順の変える手の列から作る。同じ種類の手が重なっていれば断る。
    pub fn try_new(核: 空でない文字列, 変える手list: Vec<変える手>) -> Result<Self, 動機の生成Error> {
        for (位置, 手) in 変える手list.iter().enumerate() {
            if 変える手list[..位置].iter().any(|前の手| 前の手.種類() == 手.種類()) {
                return Err(動機の生成Error::同じ手が重なっている { 種類: 手.種類() });
            }
        }
        Ok(Self { 核, 変える手list })
    }

    pub fn 核(&self) -> &空でない文字列 {
        &self.核
    }

    /// @explain 核を変える手の列。書いた順である。
    pub fn 変える手list(&self) -> &[変える手] {
        &self.変える手list
    }
}
