//! @contract @explain 未確定頂点属性(NORMAL/TANGENT欠如の可能性あり)を最終的なメッシュ頂点属性へ解決する
//! (判断46)。複数プリミティブ連結後の全体に対して1回だけ計算する。
//! glTF から読んだ生の成分は、ここで位置・方向・接線の型へ通す。法線と接線の向きは、作者の書き出しの丸めを受け入れるため正規化してから方向にし、接線の w 成分は符号で右手か左手を決める。非有限の位置、長さが0か非有限の法線と接線の向き、0か非有限の w 成分を拒む。UVは検査しない。

use blitz_engine::{メッシュ頂点属性, メッシュ頂点属性の生成Error, 従法線の向きKind, 頂点の接線};
use blitz_math::{ローカル, 位置, 方向};

use super::primitive::未確定頂点属性;
use super::ベクトルの演算::正規化する;
use super::接線を埋める::接線を確定する;
use super::法線を埋める::法線を確定する;

pub(super) fn try_頂点属性を確定する(頂点一覧: Vec<未確定頂点属性>, インデックス一覧: &[u32]) -> Result<Vec<メッシュ頂点属性>, メッシュ頂点属性の生成Error> {
    let 頂点数 = 頂点一覧.len();
    let mut 位置一覧 = Vec::with_capacity(頂点数);
    let mut 法線一覧 = Vec::with_capacity(頂点数);
    let mut 接線一覧 = Vec::with_capacity(頂点数);
    let mut テクスチャ座標list = Vec::with_capacity(頂点数);
    for 属性 in 頂点一覧 {
        位置一覧.push(属性.位置);
        法線一覧.push(属性.法線);
        接線一覧.push(属性.接線);
        テクスチャ座標list.push(属性.テクスチャ座標);
    }

    let 確定法線一覧 = 法線を確定する(&位置一覧, インデックス一覧, 法線一覧);
    let 確定接線一覧 = 接線を確定する(&確定法線一覧, 接線一覧);

    位置一覧
        .into_iter()
        .zip(確定法線一覧)
        .zip(確定接線一覧)
        .zip(テクスチャ座標list)
        .map(|(((位置, 法線), 接線), テクスチャ座標)| -> Result<メッシュ頂点属性, メッシュ頂点属性の生成Error> {
            let 位置 = 位置::try_from_xyz配列(位置).map_err(|_| メッシュ頂点属性の生成Error::位置が非有限)?;
            let 法線 = try_正規化した向き(法線).ok_or(メッシュ頂点属性の生成Error::法線が不正)?;
            let 接線 = try_正規化した接線(接線).ok_or(メッシュ頂点属性の生成Error::接線が不正)?;
            メッシュ頂点属性::try_from位置と法線と接線とテクスチャ座標(位置, 法線, 接線, テクスチャ座標)
        })
        .collect()
}

// @rejected @explain 退化した向きは零にして方向の生成で拒む。欠けた属性を埋める処理とは違い、作者の不正な値を既定方向へ読み替えない。
fn try_正規化した向き(成分: [f32; 3]) -> Option<方向<ローカル>> {
    方向::try_from_xyz配列(正規化する(成分, [0.0; 3])).ok()
}

// @explain @external 接線の向きを正規化し、w 成分の符号で掌の向きを決める。0か非有限の w は、符号を決められないため無い。
fn try_正規化した接線(成分: [f32; 4]) -> Option<頂点の接線> {
    let [x, y, z, w] = 成分;
    let 掌の向き = match w {
        w if w.is_finite() && w > 0.0 => 従法線の向きKind::右手,
        w if w.is_finite() && w < 0.0 => 従法線の向きKind::左手,
        _ => return None,
    };
    Some(頂点の接線::new(try_正規化した向き([x, y, z])?, 掌の向き))
}
