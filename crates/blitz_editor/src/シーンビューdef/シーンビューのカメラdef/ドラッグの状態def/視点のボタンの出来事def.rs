//! @explain 視点のボタンの出来事: 押したボタンが視点をどう動かすか(視点のドラッグ)と、そのボタンを欄の上で押したか・欄の外で押したか・放したかを分ける値。
//! ドラッグの状態は、欄の上で押した出来事でドラッグを始め、放した出来事で終える。

use blitz_design::{MValueObject, M不変Data};

use crate::シーンビューdef::押したボタン;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 視点のドラッグ {
    その場で見回す,
    注視点のまわりを回す,
    平行に動かす,
    寄る,
}

impl M不変Data for 視点のドラッグ {}
impl MValueObject for 視点のドラッグ {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 視点のボタンの出来事 {
    欄の上で押した(視点のドラッグ),
    欄の外で押した(視点のドラッグ),
    放した(視点のドラッグ),
    視点に関わらない,
}

impl M不変Data for 視点のボタンの出来事 {}
impl MValueObject for 視点のボタンの出来事 {}

impl 視点のボタンの出来事 {
    /// @explain ボタンの押し下げを、押した場所が欄の上かで分ける。視点を動かすボタンでなければ、視点に関わらない。
    pub(crate) fn from押し下げ(ボタン: 押したボタン, 欄の上か: bool) -> Self {
        match (ボタン, 欄の上か) {
            (押したボタン::視点(ドラッグ), true) => Self::欄の上で押した(ドラッグ),
            (押したボタン::視点(ドラッグ), false) => Self::欄の外で押した(ドラッグ),
            (押したボタン::左 | 押したボタン::ほか, _) => Self::視点に関わらない,
        }
    }

    /// @explain ボタンを放したことを分ける。視点を動かすボタンでなければ、視点に関わらない。
    pub(crate) fn from放したこと(ボタン: 押したボタン) -> Self {
        match ボタン {
            押したボタン::視点(ドラッグ) => Self::放した(ドラッグ),
            押したボタン::左 | 押したボタン::ほか => Self::視点に関わらない,
        }
    }
}
