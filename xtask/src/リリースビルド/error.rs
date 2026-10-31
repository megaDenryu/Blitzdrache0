//! 計測用のリリースビルドが返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`に倣う。
//!
//! 「起こせなかった」と「失敗して終わった」を別の選択肢で持つのは、直す側が見る場所が違うためである。
//! 前者はcargoが実行環境に無く、後者はコードが通っていない。

use crate::本番の漏れの検査::本番の漏れError;

#[derive(Debug)]
pub enum 計測用の構築Error {
    構築の道具cargoを起こせなかった { コマンド名: &'static str, 誤り: std::io::Error },
    構築が失敗して終わった { コマンド名: &'static str, 終了状態: String },
    本番の漏れを検出した { コマンド名: &'static str, 理由: 本番の漏れError },
}

impl std::error::Error for 計測用の構築Error {}

impl std::fmt::Display for 計測用の構築Error {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::構築の道具cargoを起こせなかった { コマンド名, 誤り } => {
                write!(書き手, "{コマンド名}のリリースビルドでcargoを起動できなかった: {誤り}")
            }
            Self::構築が失敗して終わった { コマンド名, 終了状態 } => write!(書き手, "{コマンド名}のリリースビルドが終了コード{終了状態}で失敗した(直そうとした版で測れないためここで止める)"),
            Self::本番の漏れを検出した { コマンド名, 理由 } => write!(書き手, "{コマンド名}のリリースビルドで、本番の漏れの検査が落ちた: {理由}"),
        }
    }
}
