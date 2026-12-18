//! 凸の切り抜き。

use std::f64::consts::TAU;

use blitz_design::{MValueObject, M不変Data};

use super::{経路, 経路の切り抜きError, 経路の区間, 部分経路};
use crate::幾何::点;

/// @proof @contract @purpose @external 凸の切り抜きとは、それより後の塗る操作と線を引く操作を、内側だけに限る凸の形のことである。Canvas の `clip()` に当たる。
/// 凸に限るのは、egui の図形の層が凸の多角形で三角形と線を切る(Sutherland–Hodgman の方法)ためである。モックの切り抜きは2か所とも凸のレンズの形である。
/// 作れるのは、部分経路が1つで、その区間の点(始点・制御点・終点)を順につないだ多角形が凸であるか、全周の楕円の弧1つだけの経路である。制御点の多角形が凸なら曲線で囲んだ形も凸である(ベジェ曲線の変動減少の性質)。
#[derive(Debug, Clone, PartialEq)]
pub struct 凸の切り抜き {
    部分経路: 部分経路,
}

impl M不変Data for 凸の切り抜き {}
impl MValueObject for 凸の切り抜き {}

impl 凸の切り抜き {
    /// @explain @contract @purpose 経路が凸の形であることを検査して作る。凸でない経路は、egui の図形の層で切り抜けないので断る。
    pub fn try_from経路(経路: &経路) -> Result<Self, 経路の切り抜きError> {
        let [部分経路] = 経路.部分経路list() else {
            return Err(経路の切り抜きError::部分経路が1つでない {
                部分経路の数: 経路.部分経路list().len()
            });
        };
        check凸の形(部分経路)?;
        Ok(Self { 部分経路: 部分経路.clone() })
    }

    /// @explain @contract 切り抜く形の部分経路(写した後の座標)。閉じていなくても閉じたものとして扱う。
    pub fn 部分経路(&self) -> &部分経路 {
        &self.部分経路
    }
}

fn check凸の形(部分経路: &部分経路) -> Result<(), 経路の切り抜きError> {
    let 弧を含むか = 部分経路.区間list().iter().any(|区間| matches!(区間, 経路の区間::楕円の弧(_)));
    if 弧を含むか {
        return match 部分経路.区間list() {
            [経路の区間::楕円の弧(弧)] if 弧.全周か() => Ok(()),
            _ => Err(経路の切り抜きError::全周でない弧を含む),
        };
    }
    if 多角形が凸か(&制御点の多角形(部分経路)) { Ok(()) } else { Err(経路の切り抜きError::凸でない) }
}

// @explain 始点と、区間ごとの制御点と終点を順に並べた多角形。続けて同じ点が来たら1つにまとめる。
fn 制御点の多角形(部分経路: &部分経路) -> Vec<点> {
    let mut 点list = vec![部分経路.始点()];
    for 区間 in 部分経路.区間list() {
        let 区間の点list = match *区間 {
            経路の区間::直線 { 終点 } => vec![終点],
            経路の区間::二次曲線 { 制御点, 終点 } => vec![制御点, 終点],
            経路の区間::三次曲線 { 制御点1, 制御点2, 終点 } => vec![制御点1, 制御点2, 終点],
            経路の区間::楕円の弧(弧) => vec![弧.calc写した終点()],
        };
        for 点 in 区間の点list {
            if 点list.last() != Some(&点) {
                点list.push(点);
            }
        }
    }
    if 点list.len() > 1 && 点list.first() == 点list.last() {
        点list.pop();
    }
    点list
}

// @explain @contract 閉じた多角形の曲がりがどの頂点でも同じ向きで、曲がりの合計が1周を超えないか。点が3つ未満なら面積が無いので凸とみなす。
// 注意: 一直線に並んだ点の外積は、変換の丸めで0の前後に揺れる。辺の長さの積に対して十分小さい外積は0とみなす。
fn 多角形が凸か(点list: &[点]) -> bool {
    let 点の数 = 点list.len();
    if 点の数 < 3 {
        return true;
    }
    let (mut 左回りを見たか, mut 右回りを見たか, mut 曲がりの合計) = (false, false, 0.0_f64);
    for 番号 in 0..点の数 {
        let 入る辺 = 点list[(番号 + 1) % 点の数] - 点list[番号];
        let 出る辺 = 点list[(番号 + 2) % 点の数] - 点list[(番号 + 1) % 点の数];
        let 外積 = 入る辺.calc外積(出る辺);
        let 内積 = 入る辺.calc内積(出る辺);
        let 誤差の幅 = 1e-9 * 入る辺.calc長さ() * 出る辺.calc長さ();
        左回りを見たか |= 外積 > 誤差の幅;
        右回りを見たか |= 外積 < -誤差の幅;
        曲がりの合計 += 外積.atan2(内積);
    }
    !(左回りを見たか && 右回りを見たか) && 曲がりの合計.abs() <= TAU + 1e-6
}
