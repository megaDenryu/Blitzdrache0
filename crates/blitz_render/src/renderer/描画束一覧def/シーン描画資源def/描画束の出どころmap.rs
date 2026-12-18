//! @explain @purpose @contract @see 描画束の出どころMap: 開いている描画束の出どころと、出どころごとに実際にGPU資源を破棄し終えた束のIDの列を持つ型。
//! 列を出どころごとに分けるのは、前の再生の束の実破棄の知らせが、同じ座標の束IDを持つ次の再生へ届かないためである。届くと、次の再生のストリーミングが自分の束の解除と読み違える。
//! 閉じた出どころはMapから消す。閉じた出どころの束が後で実破棄されたときの知らせは、どの列にも積まずに捨てる。閉じた出どころの列を引き取る者はいないためである。
//! 出どころの番号は開くたびに1つずつ進め、使い直さない。
//! 参照: `_doc/設計/試遊の共有の契約の実装の設計.md`「3.1 描画束の出どころ(レンダラー)」

use std::collections::BTreeMap;

use crate::描画束id::{描画束ID, 描画束の出どころID};

pub(in crate::renderer) struct 描画束の出どころMap {
    次に開く出どころ: 描画束の出どころID,
    出どころごとの実破棄済み描画束map: BTreeMap<描画束の出どころID, Vec<描画束ID>>, // 開いている出どころだけをキーに持つ
}

impl 描画束の出どころMap {
    pub(in crate::renderer) fn new() -> Self {
        Self {
            次に開く出どころ: 描画束の出どころID::new(0),
            出どころごとの実破棄済み描画束map: BTreeMap::new(),
        }
    }

    pub(in crate::renderer) fn 出どころを開く(&mut self) -> 描画束の出どころID {
        let 出どころ = self.次に開く出どころ;
        self.次に開く出どころ = 出どころ.次の出どころ();
        self.出どころごとの実破棄済み描画束map.insert(出どころ, Vec::new());
        出どころ
    }

    /// @explain @contract 出どころをMapから消し、その出どころの実破棄済みの列を捨てる。
    /// 注意: 閉じる権利を持つ値(`描画束の出どころの持ち主`)は1つの出どころに1つだけであり、使い切って閉じるため、開いていない出どころを閉じる呼び出しは破られた不変条件である。
    pub(in crate::renderer) fn 出どころを閉じる(&mut self, 出どころ: 描画束の出どころID) {
        if self.出どころごとの実破棄済み描画束map.remove(&出どころ).is_none() {
            panic!("開いていない描画束の出どころ{}を閉じた(出どころの持ち主は1つの出どころに1つだけであり、閉じるメソッドが使い切る)", 出どころ.番号を返す());
        }
    }

    pub(in crate::renderer) fn 開いているか(&self, 出どころ: 描画束の出どころID) -> bool {
        self.出どころごとの実破棄済み描画束map.contains_key(&出どころ)
    }

    /// @explain 実破棄した束のIDを、その束の出どころの列へ積む。出どころを閉じていれば捨てる。
    pub(in crate::renderer) fn 実破棄した描画束を積む(&mut self, 出どころ: 描画束の出どころID, 束: 描画束ID) {
        if let Some(実破棄済みlist) = self.出どころごとの実破棄済み描画束map.get_mut(&出どころ) {
            実破棄済みlist.push(束);
        }
    }

    /// @explain 出どころの実破棄済みの列を受け皿へ移して空にする。開いていない出どころなら何も移さない。
    pub(in crate::renderer) fn 実破棄済みを引き取る(&mut self, 出どころ: 描画束の出どころID, 受け皿: &mut Vec<描画束ID>) {
        if let Some(実破棄済みlist) = self.出どころごとの実破棄済み描画束map.get_mut(&出どころ) {
            受け皿.append(実破棄済みlist);
        }
    }
}
