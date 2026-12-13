//! 目印の入出力の失敗を、無い・壊れている・保存の形のバージョンが違う、保存できないに分ける型。

use super::プロジェクトの名前の生成Error;
use blitz_editor_core::{プロジェクトの識別子の生成Error, 保存の形のバージョンの確認Error};
use blitz_form_version_json::JSONのparseError;

/// 目印のreadErrorとは、プロジェクトの目印を読めなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 目印のreadError {
    #[error("プロジェクト.blitzproject が無い")]
    目印が無い,
    #[error("プロジェクト.blitzproject を読めない: {0}")]
    ファイルを読めない(std::io::Error),
    #[error("プロジェクト.blitzproject の内容が壊れている: {0}")]
    内容が壊れている(#[from] JSONのparseError),
    #[error("プロジェクト.blitzproject の名前が使えない: {0}")]
    名前が使えない(#[from] プロジェクトの名前の生成Error),
    #[error("プロジェクト.blitzproject の識別子が使えない: {0}")]
    識別子が使えない(#[from] プロジェクトの識別子の生成Error),
    #[error("プロジェクト.blitzproject を読み込まなかった: {}{}", .0, 登録し直す案内(.0))]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
}

/// 古いバージョンか、保存の形のバージョンを持たない前の形式で断ったときだけ、目印を消して登録し直す案内を返す。新しいバージョンで断ったときは、消すと新しい側の目印を失うので案内しない。
fn 登録し直す案内(確認: &保存の形のバージョンの確認Error) -> &'static str {
    match 確認 {
        保存の形のバージョンの確認Error::古いバージョン { .. } | 保存の形のバージョンの確認Error::バージョンを持たない前の形式 { .. } => {
            "。プロジェクト.blitzproject を消してから、ランチャーの「既存のフォルダーを追加」でこのフォルダーを登録し直せば開ける(識別子は新しく作られる)"
        }
        保存の形のバージョンの確認Error::新しいバージョン { .. } => "",
    }
}

/// 目印のwriteErrorとは、目印を新しく保存できなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 目印のwriteError {
    #[error(transparent)]
    名前が使えない(#[from] プロジェクトの名前の生成Error),
    #[error("目印のJSONを書けない: {0}")]
    内容を書けない(#[from] serde_json::Error),
    #[error("目印を保存できない: {0}")]
    ファイルを書けない(#[from] std::io::Error),
}
