//! @explain 層の識別子: 層の積み重ねが発行する、層1つを指す整数。発行の規則(次に発行する識別子の持ち方・使い回さないこと)は層の積み重ねが持ち、この型は値と順序だけを持つ。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// @explain @contract 層の識別子とは、層の積み重ねが発行する、層1つを指す整数のことである。消した層の識別子は使い回さない。大小は積み重ねの順と一致するとは限らない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 層の識別子(u32);

impl M不変Data for 層の識別子 {}
impl MValueObject for 層の識別子 {}
impl MEntityIdentifier for 層の識別子 {}

impl 層の識別子 {
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(&self) -> u32 {
        self.0
    }

    // @explain @contract 次に発行する層の識別子。前提: 番号が u32 の上限でない(積み重ねが読み込みで拒む)。このクレートの中だけが使い、外は、積み重ねが発行する次に発行する層の識別子を読む。
    #[must_use]
    pub(crate) fn calc次の識別子(&self) -> Self {
        match self.0.checked_add(1) {
            Some(次の番号) => Self(次の番号),
            None => panic!("層の識別子の番号が u32 の上限に達しており、次の識別子を発行できない。積み重ねが上限の識別子を読み込みで拒む不変条件が破れている"),
        }
    }
}
