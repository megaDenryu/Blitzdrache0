//! @explain @contract @purpose @see 材質スロットの割り振り: 扱う形のメッシュの面ごとの材質を、エンジンの材質スロットの番号へ割り振った値。三角形を材質スロットごとのプリミティブにまとめるときと、スロットごとの描画の材質を作るときに使う。
//! スロットは、面が使う面の材質ごとに1つであり、未割り当てを先に、続けて材質の識別子の昇順に番号を振る。面が使わない材質にはスロットを作らない。面が1つも無ければ、未割り当てのスロットを1つだけ作る(材質集合とプリミティブ列は空にできないため)。材質の属性が無いメッシュは、全部の面を未割り当てとして読む(境目の契約の設計の U5 の節)。
//! 割り振りはメッシュの面の材質の列だけから決まるので、メッシュが同じなら同じである。材質の値(材質Map)が替わっても、割り振りは替わらない。面の材質の列の `Arc` と面の数が同じなら作り直さずに持ち越す(`面の材質の控え`)ので、作るのは面の材質を割り当て直したときと、面の数が替わったときである。
//! 作るときは、面を1回走査して違う鍵だけを小さな集合(材質の種類の数の大きさ)へ集め、もう1回走査して面ごとにその集合の番号を参照する。面の数の組を集めて並べ替えない。

use std::collections::{BTreeMap, BTreeSet};

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::材質スロットID;
use blitz_model_editing_core::{材質の識別子, 面の材質};

use super::メッシュへの変換Error;

/// @explain @contract 材質スロットの割り振りとは、スロットの番号の順に並べた各スロットの面の材質と、面の並び順に並べた各面のスロットの番号の組のことである。構築した後に値が変わらない。
#[derive(Debug, Clone, PartialEq)]
pub struct 材質スロットの割り振り {
    スロットの面の材質list: Vec<面の材質>, // 添字がスロットの番号
    面のスロットlist: Vec<usize>,          // 面の並び順。スロットの番号を添字の型で持つ
}

impl M不変Data for 材質スロットの割り振り {}
impl MValueObject for 材質スロットの割り振り {}

impl 材質スロットの割り振り {
    /// @explain @contract 面の材質の列(材質の属性が無ければ無し)と面の数から割り振る。スロットの数が32ビットの符号なし整数に収まらなければ断る。
    pub fn try_from面の材質list(面の材質list: Option<&[面の材質]>, 面の数: usize) -> Result<Self, メッシュへの変換Error> {
        let 面ごとの鍵 = |添字: usize| 面の材質list.and_then(|列| 列.get(添字)).and_then(|面の材質| to材質の並び順の鍵(*面の材質));
        let mut 鍵set: BTreeSet<Option<材質の識別子>> = BTreeSet::new();
        鍵set.extend((0..面の数).map(&面ごとの鍵)); // 1つずつ足す(collect は面の数の組を並べ替える)
        if 鍵set.is_empty() {
            鍵set.insert(None);
        }
        u32::try_from(鍵set.len()).map_err(|_| メッシュへの変換Error::材質スロットの数が上限を超えた)?;
        let スロットmap: BTreeMap<Option<材質の識別子>, usize> = 鍵set.iter().copied().zip(0..).collect();
        let スロットの面の材質list = 鍵set.into_iter().map(|鍵| 鍵.map_or(面の材質::未割り当て, 面の材質::割り当てあり)).collect();
        let 面のスロットlist = (0..面の数).map(|添字| スロットmap[&面ごとの鍵(添字)]).collect();
        Ok(Self {
            スロットの面の材質list, 面のスロットlist
        })
    }

    /// @explain @contract 面の並び順の添字が指す面の、材質スロットの番号(スロットの数より小さい添字)。前提: 面の添字は割り振った面の数より小さい。
    pub fn 面のスロット(&self, 面の添字: usize) -> usize {
        self.面のスロットlist[面の添字]
    }

    pub fn スロットの数(&self) -> usize {
        self.スロットの面の材質list.len()
    }

    /// @explain 材質スロットと、そのスロットで描く面の材質を、スロットの番号の順に取り出す。
    pub fn iterスロット(&self) -> impl Iterator<Item = (材質スロットID, 面の材質)> + '_ {
        (0_u32..).zip(&self.スロットの面の材質list).map(|(番号, 面の材質)| (材質スロットID::new(番号), *面の材質))
    }
}

/// @explain 面の材質を並び順の鍵に変換する。未割り当てが先に、割り当てた材質が識別子の昇順に並ぶ。
pub fn to材質の並び順の鍵(面の材質: 面の材質) -> Option<材質の識別子> {
    match 面の材質 {
        面の材質::未割り当て => None,
        面の材質::割り当てあり(材質) => Some(材質),
    }
}
