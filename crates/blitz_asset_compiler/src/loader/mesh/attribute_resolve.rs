//! 未確定頂点属性(NORMAL/TANGENT欠如の可能性あり)を最終的なメッシュ頂点属性へ解決する
//! (判断46)。複数プリミティブ連結後の全体に対して1回だけ計算する。

use blitz_engine::{メッシュ頂点属性, メッシュ頂点属性の生成Error};

use super::primitive::未確定頂点属性;
use super::接線を埋める::接線を確定する;
use super::法線を埋める::法線を確定する;

pub(super) fn try_頂点属性を確定する(頂点一覧: Vec<未確定頂点属性>, インデックス一覧: &[u32]) -> Result<Vec<メッシュ頂点属性>, メッシュ頂点属性の生成Error> {
    let 頂点数 = 頂点一覧.len();
    let mut 位置一覧 = Vec::with_capacity(頂点数);
    let mut 法線一覧 = Vec::with_capacity(頂点数);
    let mut 接線一覧 = Vec::with_capacity(頂点数);
    let mut uv一覧 = Vec::with_capacity(頂点数);
    for 属性 in 頂点一覧 {
        位置一覧.push(属性.位置);
        法線一覧.push(属性.法線);
        接線一覧.push(属性.接線);
        uv一覧.push(属性.uv);
    }

    let 確定法線一覧 = 法線を確定する(&位置一覧, インデックス一覧, 法線一覧);
    let 確定接線一覧 = 接線を確定する(&確定法線一覧, 接線一覧);

    位置一覧
        .into_iter()
        .zip(確定法線一覧)
        .zip(確定接線一覧)
        .zip(uv一覧)
        .map(|(((位置, 法線), 接線), uv)| メッシュ頂点属性::default().try_with位置(位置).and_then(|頂点| 頂点.try_with法線(法線)).and_then(|頂点| 頂点.try_with接線(接線)).map(|頂点| 頂点.with_uv(uv)))
        .collect()
}
