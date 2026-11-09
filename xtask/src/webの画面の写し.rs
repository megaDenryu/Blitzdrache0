//! `editor-browser` コマンド: ブラウザ側(`editor_browser`)を取り揃えてビルドし、ビルド結果を開発用の実行ファイルの隣の Web の画面のフォルダーへ写す。
//!
//! 写し先は、いまのビルドが使っている出力の木の `debug` の下と、`release` が在ればその下である。エディターは実行ファイルフォルダーの下の Web の画面のフォルダーから画面を配るため、写した後に起動し直さなくても、ブラウザで読み直せば新しい画面が出る。
//! Web の画面のフォルダーの名前は、エディターの実行ファイルのクレートが持つ同じ名前との一致を `cargo xtask conform` が確かめる。インストーラーの組み立ても、同じ名前を ISCC へ渡す。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md`「Web の画面のフォルダーと配信」。

use std::fmt;
use std::process::ExitCode;

use blitz_file::{ルートの生成Error, 絶対ディレクトリパス};

use crate::verify::コード健康診断の出力ルート;
use crate::ブラウザ側の取り揃え::ブラウザ側def::{ブラウザ側, ブラウザ側のビルドError};
use crate::リポジトリのパス::{リポジトリのルート, リポジトリの中の木を組み立てる};

/// Web の画面のフォルダーの名前。エディターは、実行ファイルと同じフォルダの下の、この名前のフォルダから画面を配る。
pub(crate) const WEBの画面のフォルダーの名前: &str = "editor_browser";

pub(crate) fn webの画面をビルドして写す() -> ExitCode {
    match try_ビルドして写す() {
        Ok(写し先一覧) => {
            for 写し先 in &写し先一覧 {
                println!("[xtask] editor-browser: Web の画面を写した: {写し先}");
            }
            println!("[xtask] editor-browser: 成功(エディターを起動し、ブラウザで配信の URL を開くか読み直す)");
            ExitCode::SUCCESS
        }
        Err(失敗) => {
            eprintln!("[xtask] editor-browser: {失敗}");
            ExitCode::FAILURE
        }
    }
}

// ビルドしてから、debug と、在れば release の隣のフォルダーへ写し、写したフォルダーを返す。
fn try_ビルドして写す() -> Result<Vec<絶対ディレクトリパス>, Webの画面の写しError> {
    let ビルド結果 = ブラウザ側::from宣言したパッケージ(リポジトリのルート(), リポジトリの中の木を組み立てる().ブラウザのパッケージ().clone())
        .try_取り揃えてビルドする()
        .map_err(Webの画面の写しError::ビルドできなかった)?;
    let 出力先 = コード健康診断の出力ルート::fromリポジトリのルート().try_いま使っている木の出力先().map_err(Webの画面の写しError::出力の木を決められなかった)?;
    let デバッグのフォルダー = 出力先.デバッグの成果物().webの画面フォルダー().このディレクトリ().clone();
    let リリース = 出力先.リリースの成果物();
    let リリースのフォルダー = リリース.このディレクトリ().在るか().then(|| リリース.webの画面フォルダー().このディレクトリ().clone());
    let 写し先一覧: Vec<絶対ディレクトリパス> = std::iter::once(デバッグのフォルダー).chain(リリースのフォルダー).collect();
    for 写し先 in &写し先一覧 {
        ビルド結果.try_フォルダーへ写す(写し先).map_err(|誤り| Webの画面の写しError::写せなかった { 写し先: 写し先.clone(), 誤り })?;
    }
    Ok(写し先一覧)
}

/// Webの画面の写しErrorとは、ブラウザ側をビルドできなかったか、いまのビルドが使っている出力の木を決められなかったか、ビルド結果を写せなかったことである。
#[derive(Debug)]
enum Webの画面の写しError {
    ビルドできなかった(ブラウザ側のビルドError),
    出力の木を決められなかった(ルートの生成Error),
    写せなかった { 写し先: 絶対ディレクトリパス, 誤り: std::io::Error },
}

impl fmt::Display for Webの画面の写しError {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ビルドできなかった(理由) => write!(書き先, "{理由}"),
            Self::出力の木を決められなかった(理由) => write!(書き先, "いまのビルドが使っている出力の木を決められなかった: {理由}"),
            Self::写せなかった { 写し先, 誤り } => write!(書き先, "ビルド結果を {写し先} へ写せなかった: {誤り}"),
        }
    }
}
