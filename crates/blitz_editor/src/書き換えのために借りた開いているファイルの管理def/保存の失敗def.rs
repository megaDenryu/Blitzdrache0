//! 保存の失敗: 開いているファイルの明示の保存が書けなかったことの、お知らせの文と画面の理由の組。
//! 画面の理由を持つのは、保存の失敗の後に続けて知らせる失敗(閉じなかった・作って指せなかった)が、保存できなかった理由を自分の理由として渡すためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::{お知らせの文, 画面の理由};

/// 保存の失敗とは、書けなかった明示の保存について、お知らせ欄に出すお知らせの文と、その理由を値として持ち運ぶ画面の理由の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 保存の失敗 {
    知らせ: お知らせの文,
    理由: 画面の理由,
}

impl M不変Data for 保存の失敗 {}
impl MValueObject for 保存の失敗 {}

impl 保存の失敗 {
    /// お知らせの文と、その理由から作る。
    pub(crate) fn new(知らせ: お知らせの文, 理由: 画面の理由) -> Self {
        Self { 知らせ, 理由 }
    }

    /// お知らせ欄に出すお知らせの文。
    pub(crate) fn 知らせ(&self) -> &お知らせの文 {
        &self.知らせ
    }

    /// 保存できなかった理由。
    pub(crate) fn 理由(&self) -> &画面の理由 {
        &self.理由
    }

    /// お知らせの文を渡し切る。
    pub(crate) fn into知らせ(self) -> お知らせの文 {
        self.知らせ
    }
}
