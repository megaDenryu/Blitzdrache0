//! @explain @contract @coupled 高さ格子を粗マスへ区切る分割と、粗マスごとの升内平均。粗マスから地形を生成する計算(塗っていない粗マスの制御点)と、高さ場から粗マスを導く計算(全ての粗マスの塗り)が同じ平均を使う。
//! 粗マス(列, 行)が含む格子点は、東の添字が 列 × 一辺 から (列 + 1) × 一辺 まで、南の添字が 行 × 一辺 から (行 + 1) × 一辺 までの (一辺 + 1) の2乗個である。隣の粗マスと縁の格子点を共有する。
//! 計算はブラウザ版の `粗マスの格子分割.ts` と同じである。

use blitz_design::{MValueObject, M不変Data};

use super::倍精度の高さと層の重みdef::倍精度の高さと層の重み;
use super::粗マスの一辺def::粗マスの一辺;
use super::粗マスの位置def::粗マスの位置;
use super::粗マスの計算の失敗def::粗マスの計算Error;
use crate::地表材質::{地表材質の層, 地表材質の重み, 正規化する前の層の重み};
use crate::{高さ場, 高さ場の格子の寸法};

// @explain @contract 粗マスの分割とは、格子の1辺の格子点の数と、粗マスの一辺の升目の数と、1辺に並ぶ粗マスの数の組のことである。一辺の升目の数は格子の升目の数を割り切る。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 粗マスの分割 {
    一辺の格子点の数: u16,
    一辺の升目の数: u16,
    一辺の粗マスの数: u16,
}

impl M不変Data for 粗マスの分割 {}
impl MValueObject for 粗マスの分割 {}

impl 粗マスの分割 {
    pub(crate) fn try_new(寸法: 高さ場の格子の寸法, 一辺: 粗マスの一辺) -> Result<Self, 粗マスの計算Error> {
        let 格子の升目の数 = 寸法.一辺の格子点の数() - 1;
        let 一辺の升目の数 = 一辺.升目の数();
        if !格子の升目の数.is_multiple_of(一辺の升目の数) {
            return Err(粗マスの計算Error::一辺が格子を割り切らない { 一辺の升目の数, 格子の升目の数 });
        }
        Ok(Self {
            一辺の格子点の数: 寸法.一辺の格子点の数(),
            一辺の升目の数,
            一辺の粗マスの数: 格子の升目の数 / 一辺の升目の数,
        })
    }

    pub(crate) fn 一辺の格子点の数(&self) -> u16 {
        self.一辺の格子点の数
    }

    pub(crate) fn 一辺の升目の数(&self) -> u16 {
        self.一辺の升目の数
    }

    pub(crate) fn 一辺の粗マスの数(&self) -> u16 {
        self.一辺の粗マスの数
    }

    // @explain @contract 北西の角から、行を外側・列を内側にして並べた全ての粗マスの位置。粗マスの番号はこの順である。
    pub(crate) fn 粗マスの位置list(&self) -> Vec<粗マスの位置> {
        (0..self.一辺の粗マスの数).flat_map(|行| (0..self.一辺の粗マスの数).map(move |列| 粗マスの位置::北西の角の粗マス().with列(列).with行(行))).collect()
    }

    pub(crate) fn try_粗マスの番号(&self, 位置: 粗マスの位置) -> Result<usize, 粗マスの計算Error> {
        if 位置.列() >= self.一辺の粗マスの数 || 位置.行() >= self.一辺の粗マスの数 {
            return Err(粗マスの計算Error::塗りが格子の外を指す {
                列: 位置.列(),
                行: 位置.行(),
                一辺の粗マスの数: self.一辺の粗マスの数,
            });
        }
        Ok(usize::from(位置.行()) * usize::from(self.一辺の粗マスの数) + usize::from(位置.列()))
    }

    // @explain 粗マスごとに、含む格子点の高さの平均と4層の重みの平均を、粗マスの番号の順に求める。
    pub(crate) fn calc升内平均(&self, 高さ場: &高さ場, 重み: &地表材質の重み) -> Vec<倍精度の高さと層の重み> {
        let (一辺, 升目) = (usize::from(self.一辺の格子点の数), usize::from(self.一辺の升目の数));
        let 点の数 = f64::from(self.一辺の升目の数 + 1) * f64::from(self.一辺の升目の数 + 1);
        self.粗マスの位置list()
            .into_iter()
            .map(|位置| {
                let mut 高さの合計 = 0.0;
                let mut 重みの合計 = [0.0_f64; 4];
                for 南の添字 in usize::from(位置.行()) * 升目..=(usize::from(位置.行()) + 1) * 升目 {
                    for 東の添字 in usize::from(位置.列()) * 升目..=(usize::from(位置.列()) + 1) * 升目 {
                        高さの合計 += f64::from(高さ場.高さlist()[南の添字 * 一辺 + 東の添字].値());
                        for 層 in 地表材質の層::層の番号の順 {
                            重みの合計[層.配列の中の位置()] += f64::from(重み.重みlist()[南の添字 * 一辺 + 東の添字].層の重みを読む(層));
                        }
                    }
                }
                倍精度の高さと層の重み::new(高さの合計 / 点の数, 正規化する前の層の重み::層ごとに求めて作る(|層| 重みの合計[層.配列の中の位置()] / 点の数))
            })
            .collect()
    }
}
