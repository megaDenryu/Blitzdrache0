//! 先頭を選んだ知らせ: 起動時に前回の名前が一覧に無かった事実だけを、最初の読み直しまで保持する。

use crate::再生の層def::一覧を読み直した結果Result;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::再生の選択肢の名前;

/// 先頭を選んだ知らせとは、一覧に無かった前回の名前と、代わりに選んだ先頭の名前の組のことである。
#[derive(Clone, PartialEq)]
pub(super) struct 先頭を選んだ知らせ {
    選んでいた名前: 再生の選択肢の名前,
    選んだ名前: 再生の選択肢の名前,
}
impl M不変Data for 先頭を選んだ知らせ {}
impl MValueObject for 先頭を選んだ知らせ {}

impl 先頭を選んだ知らせ {
    pub(super) fn from結果(結果: &一覧を読み直した結果Result) -> Option<Self> {
        match 結果 {
            一覧を読み直した結果Result::先頭を選んだ { 選んでいた名前, 選んだ名前 } => Some(Self {
                選んでいた名前: 選んでいた名前.clone(),
                選んだ名前: 選んだ名前.clone(),
            }),
            一覧を読み直した結果Result::続ける | 一覧を読み直した結果Result::一覧を読めない => None,
        }
    }

    pub(super) fn into結果(self) -> 一覧を読み直した結果Result {
        一覧を読み直した結果Result::先頭を選んだ {
            選んでいた名前: self.選んでいた名前,
            選んだ名前: self.選んだ名前,
        }
    }
}
