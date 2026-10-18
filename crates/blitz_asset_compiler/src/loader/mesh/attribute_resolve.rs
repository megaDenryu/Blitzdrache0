//! 未確定頂点属性(NORMAL/TANGENT欠如の可能性あり)を最終的なメッシュ頂点属性へ解決する
//! (判断46)。複数プリミティブ連結後の全体に対して1回だけ計算する。
//! glTF から読んだ生の成分は、ここで位置・方向・接線の型へ通す。非有限の位置・単位長でない法線と接線・+1か-1でない接線の w 成分を拒む。UVは検査しない(契約の検査が非有限のUVを拒む)。

use blitz_engine::{メッシュ頂点属性, メッシュ頂点属性の生成Error, 頂点の接線};
use blitz_math::{位置, 方向};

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
        .map(|(((位置, 法線), 接線), uv)| -> Result<メッシュ頂点属性, メッシュ頂点属性の生成Error> {
            let 位置 = 位置::try_fromxyz配列(位置).map_err(|_| メッシュ頂点属性の生成Error::位置が非有限)?;
            let 法線 = 方向::try_new(法線[0], 法線[1], 法線[2]).map_err(|_| メッシュ頂点属性の生成Error::法線が不正)?;
            let 接線 = 頂点の接線::try_fromxyzw配列(接線).map_err(|_| メッシュ頂点属性の生成Error::接線が不正)?;
            Ok(メッシュ頂点属性::new(位置, 法線, 接線, uv))
        })
        .collect()
}
