//! 面の重心座標で混ぜる値の契約。各値の混ぜ方は、このモジュール内の実装に閉じる。

use blitz_math::{ローカル, 変位};

use crate::{和をそろえる前の重み, 頂点のスキンウェイト};

pub(crate) trait 面の上で混ぜる値: Clone {
    fn calc重心座標で混ぜた(角の値list: [&Self; 3], 重みlist: [f32; 3]) -> Self;
}

impl 面の上で混ぜる値 for 変位<ローカル> {
    fn calc重心座標で混ぜた(角の値list: [&Self; 3], 重みlist: [f32; 3]) -> Self {
        角の値list[0].比で伸ばす(重みlist[0]) + 角の値list[1].比で伸ばす(重みlist[1]) + 角の値list[2].比で伸ばす(重みlist[2])
    }
}

impl 面の上で混ぜる値 for 頂点のスキンウェイト {
    fn calc重心座標で混ぜた(角の値list: [&Self; 3], 重みlist: [f32; 3]) -> Self {
        let 重みlist = 重みlist.map(|重み| match 和をそろえる前の重み::try_from実数(重み) {
            Ok(重み) => 重み,
            Err(理由) => panic!("重心座標の重みは0以上の有限の実数である不変条件が破れている: {理由}"),
        });
        Self::calc重みを付けて混ぜた(角の値list.into_iter().zip(重みlist))
    }
}
