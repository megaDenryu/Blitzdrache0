//! @explain @external JSONの位置: 読めなかった JSON の中での、行と文字の位置。
//!
//! serde_json が数える列は、その行の先頭からのバイト数である。利用者がエディターで数えるのは文字数なので、読めなかった入力のバイト列から文字数へ数え直す。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract JSONの位置とは、読めなかった JSON の中での行と、その行の先頭から何文字目かのことである。どちらも1から数え、文字は Unicode の文字である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct JSONの位置 {
    行: usize,
    文字目: usize,
}

impl M不変Data for JSONの位置 {}
impl MValueObject for JSONの位置 {}

impl JSONの位置 {
    /// @explain serde_json が返したエラーの行と列、および読もうとした入力のバイト列から、利用者が数える位置を計算する。エラーが位置を持たないとき(JSON の値から読んだときなど)は `None` を返す。
    pub(crate) fn from理由と入力(理由: &serde_json::Error, 入力: &[u8]) -> Option<Self> {
        let 行 = 理由.line();
        if 行 == 0 {
            return None;
        }
        let 行のバイト列 = 入力.split(|バイト| *バイト == b'\n').nth(行 - 1).unwrap_or_default();
        let mut 残り = 理由.column().min(行のバイト列.len());
        let mut 文字目 = 0;
        for 断片 in 行のバイト列.utf8_chunks() {
            let 正しい文字列 = 断片.valid();
            if 残り <= 正しい文字列.len() {
                // @explain UTF-8 の1文字の途中で列の位置が終わるなら、その文字の手前までを数える。
                let 境目 = 正しい文字列.floor_char_boundary(残り);
                文字目 += 正しい文字列[..境目].chars().count();
                break;
            }
            文字目 += 正しい文字列.chars().count() + usize::from(!断片.invalid().is_empty());
            残り = 残り.saturating_sub(正しい文字列.len() + 断片.invalid().len());
        }
        Some(Self { 行, 文字目: 文字目.max(1) })
    }
}

impl fmt::Display for JSONの位置 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "{}行目の{}文字目", self.行, self.文字目)
    }
}
