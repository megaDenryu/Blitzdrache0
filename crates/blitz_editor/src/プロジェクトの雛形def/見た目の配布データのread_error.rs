//! @explain 新しいプロジェクトへコピーする、建物と動物の見た目の配布データを読めなかった理由。

/// @explain @purpose 見た目の配布データのreadErrorとは、実行ファイルの隣の見た目の配布データを読めなかった理由のことである。どれも、プロジェクトを作る場所でなくエディターの入れ方に原因があるので、書き込む場所の失敗と分けて持つ。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 見た目の配布データのreadError {
    #[error("実行ファイルの場所を決められない: {0}")]
    場所を決められない(blitz_editor_core::ルートの生成Error),
    #[error("実行ファイルの隣の見た目の配布データを読めない: {0}")]
    読めない(std::io::Error),
    #[error("見た目の配布データが実行ファイルのフォルダーの外を指している")]
    外を指す,
    #[error(transparent)]
    取り出せない(#[from] blitz_chunk_editing_core::配布する見た目のreadError),
}
