//! 基準の表のファイル: ラベル1つの基準の表を書くテキストのファイルと、その書式。
//!
//! 書式は1行目に書式の宣言を置き、入口ごとに「入口 <コマンド名>」の行に続けて、ファイル1本につき
//! 「ファイル <16桁の16進の内容ハッシュ> <斜線で区切った相対パス>」、報告の項目1件につき「報告 <項目>」の行を並べる。
//! 人が開いて2つの表の差を目で追えるようにテキストにする。読み戻すときは、知らない入口・同じ入口の2度目・
//! 同じファイルや項目の2度目・どの形にも当たらない行を、行番号を添えて書式の破れにする。黙って読み飛ばさない。

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use blitz_asset_compiler::内容ハッシュ;

use super::入口の出力の定義::入口の出力;
use super::入口の実行係の定義::入口の実行係;
use super::出力の相対パスの定義::出力の相対パス;
use super::基準のラベルの定義::基準のラベル;
use super::基準の表の定義::基準の表;
use super::報告の項目の定義::報告の項目;
use super::検収の入口の定義::検収の入口;
use super::照合のエラーの定義::描画の出力の照合のエラー;

const 書式の宣言: &str = "render-digest-table 1";
const 入口の印: &str = "入口 ";
const ファイルの印: &str = "ファイル ";
const 報告の印: &str = "報告 ";

pub(super) struct 基準の表のファイル(PathBuf);

// 表の本文の1行と、人へ告げる行番号の組。
struct 表の行<'a> {
    行番号: usize,
    文字列: &'a str,
}

impl 基準の表のファイル {
    pub(super) fn ラベルから指す(実行係: &入口の実行係, ラベル: &基準のラベル) -> Self {
        Self(実行係.照合の置き場().join(ラベル.表のファイル名()))
    }

    pub(super) fn 表示用の表記(&self) -> String {
        self.0.display().to_string()
    }

    pub(super) fn 書く(&self, 表: &基準の表) -> Result<(), 描画の出力の照合のエラー> {
        let mut 本文 = format!("{書式の宣言}\n");
        for (入口, 出力) in 表.入口を並べる() {
            本文.push_str(&format!("{入口の印}{入口}\n"));
            for (相対パス, 値) in 出力.ファイルを並べる() {
                本文.push_str(&format!("{ファイルの印}{} {相対パス}\n", 値.十六進の文字列を作る()));
            }
            for 項目 in 出力.報告を並べる() {
                本文.push_str(&format!("{報告の印}{}\n", 項目.文字列()));
            }
        }
        let 書けなかった = |誤り| 描画の出力の照合のエラー::表を書けなかった { パス: self.0.clone(), 誤り };
        if let Some(親) = self.0.parent() {
            std::fs::create_dir_all(親).map_err(書けなかった)?;
        }
        std::fs::write(&self.0, 本文).map_err(書けなかった)
    }

    pub(super) fn 読む(&self) -> Result<基準の表, 描画の出力の照合のエラー> {
        let 本文 = std::fs::read_to_string(&self.0).map_err(|誤り| 描画の出力の照合のエラー::表を読めなかった { パス: self.0.clone(), 誤り })?;
        let mut 行の並び = 本文.lines().enumerate().map(|(位置, 文字列)| 表の行 { 行番号: 位置 + 1, 文字列 });
        if 行の並び.next().map(|行| 行.文字列) != Some(書式の宣言) {
            return Err(self.書式の破れ(1));
        }
        let mut 区画の並び: Vec<(検収の入口, usize, Vec<表の行>)> = Vec::new();
        for 行 in 行の並び {
            if let Some(名前) = 行.文字列.strip_prefix(入口の印) {
                let 入口 = 検収の入口::名前から探す(名前).ok_or_else(|| self.書式の破れ(行.行番号))?;
                区画の並び.push((入口, 行.行番号, Vec::new()));
                continue;
            }
            let 行番号 = 行.行番号;
            区画の並び.last_mut().ok_or_else(|| self.書式の破れ(行番号))?.2.push(行);
        }
        let mut 入口ごとの出力 = BTreeMap::new();
        for (入口, 行番号, 行の並び) in 区画の並び {
            let 出力 = self.区画を読む(行番号, &行の並び)?;
            if 入口ごとの出力.insert(入口, 出力).is_some() {
                return Err(self.書式の破れ(行番号));
            }
        }
        Ok(基準の表::生成する(入口ごとの出力))
    }

    // 入口1本の区画の行を読む。項目が1つも無い区画は、記録が書かないため書式の破れにする。
    fn 区画を読む(&self, 入口の行番号: usize, 行の並び: &[表の行]) -> Result<入口の出力, 描画の出力の照合のエラー> {
        let mut ファイル = BTreeMap::new();
        let mut 報告 = BTreeSet::new();
        for 行 in 行の並び {
            let 破れ = || self.書式の破れ(行.行番号);
            if let Some(残り) = 行.文字列.strip_prefix(ファイルの印) {
                let (値, 相対パス) = 残り.split_once(' ').ok_or_else(破れ)?;
                let 値 = 内容ハッシュ::十六進の文字列から復元する(値).ok_or_else(破れ)?;
                let 相対パス = 出力の相対パス::表の文字列から復元する(相対パス).ok_or_else(破れ)?;
                if ファイル.insert(相対パス, 値).is_some() {
                    return Err(破れ());
                }
            } else if let Some(残り) = 行.文字列.strip_prefix(報告の印) {
                if !報告.insert(報告の項目::表の文字列から復元する(残り).ok_or_else(破れ)?) {
                    return Err(破れ());
                }
            } else {
                return Err(破れ());
            }
        }
        let 出力 = 入口の出力::生成する(ファイル, 報告);
        if 出力.空か() {
            return Err(self.書式の破れ(入口の行番号));
        }
        Ok(出力)
    }

    fn 書式の破れ(&self, 行番号: usize) -> 描画の出力の照合のエラー {
        描画の出力の照合のエラー::表の書式が違う { パス: self.0.clone(), 行番号 }
    }
}
