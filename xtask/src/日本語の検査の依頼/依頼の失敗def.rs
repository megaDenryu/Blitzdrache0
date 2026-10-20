//! 日本語の検査の依頼Error: `cargo xtask gemini-japanese-check` と `cargo xtask japanese-check-reconcile` が途中で止まった理由と、その人が読む文。
//! 工程から分けるのは、こちらが持つのは失敗の選択肢と `Display` の実装(`.claude/規約/コード/分割.md` の「切り出しの根拠義務」の1号のトレイト実装の分離)であり、工程は失敗を作って返すだけだからである。

use std::fmt;

use super::やり直しの理由def::やり直しの理由;
use super::判定結果のparse_errordef::判定結果のparseError;

/// 検査の依頼が止まった理由。
#[derive(Debug)]
pub(crate) enum 日本語の検査の依頼Error {
    引数を読めない { 理由: String },
    照らし合わせの引数を読めない { 理由: String },
    パスにできない { 表記: String, 理由: String },
    ホームが分からない,
    スクリプトが無い { パス: String },
    Bashが見つからない,
    Bashを起動できない { 誤り: std::io::Error },
    やり直しても応答が得られない { 理由: やり直しの理由, 出力: String },
    ファイルを読めない { パス: String, 誤り: std::io::Error },
    ファイルを消せない { パス: String, 誤り: std::io::Error },
    ファイルに書けない { パス: String, 誤り: std::io::Error },
    判定結果を書き出せない { 誤り: serde_json::Error },
    判定結果を読めない { パス: String, 理由: 判定結果のparseError },
    結果のファイルが書かれていない { パス: String },
}

impl fmt::Display for 日本語の検査の依頼Error {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::引数を読めない { 理由 } => write!(書き先, "{理由}。使い方: cargo xtask gemini-japanese-check <対象のファイル> <結果のjson> [--naming-report <パス>] [--model <モデル>] [--timeout <秒>]"),
            Self::照らし合わせの引数を読めない { 理由 } => write!(書き先, "{理由}。使い方: cargo xtask japanese-check-reconcile <結果のjson>"),
            Self::パスにできない { 表記, 理由 } => write!(書き先, "{表記} をファイルのパスにできない({理由})"),
            Self::ホームが分からない => write!(書き先, "利用者のホームが分からない(環境変数 USERPROFILE も HOME も無い)。Gemini を呼び出すスクリプトの場所を決められない"),
            Self::スクリプトが無い { パス } => write!(書き先, "Gemini を呼び出すスクリプト {パス} が無い"),
            Self::Bashが見つからない => write!(書き先, "Git for Windows の bash が Program Files の下に見つからない。WSL の bash では動かないため、Git for Windows を入れてから再実行する"),
            Self::Bashを起動できない { 誤り } => write!(書き先, "bash を起動できなかった({誤り})"),
            Self::やり直しても応答が得られない { 理由, 出力 } => write!(書き先, "1回やり直しても、{理由}。やり直した回のスクリプトの出力:\n{出力}"),
            Self::ファイルを読めない { パス, 誤り } => write!(書き先, "{パス} を読めなかった({誤り})"),
            Self::ファイルを消せない { パス, 誤り } => write!(書き先, "前の回の結果のファイル {パス} を消せなかった({誤り})"),
            Self::ファイルに書けない { パス, 誤り } => write!(書き先, "{パス} に書けなかった({誤り})"),
            Self::判定結果を書き出せない { 誤り } => write!(書き先, "判定結果を JSON の本文にできなかった({誤り})"),
            Self::判定結果を読めない { パス, 理由 } => write!(書き先, "Gemini が書いた {パス}: {理由}"),
            Self::結果のファイルが書かれていない { パス } => write!(書き先, "Gemini が結果のファイル {パス} を書かなかった"),
        }
    }
}
