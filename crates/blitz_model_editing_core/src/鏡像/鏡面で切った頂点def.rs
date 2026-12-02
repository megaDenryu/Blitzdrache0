//! 入力頂点と入力辺から、切った後の頂点を引く対応表。
use super::切った頂点の由来def::切った頂点の由来;
use super::鏡の面からの距離def::鏡の面からの距離;
use crate::{位相つきのメッシュ, 辺の番号, 鏡像の設定, 頂点の番号};
use blitz_math::{メートル, ローカル, 位置, 大域メートル};
use std::cmp::Ordering;

#[derive(Clone, Copy)]
pub(super) struct 切った後の頂点番号(usize);

impl 切った後の頂点番号 {
    pub(super) fn 参照<T>(self, 列: &[T]) -> &T {
        &列[self.0]
    }

    fn 足す(列: &mut Vec<鏡面で切った頂点>, 点: 鏡面で切った頂点) -> Self {
        let 番号 = Self(列.len());
        列.push(点);
        番号
    }
}

pub(super) struct 鏡面で切った頂点 {
    pub(super) 由来: 切った頂点の由来,
    pub(super) 位置: 位置<ローカル>,
    pub(super) 面の上: bool,
}

struct 入力頂点の分類 {
    距離: 鏡の面からの距離,
    残る番号: Option<切った後の頂点番号>,
}

pub(super) struct 鏡面で切った頂点列 {
    pub(super) 頂点list: Vec<鏡面で切った頂点>,
    入力頂点list: Vec<入力頂点の分類>,
    辺の切り口: Vec<Option<切った後の頂点番号>>,
}

impl 鏡面で切った頂点列 {
    pub(super) fn 残る番号(&self, 番号: 頂点の番号) -> Option<切った後の頂点番号> {
        self.入力頂点list[番号.添字()].残る番号
    }
    pub(super) fn 切り口(&self, 辺: 辺の番号) -> Option<切った後の頂点番号> {
        self.辺の切り口[辺.添字()]
    }
    pub(super) fn 分類が同じか(&self, 前: &位相つきのメッシュ, 設定: &鏡像の設定) -> bool {
        self.入力頂点list.iter().zip(前.頂点list()).all(|(今, 点)| 今.距離.側 == 設定.鏡の面からの距離(点.位置()).側)
    }
}

impl 鏡像の設定 {
    pub(super) fn calc鏡面で切った頂点(&self, 入力: &位相つきのメッシュ) -> 鏡面で切った頂点列 {
        let 軸 = self.軸().添字();
        let mut 頂点list = Vec::with_capacity(入力.頂点list().len());
        let 入力頂点list: Vec<_> = 入力
            .iter頂点の番号と頂点()
            .map(|(番号, 頂点)| {
                let 元 = 頂点.位置();
                let 距離 = self.鏡の面からの距離(元);
                let 残す = match 距離.側 {
                    Ordering::Less => !self.鏡の面を超えないか(),
                    Ordering::Equal | Ordering::Greater => true,
                };
                let 残る番号 = 残す.then(|| {
                    let 面の上 = 距離.側 == Ordering::Equal;
                    let mut 成分 = [元.x(), 元.y(), 元.z()];
                    if 面の上 && self.継ぎ目をつなぐか() {
                        成分[軸] = self.面の位置();
                    }
                    let 点 = 鏡面で切った頂点 {
                        由来: 切った頂点の由来::入力の頂点(番号),
                        位置: 位置::new(成分[0], 成分[1], 成分[2]),
                        面の上,
                    };
                    切った後の頂点番号::足す(&mut 頂点list, 点)
                });
                入力頂点の分類 { 距離, 残る番号 }
            })
            .collect();
        if !self.鏡の面を超えないか() {
            return 鏡面で切った頂点列 {
                頂点list,
                入力頂点list,
                辺の切り口: Vec::new(),
            };
        }
        let 辺の切り口 = 入力
            .iter辺の番号と辺()
            .map(|(番号, 辺)| {
                let (一方, 他方) = (辺.小さい方の端(), 辺.大きい方の端());
                let a = 入力頂点list[一方.添字()].距離;
                let b = 入力頂点list[他方.添字()].距離;
                if !matches!((a.側, b.側), (Ordering::Less, Ordering::Greater) | (Ordering::Greater, Ordering::Less)) {
                    return None;
                }
                let (一方の割合, 他方の割合) = a.交点の割合(b);
                let p = 入力.頂点(一方).位置();
                let q = 入力.頂点(他方).位置();
                let 混ぜる = |x: メートル, y: メートル| {
                    (大域メートル::fromメートル(x) * 一方の割合 + 大域メートル::fromメートル(y) * 他方の割合)
                        .try_toメートル()
                        .unwrap_or_else(|理由| panic!("両端の間の位置は単精度の範囲内である: {理由}"))
                };
                let mut 成分 = [混ぜる(p.x(), q.x()), 混ぜる(p.y(), q.y()), 混ぜる(p.z(), q.z())];
                成分[軸] = self.面の位置();
                let 由来 = 切った頂点の由来::from交差する辺(番号, 一方の割合, 他方の割合);
                let 点 = 鏡面で切った頂点 {
                    由来,
                    位置: 位置::new(成分[0], 成分[1], 成分[2]),
                    面の上: true,
                };
                Some(切った後の頂点番号::足す(&mut 頂点list, 点))
            })
            .collect();
        鏡面で切った頂点列 { 頂点list, 入力頂点list, 辺の切り口 }
    }
}
