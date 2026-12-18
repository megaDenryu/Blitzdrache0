//! @explain @contract @coupled `cargo xtask building-prefabs` から呼ばれる、置ける建物と動物の見た目のプレハブをプロジェクトフォルダーへ書く入口。
//! 引数を解析し、書き出しを1回呼び、報告を標準出力へ出力するだけである。組み立ても書き込みも、`blitz_assembled_look_export` の `見た目のプレハブの書き出し` が持つ。
//! 終了コードは、0 が成功、1 が失敗(理由の全文を標準エラーへ出力する。書く前の失敗なら何も書かない)、2 が引数の誤りである。

#[path = "引数.rs"]
mod 引数;

use std::process::ExitCode;

use blitz_assembled_look_export::見た目のプレハブの書き出し;
use blitz_editor_core::プロジェクトフォルダー;

const 出力の接頭辞: &str = "[建物と動物の見た目の書き出し]";

fn main() -> ExitCode {
    let 引数list: Vec<String> = std::env::args().skip(1).collect();
    let 指定 = match 引数::try_parse引数(&引数list) {
        Ok(指定) => 指定,
        Err(エラー) => {
            eprintln!("{出力の接頭辞} 引数の誤り: {エラー}\n{}", 引数::使い方);
            return ExitCode::from(2);
        }
    };
    let 書き出し = 見た目のプレハブの書き出し::from材料とプロジェクトと既存の扱い(指定.材料のソースルート, プロジェクトフォルダー::new(指定.プロジェクト), 指定.既存の扱い);
    match 書き出し.try_書き出す() {
        Ok(報告) => {
            for 行 in 報告.to報告の行list() {
                println!("{出力の接頭辞} {行}");
            }
            ExitCode::SUCCESS
        }
        Err(エラー) => {
            eprintln!("{出力の接頭辞} 書き出せなかった: {エラー}");
            ExitCode::FAILURE
        }
    }
}
