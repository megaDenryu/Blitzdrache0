//! メッシュ頂点属性の生成が返す失敗型。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum メッシュ頂点属性の生成Error {
    #[error("メッシュ頂点属性の位置に非有限の成分がある")]
    位置が非有限,
    #[error("メッシュ頂点属性の法線に非有限の成分がある")]
    法線が非有限,
    #[error("メッシュ頂点属性の接線に非有限の成分がある")]
    接線が非有限,
}
