//! @explain @contract 観測の番号と観測の区間: 自動露出の一次計測が記録した観測を、0から数えた番号と、番号で区切った区間で指す値。
//! 区間は、ある番号から記録の終わりまでか、記録の始めからある番号の手前までの2通りであり、「区間の終わりが無い」ことを番兵の値で表さない。

use std::ops::Range;

use blitz_design::{MValueObject, M不変Data};

/// @explain 観測の番号とは、自動露出の一次計測が記録した観測を、最初の観測を0として数えた番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub(crate) struct 観測の番号(usize);

impl M不変Data for 観測の番号 {}
impl MValueObject for 観測の番号 {}

impl 観測の番号 {
    pub(crate) const 最初: Self = Self(0);

    pub(super) fn from記録の件数(件数: usize) -> Self {
        Self(件数)
    }
}

/// @explain 観測の区間とは、ある番号の観測から記録の終わりまでか、記録の始めからある番号の観測の手前までのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 観測の区間 {
    番号から記録の終わりまで(観測の番号),
    記録の始めから番号の手前まで(観測の番号),
}

impl M不変Data for 観測の区間 {}
impl MValueObject for 観測の区間 {}

impl 観測の区間 {
    // @explain @contract 記録の添字の範囲へ変換する。終わりは記録の件数で切り、始まりが件数を超える区間は空でなく範囲外として返す(読む側が無いと答える)。
    pub(super) fn 記録の添字の範囲(self, 記録の件数: usize) -> Range<usize> {
        match self {
            Self::番号から記録の終わりまで(観測の番号(始まり)) => 始まり..記録の件数.max(始まり),
            Self::記録の始めから番号の手前まで(観測の番号(終わり)) => 0..終わり.min(記録の件数),
        }
    }
}
