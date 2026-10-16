//! ゲームの周期: ゲームが「何刻みに1回回す処理」を宣言する仕組み。ゲームは周期の選択肢を列挙で持ち、その列挙が
//! `ゲームの周期`を実装して、選択肢ごとの間隔を宣言の並びとして答える。周期を数えるのは世界実行であり、固定刻みの番号が
//! 間隔の倍数の刻みで(番号0の刻みを含む。起動直後の刻みでは全部の周期が回る)、宣言の並びの順に`step周期`を呼ぶ。
//! 同じ刻みで複数の周期が重なったときの順は宣言の並びの順である。処理の中に`番号 % N`のような周期の判定を書かないため、
//! 判定はこの型と固定刻みの番号の口だけが持つ。
//! 参照: `_doc/設計/ゲームの実行の形の作り直しの実装の設計.md`「この刻み・物理の境目・周期・描画への供給」。

use std::num::NonZeroU64;

use blitz_design::{MValueObject, M不変Data};

use crate::app::{固定刻みの番号, 正の刻みの本数};

/// ゲームが周期を宣言する列挙が実装するトレイト。`宣言の並び`の順が、同じ刻みに重なった周期を回す順である。
pub(crate) trait ゲームの周期: Copy + 'static {
    const 宣言の並び: &'static [周期の宣言<Self>];
}

/// 周期の選択肢と、その周期を何刻みに1回回すかの組。
#[derive(Debug, Clone, Copy)]
pub(crate) struct 周期の宣言<周期> {
    周期: 周期,
    間隔: 周期の間隔,
}

impl<周期: Copy> M不変Data for 周期の宣言<周期> {}

impl<周期: Copy> 周期の宣言<周期> {
    pub(crate) const fn new(周期: 周期, 間隔: 周期の間隔) -> Self {
        Self { 周期, 間隔 }
    }

    pub(in crate::世界実行def) fn 周期(&self) -> 周期 {
        self.周期
    }

    /// この番号の刻みでこの周期を回すか。番号が間隔の倍数の刻みで回す。
    pub(in crate::世界実行def) fn この番号の刻みで回すか(&self, 番号: 固定刻みの番号) -> bool {
        番号.本数の倍数の番号か(self.間隔.0)
    }
}

/// 周期の間隔: 何刻みに1回回すかの刻みの本数。0刻みに1回は意味を持たないため、0を作れない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 周期の間隔(正の刻みの本数);

impl M不変Data for 周期の間隔 {}
impl MValueObject for 周期の間隔 {}

impl 周期の間隔 {
    /// 宣言の並びの定数を組むために`const`で作る。0刻みを渡したら宣言の誤りであり、定数の評価で止める。
    pub(crate) const fn from刻みの本数(本数: u64) -> Self {
        match NonZeroU64::new(本数) {
            Some(本数) => Self(正の刻みの本数::new(本数)),
            None => panic!("周期の間隔に0刻みを渡した(何刻みに1回回すかは1以上である)"),
        }
    }
}

/// 周期を持たないゲームが使う、選択肢を持たない周期。宣言の並びは空であり、`step周期`は呼ばれない。
#[derive(Debug, Clone, Copy)]
pub(crate) enum 周期を持たないKind {}

impl ゲームの周期 for 周期を持たないKind {
    const 宣言の並び: &'static [周期の宣言<Self>] = &[];
}
