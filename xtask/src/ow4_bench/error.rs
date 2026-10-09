//! 物量計測が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`と`depth_prepass_cost/error.rs`に倣う。
//!
//! 検収の器の破れを選択肢で内包するのは、この入口が起動と報告の読み取りを一続きに通すためである。
//! 折れ点の裁定は人が記録を読んで行うため、判定の破れの選択肢は検証層の指摘の残りだけである。
//!
//! 引数の解釈と支度とファイルの書き出しをここが持つのは、どれも報告の読み取りではないためである。
//! 人が読む1文へ写すのは`display`が持つ。

mod display;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use crate::acceptance::{判定Error, 検収Error};
use crate::release_build::計測用の構築Error;
use crate::shader_copy::シェーダーの一時コピーの生成Error;

#[derive(Debug)]
pub(super) enum 物量計測Error {
    検収の器が破れた(検収Error),
    判定が破れた(判定Error),
    計測用の構築が失敗した(計測用の構築Error),
    シェーダーの一時コピーを作れなかった(シェーダーの一時コピーの生成Error),
    引数の次に値が無い { 引数名: &'static str },
    引数の値を数として読めない { 引数名: &'static str, 語: String },
    チャンクあたり個体数が零である, // 個体が1体も無い物量点は、物量を振ったことにならない
    検証用ソースアセットを生成できなかった,
    物量点の実行時アセットを生成できなかった { チャンクあたり個体数: usize },
    出力先を作れなかった { パス: 絶対ディレクトリパス, 誤り: std::io::Error },
    実行の標準出力を読めなかった { パス: 絶対ファイルパス, 誤り: std::io::Error },
    実行が標本を1つも採れなかった { 名前: String }, // プロセスの実測が空のまま表へ載ると、載っていない値を読むことになる
}

impl std::error::Error for 物量計測Error {}

impl From<検収Error> for 物量計測Error {
    fn from(破れ: 検収Error) -> Self {
        Self::検収の器が破れた(破れ)
    }
}

impl From<判定Error> for 物量計測Error {
    fn from(破れ: 判定Error) -> Self {
        Self::判定が破れた(破れ)
    }
}
