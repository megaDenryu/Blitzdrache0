//! @purpose @explain 前のクリック: 道作成のモードの直前のクリックの時刻と画素の位置。次のクリックがダブルクリックの2回目かを見分けるために持つ。

use std::time::{Duration, Instant};

use blitz_design::{MValueObject, M不変Data};

use super::押した場所def::クリックとみなす画素の数;
use crate::シーンビューの中の画素の位置;

const ダブルクリックの間隔: Duration = Duration::from_millis(500); // 前のクリックからこの時間以内の同じ場所のクリックはダブルクリックの2回目である

/// @explain 前のクリックとは、道作成のモードの直前のクリックの時刻と、そのときのシーンビューの中の画素の位置の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 前のクリック {
    時刻: Instant,
    画素: シーンビューの中の画素の位置,
}

impl M不変Data for 前のクリック {}
impl MValueObject for 前のクリック {}

impl 前のクリック {
    pub(super) fn new(時刻: Instant, 画素: シーンビューの中の画素の位置) -> Self {
        Self { 時刻, 画素 }
    }

    /// @explain 今その画素でしたクリックが、このクリックから間隔以内に同じ場所(4画素以内)を続けて押したダブルクリックの2回目か。
    pub(super) fn 続けて押した二回目か(&self, 今: Instant, 画素: シーンビューの中の画素の位置) -> bool {
        今.duration_since(self.時刻) <= ダブルクリックの間隔 && self.画素.calc点までの画素数(画素) <= クリックとみなす画素の数
    }
}
