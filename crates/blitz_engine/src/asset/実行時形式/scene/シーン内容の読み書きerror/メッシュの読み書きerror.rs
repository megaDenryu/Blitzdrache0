//! @explain シーンのメッシュ(頂点・インデックス)の読み書きで返す失敗型。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum メッシュの読み書きError {
    #[error("メッシュには1頂点以上が必要である")]
    頂点なし,
    #[error("メッシュには1インデックス以上が必要である")]
    インデックスなし,
    #[error("インデックス{インデックス}が頂点数{頂点数}の範囲外である")]
    インデックス範囲外 { インデックス: u32, 頂点数: usize },
}
