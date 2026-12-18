//! @explain @see 台本: ベイクした1つの世界の、進行の定義と、名簿の人物ごとの会話の場面のList。
//! 参照: `_doc/設計/人物定義.md`

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::進行の定義;
use blitz_rpg_conversation::会話の場面の判定対象;

use crate::{人物の台本, 人物の識別子, 台本の場面, 台本の生成Error, 番号付きの台本の場面};

/// @explain @contract 台本とは、ベイクした1つの世界の、進行の定義と、名簿の人物ごとの会話の場面のListの組のことである。
/// 場面の進行の条件は、一緒に持つ進行の定義の番号で書いてあり、この定義と組でしか意味を持たない。
/// 不変条件: 人物は識別子の昇順で重ならない。場面の進行の条件が指す章と時間帯の番号は、進行の定義の章と時間帯の数より小さい。人物ごとの場面のListは書いた順であり、条件が重なる場面は後に書いたものが勝つ。
#[derive(Debug, Clone, PartialEq)]
pub struct 台本 {
    進行の定義: 進行の定義,
    人物ごとの場面: BTreeMap<人物の識別子, Vec<台本の場面>>,
}

impl M不変Data for 台本 {}
impl MValueObject for 台本 {}

impl 台本 {
    /// @explain 章も時間帯も人物も無い台本。人物のいない世界は、この台本を持つ。
    pub fn 空の台本() -> Self {
        Self {
            進行の定義: 進行の定義::default(),
            人物ごとの場面: BTreeMap::new(),
        }
    }

    /// @explain @contract @purpose 進行の定義と人物ごとの台本のListから作る。人物の識別子が重なるか、場面の条件が進行の定義の外の番号を指せば断る。
    /// 人物は識別子の昇順に並べ直す。人物ごとの場面のListは書いた順のまま変えず、場面の条件が重なることは断らない(後に書いた場面が勝つ約束のため)。
    pub fn try_new(進行の定義: 進行の定義, 人物の台本list: Vec<人物の台本>) -> Result<Self, 台本の生成Error> {
        let mut 人物ごとの場面 = BTreeMap::new();
        for 人物の台本 in 人物の台本list {
            let (人物, 場面list) = 人物の台本.into識別子と場面list();
            for 場面 in &場面list {
                check場面の番号が進行の定義に収まること(&進行の定義, &人物, 場面)?;
            }
            if 人物ごとの場面.contains_key(&人物) {
                return Err(台本の生成Error::人物の識別子が重なる { 識別子: 人物 });
            }
            人物ごとの場面.insert(人物, 場面list);
        }
        Ok(Self { 進行の定義, 人物ごとの場面 })
    }

    /// @explain 場面の進行の条件の番号が指す進行の定義。
    pub fn 進行の定義(&self) -> &進行の定義 {
        &self.進行の定義
    }

    /// @explain 人物の場面のList(書いた順)。台本に無い人物なら None を返す。
    pub fn 場面list(&self, 人物: &人物の識別子) -> Option<&[台本の場面]> {
        self.人物ごとの場面.get(人物).map(Vec::as_slice)
    }

    /// @explain 人物の場面を、書いた順に、場面のListでの番号(1から数える)と組にして返す。台本に無い人物は何も返さない。
    pub fn iter番号付きの場面(&self, 人物: &人物の識別子) -> impl Iterator<Item = 番号付きの台本の場面<'_>> {
        self.場面list(人物).unwrap_or_default().iter().enumerate().map(|(位置, 場面)| 番号付きの台本の場面::from場面番号と場面(位置.saturating_add(1), 場面))
    }

    /// @explain 台本に載っている人物の識別子(昇順)。
    pub fn iter人物の識別子(&self) -> impl Iterator<Item = &人物の識別子> {
        self.人物ごとの場面.keys()
    }
}

// @explain @contract 場面の章の範囲の両端と、時間帯の指定の番号が、進行の定義の章と時間帯の数より小さいかを検査する。
fn check場面の番号が進行の定義に収まること(定義: &進行の定義, 人物: &人物の識別子, 場面: &台本の場面) -> Result<(), 台本の生成Error> {
    let 条件 = 場面.進行の条件();
    let 章の数 = 定義.章list().len();
    if let Some(章) = [条件.章().始まり(), 条件.章().終わり()].into_iter().flatten().find(|章| 章.位置() >= 章の数) {
        return Err(台本の生成Error::章の番号が進行の定義の外 { 人物: 人物.clone(), 章, 章の数 });
    }
    let 時間帯の数 = 定義.時間帯list().len();
    if let Some(時間帯) = 条件.時間帯().番号set().into_iter().flatten().find(|時間帯| 時間帯.位置() >= 時間帯の数) {
        return Err(台本の生成Error::時間帯の番号が進行の定義の外 {
            人物: 人物.clone(),
            時間帯: *時間帯,
            時間帯の数,
        });
    }
    Ok(())
}
