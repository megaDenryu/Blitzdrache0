//! @explain カタログの内容(版1から版4)の読み書きで返す失敗型。バイト列の境界の失敗は、そのまま包んで運ぶ。

use super::バイト列の読み書きerror::バイト列の読み書きError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum カタログ内容の読み書きError {
    #[error(transparent)]
    バイト列(#[from] バイト列の読み書きError),
    #[error("カタログのパスをUTF-8で表現できないか、生成物のパスがカタログの並ぶディレクトリからの相対ファイルパスとして読めない")]
    不正なパス,
    #[error("カタログでアセットIDが重複している")]
    カタログID重複,
    #[error("カタログの世界の由来が不正だった: {0}")]
    世界の由来が不正(&'static str),
}
