//! 照合の失敗を、ファイルの役割と所有する文字列だけで読み込み器の外へ返す。

use blitz_dev_build_record::{ファイルの記載, 記録されるファイルの役割Kind};
use blitz_file::絶対ファイルパス;
use thiserror::Error;

/// DLL を読み込む前に行う、記録と実際のファイルの照合の失敗。
#[derive(Debug, Clone, Error)]
pub enum ビルドの照合Error {
    /// 現在の実行ファイルの場所か名前を読めない。
    #[error("動いているエディターの場所を読めない: {理由}")]
    実行ファイルの場所 {
        /// 事由の所有する文字列。
        理由: String,
    },
    /// 記録が無い、読めない、または中身の形が違う。
    #[error("ビルドの記録を読めない: {理由}")]
    ビルドの記録の読み込み {
        /// 事由の所有する文字列。
        理由: String,
    },
    /// 照合の対象を開けないか、内容を読めない。
    #[error("{役割} {ファイル} を照合できない: {理由}")]
    ファイルのread {
        /// 確かめるファイルの役割。
        役割: 記録されるファイルの役割Kind,
        /// 対象のファイルの表記。
        ファイル: String,
        /// 入出力の失敗の表記。
        理由: String,
    },
    /// 名前か内容がビルドの記録と合わない。
    #[error("{役割} {ファイル} がビルドの記録と合わない: {理由}")]
    不一致 {
        /// 合わなかったファイルの役割。
        役割: 記録されるファイルの役割Kind,
        /// 合わなかったファイル名。
        ファイル: String,
        /// 名前か内容の食い違いの表記。
        理由: String,
    },
    /// 書き換えと削除を防ぐ開き方を実装していない OS。
    #[error("試遊の DLL の照合は Windows だけに対応している")]
    未対応のOS,
}

impl ビルドの照合Error {
    pub(crate) fn from実行ファイルのエラー(エラー: impl std::fmt::Display) -> Self {
        Self::実行ファイルの場所 { 理由: エラー.to_string() }
    }

    pub(crate) fn from記録の読み込みのエラー(エラー: impl std::fmt::Display) -> Self {
        Self::ビルドの記録の読み込み { 理由: エラー.to_string() }
    }

    pub(crate) fn fromファイルのreadのエラー(役割: 記録されるファイルの役割Kind, ファイル: &絶対ファイルパス, エラー: impl std::fmt::Display) -> Self {
        Self::ファイルのread {
            役割,
            ファイル: ファイル.to_string(),
            理由: エラー.to_string(),
        }
    }

    pub(crate) fn from不一致(実際: &ファイルの記載, エラー: impl std::fmt::Display) -> Self {
        Self::不一致 {
            役割: 実際.役割(),
            ファイル: 実際.ファイル名().to_string(),
            理由: エラー.to_string(),
        }
    }
}
