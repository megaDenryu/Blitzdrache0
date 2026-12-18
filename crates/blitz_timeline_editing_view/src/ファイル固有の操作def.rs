//! @purpose @explain @contract ファイル固有の操作: パネルが番号で指すもの(選択対象と、左ボタンで掴んでいるクリップかシグナルのドラッグ)の組。
//! 選択対象とドラッグは、クリップとシグナルとトラックを番号で指すため、選んだとき・掴んだときのファイルの識別子と更新番号が今の映しているファイルと違えば、外す。この判断は、パネルではなくこの型が持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::左ボタンのドラッグの状態def::左ボタンのドラッグの状態;
use crate::映しているファイルdef::映しているファイル;
use crate::選択対象def::選択対象;

/// @explain ファイル固有の操作とは、選択対象と、左ボタンで掴んでいるものの組のことである。選択対象も掴んでいるものも、映しているファイルが替わるか、ファイルの更新番号が変わると、有効でなくなる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct ファイル固有の操作 {
    選択: Option<選択対象>,
    左ボタン: 左ボタンのドラッグの状態,
}

impl M不変Data for ファイル固有の操作 {}
impl MValueObject for ファイル固有の操作 {}

impl ファイル固有の操作 {
    /// @explain 今映しているファイルに合わせた値。ファイルの識別子か更新番号が合わない選択を外し、合わないクリップとシグナルのドラッグを取りやめる。適用待ちの選択は、コマンドが断られたか当たったかを今のファイルの更新番号で決める。
    #[must_use]
    pub(crate) fn withファイルに揃えた値(self, ファイル: &映しているファイル<'_>) -> Self {
        Self {
            選択: self.選択.and_then(|選択| 選択.withファイルに揃えた値(ファイル)),
            左ボタン: self.左ボタン.withファイルに揃えた値(ファイル),
        }
    }

    /// @explain 選択対象。何も選んでいなければ無い。
    pub(crate) fn 選択(&self) -> Option<選択対象> {
        self.選択
    }

    pub(crate) fn 左ボタンのドラッグの状態(&self) -> 左ボタンのドラッグの状態 {
        self.左ボタン
    }

    #[must_use]
    pub(crate) fn with選択(self, 選択: Option<選択対象>) -> Self {
        Self { 選択, ..self }
    }

    #[must_use]
    pub(crate) fn with左ボタン(self, 左ボタン: 左ボタンのドラッグの状態) -> Self {
        Self { 左ボタン, ..self }
    }
}
