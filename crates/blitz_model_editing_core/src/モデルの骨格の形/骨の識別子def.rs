//! 骨の識別子: 骨格が発行する、骨1本を指す整数。発行の規則(次に発行する識別子の持ち方・使い回さないこと)は骨格が持ち、この型は値と順序だけを持つ。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// 骨の識別子とは、骨格が発行する、骨1本を指す整数のことである。消した骨の識別子は使い回さない。骨の並びの添字ではないので、骨を消しても並べ替えても、ほかの骨の識別子は変わらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 骨の識別子(u32);

impl M不変Data for 骨の識別子 {}
impl MValueObject for 骨の識別子 {}
impl MEntityIdentifier for 骨の識別子 {}

impl 骨の識別子 {
    /// 番号から骨の識別子を作る。
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    /// 骨の識別子の番号。
    pub const fn 番号(&self) -> u32 {
        self.0
    }

    // 次に発行する骨の識別子。前提: 番号が u32 の上限でない(骨格が作るときに拒む)。
    #[must_use]
    pub(crate) fn calc次の識別子(&self) -> Self {
        match self.0.checked_add(1) {
            Some(次の番号) => Self(次の番号),
            None => panic!("骨の識別子の番号が u32 の上限に達しており、次の識別子を発行できない。骨格が上限の識別子を拒む不変条件が破れている"),
        }
    }
}
