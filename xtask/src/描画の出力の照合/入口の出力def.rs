//! 入口の出力: 検収の入口1本を走らせて得た照合の対象の全部。書いたファイルの内容ハッシュと、報告の項目の2つを持つ。
//!
//! 基準の表の書き出しでは同じ入口を2回走らせ、2回とも同じ値を持つものだけを基準として残す。照合では基準の出力を相手の出力と突き合わせる。
//! この2つの操作をこの型が持つのは、どちらもファイルと報告の項目の両方を同じ規則で扱うためである。

use std::collections::{BTreeMap, BTreeSet};

use blitz_asset_compiler::内容ハッシュ;

use super::入口の照合の結果def::入口の照合の結果;
use super::出力の相対パスdef::出力の相対パス;
use super::出力の食い違い::出力の食い違い;
use super::報告の項目def::報告の項目;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 入口の出力 {
    ファイル: BTreeMap<出力の相対パス, 内容ハッシュ>,
    報告: BTreeSet<報告の項目>,
}

impl 入口の出力 {
    pub(super) fn new(ファイル: BTreeMap<出力の相対パス, 内容ハッシュ>, 報告: BTreeSet<報告の項目>) -> Self {
        Self { ファイル, 報告 }
    }

    pub(super) fn ファイルの本数(&self) -> usize {
        self.ファイル.len()
    }

    pub(super) fn 報告の項目の件数(&self) -> usize {
        self.報告.len()
    }

    pub(super) fn 空か(&self) -> bool {
        self.ファイル.is_empty() && self.報告.is_empty()
    }

    pub(super) fn ファイルを並べる(&self) -> impl Iterator<Item = (&出力の相対パス, 内容ハッシュ)> {
        self.ファイル.iter().map(|(相対パス, 値)| (相対パス, *値))
    }

    pub(super) fn 報告を並べる(&self) -> impl Iterator<Item = &報告の項目> {
        self.報告.iter()
    }

    // 2回の両方で同じ値を持つファイルと、両方に現れた報告の項目だけを残す。片方にしか無いものと値の違うものは外す。
    pub(super) fn 二回とも同じものだけ残す(&self, 二回目: &Self) -> Self {
        let ファイル = self.ファイル.iter().filter(|(相対パス, 値)| 二回目.ファイル.get(*相対パス) == Some(値)).map(|(相対パス, 値)| (相対パス.clone(), *値)).collect();
        let 報告 = self.報告.intersection(&二回目.報告).cloned().collect();
        Self { ファイル, 報告 }
    }

    // 2回のどちらかに現れたもののうち、`二回とも同じものだけ残す`が外す件数。外した事実を報告へ出すために数える。
    pub(super) fn 二回で食い違った件数(&self, 二回目: &Self) -> usize {
        let 現れたファイルの本数 = self.ファイル.keys().chain(二回目.ファイル.keys()).collect::<BTreeSet<_>>().len();
        let 現れた項目の件数 = self.報告.union(&二回目.報告).count();
        let 残る件数 = self.二回とも同じものだけ残す(二回目).件数();
        現れたファイルの本数 + 現れた項目の件数 - 残る件数
    }

    // この出力を基準として、照合で走らせた出力と突き合わせる。基準の全件を見て、食い違いを全部並べる。
    pub(super) fn 照合の出力と突き合わせる(&self, 照合: &Self) -> 入口の照合の結果 {
        let mut 食い違い = Vec::new();
        for (相対パス, 基準の値) in &self.ファイル {
            match 照合.ファイル.get(相対パス) {
                None => 食い違い.push(出力の食い違い::ファイルが欠けた { 相対パス: 相対パス.clone() }),
                Some(照合の値) if 照合の値 != 基準の値 => 食い違い.push(出力の食い違い::ファイルの中身が違う {
                    相対パス: 相対パス.clone(),
                    基準の値: *基準の値,
                    照合の値: *照合の値,
                }),
                Some(_) => {}
            }
        }
        食い違い.extend(self.報告.difference(&照合.報告).map(|項目| 出力の食い違い::報告の項目が欠けた { 項目: 項目.clone() }));
        let 基準に無いファイルの本数 = 照合.ファイル.keys().filter(|相対パス| !self.ファイル.contains_key(*相対パス)).count();
        let 基準に無い項目の件数 = 照合.報告.difference(&self.報告).count();
        入口の照合の結果::new(self.件数(), 食い違い, 基準に無いファイルの本数 + 基準に無い項目の件数)
    }

    fn 件数(&self) -> usize {
        self.ファイル.len() + self.報告.len()
    }
}

#[cfg(test)]
#[path = "入口の出力def/入口の出力tests.rs"]
mod 入口の出力tests;
