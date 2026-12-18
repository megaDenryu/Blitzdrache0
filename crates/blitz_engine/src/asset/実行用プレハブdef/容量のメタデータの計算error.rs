//! @explain 実行用プレハブの容量のメタデータを数えるときの失敗。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 容量のメタデータの計算Error {
    #[error("実行用プレハブの容量のメタデータの件数かバイト数をu64で表現できない")]
    件数超過,
}
