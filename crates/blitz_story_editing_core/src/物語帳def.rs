//! 物語編集の道具の編集ファイル。検証を通った、登場人物の並びと章の並びと改訂の組である。
//!
//! 検証は `try_new` が唯一の入口として持つ。識別子の型が空を断るため、ここで確かめるのは重ならないことと台詞の話者が登録されていることである。
//! 保存の内容から読むときの空の識別子は、保存の形の素データの変換が `物語帳の検証Error` の空の選択肢で断る。

use std::collections::HashSet;

use blitz_editor_core::ファイルの拡張子;

use crate::{ブロックの中身, ブロック識別子, 改訂, 物語帳の検証Error, 章, 章識別子, 登場人物, 登場人物識別子};

/// 物語帳とは、検証を通った、登場人物の並びと章の並びと改訂の組のことである。台詞の話者は登場人物の並びに在ることが検証済みである。新しく作る物語帳(`Default`)は、改訂0で、登場人物も章も無い。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 物語帳 {
    改訂: 改訂,
    登場人物list: Vec<登場人物>,
    章list: Vec<章>,
}

impl 物語帳 {
    /// 物語帳に付ける拡張子。保存先の選択の画面の絞り込みと、保存先へ拡張子を補うときに使う。
    pub const 保存先の拡張子: ファイルの拡張子 = ファイルの拡張子::new("blitzstory");

    /// 改訂と登場人物の並びと章の並びから、物語帳の不変条件を確かめて物語帳を作る。
    pub fn try_new(改訂: 改訂, 登場人物list: Vec<登場人物>, 章list: Vec<章>) -> Result<Self, 物語帳の検証Error> {
        check登場人物の識別子が重ならない(&登場人物list)?;
        check章とブロックの識別子が重ならない(&章list)?;
        check台詞の話者が登録されている(&登場人物list, &章list)?;
        Ok(Self {
            改訂, 登場人物list, 章list
        })
    }

    /// 改訂(保存の通し番号)。
    pub fn 改訂(&self) -> 改訂 {
        self.改訂
    }

    /// 登場人物の並び。登録した順である。
    pub fn 登場人物list(&self) -> &[登場人物] {
        &self.登場人物list
    }

    /// 章の並び。読む順である。
    pub fn 章list(&self) -> &[章] {
        &self.章list
    }

    /// 登場人物の並びから、識別子が合う登場人物を探す。
    pub fn find登場人物(&self, 識別子: &登場人物識別子) -> Option<&登場人物> {
        self.登場人物list.iter().find(|登場人物| 登場人物.識別子() == 識別子)
    }

    /// 章の並びから、識別子が合う章を探す。
    pub fn find章(&self, 識別子: &章識別子) -> Option<&章> {
        self.章list.iter().find(|章| 章.識別子() == 識別子)
    }

    /// 章の並びから、識別子が合うブロックを持つ章を探す。ブロックの識別子は帳の全体で重ならないため、見つかる章は高々1つである。
    pub fn findブロックを持つ章(&self, 識別子: &ブロック識別子) -> Option<&章> {
        self.章list.iter().find(|章| 章.findブロック(識別子).is_some())
    }

    // 帳を改訂と登場人物の並びと章の並びへ分ける。物語帳の書き換えが、並びの一部を書き換えて組み直すために使う。
    pub(crate) fn into部品(self) -> (改訂, Vec<登場人物>, Vec<章>) {
        (self.改訂, self.登場人物list, self.章list)
    }

    // 前提: 部品は、確かめを通った書き換えを帳から分けた部品へ行った結果であり、物語帳の不変条件を満たす。ここでは確かめ直さない。
    pub(crate) fn from検証を通った部品(改訂: 改訂, 登場人物list: Vec<登場人物>, 章list: Vec<章>) -> Self {
        Self {
            改訂, 登場人物list, 章list
        }
    }
}

fn check登場人物の識別子が重ならない(登場人物list: &[登場人物]) -> Result<(), 物語帳の検証Error> {
    let mut 使用済み = HashSet::new();
    for 登場人物 in 登場人物list {
        if !使用済み.insert(登場人物.識別子()) {
            return Err(物語帳の検証Error::登場人物識別子が重複 {
                識別子: 登場人物.識別子().clone()
            });
        }
    }
    Ok(())
}

fn check章とブロックの識別子が重ならない(章list: &[章]) -> Result<(), 物語帳の検証Error> {
    let (mut 使用済みの章, mut 使用済みのブロック) = (HashSet::new(), HashSet::new());
    for 章 in 章list {
        if !使用済みの章.insert(章.識別子()) {
            return Err(物語帳の検証Error::章識別子が重複 {
                識別子: 章.識別子().clone()
            });
        }
        for ブロック in 章.本文() {
            if !使用済みのブロック.insert(ブロック.識別子()) {
                return Err(物語帳の検証Error::ブロック識別子が重複 {
                    章識別子: 章.識別子().clone(),
                    識別子: ブロック.識別子().clone(),
                });
            }
        }
    }
    Ok(())
}

fn check台詞の話者が登録されている(登場人物list: &[登場人物], 章list: &[章]) -> Result<(), 物語帳の検証Error> {
    let 登録済み: HashSet<&登場人物識別子> = 登場人物list.iter().map(登場人物::識別子).collect();
    for ブロック in 章list.iter().flat_map(章::本文) {
        let ブロックの中身::台詞 { 話者: Some(話者), .. } = ブロック.中身() else {
            continue;
        };
        if !登録済み.contains(話者) {
            return Err(物語帳の検証Error::台詞の話者が未登録 {
                ブロック識別子: ブロック.識別子().clone(),
                話者: 話者.clone(),
            });
        }
    }
    Ok(())
}
