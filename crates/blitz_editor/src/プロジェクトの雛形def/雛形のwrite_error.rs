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
    #[error("実行ファイルの場所を決められない: {0}")]
    配布データの場所を決められない(blitz_editor_core::ルートの生成Error),
    #[error("実行ファイルの隣の見た目の配布データを読めない: {0}")]
    配布データを読めない(std::io::Error),
    #[error("見た目の配布データが実行ファイルのフォルダーの外を指している")]
    配布データが外を指す,
    #[error(transparent)]
    見た目の一式を取り出せない(#[from] blitz_chunk_editing_core::配布する見た目のreadError),
    #[error("見た目を写す場所を確認できない: {0}")]
    見た目の場所を決められない(#[from] blitz_editor_core::プロジェクトフォルダーからの相対パスの変換Error),
    #[error("見た目を {位置} へ写せない: {理由}")]
    見た目を書けない { 位置: String, 理由: std::io::Error },
}
