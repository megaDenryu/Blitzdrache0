//! アニメーションクリップの生成が返す失敗型。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum アニメーションクリップの生成Error {
    #[error("アニメーションクリップの継続秒が0以上の有限値ではない")]
    継続秒が負か非有限,
}
