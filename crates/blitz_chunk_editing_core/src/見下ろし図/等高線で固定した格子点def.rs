//! @explain @coupled @purpose @contract 等高線から高さ場を生成する計算の、等高線が通る格子点の固定と、固定していない格子点を解く反復。
//! 計算はブラウザ版の `等高線の格子点への固定.ts` と `等高線から高さ場を生成する計算.ts` と同じである。各線分を格子の間隔の半分の刻みで標本し、標本ごとに最も近い格子点をその線の高さに固定する。
//! 刻みを格子の間隔の半分に抑えるのは、隣り合う標本の最寄りの格子点が上下左右で繋がり、線が格子の上で途切れないためである。
//! 固定していない内側の格子点は、上下左右の平均へその場で置き換える反復(ガウス・ザイデル法)で解く。外周の格子点は変えず、隣のチャンクとの縁の一致を壊さない。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{try_to単精度の無次元量, メートル};

use super::等高線def::等高線;
use super::等高線から高さ場を生成できない理由def::等高線からの高さ場の生成Error;
use crate::ブラウザ版と同じ数値計算::ブラウザ版と同じ四捨五入;
use crate::実数の切り捨ての計算::calc切り捨てた整数;
use crate::高さ場の格子の寸法;

// @explain @purpose 同じ拘束を表す2本の等高線の単精度への丸めの差だけを吸収し、人が描き分けた高さの違いは拒む差(メートル)。
const 高さの一致とみなす差: f64 = 0.0001;
const 収束とみなす最大の変化: f64 = 0.001;
const 反復の上限の格子点の総数に対する倍率: usize = 10;

// @explain 固定した高さとは、格子点を固定した等高線の、一覧の中の番号と高さの組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
struct 固定した高さ {
    等高線の番号: usize,
    高さ: メートル,
}

impl M不変Data for 固定した高さ {}
impl MValueObject for 固定した高さ {}

// @explain 等高線で固定した格子点とは、格子点ごとに、固定した等高線の高さを持つか持たないかの配列のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 等高線で固定した格子点 {
    寸法: 高さ場の格子の寸法,
    固定した高さlist: Vec<Option<固定した高さ>>,
}

impl M不変Data for 等高線で固定した格子点 {}
impl MValueObject for 等高線で固定した格子点 {}

impl 等高線で固定した格子点 {
    pub(crate) fn try_from等高線list(等高線list: &[等高線], 寸法: 高さ場の格子の寸法) -> Result<Self, 等高線からの高さ場の生成Error> {
        let 一辺 = usize::from(寸法.一辺の格子点の数());
        let mut 固定した高さlist: Vec<Option<固定した高さ>> = vec![None; 寸法.格子点の総数()];
        for (等高線の番号, 線) in 等高線list.iter().enumerate() {
            for 位置 in 線.拘束を標本する位置list(寸法.倍精度の格子間隔() / 2.0) {
                let 最寄りの添字 = |長さ: f64| {
                    calc切り捨てた整数(ブラウザ版と同じ四捨五入((長さ + 寸法.倍精度の一辺の半分の長さ()) / 寸法.倍精度の格子間隔()))
                        .and_then(|整数| u16::try_from(整数).ok())
                        .filter(|添字| *添字 < 寸法.一辺の格子点の数())
                };
                let (Some(東の添字), Some(南の添字)) = (最寄りの添字(位置.東()), 最寄りの添字(位置.南())) else {
                    continue;
                };
                let 番号 = usize::from(南の添字) * 一辺 + usize::from(東の添字);
                if let Some(先) = 固定した高さlist[番号]
                    && 先.等高線の番号 != 等高線の番号
                    && (f64::from(先.高さ.値()) - f64::from(線.高さ().値())).abs() > 高さの一致とみなす差
                {
                    return Err(等高線からの高さ場の生成Error::異なる高さを拘束している {
                        先の等高線の番号: 先.等高線の番号,
                        後の等高線の番号: 等高線の番号,
                        東の添字,
                        南の添字,
                        先の高さ: 先.高さ,
                        後の高さ: 線.高さ(),
                    });
                }
                固定した高さlist[番号] = Some(固定した高さ { 等高線の番号, 高さ: 線.高さ() });
            }
        }
        Ok(Self { 寸法, 固定した高さlist })
    }

    // @explain @contract 内側の固定した格子点へ等高線の高さを書き、固定していない内側の格子点を上下左右の平均へ近づける。1反復の最大の変化が0.001メートル未満で止め、反復の上限(格子点の総数の10倍)に達したら未収束のまま返す。
    pub(crate) fn 固定していない格子点を解いた高さlist(&self, 現在の高さlist: &[メートル]) -> Vec<メートル> {
        let 一辺 = usize::from(self.寸法.一辺の格子点の数());
        let 内側 = |番号: usize| (1..一辺 - 1).contains(&(番号 % 一辺)) && (1..一辺 - 1).contains(&(番号 / 一辺));
        let mut 高さlist: Vec<f32> = 現在の高さlist
            .iter()
            .zip(&self.固定した高さlist)
            .enumerate()
            .map(|(番号, (高さ, 固定))| (*固定).filter(|_| 内側(番号)).map_or(*高さ, |固定| 固定.高さ).値())
            .collect();
        let 解く番号: Vec<usize> = (0..高さlist.len()).filter(|番号| 内側(*番号) && self.固定した高さlist[*番号].is_none()).collect();
        for _ in 0..self.寸法.格子点の総数() * 反復の上限の格子点の総数に対する倍率 {
            let mut 最大の変化 = 0.0_f64;
            for 番号 in 解く番号.iter().copied() {
                let 平均 = (f64::from(高さlist[番号 - 1]) + f64::from(高さlist[番号 + 1]) + f64::from(高さlist[番号 - 一辺]) + f64::from(高さlist[番号 + 一辺])) / 4.0;
                最大の変化 = 最大の変化.max((平均 - f64::from(高さlist[番号])).abs());
                高さlist[番号] = match try_to単精度の無次元量(平均) {
                    Ok(狭めた) => 狭めた,
                    Err(失敗) => panic!("有限の高さの平均は単精度に収まるという不変条件が破られた: {失敗}"),
                };
            }
            if 最大の変化 < 収束とみなす最大の変化 {
                break;
            }
        }
        高さlist.into_iter().map(メートル::new).collect()
    }
}
