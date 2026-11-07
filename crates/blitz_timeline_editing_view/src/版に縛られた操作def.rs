//! 版に縛られた操作: パネルが番号で指すもの(選択対象と、左ボタンで掴んでいるクリップかシグナルのドラッグ)の組。
//! 選択対象とドラッグは、クリップとシグナルとトラックを番号で指すため、選んだとき・掴んだときのファイルの版が今の版と違えば、外す。この判断は、パネルではなくこの型が持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::編集ファイルの版;

use crate::左ボタンのドラッグの状態def::左ボタンのドラッグの状態;
use crate::選択対象def::選択対象;

/// 版に縛られた操作とは、パネルが選択対象と、左ボタンで掴んでいるものの組で、どちらもファイルの版が変わると有効でなくなるもののことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct 版に縛られた操作 {
    選択: Option<選択対象>,
    左ボタン: 左ボタンのドラッグの状態,
}

impl M不変Data for 版に縛られた操作 {}
impl MValueObject for 版に縛られた操作 {}

impl 版に縛られた操作 {
    /// ファイルの今の版に合わせた値。版に合わない選択を外し、版に合わないクリップとシグナルのドラッグを取りやめる。適用待ちの選択は、コマンドが断られたか当たったかをこの版で決める。
    #[must_use]
    pub(crate) fn ファイルの版に合わせた値(self, 今の版: 編集ファイルの版) -> Self {
        Self {
            選択: self.選択.and_then(|選択| 選択.ファイルに合わせた値(今の版)),
            左ボタン: self.左ボタン.版に合わせた値(今の版),
        }
    }

    /// 選択対象。何も選んでいなければ無い。
    pub(crate) fn 選択(&self) -> Option<選択対象> {
        self.選択
    }

    /// 左ボタンで掴んでいるもの。
    pub(crate) fn 左ボタン(&self) -> 左ボタンのドラッグの状態 {
        self.左ボタン
    }

    /// 選択対象だけを替えた値。
    #[must_use]
    pub(crate) fn with選択(self, 選択: Option<選択対象>) -> Self {
        Self { 選択, ..self }
    }

    /// 左ボタンで掴んでいるものだけを替えた値。
    #[must_use]
    pub(crate) fn with左ボタン(self, 左ボタン: 左ボタンのドラッグの状態) -> Self {
        Self { 左ボタン, ..self }
    }
}
