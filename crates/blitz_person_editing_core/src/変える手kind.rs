//! 変える手Kind: 動機の核を、場面に応じて変えるときの手の種類。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// 変える手Kindとは、人物の動機の核を、場面に応じて変えて見せるときの手の種類のことである。言い回しを変える・核だけ残す・別の場所や人に渡すの3つがある。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 変える手Kind {
    /// 核の言い回しを変える。
    言い回しを変える,
    /// 核だけを残し、ほかを抜く。
    核だけ残す,
    /// 核を別の場所や人に渡す。
    別の場所や人に渡す,
}

impl M不変Data for 変える手Kind {}
impl MValueObject for 変える手Kind {}

impl 変える手Kind {
    /// 3つの手の種類。ファイルに書く名前の一覧を作るときの順である。
    pub const 全部: [Self; 3] = [Self::言い回しを変える, Self::核だけ残す, Self::別の場所や人に渡す];

    /// ファイルに書く、手の名前。
    pub const fn 名前(self) -> &'static str {
        match self {
            Self::言い回しを変える => "言い回しを変える",
            Self::核だけ残す => "核だけ残す",
            Self::別の場所や人に渡す => "別の場所や人に渡す",
        }
    }

    // 手の名前に当たる種類を返す。3つのどれでもなければ None を返す。
    pub(crate) fn find名前が一致する種類(名前: &str) -> Option<Self> {
        Self::全部.into_iter().find(|種類| 種類.名前() == 名前)
    }
}

impl fmt::Display for 変える手Kind {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き先.write_str(self.名前())
    }
}
