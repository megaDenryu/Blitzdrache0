//! @proof 入力頂点ごとの鏡の面に対する分類と、切った後に残る場合の頂点番号をまとめて持つ。
use super::切った後の頂点番号def::切った後の頂点番号;
use super::切った頂点の由来def::切った頂点の由来;
use super::鏡の面からの距離def::鏡の面からの距離;
use super::鏡の面で切った頂点def::鏡の面で切った頂点;
use super::鏡の面に対する頂点の側def::鏡の面に対する頂点の側;
use crate::{位相つきのメッシュ, 鏡像の設定};
use blitz_design::{MValueObject, M不変Data};
use blitz_math::位置;

/// @proof 入力頂点の分類とは、入力頂点の鏡の面からの距離と、切った後にも残る場合の頂点番号の組である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 入力頂点の分類 {
    pub(super) 距離: 鏡の面からの距離,
    pub(super) 残した頂点の番号: Option<切った後の頂点番号>,
}

impl M不変Data for 入力頂点の分類 {}
impl MValueObject for 入力頂点の分類 {}

impl 入力頂点の分類 {
    pub(super) fn calc入力頂点の分類list(設定: &鏡像の設定, 入力: &位相つきのメッシュ, 頂点list: &mut Vec<鏡の面で切った頂点>) -> Vec<Self> {
        let mut 分類list = Vec::with_capacity(入力.頂点list().len());
        for (番号, 頂点) in 入力.頂点list().iter頂点の番号と頂点() {
            let 元の位置 = 頂点.位置();
            let 距離 = 鏡の面からの距離::from設定と位置(設定, 元の位置);
            let 残すか = match 距離.側 {
                鏡の面に対する頂点の側::切り落とす側 => !設定.鏡の面を超えないか(),
                鏡の面に対する頂点の側::面の上 | 鏡の面に対する頂点の側::残す側 => true,
            };
            let 残した頂点の番号 = 残すか.then(|| {
                let 面の上か = 距離.側 == 鏡の面に対する頂点の側::面の上;
                let mut 成分 = [元の位置.x(), 元の位置.y(), 元の位置.z()];
                if 面の上か && 設定.継ぎ目をつなぐか() {
                    成分[設定.軸().添字()] = 設定.面の位置();
                }
                let 点 = 鏡の面で切った頂点 {
                    由来: 切った頂点の由来::入力の頂点(番号),
                    位置: 位置::new(成分[0], 成分[1], 成分[2]),
                    面の上か,
                };
                切った後の頂点番号::足す(頂点list, 点)
            });
            分類list.push(Self { 距離, 残した頂点の番号 });
        }
        分類list
    }
}
