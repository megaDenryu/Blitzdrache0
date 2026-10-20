//! 照らし合わせの入口: `cargo xtask japanese-check-reconcile` の入口。起動引数を読み、照らし合わせの係を組んで走らせ、要約か失敗の理由を表示して終了コードを返す。Gemini は呼ばない。

use std::process::ExitCode;

use crate::リポジトリのパス::リポジトリの中の木を組み立てる;

use super::依頼の失敗def::日本語の検査の依頼Error;
use super::照らし合わせの係def::照らし合わせの係;
use super::照らし合わせの引数def::照らし合わせの引数;

/// Gemini が書いた結果の JSON を現物と照らし合わせて書き直し、観点の外の指摘と新しい観点の案を候補置き場へ足す。
pub(crate) fn 日本語の検査の結果を照らし合わせる(引数一覧: &[String]) -> ExitCode {
    match try_起動引数から組む(引数一覧).and_then(|係| 係.try_照らし合わせる()) {
        Ok(要約) => {
            print!("{要約}");
            ExitCode::SUCCESS
        }
        Err(失敗) => {
            eprintln!("[xtask] japanese-check-reconcile: {失敗}");
            ExitCode::FAILURE
        }
    }
}

fn try_起動引数から組む(引数一覧: &[String]) -> Result<照らし合わせの係, 日本語の検査の依頼Error> {
    let 引数 = 照らし合わせの引数::try_parse起動引数(引数一覧)?;
    let リポジトリ = リポジトリの中の木を組み立てる();
    let ルート = リポジトリ.このディレクトリ().clone();
    let 結果 = 引数.try_to結果のファイル(&ルート)?;
    let 候補置き場 = リポジトリ.文書置き場().計画().日本語の観点の候補().clone();
    Ok(照らし合わせの係::new(ルート, 結果, 候補置き場))
}
