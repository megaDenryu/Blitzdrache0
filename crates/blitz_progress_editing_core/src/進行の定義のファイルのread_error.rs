//! 進行の定義のファイルの中身を読めない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{保存の形のバージョンの確認Error, 読めなかった理由Kind, 読めなかった理由の判定};
use blitz_form_version_json::JSONのparseError;
use blitz_progress::{進行の名前の生成Error, 進行の定義の生成Error};

/// 進行の定義のファイルのreadErrorとは、進行の定義のファイルの中身を読めない理由のことである。JSON として読めない・バージョン不一致・章の名前が正しくない・時間帯の名前が正しくない・名前が重なる、の5つに分かれる。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 進行の定義のファイルのreadError {
    /// JSON として読めない。UTF-8 でない内容・知らないキー・欄の型の違い・組のキーが無い内容を含む。行と文字の位置(または桁)は説明の文に含まれる。
    #[error("JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// 進行の定義のファイルの保存の形のバージョンが、読み書きするバージョンと違う。
    #[error("進行の定義のファイルのバージョン不一致: {0}")]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
    /// 章の List に含まれる名前の1つが、決まりに合わない。
    #[error("章の{何番目}番目の名前が正しくない: {理由}")]
    章の名前が正しくない {
        /// 正しくなかった名前が、章の List の何番目か。1から数える。
        何番目: usize,
        /// 決まりに合わない理由。
        理由: 進行の名前の生成Error,
    },
    /// 時間帯の List に含まれる名前の1つが、決まりに合わない。
    #[error("時間帯の{何番目}番目の名前が正しくない: {理由}")]
    時間帯の名前が正しくない {
        /// 正しくなかった名前が、時間帯の List の何番目か。1から数える。
        何番目: usize,
        /// 決まりに合わない理由。
        理由: 進行の名前の生成Error,
    },
    /// 同じ種類の List の中で名前が重なっている。
    #[error("{0}")]
    名前が重なる(進行の定義の生成Error),
}

impl M不変Data for 進行の定義のファイルのreadError {}
impl MValueObject for 進行の定義のファイルのreadError {}

impl From<serde_json::Error> for 進行の定義のファイルのreadError {
    fn from(理由: serde_json::Error) -> Self {
        Self::JSONとして読めない { 説明: 理由.to_string() }
    }
}

impl From<JSONのparseError> for 進行の定義のファイルのreadError {
    fn from(理由: JSONのparseError) -> Self {
        Self::JSONとして読めない { 説明: 理由.to_string() }
    }
}

impl 読めなかった理由の判定 for 進行の定義のファイルのreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::バージョン不一致(理由) => 読めなかった理由Kind::バージョン不一致(*理由),
            Self::JSONとして読めない { .. } | Self::章の名前が正しくない { .. } | Self::時間帯の名前が正しくない { .. } | Self::名前が重なる(_) => 読めなかった理由Kind::内容破損,
        }
    }
}
