//! @explain 照合の失敗を、ファイルの役割と所有する値だけで読み込み器の外へ返す。

use blitz_dev_build_record::{ビルドの記録との一致の確認Error, 記録されるファイルの役割Kind, 開発中のビルド出力先のパス};
use blitz_file::絶対ファイルパス;
use thiserror::Error;

/// @explain DLL を読み込む前に行う、記録と実際のファイルの照合の失敗。
#[derive(Debug, Clone, Error)]
pub enum ビルドの照合Error {
    /// @explain 現在の実行ファイルの場所か名前を読めない。
    #[error("動いているエディターの場所を読めない: {理由}")]
    実行ファイルの場所 {
        理由: String,
    },
    /// @explain 渡された出力先が、動いているエディターの実行ファイルのディレクトリでない。
    #[error("出力先 {出力先} が、動いているエディター {実行ファイル} と同じディレクトリでない")]
    実行ファイルの隣でない出力先 {
        出力先: String,
        実行ファイル: String,
    },
    /// @explain 記録が無い、読めない、または中身の形が違う(記録のバージョンが違うときを含む)。`cargo xtask playtest-build` を打ち直せば、記録が今の形で書き直される。
    #[error("ビルドの記録を読めない: {理由}。`cargo xtask playtest-build` を打ち直すと、ビルドの記録が今の形で書き直される")]
    ビルドの記録の読み込み {
        理由: String,
    },
    /// @explain 照合の対象を開けないか、内容を読めない。
    #[error("{役割} {ファイル} を照合できない: {理由}")]
    ファイルのread {
        役割: 記録されるファイルの役割Kind,
        ファイル: String,
        理由: String,
    },
    /// @explain 名前か内容がビルドの記録と合わない。どの役割のファイルが名前と内容のどちらで合わないかを持つ。
    #[error("ビルドの記録と合わない: {0}")]
    不一致(ビルドの記録との一致の確認Error),
    /// @explain 書き換えと削除を防ぐ開き方を実装していない OS。
    #[error("試遊の DLL の照合は Windows だけに対応している")]
    未対応のOS,
}

impl ビルドの照合Error {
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

    pub(crate) fn from実行ファイルの隣でない出力先(実行ファイル: &絶対ファイルパス, 出力先: &開発中のビルド出力先のパス) -> Self {
        Self::実行ファイルの隣でない出力先 {
            出力先: 出力先.このディレクトリ().to_string(),
            実行ファイル: 実行ファイル.to_string(),
        }
    }

    /// @explain ゲームのDLLの内容がビルドの記録と違うために断ったか。ほかの役割のファイルの食い違い・名前の食い違い・記録や出力先の誤りでは偽である。
    pub fn ゲームのdllの内容が記録と違うか(&self) -> bool {
        matches!(
            self,
            Self::不一致(ビルドの記録との一致の確認Error::内容が違う {
                役割: 記録されるファイルの役割Kind::ゲームのDLL,
                ..
            })
        )
    }
}
