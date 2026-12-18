//! @explain 時間と長さに上限を掛けて接続から1行を読んだときの失敗。

/// @proof 行のreadErrorとは、接続から改行までの1行を、時間の上限と長さの上限の内側で読めなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(super) enum 行のreadError {
    #[error("読み取りの時間の上限を超えた")]
    時間切れ,
    #[error("改行より前に接続が閉じられた")]
    接続が閉じられた,
    #[error("1行の長さが上限を超えた")]
    行が長すぎる,
    #[error("接続の入出力に失敗した: {説明}")]
    入出力の失敗 { 説明: String },
}
