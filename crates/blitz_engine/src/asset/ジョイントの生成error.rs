//! @explain ジョイントの生成が返す失敗型。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ジョイントの生成Error {
    #[error("ジョイントの逆バインド行列に非有限の成分がある")]
    逆バインド行列が非有限,
}
