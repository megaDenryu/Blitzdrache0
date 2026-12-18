//! @explain @rejected @coupled 外部の道具の呼び出しError: 開発中のビルドと本番のビルドが呼ぶ外部の道具(cargo・rustc)を起動できなかった理由と、道具が返した出力を読めなかった理由。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。様式は`リリースビルド/error.rs`に倣う。

use std::fmt;

use blitz_file::ルートの生成Error;

#[derive(Debug)]
pub(crate) enum 外部の道具の呼び出しError {
    起動できなかった { 道具: &'static str, エラー: std::io::Error },
    失敗した { 道具: &'static str, 終了状態: String, 標準エラー: String },
    出力を読めない { 道具: &'static str, 事由: String },
    出力のパスを決められなかった { 道具: &'static str, 理由: ルートの生成Error },
}

impl std::error::Error for 外部の道具の呼び出しError {}

impl fmt::Display for 外部の道具の呼び出しError {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::起動できなかった { 道具, エラー } => write!(書き手, "{道具} を起動できなかった: {エラー}"),
            Self::失敗した { 道具, 終了状態, 標準エラー } if 標準エラー.trim().is_empty() => write!(書き手, "{道具} が失敗した({終了状態})"),
            Self::失敗した { 道具, 終了状態, 標準エラー } => write!(書き手, "{道具} が失敗した({終了状態}): {}", 標準エラー.trim()),
            Self::出力を読めない { 道具, 事由 } => write!(書き手, "{道具} の出力を読めない: {事由}"),
            Self::出力のパスを決められなかった { 道具, 理由 } => write!(書き手, "{道具} が出したパスを絶対パスにできない: {理由}"),
        }
    }
}
