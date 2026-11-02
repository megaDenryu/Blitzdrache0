//! 合格した判定の記録。この起動の間に1回以上合格した判定の種類を持ち、計画が持つ判定の種類と照らして、1回も合格していない種類を答える。
//! 判定が落ちたときはその場で起動の誤りで終わるため、記録に入るのは「走って合格した」種類だけである。順・回数・描画機会の番号・総フレーム数は持たない。
//! 総フレーム数が判定の描画機会に届かず、計画の判定が1つも走らないままステージが成功する取りこぼしを、最後の描画機会の後に見つけるために置く。

use std::collections::BTreeSet;

use crate::error::起動Error;
use crate::smoke::スモークの判定Kind;

#[derive(Default)]
pub(super) struct 合格した判定の記録 {
    合格した判定KindSet: BTreeSet<スモークの判定Kind>,
}

impl 合格した判定の記録 {
    /// 判定が合格した直後に呼ぶ。同じ種類が何回合格しても、1つとして数える。
    pub(super) fn 合格を数える(&mut self, 判定Kind: スモークの判定Kind) {
        self.合格した判定KindSet.insert(判定Kind);
    }

    /// 計画が持つ判定の種類が全て、1回以上合格したかを確かめる。合格していない種類があれば、その一覧を持つ起動の誤りを返し、`[smoke]`の行でも一覧を出す。
    pub(super) fn check全て合格した(&self, 計画が持つ判定KindSet: &BTreeSet<スモークの判定Kind>) -> Result<(), 起動Error> {
        let 足りない判定KindSet: BTreeSet<スモークの判定Kind> = 計画が持つ判定KindSet.difference(&self.合格した判定KindSet).copied().collect();
        if !足りない判定KindSet.is_empty() {
            println!("[smoke] 計画の判定が走らなかった: 足りない判定の種類 {足りない判定KindSet:?}");
            return Err(起動Error::計画の判定が走らなかった(足りない判定KindSet));
        }
        if !計画が持つ判定KindSet.is_empty() {
            println!("[smoke] 計画の判定の種類が全て合格した: {計画が持つ判定KindSet:?}");
        }
        Ok(())
    }
}
