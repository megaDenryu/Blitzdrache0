//! @proof 入力頂点と入力辺から、切った後の頂点を調べる対応表。
use super::入力頂点の分類def::入力頂点の分類;
use super::切った後の頂点番号def::切った後の頂点番号;
use super::鏡の面からの距離def::鏡の面からの距離;
use super::鏡の面で切った頂点def::鏡の面で切った頂点;
use super::鏡の面に対する頂点の側def::鏡の面に対する頂点の側;
use crate::{位相つきのメッシュ, 辺の番号, 鏡像の設定, 頂点の番号};

/// @proof 鏡の面で切った頂点と切り口とは、残る頂点に辺の切り口を続けた列と、入力の番号からその列を参照するための対応表である。
pub(super) struct 鏡の面で切った頂点と切り口 {
    pub(super) 頂点list: Vec<鏡の面で切った頂点>,
    入力頂点list: Vec<入力頂点の分類>,
    辺の切り口list: Option<Vec<Option<切った後の頂点番号>>>,
}

impl 鏡の面で切った頂点と切り口 {
    pub(super) fn from設定と入力(設定: &鏡像の設定, 入力: &位相つきのメッシュ) -> Self {
        let mut 頂点list = Vec::with_capacity(入力.頂点list().len());
        let 入力頂点list = 入力頂点の分類::calc入力頂点の分類list(設定, 入力, &mut 頂点list);
        let 辺の切り口list = 設定.鏡の面を超えないか().then(|| Self::calc辺の切り口list(設定, 入力, &入力頂点list, &mut 頂点list));
        Self {
            頂点list, 入力頂点list, 辺の切り口list
        }
    }

    fn calc辺の切り口list(設定: &鏡像の設定, 入力: &位相つきのメッシュ, 分類list: &[入力頂点の分類], 頂点list: &mut Vec<鏡の面で切った頂点>) -> Vec<Option<切った後の頂点番号>> {
        入力
            .辺list()
            .iter辺の番号と辺()
            .map(|(番号, 辺)| 鏡の面で切った頂点::calc辺の切り口(設定, 入力, 分類list, 番号, 辺).map(|点| 切った後の頂点番号::足す(頂点list, 点)))
            .collect()
    }

    pub(super) fn find残した頂点の番号(&self, 番号: 頂点の番号) -> Option<切った後の頂点番号> {
        self.入力頂点list[番号.添字()].残した頂点の番号
    }

    pub(super) fn 切り口(&self, 辺: 辺の番号) -> Option<切った後の頂点番号> {
        self.辺の切り口list.as_ref()?[辺.添字()]
    }

    pub(super) fn 分類が同じか(&self, 前: &位相つきのメッシュ, 設定: &鏡像の設定) -> bool {
        self.入力頂点list.iter().zip(前.頂点list()).all(|(今, 点)| 今.距離.側 == 鏡の面からの距離::from設定と位置(設定, 点.位置()).側)
    }

    // @explain @purpose 切り落とすときに、入力の面が1枚以上あり、残す側の頂点(鏡の面の上の頂点を除く)を角に持つ面が1枚も無いか。鏡の面の上の頂点だけを残す面は、線か鏡の面の上の面しか残さず、継ぎ目をつなげば像と重なって消え、つながなければ像と重なった面だけになる。鏡の面を形の外へ動かしたときと境目ちょうどに置いたときで結果を変えないため、どちらも全部切り落としたことにする。
    pub(super) fn 形が全部切り落とされたか(&self, 入力: &位相つきのメッシュ) -> bool {
        self.辺の切り口list.is_some() && !入力.面list().is_empty() && !入力.面list().iter().any(|面| 面.角list().iter().any(|角| self.入力頂点list[角.添字()].距離.側 == 鏡の面に対する頂点の側::残す側))
    }

    // @explain @contract 外周を一周したときに「切り落とす角から残る角へ」が2回あれば、交点の位置で輪の結び方が変わりうる。
    pub(super) fn 残る外周が複数ある面を含むか(&self, 入力: &位相つきのメッシュ) -> bool {
        self.辺の切り口list.is_some()
            && 入力.面list().iter().any(|面| {
                let 角list = 面.角list();
                if 角list.len() < 4 {
                    return false;
                }
                let mut 前は残る = self.find残した頂点の番号(角list[角list.len() - 1]).is_some();
                let mut 外周がある = false;
                for &角 in 角list {
                    let 今は残る = self.find残した頂点の番号(角).is_some();
                    if 今は残る && !前は残る {
                        if 外周がある {
                            return true;
                        }
                        外周がある = true;
                    }
                    前は残る = 今は残る;
                }
                false
            })
    }
}
