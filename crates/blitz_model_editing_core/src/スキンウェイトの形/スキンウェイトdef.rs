//! スキンウェイト: 頂点1つの、骨の重みの組の列。骨の順に並び、骨は重ならず、重みはどれも 0 より大きく、和は1である。

use blitz_design::{MValueObject, M不変Data};

use super::{スキンの重み, スキンウェイトの生成Error, 和をそろえる前の重み, 和をそろえる前の骨の重みの組, 骨の重みの組};
use crate::骨の識別子;

/// スキンウェイトとは、頂点1つの、骨の重みの組の列のことである。組は骨の識別子の順に並び、骨は重ならず、重みはどれも 0 より大きく、和は1である。和が1であることは、この型が守る。
/// 作る口は2つある。計算が使う `try_from組listの和をそろえて` は和を1にそろえ、読み込みが使う `try_from和が1の組list` は値を変えずに確かめる。f32 で割り直すと最下位のビットが変わりうるので、保存して開き直すと同じ値に戻るように分けた。
#[derive(Debug, Clone, PartialEq)]
pub struct スキンウェイト {
    組list: Vec<骨の重みの組>,
}

impl M不変Data for スキンウェイト {}
impl MValueObject for スキンウェイト {}

impl スキンウェイト {
    const 和の許す誤差: f32 = 1e-5; // 読み込みで、和が1とみなす誤差
    const 落とす重みの下限: f32 = 1e-3; // 和をそろえた後にこれより小さい重みの組は落とす。自動付けの 1/d⁴ で、疎な組が骨の数だけの密な組になるのを防ぐ

    /// 和をそろえる前の組の列の和を1にそろえて、スキンウェイトを作る。そろえた後の重みが 1e-3 より小さい組を落とし、残りでそろえ直す。骨が重なるか、重みが全部0か、落とした後に組が残らなければ断る。重みは 0 以上の有限の実数で、1 を超えてよい。
    pub fn try_from組listの和をそろえて(mut 組list: Vec<和をそろえる前の骨の重みの組>) -> Result<Self, スキンウェイトの生成Error> {
        組list.sort_by_key(和をそろえる前の骨の重みの組::骨);
        check骨の重なり(&組list.iter().map(|組| 組.骨()).collect::<Vec<_>>())?;
        let 和 = calc重みの和(組list.iter().map(|組| 組.重み().値()));
        if 和 <= 0.0 {
            return Err(スキンウェイトの生成Error::全部の重みが0);
        }
        let 残す組list: Vec<和をそろえる前の骨の重みの組> = 組list.into_iter().filter(|組| 組.重み().値() / 和 >= Self::落とす重みの下限).collect();
        let 残りの和 = calc重みの和(残す組list.iter().map(|組| 組.重み().値()));
        if 残す組list.is_empty() || 残りの和 <= 0.0 {
            return Err(スキンウェイトの生成Error::全部の重みが0);
        }
        let 組list = 残す組list.into_iter().map(|組| 骨の重みの組::from骨と重み(組.骨(), スキンの重み::from範囲の中の実数(組.重み().値() / 残りの和))).collect();
        Ok(Self { 組list })
    }

    /// 和が1の組の列を、値を変えずに確かめて、スキンウェイトを作る。骨が重なるか、0 の重みの組があるか、和が 1 ± 1e-5 の外なら断る。組は骨の順に並べ直す。
    pub fn try_from和が1の組list(mut 組list: Vec<骨の重みの組>) -> Result<Self, スキンウェイトの生成Error> {
        組list.sort_by_key(骨の重みの組::骨);
        check骨の重なり(&組list.iter().map(|組| 組.骨()).collect::<Vec<_>>())?;
        if let Some(組) = 組list.iter().find(|組| 組.重み().値() <= 0.0) {
            return Err(スキンウェイトの生成Error::重みが0の組がある { 骨: 組.骨() });
        }
        let 和 = calc重みの和(組list.iter().map(|組| 組.重み().値()));
        if !Self::is和が許す誤差の中(和) {
            return Err(スキンウェイトの生成Error::和が1でない { 和 });
        }
        Ok(Self { 組list })
    }

    // 和が1とみなす誤差の中か。
    fn is和が許す誤差の中(和: f32) -> bool {
        (和 - 1.0).abs() <= Self::和の許す誤差
    }

    /// 骨の重みの組の列。骨の識別子の順である。
    pub fn 組list(&self) -> &[骨の重みの組] {
        &self.組list
    }

    /// 骨1本の重み。付いていない骨は 0 である。
    pub fn 骨の重み(&self, 骨: 骨の識別子) -> スキンの重み {
        self.組list.binary_search_by_key(&骨, 骨の重みの組::骨).map_or_else(|_| スキンの重み::zero(), |添字| self.組list[添字].重み())
    }

    // 消す骨の組を取り除き、その重みを移す先の骨の重みに足した値。足した後の和が `和の許す誤差` の中なら、値を変えない。保存から読んだ和が許す誤差の境目にあると、足した後の和が外へ出うるので、外のときだけ組を落とさずに和で割り直す。移す先が無ければ、残りの組で和を1にそろえ直し、組が残らなければ None を返す。消す骨が付いていなければ、同じ値を返す。
    pub(crate) fn with骨の重みを移した(&self, 消す骨: 骨の識別子, 移す先: Option<骨の識別子>) -> Option<Self> {
        let Ok(消す位置) = self.組list.binary_search_by_key(&消す骨, 骨の重みの組::骨) else {
            return Some(self.clone());
        };
        let 移す重み = self.組list[消す位置].重み();
        let mut 残す組list = self.組list.clone();
        残す組list.remove(消す位置);
        match 移す先 {
            Some(移す先) => match Self::try_from和が1の組list(calc和を許す誤差の中へ戻した組list(calc重みを足した組list(残す組list, 移す先, 移す重み))) {
                Ok(移したウェイト) => Some(移したウェイト),
                Err(理由) => panic!("和が1のスキンウェイトで、消す骨の重みを移す先の骨へ足しても、和は1のままのはずである(破れたのはバグである): {理由}"),
            },
            None => match Self::try_from組listの和をそろえて(残す組list.into_iter().map(|組| 和をそろえる前の骨の重みの組::from骨と重み(組.骨(), 和をそろえる前の重み::fromスキンの重み(組.重み()))).collect())
            {
                Ok(そろえたウェイト) => Some(そろえたウェイト),
                Err(スキンウェイトの生成Error::全部の重みが0) => None,
                Err(理由) => panic!("和が1のスキンウェイトから組を1つ取り除いても、骨は重ならないはずである(破れたのはバグである): {理由}"),
            },
        }
    }
}

// 骨の順に並べた組の列で、骨の重みに重みを足した列。骨の組が無ければ、骨の順の位置へ組を差し込む。足した重みが f32 の丸めで 1 をわずかに超えたら 1 にする。
fn calc重みを足した組list(mut 組list: Vec<骨の重みの組>, 骨: 骨の識別子, 足す重み: スキンの重み) -> Vec<骨の重みの組> {
    match 組list.binary_search_by_key(&骨, 骨の重みの組::骨) {
        Ok(位置) => {
            let 足した重み = (組list[位置].重み().値() + 足す重み.値()).min(1.0);
            組list[位置] = 骨の重みの組::from骨と重み(骨, スキンの重み::from範囲の中の実数(足した重み));
        }
        Err(位置) => 組list.insert(位置, 骨の重みの組::from骨と重み(骨, 足す重み)),
    }
    組list
}

// 和が `和の許す誤差` の外なら、組を落とさずに、重みを和で割り直した列。中なら、値を変えずに返す。
fn calc和を許す誤差の中へ戻した組list(組list: Vec<骨の重みの組>) -> Vec<骨の重みの組> {
    let 和 = calc重みの和(組list.iter().map(|組| 組.重み().値()));
    if スキンウェイト::is和が許す誤差の中(和) {
        return 組list;
    }
    組list.into_iter().map(|組| 骨の重みの組::from骨と重み(組.骨(), スキンの重み::from範囲の中の実数((組.重み().値() / 和).min(1.0)))).collect()
}

// 骨の順に並べた骨の列で、同じ骨が2回現れないことを確かめる。
fn check骨の重なり(並べた骨list: &[骨の識別子]) -> Result<(), スキンウェイトの生成Error> {
    match 並べた骨list.windows(2).find(|隣り合う骨| 隣り合う骨[0] == 隣り合う骨[1]) {
        Some(隣り合う骨) => Err(スキンウェイトの生成Error::骨が重なっている { 骨: 隣り合う骨[0] }),
        None => Ok(()),
    }
}

// 重みの和。和をそろえる前の組の列にも、そろえた後の組の列にも使う。
fn calc重みの和(重みlist: impl Iterator<Item = f32>) -> f32 {
    重みlist.sum()
}
