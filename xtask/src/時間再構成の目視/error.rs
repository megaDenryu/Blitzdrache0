//! @rejected @purpose 時間再構成の目視材料の撮影が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`と`テクスチャの圧縮/error.rs`に倣う。
//!
//! 検収の器の破れと判定の破れを選択肢で内包するのは、この入口が絵を撮る工程と判定の工程と外部の道具の起動を
//! 一続きに通すためである。3つを別の型で返すと、通す側が段ごとに変換を書くことになる。
//!
//! 判定でも報告の読み取りでもない破れをここが持つのは、目視見本世界の用意と区画を拡大する道具の起動が、
//! どちらもこの入口だけが行う外部への働きかけだからである。人が読む1文へ写すのは`display`が持つ。

#[path = "error/display.rs"]
mod display;

use blitz_file::{名前の生成Error, 絶対ファイルパス};

use crate::acceptance::{判定Error, 検収Error};

#[derive(Debug)]
pub(super) enum 時間再構成の目視材料の撮影Error {
    検収の器が破れた(検収Error),
    判定が破れた(判定Error),
    目視見本世界を用意できなかった(crate::世界の準備::検収世界の用意Error),
    区画の端を数へ直せなかった { 端の呼び名: &'static str, 端の位置: u32 }, // 切り取る区画の端を、絵の寸法と比べられる数へ直せなかった
    区画を拡大する道具を起こせなかった { 誤り: std::io::Error },            // 撮った絵の一区画を切り取って拡大する外部の道具
    区画を拡大する道具が失敗して終わった { 終了状態: String },
    拡大した絵が書かれていない { パス: 絶対ファイルパス }, // 拡大する道具が成功を返したのに絵のファイルが無い
    時刻の名前をファイル名にできない { 名前: &'static str, 理由: 名前の生成Error },
}

impl std::error::Error for 時間再構成の目視材料の撮影Error {}

impl From<検収Error> for 時間再構成の目視材料の撮影Error {
    fn from(破れ: 検収Error) -> Self {
        Self::検収の器が破れた(破れ)
    }
}

impl From<判定Error> for 時間再構成の目視材料の撮影Error {
    fn from(破れ: 判定Error) -> Self {
        Self::判定が破れた(破れ)
    }
}
