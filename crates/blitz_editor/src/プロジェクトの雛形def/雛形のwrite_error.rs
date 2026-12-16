//! 新しいプロジェクトの雛形を書けなかった理由。

use super::見た目の配布データのread_error::見た目の配布データのreadError;
use blitz_editor_core::プロジェクトフォルダーからの相対パス;

/// 雛形のwriteErrorとは、新しいプロジェクトの雛形のフォルダーかファイルを書けなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 雛形のwriteError {
    #[error("素材フォルダーを作れない: {0}")]
    素材フォルダーを作れない(std::io::Error),
    #[error(".gitattributes を書けない: {0}")]
    Gitattributesを書けない(std::io::Error),
    #[error(".gitignore を書けない: {0}")]
    Gitignoreを書けない(std::io::Error),
    #[error(transparent)]
    見た目の配布データを読めない(#[from] 見た目の配布データのreadError),
    #[error("見た目を写す場所を確認できない: {0}")]
    見た目の場所を決められない(#[from] blitz_editor_core::プロジェクトフォルダーからの相対パスの変換Error),
    #[error("見た目を {位置} へ写せない: {理由}")]
    見た目を書けない { 位置: プロジェクトフォルダーからの相対パス, 理由: std::io::Error },
}
