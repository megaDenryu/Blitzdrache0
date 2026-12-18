//! @explain @purpose @see 面の角の値補間: 控えた形の面を扇形に分けた三角形の索引を使い、今の面1つに一番近い元の面を決め、その元の面の角の UV を、今の面の角に一番近い点の重心座標で混ぜる計算(判断6の第2段階)。
//! 角の値を頂点の識別子で参照する `面の値補間` と違い、三角形の角の値を元の面の角から取り、1つの元の面だけから値を取るので、別の島の値を混ぜない。
//! 索引は角の UV を値で持ち、借用を持たない。UV の層を当てるときは1回の写し直しの中だけで使い、ドラッグのあいだは、ドラッグ開始時の入力で作った索引を持ち続け、動いた元の面だけを差し替えて探す(`動いた元の面を差し替えた索引`)。一番近い三角形の決め方は、どちらも同じ探索(`一番近い三角形の探索状態`)で行う。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断6。

#[path = "面の角の値補間def/一番近い三角形の探索状態def.rs"]
mod 一番近い三角形の探索状態def;
#[path = "面の角の値補間def/動いた元の面を差し替えた索引def.rs"]
mod 動いた元の面を差し替えた索引def;
#[path = "面の角の値補間def/面の角の値補間の組み立て器def.rs"]
mod 面の角の値補間の組み立て器def;

use std::cell::OnceCell;

use blitz_design::{MEntity, M不変Data};
use blitz_math::{ローカル, 位置};

use super::三角形の箱の木def::三角形の箱の木;
use super::今の頂点の位置map::今の頂点の位置Map;
use super::値を持つ三角形list::{UVの三角形List, 三角形の通し番号};
use super::写し直しの元の面def::写し直しの元の面;
use crate::位相つきのメッシュの形::try_calc角の位置listの法線;
use crate::要素の識別子::識別子を鍵にするMap;
use crate::{UVの層, メッシュの頂点List, 面の角のUV, 頂点の識別子};
use 一番近い三角形の探索状態def::一番近い三角形の探索状態;
pub(crate) use 動いた元の面を差し替えた索引def::動いた元の面を差し替えた索引;
pub(crate) use 面の角の値補間の組み立て器def::面の角の値補間の組み立て器;

/// @explain @contract 面の角の値補間とは、控えた形の元の面を扇形に分けた、角の UV を値で持つ三角形の列と、その列を探す木と、三角形を持つ元の面ごとの、三角形の範囲と法線の列と、三角形の通し番号から元の面を参照する対応の組のことである。三角形は列に1つだけ持つ。
/// 元の面の角の位置は、`今の頂点の位置Map` の規則(今のメッシュに全部の角の頂点があれば今の位置、無ければ控えた位置)で決める。作った後は変えない。作るあいだの途中の状態は、面の角の値補間の組み立て器が持つ。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 面の角の値補間 {
    三角形list: UVの三角形List,
    三角形の箱の木: Option<三角形の箱の木>,   // 三角形が1つも無ければ持たない
    元の面list: Vec<写し直しの元の面>,        // 三角形を1つ以上持つ元の面だけ
    三角形ごとの元の面の添字list: Vec<usize>, // 三角形の通し番号(列の中の位置)ごとに、対応する元の面list の添字を持つ列
}

impl M不変Data for 面の角の値補間 {}

impl 面の角の値補間 {
    pub(super) fn from三角形と元の面(三角形list: UVの三角形List, 元の面list: Vec<写し直しの元の面>, 三角形ごとの元の面の添字list: Vec<usize>) -> Self {
        let 三角形の箱の木 = 三角形の箱の木::from_uvの三角形list(&三角形list);
        Self {
            三角形list,
            三角形の箱の木,
            元の面list,
            三角形ごとの元の面の添字list,
        }
    }

    pub(super) fn 三角形の箱の木(&self) -> Option<&三角形の箱の木> {
        self.三角形の箱の木.as_ref()
    }
    pub(super) fn 三角形list(&self) -> &UVの三角形List {
        &self.三角形list
    }

    // @explain @contract UV の層が持つ控えた形の全部の元の面と、形の面の角の並び順の UV の列から索引を作る。UV の列の長さが形の面の角の数に等しいことは、UV の層の不変条件である。
    // 識別子の表には識別子のハッシュ器を使い、控えた位置の表は今のメッシュに無い頂点を初めて見たときだけ作る。面の角の位置は、面ごとに確保せず1本の列を使い回す。
    pub(crate) fn from_uvの層(層: &UVの層, 今の頂点list: &メッシュの頂点List) -> Self {
        let (形, uvlist) = (層.形(), 層.uvlist());
        let 今の位置map = 今の頂点の位置Map::from今の頂点list(今の頂点list);
        let 控えの位置map: OnceCell<識別子を鍵にするMap<&頂点の識別子, 位置<ローカル>>> = OnceCell::new();
        let 控えた位置 = |角: &頂点の識別子| match 控えの位置map.get_or_init(|| 形.頂点list().iter().map(|頂点| (頂点.識別子(), 頂点.位置())).collect()).get(角) {
            Some(位置) => *位置,
            None => panic!("控えた形の面の角は控えの頂点にある不変条件が破れている"),
        };
        // @purpose 角が n 個の面は n - 2 個の三角形に分けるので、三角形の数は面の角の数から面の数の2倍を引いた数を超えない。
        let 三角形の数の見込み = uvlist.len().saturating_sub(形.面list().len() * 2);
        let mut 組み立て器 = 面の角の値補間の組み立て器::from元の面の数と三角形の数の見込み(形.面list().len(), 三角形の数の見込み);
        let mut 角の位置list: Vec<位置<ローカル>> = Vec::new();
        let mut 面の最初の角の添字 = 0;
        for (元の面の添字, 面) in 形.面list().iter().enumerate() {
            let 角の数 = 面.角の頂点list().len();
            let 角のuvlist = &uvlist[面の最初の角の添字..面の最初の角の添字 + 角の数];
            面の最初の角の添字 += 角の数;
            今の位置map.calc控えた面の角の位置list(面, 控えた位置, &mut 角の位置list);
            組み立て器.元の面を足す(元の面の添字, &角の位置list, 角のuvlist);
        }
        組み立て器.into面の角の値補間()
    }

    // @explain @contract 今の面1つについて、面の角の位置の平均に一番近い元の面を決め、対象の位置ごとの UV を返す。元の面が1つも無いか、元の面と今の面の法線の内積が負なら None を返す。
    // 前提: 今の面の角の位置は3つ以上ある。
    pub(crate) fn calc今の面のuvlist(&self, 今の面の角の位置list: &[位置<ローカル>], 対象の位置list: &[位置<ローカル>]) -> Option<Vec<面の角のUV>> {
        let mut 探索 = 一番近い三角形の探索状態::from今の面の角の位置list(今の面の角の位置list);
        探索.索引の三角形を調べる(self);
        探索.calc一番近い元の面の上のuvlist(今の面の角の位置list, 対象の位置list)
    }

    // @explain 通し番号が指す三角形が属する元の面の上で、対象の位置ごとの UV を返す。今の面と元の面の法線の内積が負(表と裏が逆)なら None を返す。
    fn calc元の面の上のuvlist(&self, 番号: 三角形の通し番号, 今の面の角の位置list: &[位置<ローカル>], 対象の位置list: &[位置<ローカル>]) -> Option<Vec<面の角のUV>> {
        let 元の面 = &self.元の面list[self.三角形ごとの元の面の添字list[番号.添字()]];
        if 元の面.表と裏が逆か(try_calc角の位置listの法線(今の面の角の位置list).ok()) {
            return None;
        }
        対象の位置list.iter().map(|位置| 元の面.calc位置のuv(&self.三角形list, *位置)).collect()
    }
}
