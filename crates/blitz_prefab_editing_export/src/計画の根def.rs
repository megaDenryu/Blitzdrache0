//! @explain 計画の根は親の根と自身の編集用の識別子を結び、実行中に書き換えるローカル変換を保持する。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変換};
use blitz_prefab_editing_core::ローカル変換;

/// @explain 先行順で並ぶ計画の根の列の添字。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 計画の根の添字(usize);

impl 計画の根の添字 {
    pub(crate) const fn new(添字: usize) -> Self {
        Self(添字)
    }

    pub(crate) const fn 添字(self) -> usize {
        self.0
    }
}

impl M不変Data for 計画の根の添字 {}
impl MValueObject for 計画の根の添字 {}

/// @explain プレハブ全体の置き場所、または実行中に動かせるゲームオブジェクト。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 計画の根 {
    /// @contract 添字0。親とゲームオブジェクトを持たず、変換は恒等変換である。
    プレハブ全体,
    /// @explain 親の根から親までの変換と、実行中に書き換えられる自身の変換を持つ。
    ゲームオブジェクト {
        親の根: 計画の根の添字,
        /// @explain プレハブ内の識別子。
        元のゲームオブジェクト: blitz_engine::元のゲームオブジェクトへの経路,
        /// @explain 自身の親の空間の点を親の根の空間へ写す。
        親の根から親までの変換: 変換<ローカル, ローカル>,
        /// @explain 自身の親からの位置、回転、大きさ。
        ローカル変換: ローカル変換,
    },
}

impl M不変Data for 計画の根 {}
impl MValueObject for 計画の根 {}
