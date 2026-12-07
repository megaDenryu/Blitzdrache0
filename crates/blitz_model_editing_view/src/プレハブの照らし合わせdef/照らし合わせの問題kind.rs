//! 木の一覧のバッジとインスペクターの件数の欄で共有する、問題の種類と表示。

use blitz_design::{MValueObject, M不変Data};

/// 照らし合わせの問題Kindとは、木の一覧のバッジで知らせる問題の4種類のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 照らし合わせの問題Kind {
    足りない枠,
    見つからない参照,
    範囲の外か選択肢に無い値,
    種類の合わない値,
}

impl M不変Data for 照らし合わせの問題Kind {}
impl MValueObject for 照らし合わせの問題Kind {}

impl 照らし合わせの問題Kind {
    /// 画面で使う種類名と件数。
    pub(crate) fn 件数の表示(self, 件数: usize) -> String {
        let 名前 = match self {
            Self::足りない枠 => "足りない枠",
            Self::見つからない参照 => "見つからない参照",
            Self::範囲の外か選択肢に無い値 => "範囲の外か選択肢に無い値",
            Self::種類の合わない値 => "種類の合わない値",
        };
        件数の表示(名前, 件数)
    }
}

pub(super) fn 件数の表示(名前: &str, 件数: usize) -> String {
    format!("{名前}: {件数}件")
}
