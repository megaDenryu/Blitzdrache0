//! @explain 形式バージョン付きカタログファイルの読込で返す型付きエラー。

use super::実行時形式::アセットの実行時形式の読み書きError;
use super::実行時形式のファイルdef::実行時形式のファイルの読み取りError;

#[derive(Debug, thiserror::Error)]
pub enum 実行時カタログのreadError {
    #[error("実行時カタログのファイル読込に失敗した: {0}")]
    ファイル読込失敗(#[from] 実行時形式のファイルの読み取りError),
    #[error("実行時カタログの形式検査に失敗した: {0}")]
    形式不正(#[from] アセットの実行時形式の読み書きError),
}
