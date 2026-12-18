//! @explain @contract @see 人物の名簿と台本: 同じベイクで作った名簿と台本の組。名簿と台本の人物の集合が等しいことを型が保つ。
//! 参照: `_doc/設計/人物定義.md`

use blitz_design::{MValueObject, M不変Data};

use crate::{人物の名簿と台本の生成Error, 人物の識別子, 台本, 置いた人物の名簿};

/// @explain @contract 人物の名簿と台本とは、同じベイクで作った名簿と台本の組のことである。
/// 不変条件: 台本の人物の集合と名簿の人物の集合は等しい。名簿にいて会話を書いていない人物は、場面の無い人物として台本に載る。
#[derive(Debug, Clone, PartialEq)]
pub struct 人物の名簿と台本 {
    名簿: 置いた人物の名簿,
    台本: 台本,
}

impl M不変Data for 人物の名簿と台本 {}
impl MValueObject for 人物の名簿と台本 {}

impl 人物の名簿と台本 {
    /// @explain 人物のいない名簿と空の台本の組。カタログに名簿も台本も無い世界と、カタログを読まない起動は、この組を持つ。
    pub fn 人物のいない組() -> Self {
        Self {
            名簿: 置いた人物の名簿::人物のいない名簿(),
            台本: 台本::空の台本(),
        }
    }

    /// @explain @contract 名簿と台本から作る。名簿と台本の人物の集合が等しくなければ、食い違った人物を全部並べて断る。
    pub fn try_new(名簿: 置いた人物の名簿, 台本: 台本) -> Result<Self, 人物の名簿と台本の生成Error> {
        let 名簿の人物list: Vec<&人物の識別子> = 名簿.人物list().iter().map(|人物| 人物.識別子()).collect();
        let 台本の人物list: Vec<&人物の識別子> = 台本.iter人物の識別子().collect();
        if 名簿の人物list == 台本の人物list {
            return Ok(Self { 名簿, 台本 });
        }
        let 名簿だけにいる人物list = 名簿の人物list.iter().copied().filter(|人物| 台本.場面list(人物).is_none()).cloned().collect();
        let 台本だけにいる人物list = 台本の人物list.iter().copied().filter(|人物| 名簿の人物list.binary_search(人物).is_err()).cloned().collect();
        Err(人物の名簿と台本の生成Error::人物の集合が違う {
            名簿だけにいる人物list,
            台本だけにいる人物list,
        })
    }

    pub fn 名簿(&self) -> &置いた人物の名簿 {
        &self.名簿
    }

    pub fn 台本(&self) -> &台本 {
        &self.台本
    }

    pub fn into名簿と台本(self) -> (置いた人物の名簿, 台本) {
        (self.名簿, self.台本)
    }
}
