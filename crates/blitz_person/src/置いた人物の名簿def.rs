//! @explain @contract @see 置いた人物の名簿: ベイクした1つの世界に置く人物の一覧。識別子が重ならず、識別子の昇順であることを型が保つ。
//! 参照: `_doc/設計/人物定義.md`

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::チャンク一辺;
use blitz_math::大域ワールド位置;

use crate::{置いた人物, 置いた人物の名簿の生成Error};

/// @explain @contract 置いた人物の名簿とは、ベイクした1つの世界に置いた人物の並びのことである。
/// 不変条件: 識別子は重ならない。並び順は識別子の昇順である。人物が1人以上いる名簿は、その世界のチャンクの一辺を持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct 置いた人物の名簿 {
    中身: 名簿の中身,
}

// @purpose @contract 人物がいるときだけ一辺を持つ。「一辺があって人物がいない」「一辺が無くて人物がいる」を型の上で作れなくする。
#[derive(Debug, Clone, PartialEq)]
enum 名簿の中身 {
    人物なし,
    人物あり { 一辺: チャンク一辺, 人物list: Vec<置いた人物> }, // 人物listは空でなく識別子の昇順
}

impl M不変Data for 置いた人物の名簿 {}
impl MValueObject for 置いた人物の名簿 {}

impl 置いた人物の名簿 {
    /// @explain @contract 人物が1人もいない名簿。カタログに名簿が無い世界は、この名簿として読む。
    pub fn 人物のいない名簿() -> Self {
        Self { 中身: 名簿の中身::人物なし }
    }

    /// @explain @contract 一辺と人物の List から作る。識別子が重なれば断る。識別子の昇順に並べ直す。空なら人物のいない名簿と等しい。
    pub fn try_from一辺と人物list(一辺: チャンク一辺, mut 人物list: Vec<置いた人物>) -> Result<Self, 置いた人物の名簿の生成Error> {
        if 人物list.is_empty() {
            return Ok(Self::人物のいない名簿());
        }
        人物list.sort_by(|前, 後| 前.識別子().cmp(後.識別子()));
        let 重なった識別子 = 人物list.iter().zip(人物list.iter().skip(1)).find(|(前, 後)| 前.識別子() == 後.識別子()).map(|(前, _)| 前.識別子().clone());
        if let Some(識別子) = 重なった識別子 {
            return Err(置いた人物の名簿の生成Error::識別子が重なる { 識別子 });
        }
        Ok(Self {
            中身: 名簿の中身::人物あり { 一辺, 人物list }
        })
    }

    /// @explain 置いた人物の一覧(識別子の昇順)。
    pub fn 人物list(&self) -> &[置いた人物] {
        match &self.中身 {
            名簿の中身::人物なし => &[],
            名簿の中身::人物あり { 人物list, .. } => 人物list,
        }
    }

    /// @explain 置いた人物と、その大域の水平位置(高さは0)の組のイテレータ(識別子の昇順)。
    pub fn iter人物と大域の水平位置(&self) -> impl Iterator<Item = (&置いた人物, 大域ワールド位置)> {
        self.一辺と人物list().into_iter().flat_map(|(一辺, 人物list)| 人物list.iter().map(move |人物| (人物, 人物.置いた位置().calc大域の水平位置(一辺))))
    }

    // @explain 人物がいるときだけ、世界のチャンクの一辺と人物の並びを返す。
    pub(crate) fn 一辺と人物list(&self) -> Option<(チャンク一辺, &[置いた人物])> {
        match &self.中身 {
            名簿の中身::人物なし => None,
            名簿の中身::人物あり { 一辺, 人物list } => Some((*一辺, 人物list.as_slice())),
        }
    }
}
