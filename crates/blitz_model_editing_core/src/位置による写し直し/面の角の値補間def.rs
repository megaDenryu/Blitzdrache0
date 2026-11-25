//! 面の角の値補間: 控えた形の面を扇形に分けた三角形の索引を使い、今の面1つに一番近い元の面を決め、その元の面の角の UV を、今の面の角に一番近い点の重心座標で混ぜる計算(判断6の第2段階)。
//! 角の値を頂点の識別子で参照する `面の値補間` と違い、三角形の角の値を元の面の角から取り、1つの元の面だけから値を取るので、別の島の値を混ぜない。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断6。

use std::cell::OnceCell;
use std::collections::HashMap;

use blitz_design::{MEntity, M不変Data};
use blitz_math::{ローカル, 位置};

use super::三角形の索引def::三角形の索引;
use super::値を持つ三角形listdef::値を持つ三角形List;
use super::写し直しの元の面def::写し直しの元の面;
use crate::位相つきのメッシュの形::try_calc角の位置listの法線;
use crate::要素の識別子::識別子のハッシュ器;
use crate::{UVの層, メッシュの頂点, 面の角のUV, 頂点の識別子};

/// 面の角の値補間とは、控えた形の全部の面を扇形に分けた三角形の索引と、三角形の通し番号から元の面を参照する対応と、元の面ごとの三角形の範囲と法線の組のことである。三角形は索引の列に1つだけ持つ。
/// 元の面の角の位置は、今のメッシュに全部の角の頂点があれば今の位置、無ければ控えた位置である(`面の値補間` と同じ規則)。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 面の角の値補間<'a> {
    索引: 三角形の索引<'a, 面の角のUV>,
    元の面list: Vec<写し直しの元の面>,
    三角形ごとの元の面の添字list: Vec<usize>, // 三角形の通し番号(列の中の位置)ごとに、対応する元の面の添字を持つ列
}

impl M不変Data for 面の角の値補間<'_> {}

impl<'a> 面の角の値補間<'a> {
    // UV の層が持つ控えた形と、形の面の角の並び順の UV の列から索引を作る。UV の列の長さが形の面の角の数に等しいことは、UV の層の不変条件である。
    // 識別子の表は識別子のハッシュ器で引き、控えた位置の表は今のメッシュに無い頂点を初めて見たときだけ作る。面の角の位置は、面ごとに確保せず1本の列を使い回す。
    pub(crate) fn from_uvの層(層: &'a UVの層, 今の頂点list: &[メッシュの頂点]) -> Self {
        let (形, uvlist) = (層.形(), 層.uvlist());
        let 控えの位置map: OnceCell<HashMap<&頂点の識別子, 位置<ローカル>, 識別子のハッシュ器>> = OnceCell::new();
        let mut 今の位置map = HashMap::with_capacity_and_hasher(今の頂点list.len(), 識別子のハッシュ器::default());
        今の位置map.extend(今の頂点list.iter().map(|頂点| (頂点.識別子(), 頂点.位置())));
        // 角が n 個の面は n - 2 個の三角形に分けるので、三角形の数は面の角の数から面の数の2倍を引いた数を超えない。
        let 三角形の数の見込み = uvlist.len().saturating_sub(形.面list().len() * 2);
        let mut 元の面list = Vec::with_capacity(形.面list().len());
        let mut 三角形list = 値を持つ三角形List::from見込み数(三角形の数の見込み);
        let mut 三角形ごとの元の面の添字list = Vec::with_capacity(三角形の数の見込み);
        let mut 角の位置list: Vec<位置<ローカル>> = Vec::new();
        let mut 面の最初の角の添字 = 0;
        for 面 in 形.面list() {
            let 角の数 = 面.角の頂点list().len();
            let 角の値list = &uvlist[面の最初の角の添字..面の最初の角の添字 + 角の数];
            面の最初の角の添字 += 角の数;
            角の位置list.clear();
            角の位置list.extend(面.角の頂点list().iter().map_while(|角| 今の位置map.get(角).copied()));
            if 角の位置list.len() != 角の数 {
                let 控えの位置map = 控えの位置map.get_or_init(|| 形.頂点list().iter().map(|頂点| (頂点.識別子(), 頂点.位置())).collect());
                角の位置list.clear();
                角の位置list.extend(面.角の頂点list().iter().map(|角| match 控えの位置map.get(角) {
                    Some(位置) => *位置,
                    None => panic!("控えた形の面の角は控えの頂点にある不変条件が破れている"),
                }));
            }
            let 三角形の範囲 = 三角形list.面を扇形に分けた三角形を足す(&角の位置list, 角の値list.iter());
            let 元の面 = 写し直しの元の面::from三角形の範囲と角の位置list(三角形の範囲, &角の位置list);
            if 元の面.三角形の数() == 0 {
                continue;
            }
            三角形ごとの元の面の添字list.extend(std::iter::repeat_n(元の面list.len(), 元の面.三角形の数()));
            元の面list.push(元の面);
        }
        Self {
            索引: 三角形の索引::from三角形list(三角形list),
            元の面list,
            三角形ごとの元の面の添字list,
        }
    }

    // 今の面1つについて、面の角の位置の平均に一番近い元の面を決め、対象の位置ごとの UV を返す。元の面が1つも無いか、元の面と今の面の法線の内積が負なら None を返す。
    // 前提: 今の面の角の位置は3つ以上ある。
    pub(crate) fn calc今の面のuvlist(&self, 今の面の角の位置list: &[位置<ローカル>], 対象の位置list: &[位置<ローカル>]) -> Option<Vec<面の角のUV>> {
        let mut 最近点 = None;
        self.索引.find最近点(calc位置の平均(今の面の角の位置list), &mut 最近点);
        let 元の面 = &self.元の面list[self.三角形ごとの元の面の添字list[最近点?.通し番号().添字()]];
        if 元の面.表と裏が逆か(try_calc角の位置listの法線(今の面の角の位置list).ok()) {
            return None;
        }
        対象の位置list.iter().map(|位置| 元の面.calc位置の値(self.索引.三角形list(), *位置)).collect()
    }
}

// 位置の列の平均。最初の位置から各位置への変位の平均だけ、最初の位置を動かした位置である。前提: 位置は1つ以上ある。
fn calc位置の平均(位置list: &[位置<ローカル>]) -> 位置<ローカル> {
    let Some((最初の位置, 残りの位置list)) = 位置list.split_first() else {
        panic!("今の面の角は3つ以上である不変条件が破れている: 角が無い");
    };
    let 個数: f32 = 位置list.iter().map(|_| 1.0).sum();
    let Some(変位の和) = 残りの位置list.iter().map(|位置| *位置 - *最初の位置).reduce(|和, 変位| 和 + 変位) else {
        return *最初の位置;
    };
    最初の位置.変位を足す(変位の和.比で伸ばす(1.0 / 個数))
}
