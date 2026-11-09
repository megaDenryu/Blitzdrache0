use crate::ブリッツランチャーのプロジェクトの一覧def::{一覧のreadError, 一覧のwriteError, 一覧の操作Error};
use crate::プロジェクトの目印def::{目印のreadError, 目印のwriteError};
use crate::自分の実行ファイルの起動def::自分の実行ファイルの起動Error;

#[derive(Debug, thiserror::Error)]
pub(super) enum ランチャーの操作Error {
    #[error("プロジェクトの目印を読めない: {0}")]
    目印を読めない(#[from] 目印のreadError),
    #[error("プロジェクトの目印を作れない: {0}")]
    目印を作れない(#[from] 目印のwriteError),
    #[error("プロジェクトの一覧を読み直せないため、操作を当てていない: {0}")]
    一覧を読み直せない(#[from] 一覧のreadError),
    #[error("プロジェクトの一覧を変えられない: {0}")]
    一覧を変えられない(#[from] 一覧の操作Error),
    #[error("プロジェクトの一覧を保存できない: {0}")]
    一覧を保存できない(#[from] 一覧のwriteError),
    #[error("エディターを起動できない: {0}")]
    起動できない(#[from] 自分の実行ファイルの起動Error),
    #[error("フォルダーをOSのファイルの画面で開けない: {0}")]
    フォルダーを開けない(std::io::Error),
    #[error("この表示の行は一覧に無い")]
    行が無い,
    #[error("この行のプロジェクトは開けない。表示した理由を確認してください")]
    開けない行,
}
