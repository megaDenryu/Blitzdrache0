//! @explain @purpose @see 展開からコピーした止まった所Map: シーンのインスタンスの識別子から、そのインスタンスの止まった所を検索する表。展開の更新番号が替わるたびにコピーし直すだけで、書き換えない。
//! 構造のパネルとゲームオブジェクトのインスペクターが同じ表を持つので、`展開からコピーした止まった所` が `Arc` で共有する。描くたびに行う値の複製が、表の複製でなく参照の数え上げだけで済むようにするためである。
//! 参照: `_doc/設計/シーン構造の実装の設計.md` の判断10の「止まった所」。

use std::collections::BTreeMap;

use blitz_design::M共有される不変Data;
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

use crate::ゲームオブジェクトの形list::いちばん外側のインスタンスの止まった所;

/// @proof @contract 展開からコピーした止まった所Mapとは、シーンのインスタンスの識別子から止まった所を検索する、書き換えない表のことである。
#[derive(Debug, Default)]
pub(crate) struct 展開からコピーした止まった所Map(BTreeMap<ゲームオブジェクトの識別子, いちばん外側のインスタンスの止まった所>);

impl M共有される不変Data for 展開からコピーした止まった所Map {}

impl FromIterator<(ゲームオブジェクトの識別子, いちばん外側のインスタンスの止まった所)> for 展開からコピーした止まった所Map {
    fn from_iter<組のIter: IntoIterator<Item = (ゲームオブジェクトの識別子, いちばん外側のインスタンスの止まった所)>>(組: 組のIter) -> Self {
        Self(組.into_iter().collect())
    }
}

impl 展開からコピーした止まった所Map {
    /// @explain @contract 識別子の止まった所。表に無い識別子なら無い。
    pub(crate) fn find止まった所(&self, 識別子: ゲームオブジェクトの識別子) -> Option<いちばん外側のインスタンスの止まった所> {
        self.0.get(&識別子).copied()
    }
}
