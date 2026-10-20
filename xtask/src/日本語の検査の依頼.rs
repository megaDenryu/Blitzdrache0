//! `cargo xtask gemini-japanese-check` の入口。1つのファイルの日本語の識別子とコメントを Gemini(agy)に検査させ、返ってきた指摘を現物と照らし、規約の観点の外の指摘と新しい観点の案を候補置き場へ足す。
//!
//! 手順は観点外のキモイ日本語チェック員の定義(`.claude/agents/観点外のキモイ日本語チェック員.md`)の「Gemini の呼び方」「依頼文」「返ってきた結果の確かめ方」「候補の一覧へ足す」「親へ返すもの」のとおりであり、判断の要らない作業だけをコードで行う。
//! 日本語の良し悪しは Gemini が判定し、このコマンドは判定も対案も変えない。直してよいのは指摘の `場所` の行と、照らし合わせで足す2つの欄だけである。
//! 作業ディレクトリ(リポジトリのルート)・Gemini を呼び出すスクリプト(ホームの下の `.claude/scripts/agy-bash.sh`)・候補置き場(`_doc/計画/日本語の観点の候補.md`)はコードが決める。
//! 結果の JSON の形は、依頼文の雛形(`日本語の検査の依頼/依頼文の雛形.txt`)の見本を写した型(`判定結果def.rs`・`指摘def.rs`)が正本である。書き戻す JSON の欄は、型の欄の定義の順に並ぶ。雛形に無い欄は、読むときに捨てる。

#[path = "日本語の検査の依頼/bashの実行ファイルdef.rs"]
pub(crate) mod bashの実行ファイルdef;
#[path = "日本語の検査の依頼/geminiのモデルdef.rs"]
pub(crate) mod geminiのモデルdef;
#[path = "日本語の検査の依頼/geminiの出力def.rs"]
pub(crate) mod geminiの出力def;
#[path = "日本語の検査の依頼/geminiの呼び出しdef.rs"]
pub(crate) mod geminiの呼び出しdef;
#[path = "日本語の検査の依頼/ファイルの原文def.rs"]
pub(crate) mod ファイルの原文def;
#[path = "日本語の検査の依頼/ファイルの表記def.rs"]
pub(crate) mod ファイルの表記def;
#[path = "日本語の検査の依頼/依頼の失敗def.rs"]
pub(crate) mod 依頼の失敗def;
#[path = "日本語の検査の依頼/依頼文def.rs"]
pub(crate) mod 依頼文def;
#[path = "日本語の検査の依頼/判定結果def.rs"]
pub(crate) mod 判定結果def;
#[path = "日本語の検査の依頼/判定結果のparse_errordef.rs"]
pub(crate) mod 判定結果のparse_errordef;
#[path = "日本語の検査の依頼/場所の表記def.rs"]
pub(crate) mod 場所の表記def;
#[path = "日本語の検査の依頼/対象のファイルの表記def.rs"]
pub(crate) mod 対象のファイルの表記def;
#[path = "日本語の検査の依頼/引数def.rs"]
pub(crate) mod 引数def;
#[path = "日本語の検査の依頼/応答を待つ秒数def.rs"]
pub(crate) mod 応答を待つ秒数def;
#[path = "日本語の検査の依頼/指摘def.rs"]
pub(crate) mod 指摘def;
#[path = "日本語の検査の依頼/指摘の区分def.rs"]
pub(crate) mod 指摘の区分def;
#[path = "日本語の検査の依頼/指摘の照らし合わせdef.rs"]
pub(crate) mod 指摘の照らし合わせdef;
#[path = "日本語の検査の依頼/指摘の種類def.rs"]
pub(crate) mod 指摘の種類def;
#[path = "日本語の検査の依頼/検査で読み書きするファイルdef.rs"]
pub(crate) mod 検査で読み書きするファイルdef;
#[path = "日本語の検査の依頼/検査の係def.rs"]
pub(crate) mod 検査の係def;
#[path = "日本語の検査の依頼/検査の要約def.rs"]
pub(crate) mod 検査の要約def;
#[path = "日本語の検査の依頼/照らし合わせで足す欄def.rs"]
pub(crate) mod 照らし合わせで足す欄def;
#[path = "日本語の検査の依頼/結果の本文の読み方def.rs"]
pub(crate) mod 結果の本文の読み方def;
#[path = "日本語の検査の依頼/行番号def.rs"]
pub(crate) mod 行番号def;
#[path = "日本語の検査の依頼/観点の候補def.rs"]
pub(crate) mod 観点の候補def;
#[path = "日本語の検査の依頼/観点の候補置き場の原文def.rs"]
pub(crate) mod 観点の候補置き場の原文def;

use std::process::ExitCode;

use crate::リポジトリのパス::リポジトリの中の木を組み立てる;
use geminiの呼び出しdef::Geminiの呼び出し;
use 依頼の失敗def::日本語の検査の依頼Error;
use 引数def::日本語の検査の依頼の引数;
use 検査の係def::日本語の検査の係;

pub(crate) fn 日本語の検査をgeminiへ依頼する(引数一覧: &[String]) -> ExitCode {
    match try_起動引数から組む(引数一覧).and_then(|(検査, 呼び出し)| 検査.try_依頼して照らし合わせる(&呼び出し)) {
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

fn try_起動引数から組む(引数一覧: &[String]) -> Result<(日本語の検査の係, Geminiの呼び出し), 日本語の検査の依頼Error> {
    let 引数 = 日本語の検査の依頼の引数::try_parse起動引数(引数一覧)?;
    let リポジトリ = リポジトリの中の木を組み立てる();
    let ルート = リポジトリ.このディレクトリ().clone();
    let ファイル = 引数.try_to読み書きするファイル(&ルート)?;
    let 呼び出し = Geminiの呼び出し::try_環境から組む(ルート.clone(), 引数.モデル().clone(), 引数.待つ秒数())?;
    let 候補置き場 = リポジトリ.文書置き場().計画().日本語の観点の候補().clone();
    Ok((日本語の検査の係::new(ルート, ファイル, 候補置き場), 呼び出し))
}
