//! @explain 計測用のリリースビルドが返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`に倣う。
//!
//! 「起こせなかった」と「失敗して終わった」の区別は、本番のビルドの構築Error が持つ。直す側が見る場所が違うためである。
//! 前者はcargoが実行環境に無く、後者はコードが通っていない。

use crate::本番のビルド::本番のビルドの構築Error;

#[derive(Debug)]
pub enum 計測用の構築Error {
    本番のビルドを構築できなかった { コマンド名: &'static str, 理由: 本番のビルドの構築Error },
}

impl std::error::Error for 計測用の構築Error {}

impl std::fmt::Display for 計測用の構築Error {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::本番のビルドを構築できなかった { コマンド名, 理由 } => write!(書き手, "{コマンド名}のリリースビルドで止めた(直そうとした版で測れないため): {理由}"),
        }
    }
}
