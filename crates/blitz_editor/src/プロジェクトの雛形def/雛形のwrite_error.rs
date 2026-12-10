//! 新しいプロジェクトの雛形を書けなかった理由。

/// 雛形のwriteErrorとは、新しいプロジェクトの雛形のフォルダーかファイルを書けなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 雛形のwriteError {
    #[error("素材フォルダーを作れない: {0}")]
    素材フォルダーを作れない(std::io::Error),
    #[error(".gitattributes を書けない: {0}")]
    Gitattributesを書けない(std::io::Error),
    #[error(".gitignore を書けない: {0}")]
    Gitignoreを書けない(std::io::Error),
}
