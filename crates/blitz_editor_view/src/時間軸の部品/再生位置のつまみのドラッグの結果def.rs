//! @explain 再生位置のつまみのドラッグの結果: 目盛りの欄の出来事かEscを受けた後の再生位置のつまみのドラッグと、再生位置を替えるならその時刻の組。

use blitz_design::{MValueObject, M不変Data};
use blitz_timeline::タイムラインの時刻;

use super::再生位置のつまみのドラッグdef::再生位置のつまみのドラッグ;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 再生位置のつまみのドラッグの結果 {
    ドラッグ: 再生位置のつまみのドラッグ,
    再生位置: Option<タイムラインの時刻>,
}

impl M不変Data for 再生位置のつまみのドラッグの結果 {}
impl MValueObject for 再生位置のつまみのドラッグの結果 {}

impl 再生位置のつまみのドラッグの結果 {
    pub(super) fn fromドラッグと再生位置(ドラッグ: 再生位置のつまみのドラッグ, 再生位置: Option<タイムラインの時刻>) -> Self {
        Self { ドラッグ, 再生位置 }
    }

    pub fn ドラッグ(self) -> 再生位置のつまみのドラッグ {
        self.ドラッグ
    }

    /// @explain 更新後の再生位置。変更がなければ無い。
    pub fn 再生位置(self) -> Option<タイムラインの時刻> {
        self.再生位置
    }
}
