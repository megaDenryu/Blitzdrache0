//! 依頼の入口: `cargo xtask gemini-japanese-check` の入口。起動引数を読み、Gemini へ依頼する係を組んで走らせ、要約か失敗の理由を表示して終了コードを返す。

use std::process::ExitCode;

use crate::リポジトリのパス::リポジトリの中の木を組み立てる;

use super::geminiの呼び出しdef::Geminiの呼び出し;
use super::依頼の係def::Geminiへの依頼の係;
use super::依頼の失敗def::日本語の検査の依頼Error;
use super::引数def::日本語の検査の依頼の引数;

/// 1つのファイルの日本語の検査を Gemini へ依頼し、結果の JSON が型として読めることまでを確かめる。
pub(crate) fn 日本語の検査をgeminiへ依頼する(引数一覧: &[String]) -> ExitCode {
    match try_起動引数から組む(引数一覧).and_then(|(係, 呼び出し)| 係.try_依頼する(&呼び出し)) {
        Ok(要約) => {
            print!("{要約}");
            ExitCode::SUCCESS
        }
        Err(失敗) => {
            eprintln!("[xtask] gemini-japanese-check: {失敗}");
            ExitCode::FAILURE
        }
    }
}

fn try_起動引数から組む(引数一覧: &[String]) -> Result<(Geminiへの依頼の係, Geminiの呼び出し), 日本語の検査の依頼Error> {
    let 引数 = 日本語の検査の依頼の引数::try_parse起動引数(引数一覧)?;
    let ルート = リポジトリの中の木を組み立てる().このディレクトリ().clone();
    let ファイル = 引数.try_to読み書きするファイル(&ルート)?;
    let 呼び出し = Geminiの呼び出し::try_環境から組む(ルート, 引数.モデル().clone(), 引数.待つ秒数())?;
    Ok((Geminiへの依頼の係::new(ファイル), 呼び出し))
}
