//! 保存の内容を人物定義として読めない理由。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{保存の形のバージョンの確認Error, 読めなかった理由Kind, 読めなかった理由の判定};
use blitz_form_version_json::JSONのparseError;

use super::定義した区切り;

/// 人物定義のreadErrorとは、保存の内容を人物定義として読めない理由のことである。JSON として読めない・枠か区切りのバージョン不一致・区切りの形が違う・見出しが無い・欄の値が正しくない、の5つに分かれる。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 人物定義のreadError {
    /// JSON として読めない。UTF-8 でない内容・JSON の形でない内容・最上位がオブジェクトでない内容・同じ区切りを2回書いた内容・組のキーが無い内容を含む。行と文字の位置(または桁)は説明の文に含まれる。
    #[error("JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// 人物定義の枠(最上位)のバージョンが、読み書きするバージョンと違う。
    #[error("人物定義の枠のバージョン不一致: {0}")]
    枠のバージョン不一致(#[from] 保存の形のバージョンの確認Error),
    /// 定義した区切りのバージョンが、読み書きするバージョンと違う。
    #[error("{区切り}の区切りのバージョン不一致: {理由}")]
    区切りのバージョン不一致 {
        /// バージョンが違った区切り。
        区切り: 定義した区切り,
        /// 古いか新しいかの理由。
        理由: 保存の形のバージョンの確認Error,
    },
    /// 定義した区切りの形が違う。知らないキー・欄の型の違い・組のキーが無い区切り・前の書き方のキー `版` を含む。
    #[error("{区切り}の区切りの形が違う: {説明}")]
    区切りの形が違う {
        /// 形が違った区切り。
        区切り: 定義した区切り,
        /// 読めなかった理由の文。
        説明: String,
    },
    /// 見出しの区切りが無い。
    #[error("見出しの区切りが無い")]
    見出しが無い,
    /// 区切りの欄の値が決まりに合わない。
    #[error("{区切り}の区切りの欄 {欄} の値が正しくない: {理由}")]
    欄の値が正しくない {
        /// 値が正しくなかった区切り。
        区切り: 定義した区切り,
        /// 値が正しくなかった欄の名前。入れ子の欄は何番目かを含む。
        欄: String,
        /// 決まりに合わない理由の文。
        理由: String,
    },
}

impl M不変Data for 人物定義のreadError {}
impl MValueObject for 人物定義のreadError {}

impl From<serde_json::Error> for 人物定義のreadError {
    fn from(理由: serde_json::Error) -> Self {
        Self::JSONとして読めない { 説明: 理由.to_string() }
    }
}

impl From<JSONのparseError> for 人物定義のreadError {
    fn from(理由: JSONのparseError) -> Self {
        Self::JSONとして読めない { 説明: 理由.to_string() }
    }
}

impl 人物定義のreadError {
    // 区切りの欄の値を作れなかった理由から、`欄の値が正しくない` を作る。
    pub(super) fn from区切りと欄と理由(区切り: 定義した区切り, 欄: impl Into<String>, 理由: impl fmt::Display) -> Self {
        Self::欄の値が正しくない {
            区切り, 欄: 欄.into(), 理由: 理由.to_string()
        }
    }
}

impl 読めなかった理由の判定 for 人物定義のreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::枠のバージョン不一致(理由) | Self::区切りのバージョン不一致 { 理由, .. } => 読めなかった理由Kind::バージョン不一致(*理由),
            Self::JSONとして読めない { .. } | Self::区切りの形が違う { .. } | Self::見出しが無い | Self::欄の値が正しくない { .. } => 読めなかった理由Kind::内容破損,
        }
    }
}
