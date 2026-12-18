//! @explain @contract @see 変形に使う骨の重みの組List: 頂点1つのスキンウェイトのうち、ゲームの形のスキンの変形に使う骨だけを、上限の本数まで残して和を1にそろえた組の列。残す骨の決め方を持つ唯一の場所である。
//! 参照: `_doc/設計/モデル編集の道具の骨格とスキンウェイト/任務1cの設計.md` の判断3、`任務2bの設計.md` の決め3。

use blitz_design::{MValueObject, M不変Data};

use super::スキンの重み;
use crate::ゲームの形の頂点ウェイト;

const 骨の数の上限: usize = ゲームの形の頂点ウェイト::骨の数の上限;

/// @explain @contract 変形に使う骨の重みの組Listとは、頂点1つのスキンウェイトの組のうち変形に使える骨のものだけを、重みの大きい順(等しければ骨の識別子の小さい順)に最大で `ゲームの形の頂点ウェイト::骨の数の上限` 本まで残し、残した重みの和で割って和を1にそろえた、キーと重みの組の列のことである。キーは骨を指す値であり、ゲームの形では関節の添字、ウェイトの色表示では骨の識別子を使う。残す組が無ければ空である。
/// 固定長の配列に持ち、確保しない。スキンウェイトの和をそろえる作り方(`try_from和をそろえる前の骨の重みの組list`)を通さないのは、通すと 1e-3 未満の組を落とす決まりが掛かるためである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 変形に使う骨の重みの組List<キー: Copy> {
    組list: [Option<(キー, スキンの重み)>; 骨の数の上限], // 重みの大きい順に先頭から詰める
}

impl<キー: Copy> M不変Data for 変形に使う骨の重みの組List<キー> {}
impl<キー: Copy + PartialEq> MValueObject for 変形に使う骨の重みの組List<キー> {}

impl<キー: Copy + PartialEq> 変形に使う骨の重みの組List<キー> {
    // @explain 変形に使える骨のキーと重みの組を、骨の識別子の順に受け取って作る。
    pub(crate) fn from骨の順の組list(組list: impl Iterator<Item = (キー, スキンの重み)>) -> Self {
        let mut 残す組list: [Option<(キー, スキンの重み)>; 骨の数の上限] = [None; 骨の数の上限];
        for 組 in 組list {
            // @explain 先に残す順に並べた配列へ、組を差し込む。骨の識別子の順に受け取るので、重みが等しい組は先に受け取った組を先に残し、重みが大きいときだけ前へ入る。押し出された組は次の位置へ送り、配列の最後からあふれた組は捨てる。
            let mut 差し込む組 = 組;
            for 位置 in &mut 残す組list {
                match *位置 {
                    None => {
                        *位置 = Some(差し込む組);
                        break;
                    }
                    Some(今の組) if 差し込む組.1.値() > 今の組.1.値() => {
                        *位置 = Some(差し込む組);
                        差し込む組 = 今の組;
                    }
                    Some(_) => {}
                }
            }
        }
        // @explain 重みの大きい順に足す。
        let 和: f32 = 残す組list.iter().flatten().map(|(_, 重み)| 重み.値()).sum();
        if 和 <= 0.0 {
            return Self { 組list: [None; 骨の数の上限] };
        }
        for (_, 重み) in 残す組list.iter_mut().flatten() {
            *重み = スキンの重み::from範囲内の実数(重み.値() / 和);
        }
        Self { 組list: 残す組list }
    }

    // @explain 残した組が無いか。
    pub(crate) fn 空か(&self) -> bool {
        self.組list.iter().all(Option::is_none)
    }

    // @explain 残したキーと重みの組を、重みの大きい順に取り出す。
    pub(crate) fn iter組list(&self) -> impl Iterator<Item = (キー, スキンの重み)> + '_ {
        self.組list.iter().flatten().copied()
    }

    // @explain キーが指す骨の重み。残っていなければ 0 である。
    pub(crate) fn 重み(&self, キー: キー) -> スキンの重み {
        self.iter組list().find(|(残したキー, _)| *残したキー == キー).map_or_else(スキンの重み::zero, |(_, 重み)| 重み)
    }
}
