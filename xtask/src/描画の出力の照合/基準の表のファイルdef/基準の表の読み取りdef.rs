// @explain 基準の表の読み取りは、入口ごとの区画を検査し、読めない行を行番号付きの破れにする。
use super::super::入口の出力def::入口の出力;
use super::super::出力の相対パスdef::出力の相対パス;
use super::super::基準の表def::基準Map;
use super::super::報告の項目def::報告の項目;
use super::super::検収の入口def::検収の入口;
use super::super::照合error::描画の出力の照合Error;
use super::{ファイルの行の見出し語, 入口の行の見出し語, 報告の行の見出し語, 書式の宣言};
use blitz_asset_compiler::内容ハッシュ;
use blitz_file::絶対ファイルパス;
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct 基準の表の読み取り<'パス> {
    パス: &'パス 絶対ファイルパス,
}

struct 表の行<'本文> {
    行番号: usize,
    文字列: &'本文 str,
}

// @explain 入口の区画は、入口を宣言した行番号と、その入口の出力を宣言する行を保持する。
struct 入口の区画<'本文> {
    入口: 検収の入口,
    行番号: usize,
    行の並び: Vec<表の行<'本文>>,
}

impl<'パス> 基準の表の読み取り<'パス> {
    pub(super) fn fromファイル(パス: &'パス 絶対ファイルパス) -> Self {
        Self { パス }
    }
    pub(super) fn try_本文を読む(&self, 本文: &str) -> Result<基準Map, 描画の出力の照合Error> {
        let mut 行の並び = 本文.lines().enumerate().map(|(位置, 文字列)| 表の行 { 行番号: 位置 + 1, 文字列 });
        if 行の並び.next().map(|行| 行.文字列) != Some(書式の宣言) {
            return Err(self.書式の破れ(1));
        }
        let mut 区画の並び: Vec<入口の区画> = Vec::new();
        for 行 in 行の並び {
            if let Some(名前) = 行.文字列.strip_prefix(入口の行の見出し語) {
                let 入口 = 検収の入口::find名前(名前).ok_or_else(|| self.書式の破れ(行.行番号))?;
                区画の並び.push(入口の区画 {
                    入口, 行番号: 行.行番号, 行の並び: Vec::new()
                });
                continue;
            }
            let 行番号 = 行.行番号;
            区画の並び.last_mut().ok_or_else(|| self.書式の破れ(行番号))?.行の並び.push(行);
        }
        let mut 入口ごとの出力 = BTreeMap::new();
        for 区画 in 区画の並び {
            let 出力 = self.try_区画を読む(区画.行番号, &区画.行の並び)?;
            if 入口ごとの出力.insert(区画.入口, 出力).is_some() {
                return Err(self.書式の破れ(区画.行番号));
            }
        }
        Ok(基準Map::new(入口ごとの出力))
    }

    // @contract 項目が1つも無い区画は照合の基準にならないため、読み取りは書式の破れにする。
    fn try_区画を読む(&self, 入口の行番号: usize, 行の並び: &[表の行]) -> Result<入口の出力, 描画の出力の照合Error> {
        let mut ファイル = BTreeMap::new();
        let mut 報告 = BTreeSet::new();
        for 行 in 行の並び {
            let 破れ = || self.書式の破れ(行.行番号);
            if let Some(残り) = 行.文字列.strip_prefix(ファイルの行の見出し語) {
                let (値, 相対パス) = 残り.split_once(' ').ok_or_else(破れ)?;
                let 値 = 内容ハッシュ::from十六進の文字列(値).ok_or_else(破れ)?;
                let 相対パス = 出力の相対パス::from表の文字列(相対パス).ok_or_else(破れ)?;
                if ファイル.insert(相対パス, 値).is_some() {
                    return Err(破れ());
                }
            } else if let Some(残り) = 行.文字列.strip_prefix(報告の行の見出し語) {
                if !報告.insert(報告の項目::from表の文字列(残り).ok_or_else(破れ)?) {
                    return Err(破れ());
                }
            } else {
                return Err(破れ());
            }
        }
        let 出力 = 入口の出力::new(ファイル, 報告);
        if 出力.空か() {
            return Err(self.書式の破れ(入口の行番号));
        }
        Ok(出力)
    }

    fn 書式の破れ(&self, 行番号: usize) -> 描画の出力の照合Error {
        描画の出力の照合Error::表の書式が違う { パス: self.パス.clone(), 行番号 }
    }
}
