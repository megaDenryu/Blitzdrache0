//! 軸ごとの倍率の生成が返す失敗型。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 軸ごとの倍率の生成Error {
    #[error("軸ごとの倍率の{添字}番目の成分が非有限である")]
    非有限の成分 { 添字: usize },
}
