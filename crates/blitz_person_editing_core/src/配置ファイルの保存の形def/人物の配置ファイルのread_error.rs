//! 暫定の配置ファイルを読めない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{保存の形のバージョンの確認Error, 読めなかった理由Kind, 読めなかった理由の判定};
use blitz_form_version_json::JSONのparseError;

/// 人物の配置ファイルのreadErrorとは、暫定の配置ファイルの中身を読めない理由のことである。JSON として読めない・バージョン不一致・欄の値が正しくない、の3つに分かれる。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 人物の配置ファイルのreadError {
    /// JSON として読めない。UTF-8 でない内容・知らないキー・欄の型の違い・組のキーが無い内容を含む。行と文字の位置(または桁)は説明の文に含まれる。
    #[error("JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// 配置ファイルの保存の形のバージョンが、読み書きするバージョンと違う。
    #[error("人物の配置ファイルのバージョン不一致: {0}")]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
    /// 配置の欄の値が決まりに合わない。
    #[error("配置の{配置番号}番目の欄 {欄} の値が正しくない: {理由}")]
    欄の値が正しくない {
        /// 値が正しくなかった配置が、配置の配列の何番目か。1から数える。
        配置番号: usize,
        /// 値が正しくなかった欄の名前。
        欄: &'static str,
        /// 決まりに合わない理由の文。
        理由: String,
    },
}

impl M不変Data for 人物の配置ファイルのreadError {}
impl MValueObject for 人物の配置ファイルのreadError {}

impl From<serde_json::Error> for 人物の配置ファイルのreadError {
    fn from(理由: serde_json::Error) -> Self {
        Self::JSONとして読めない { 説明: 理由.to_string() }
    }
}

impl From<JSONのparseError> for 人物の配置ファイルのreadError {
    fn from(理由: JSONのparseError) -> Self {
        Self::JSONとして読めない { 説明: 理由.to_string() }
    }
}

impl 読めなかった理由の判定 for 人物の配置ファイルのreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::バージョン不一致(理由) => 読めなかった理由Kind::バージョン不一致(*理由),
            Self::JSONとして読めない { .. } | Self::欄の値が正しくない { .. } => 読めなかった理由Kind::内容破損,
        }
    }
}
