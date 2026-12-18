//! @explain 平行投影の完全な描き方の検証計画の判定が落ちた理由から、起動エラーのピクセル判定の失敗を作る。

use super::起動Error;

impl 起動Error {
    /// @explain @purpose 理由の先頭に判定の名前を付け、どの判定の失敗かを読めるようにする。
    pub(crate) fn from平行投影の完全な描き方の判定失敗(理由: String) -> Self {
        Self::ピクセル判定失敗(format!("平行投影の完全な描き方: {理由}"))
    }
}
