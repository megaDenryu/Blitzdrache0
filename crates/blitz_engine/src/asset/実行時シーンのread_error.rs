//! @explain カタログ経由の実行時シーン読込で返す型付きエラー。

use super::実行時形式のファイルdef::実行時形式のファイルの読み取りError;
use super::{id::アセットID, 実行時形式::アセットの実行時形式の読み書きError};

#[derive(Debug, thiserror::Error)]
pub enum 実行時シーンのreadError {
    #[error("カタログに未登録のアセットID: {0}")]
    カタログ未登録(アセットID),
    #[error("実行時アセットのファイル読込に失敗した: {0}")]
    ファイル読込失敗(#[from] 実行時形式のファイルの読み取りError),
    #[error("実行時アセットの形式検査に失敗した: {0}")]
    形式不正(#[from] アセットの実行時形式の読み書きError),
}
