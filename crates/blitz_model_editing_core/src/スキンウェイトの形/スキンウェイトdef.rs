//! @explain @contract スキンウェイト: 頂点1つの、骨の重みの組の列。骨の順に並び、骨は重ならず、重みはどれも 0 より大きく、和は1である。

use blitz_design::{MValueObject, M不変Data};

use super::{スキンの重み, スキンウェイトの生成Error, 和をそろえる前の骨の重みの組, 骨の重みの組, 骨の重みの組List};
use crate::骨の識別子;

/// @explain @contract @purpose スキンウェイトとは、頂点1つの、骨の重みの組の列のことである。組は骨の識別子の順に並び、骨は重ならず、重みはどれも 0 より大きく、和は1である。和が1であることは、この型が守る。
/// 組の列は `骨の重みの組List` で持ち、組が4つまでなら配列に持って確保せず、複製するときも確保しない。生成メソッドは2つある。計算が使う `try_from和をそろえる前の骨の重みの組list` は和を1にそろえ、読み込みが使う `try_from和が1の組list` は値を変えずに条件を確認する。f32 で割り直すと最下位のビットが変わりうるので、保存して開き直すと同じ値に戻るように分けた。
#[derive(Debug, Clone, PartialEq)]
pub struct スキンウェイト {
    組list: 骨の重みの組List,
}

impl M不変Data for スキンウェイト {}
impl MValueObject for スキンウェイト {}

impl スキンウェイト {
    const 和の許容誤差: f32 = 1e-5; // 読み込み時に、和を1とみなす許容誤差
    const 残す重みの下限: f32 = 1e-3; // 和をそろえた後にこれより小さい重みの組は落とす。スキンウェイトの自動割り当ての 1/d⁴ で、疎な組が骨の本数分すべて埋まった密なデータになるのを防ぐ

    /// @explain @contract 和をそろえる前の組の列の和を1にそろえて、スキンウェイトを作る。そろえた後の重みが 1e-3 より小さい組を落とし、残りで和を1にそろえ直す。骨が重なるか、重みが全部0か、落とした後に組が残らなければ断る。重みは 0 以上の有限の実数で、1 を超えてよい。
    /// 受け取った組の列は、その場で並べ替えて絞る(別の列を作らない)。
    pub fn try_from和をそろえる前の骨の重みの組list(mut 組list: Vec<和をそろえる前の骨の重みの組>) -> Result<Self, スキンウェイトの生成Error> {
        組list.sort_by_key(和をそろえる前の骨の重みの組::骨);
        check骨の重なり(組list.iter().map(|組| 組.骨()))?;
        let 和 = calc重みの和(組list.iter().map(|組| 組.重み().値()));
        if 和 <= 0.0 {
            return Err(スキンウェイトの生成Error::全部の重みが0);
        }
        組list.retain(|組| 組.重み().値() / 和 >= Self::残す重みの下限);
        let 残りの和 = calc重みの和(組list.iter().map(|組| 組.重み().値()));
        if 組list.is_empty() || 残りの和 <= 0.0 {
            return Err(スキンウェイトの生成Error::全部の重みが0);
        }
        let 組list = 組list.into_iter().map(|組| 骨の重みの組::from骨と重み(組.骨(), スキンの重み::from範囲内の実数(組.重み().値() / 残りの和))).collect();
        Ok(Self { 組list })
    }

    /// @explain @contract 和が1の組の列を、値を変えずに確認して、スキンウェイトを作る。骨が重なるか、0 の重みの組があるか、和が 1 ± 1e-5 の範囲外なら断る。組は骨の順に並べ直す。
    pub fn try_from和が1の組list(mut 組list: Vec<骨の重みの組>) -> Result<Self, スキンウェイトの生成Error> {
        組list.sort_by_key(骨の重みの組::骨);
        check骨の重なり(組list.iter().map(|組| 組.骨()))?;
        if let Some(組) = 組list.iter().find(|組| 組.重み().値() <= 0.0) {
            return Err(スキンウェイトの生成Error::重みが0の組がある { 骨: 組.骨() });
        }
        let 和 = calc重みの和(組list.iter().map(|組| 組.重み().値()));
        if !Self::和が許容誤差の範囲内か(和) {
            return Err(スキンウェイトの生成Error::和が1でない { 和 });
        }
        Ok(Self { 組list: 組list.into_iter().collect() })
    }

    // @explain 和を1とみなす許容誤差の範囲内か。
    fn 和が許容誤差の範囲内か(和: f32) -> bool {
        (和 - 1.0).abs() <= Self::和の許容誤差
    }

    /// @explain 骨の重みの組の列。骨の識別子の順である。
    pub fn 組list(&self) -> &[骨の重みの組] {
        self.組list.組list()
    }

    /// @explain 骨1本の重み。割り当てられていない骨は 0 である。
    pub fn 骨の重み(&self, 骨: 骨の識別子) -> スキンの重み {
        let 組list = self.組list();
        組list.binary_search_by_key(&骨, 骨の重みの組::骨).map_or_else(|_| スキンの重み::zero(), |添字| 組list[添字].重み())
    }
}

// @explain 骨の順に並べた骨の列で、同じ骨が2回現れないか確認する。列を作らず、前の骨だけを覚えて隣り合う骨を比べる。
fn check骨の重なり(並べた骨list: impl Iterator<Item = 骨の識別子>) -> Result<(), スキンウェイトの生成Error> {
    let mut 前の骨: Option<骨の識別子> = None;
    for 骨 in 並べた骨list {
        if 前の骨 == Some(骨) {
            return Err(スキンウェイトの生成Error::骨が重なっている { 骨 });
        }
        前の骨 = Some(骨);
    }
    Ok(())
}

// @explain 重みの和。和をそろえる前の組の列にも、そろえた後の組の列にも使う。
fn calc重みの和(重みlist: impl Iterator<Item = f32>) -> f32 {
    重みlist.sum()
}
