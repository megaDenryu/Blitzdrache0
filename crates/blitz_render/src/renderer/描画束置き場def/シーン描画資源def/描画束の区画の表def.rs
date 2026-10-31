//! 描画束の区画の表: 開いている描画束の区画と、区画ごとに実際にGPU資源を破棄し終えた束のIDの列を持つ型。
//! 列を区画ごとに分けるのは、前の再生の束の実破棄の知らせが、同じ座標の束IDを持つ次の再生へ届かないためである。届くと、次の再生のストリーミングが自分の束の解除と読み違える。
//! 閉じた区画は表から消す。閉じた区画の束が後で実破棄されたときの知らせは、どの列にも積まずに捨てる。閉じた区画の列を引き取る者はいないためである。
//! 区画の番号は開くたびに1つずつ進め、使い直さない。
//! 参照: `_doc/設計/試遊の共有の契約の実装の設計.md`「3.1 描画束の区画(レンダラー)」

use std::collections::BTreeMap;

use crate::draw_bundle_id::{描画束ID, 描画束の区画ID};

pub(in crate::renderer) struct 描画束の区画の表 {
    次に開く区画: 描画束の区画ID,
    区画ごとの実破棄済みMap: BTreeMap<描画束の区画ID, Vec<描画束ID>>, // 開いている区画だけをキーに持つ
}

impl 描画束の区画の表 {
    /// 区画を1つも開いていない表を作る。
    pub(in crate::renderer) fn new() -> Self {
        Self {
            次に開く区画: 描画束の区画ID::new(0),
            区画ごとの実破棄済みMap: BTreeMap::new(),
        }
    }

    /// 新しい区画を開き、そのIDを返す。
    pub(in crate::renderer) fn 区画を開く(&mut self) -> 描画束の区画ID {
        let 区画 = self.次に開く区画;
        self.次に開く区画 = 区画.次の区画();
        self.区画ごとの実破棄済みMap.insert(区画, Vec::new());
        区画
    }

    /// 区画を表から消し、その区画の実破棄済みの列を捨てる。
    /// 注意: 閉じる権利を持つ値(`描画束の区画の持ち主`)は1つの区画に1つだけであり、使い切って閉じるため、開いていない区画を閉じる呼び出しは破られた不変条件である。
    pub(in crate::renderer) fn 区画を閉じる(&mut self, 区画: 描画束の区画ID) {
        if self.区画ごとの実破棄済みMap.remove(&区画).is_none() {
            panic!("開いていない描画束の区画{}を閉じた(区画の持ち主は1つの区画に1つだけであり、閉じる口が使い切る)", 区画.番号を返す());
        }
    }

    pub(in crate::renderer) fn 開いているか(&self, 区画: 描画束の区画ID) -> bool {
        self.区画ごとの実破棄済みMap.contains_key(&区画)
    }

    /// 実破棄した束のIDを、その束の区画の列へ積む。区画を閉じていれば捨てる。
    pub(in crate::renderer) fn 実破棄を知らせる(&mut self, 区画: 描画束の区画ID, 束: 描画束ID) {
        if let Some(列) = self.区画ごとの実破棄済みMap.get_mut(&区画) {
            列.push(束);
        }
    }

    /// 区画の実破棄済みの列を受け皿へ移して空にする。開いていない区画なら何も移さない。
    pub(in crate::renderer) fn 実破棄済みを引き取る(&mut self, 区画: 描画束の区画ID, 受け皿: &mut Vec<描画束ID>) {
        if let Some(列) = self.区画ごとの実破棄済みMap.get_mut(&区画) {
            受け皿.append(列);
        }
    }
}
