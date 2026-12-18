//! @explain @contract Listの書き換え: `Vec` の1か所を、差し込む・取り除く・置き換える・動かすのどれかで変える書き換え。適用すると、書き換えの前へ戻す逆の書き換えが得られる。
//!
//! 位置が範囲の外なら作れない。作った後の適用は失敗しない。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract Listの書き換えとは、`Vec` の1か所を変える操作を値で表したもののことである。位置は0から数える。作るときに、位置が `Vec` の件数に合うことを確認する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Listの書き換え<要素> {
    差し込む { 位置: usize, 要素: 要素 },
    取り除く { 位置: usize },
    置き換える { 位置: usize, 要素: 要素 },
    動かす { 元の位置: usize, 先の位置: usize },
}

impl<要素: M不変Data> M不変Data for Listの書き換え<要素> {}
impl<要素: MValueObject> MValueObject for Listの書き換え<要素> {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 範囲の外の位置 {
    位置: usize,
}

impl M不変Data for 範囲の外の位置 {}
impl MValueObject for 範囲の外の位置 {}

impl 範囲の外の位置 {
    pub(crate) fn 位置(&self) -> usize {
        self.位置
    }
}

impl<要素> Listの書き換え<要素> {
    // @contract 位置は件数まで許す。件数と同じなら末尾へ差し込む。
    pub(crate) fn try_差し込む(件数: usize, 位置: usize, 要素: 要素) -> Result<Self, 範囲の外の位置> {
        if 位置 > 件数 {
            return Err(範囲の外の位置 { 位置 });
        }
        Ok(Self::差し込む { 位置, 要素 })
    }

    pub(crate) fn try_取り除く(件数: usize, 位置: usize) -> Result<Self, 範囲の外の位置> {
        if 位置 >= 件数 {
            return Err(範囲の外の位置 { 位置 });
        }
        Ok(Self::取り除く { 位置 })
    }

    pub(crate) fn try_置き換える(件数: usize, 位置: usize, 要素: 要素) -> Result<Self, 範囲の外の位置> {
        if 位置 >= 件数 {
            return Err(範囲の外の位置 { 位置 });
        }
        Ok(Self::置き換える { 位置, 要素 })
    }

    // @contract 動かす先の位置は、取り除いた後の件数に対する位置である。
    pub(crate) fn try_動かす(件数: usize, 元の位置: usize, 先の位置: usize) -> Result<Self, 範囲の外の位置> {
        for 位置 in [元の位置, 先の位置] {
            if 位置 >= 件数 {
                return Err(範囲の外の位置 { 位置 });
            }
        }
        Ok(Self::動かす { 元の位置, 先の位置 })
    }

    // @explain @contract List へ適用し、適用した後の List と、適用の前へ戻す逆の書き換えを返す。失敗しない。
    // 前提: 書き換えは、この List の件数に対して作ったもの(取り消しなら、適用した直後の List に対する逆の書き換え)である。
    pub(crate) fn apply(self, mut list: Vec<要素>) -> (Vec<要素>, Self) {
        let 逆の書き換え = match self {
            Self::差し込む { 位置, 要素 } => {
                list.insert(位置, 要素);
                Self::取り除く { 位置 }
            }
            Self::取り除く { 位置 } => Self::差し込む { 位置, 要素: list.remove(位置) },
            Self::置き換える { 位置, 要素 } => Self::置き換える {
                位置,
                要素: std::mem::replace(&mut list[位置], 要素),
            },
            Self::動かす { 元の位置, 先の位置 } => {
                let 要素 = list.remove(元の位置);
                list.insert(先の位置, 要素);
                Self::動かす {
                    元の位置: 先の位置, 先の位置: 元の位置
                }
            }
        };
        (list, 逆の書き換え)
    }
}
