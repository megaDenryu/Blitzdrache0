//! @rejected @explain 高さ場の実行時形式の読み書きで返す型付きエラー。共通ヘッダーと境界検査の失敗、高さ場そのものの検査の失敗の2つを畳む。
//!
//! 高さ場の変種を`アセットの実行時形式の読み書きError`へ足さないのは、アセット種別を1つ足すたびに膨らむ形にすると、
//! シーンの検査とカタログの検査と高さ場の検査が1つの語彙へ混ざるためである。
//! 種別ごとの検査はこの型のように種別ごとの語彙へ置き、共通ヘッダーの失敗を選択肢として畳み込む。

use super::アセットの実行時形式の読み書きError;
use super::バイト列の読み書きerror::バイト列の読み書きError;
use super::共通ヘッダーの読み書きerror::共通ヘッダーの読み書きError;
use crate::高さ場::高さ場の生成Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 高さ場の実行時形式の読み書きError {
    #[error(transparent)]
    共通形式の失敗(#[from] アセットの実行時形式の読み書きError),
    #[error(transparent)]
    高さ場の内容の失敗(#[from] 高さ場の生成Error),
}

impl From<共通ヘッダーの読み書きError> for 高さ場の実行時形式の読み書きError {
    fn from(エラー: 共通ヘッダーの読み書きError) -> Self {
        Self::共通形式の失敗(エラー.into())
    }
}

impl From<バイト列の読み書きError> for 高さ場の実行時形式の読み書きError {
    fn from(エラー: バイト列の読み書きError) -> Self {
        Self::共通形式の失敗(エラー.into())
    }
}
