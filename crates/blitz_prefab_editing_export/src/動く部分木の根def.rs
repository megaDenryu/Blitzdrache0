//! 計画の根は親の根と自身の編集用の識別子を結び、実行中に書き換えるローカル変換を保持する。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変換};
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, ローカル変換};

/// 先行順で並ぶ計画の根の列の添字。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 計画の根の添字(usize);

impl 計画の根の添字 {
    pub(crate) const fn new(添字: usize) -> Self {
        Self(添字)
    }

    /// 根の列の先頭から数えた位置。
    pub(crate) const fn 添字(self) -> usize {
        self.0
    }
}

impl M不変Data for 計画の根の添字 {}
impl MValueObject for 計画の根の添字 {}

/// プレハブ全体の置き場所、または実行中に動かせるゲームオブジェクト。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum 計画の根 {
    /// 添字0。親とゲームオブジェクトを持たず、変換は恒等変換である。
    プレハブ全体,
    /// 親の根から親までの変換と、実行中に書き換えられる自身の変換を持つ。
    ゲームオブジェクト {
        /// 最も近い祖先の根。
        親の根: 計画の根の添字,
        /// プレハブ内の識別子。
        元のゲームオブジェクト: ゲームオブジェクトの識別子,
        /// 自身の親の空間の点を親の根の空間へ写す。
        親の根から親までの変換: 変換<ローカル, ローカル>,
        /// 自身の親からの位置、回転、大きさ。
        ローカル変換: ローカル変換,
    },
}

impl M不変Data for 計画の根 {}
impl MValueObject for 計画の根 {}
