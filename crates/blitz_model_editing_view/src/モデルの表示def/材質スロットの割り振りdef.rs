//! 材質スロットの割り振り: 扱う形のメッシュの面ごとの材質を、描画束の材質スロットの番号へ割り振った値。三角形を材質スロットごとのプリミティブにまとめるときと、スロットごとの描画の材質を作るときに使う。
//! スロットは、面が使う面の材質ごとに1つであり、未割り当てを先に、続けて材質の識別子の昇順に番号を振る。面が使わない材質にはスロットを作らない。面が1つも無ければ、未割り当てのスロットを1つだけ作る(材質集合とプリミティブ列は空にできないため)。材質の属性が無いメッシュは、全部の面を未割り当てとして読む(境目の契約の設計の U5 の節)。
//! 割り振りはメッシュの面の材質の列だけから決まるので、メッシュが同じなら同じである。材質の値(材質Map)が替わっても、割り振りは替わらない。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::材質スロットID;
use blitz_model_editing_core::{材質の識別子, 面の材質};

use super::モデルの表示Error;

/// 材質スロットの割り振りとは、スロットの番号の順に並べた各スロットの面の材質と、面の並び順に並べた各面のスロットの番号の組のことである。構築した後に値が変わらない。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 材質スロットの割り振り {
    スロットの面の材質list: Vec<面の材質>, // 添字がスロットの番号
    面のスロットlist: Vec<usize>,          // 面の並び順。スロットの番号を添字の型で持つ
}

impl M不変Data for 材質スロットの割り振り {}
impl MValueObject for 材質スロットの割り振り {}

impl 材質スロットの割り振り {
    /// 面の材質の列(材質の属性が無ければ無し)と面の数から割り振る。スロットの数が32ビットの符号なし整数に収まらなければ断る。
    pub(super) fn try_from面の材質list(面の材質list: Option<&[面の材質]>, 面の数: usize) -> Result<Self, モデルの表示Error> {
        let 面ごとの材質 = |添字: usize| 面の材質list.and_then(|列| 列.get(添字)).copied().unwrap_or(面の材質::未割り当て);
        let mut スロットmap: BTreeMap<Option<材質の識別子>, usize> = (0..面の数).map(|添字| (to並べる鍵(面ごとの材質(添字)), 0)).collect();
        if スロットmap.is_empty() {
            スロットmap.insert(None, 0);
        }
        u32::try_from(スロットmap.len()).map_err(|_| モデルの表示Error::材質スロットの数が上限を超えた)?;
        for (番号, スロット) in スロットmap.values_mut().enumerate() {
            *スロット = 番号;
        }
        let スロットの面の材質list = スロットmap.keys().map(|鍵| 鍵.map_or(面の材質::未割り当て, 面の材質::割り当てた)).collect();
        let 面のスロットlist = (0..面の数).map(|添字| スロットmap[&to並べる鍵(面ごとの材質(添字))]).collect();
        Ok(Self {
            スロットの面の材質list, 面のスロットlist
        })
    }

    /// 面の並び順の添字の面の、材質スロットの番号(スロットの数より小さい添字)。前提: 面の添字は割り振った面の数より小さい。
    pub(super) fn 面のスロット(&self, 面の添字: usize) -> usize {
        self.面のスロットlist[面の添字]
    }

    /// スロットの数。
    pub(super) fn スロットの数(&self) -> usize {
        self.スロットの面の材質list.len()
    }

    /// 材質スロットと、そのスロットで描く面の材質を、スロットの番号の順に取り出す。
    pub(super) fn iterスロット(&self) -> impl Iterator<Item = (材質スロットID, 面の材質)> + '_ {
        (0_u32..).zip(&self.スロットの面の材質list).map(|(番号, 面の材質)| (材質スロットID::new(番号), *面の材質))
    }
}

// 面の材質を、スロットを並べる順の鍵にする。未割り当て(None)が先に、割り当てた材質が識別子の昇順に並ぶ。
fn to並べる鍵(面の材質: 面の材質) -> Option<材質の識別子> {
    match 面の材質 {
        面の材質::未割り当て => None,
        面の材質::割り当てた(材質) => Some(材質),
    }
}
