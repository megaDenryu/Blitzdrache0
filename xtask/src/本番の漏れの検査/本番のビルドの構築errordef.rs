//! 本番のビルドの構築Error: 本番のビルドを組む工程が返す型付きエラー。
//!
//! 「起こせなかった」と「失敗して終わった」を別の選択肢で持つのは、直す側が見る場所が違うためである。前者は cargo が実行環境に無く、後者はコードが通っていない。
//! 組む前後の検査が落ちた場合は、本番の漏れの検査Error をそのまま包む。

use super::本番のビルドdef::本番のビルド;
use super::本番の漏れの検査errordef::本番の漏れの検査Error;

#[derive(Debug)]
pub enum 本番のビルドの構築Error {
    ビルドの道具cargoを起動できなかった { ビルド: 本番のビルド, エラー: std::io::Error },
    ビルドの道具cargoが失敗して終わった { ビルド: 本番のビルド, 終了状態: String },
    本番の漏れを検出した(本番の漏れの検査Error),
}

impl std::error::Error for 本番のビルドの構築Error {}

impl std::fmt::Display for 本番のビルドの構築Error {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ビルドの道具cargoを起動できなかった { ビルド, エラー } => write!(書き手, "{}のリリースビルドで cargo を起動できなかった: {エラー}", ビルド.名前()),
            Self::ビルドの道具cargoが失敗して終わった { ビルド, 終了状態 } => write!(書き手, "{}のリリースビルドが失敗した({終了状態})", ビルド.名前()),
            Self::本番の漏れを検出した(理由) => write!(書き手, "本番の漏れの検査が落ちた: {理由}"),
        }
    }
}
