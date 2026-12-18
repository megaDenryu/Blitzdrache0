//! @explain 1プリミティブから頂点属性一覧・インデックス一覧を取り出す。NORMAL/TANGENTは
//! 欠如することがあるため未確定のまま返す。計算充填はメッシュ全体連結後に
//! `attribute_resolve`が行う(判断46)。

use crate::error::{ソースのglTFのreadError, ソースのglTFの値の確認Error};

use super::super::document::読み込んだGltf;

/// @explain NORMAL/TANGENTが未確定(欠如の可能性がある)の頂点属性。
pub(super) struct 未確定頂点属性 {
    pub(super) 位置: [f32; 3],
    pub(super) 法線: Option<[f32; 3]>,
    pub(super) 接線: Option<[f32; 4]>,
    pub(super) テクスチャ座標: [f32; 2],
}

pub(super) struct 未確定メッシュデータ {
    pub(super) 頂点一覧: Vec<未確定頂点属性>,
    pub(super) インデックス一覧: Vec<u32>,
}

/// @external @explain UV未指定のプリミティブは(0,0)充填を行う（テクスチャ無しメッシュの正常系）。
/// インデックス未指定のプリミティブは頂点順の連番を充填する
/// （非インデックス描画というglTF仕様上の正当な意味を素直に翻訳したもの）。
pub(super) fn try_プリミティブから取り出す(gltf: &読み込んだGltf, プリミティブ: &gltf::Primitive<'_>) -> Result<未確定メッシュデータ, ソースのglTFのreadError> {
    let 読み取り器 = プリミティブ.reader(|バッファ| gltf.バッファ一覧.get(バッファ.index()).map(Vec::as_slice));

    let 位置一覧: Vec<[f32; 3]> = 読み取り器.read_positions().ok_or(ソースのglTFのreadError::頂点位置なし)?.collect();
    let 頂点数 = 位置一覧.len();

    let 法線一覧: Option<Vec<[f32; 3]>> = 読み取り器.read_normals().map(Iterator::collect);
    let 接線一覧: Option<Vec<[f32; 4]>> = 読み取り器.read_tangents().map(Iterator::collect);

    let テクスチャ座標list: Vec<[f32; 2]> = match 読み取り器.read_tex_coords(0) {
        Some(読み取り) => 読み取り.into_f32().collect(),
        None => vec![[0.0, 0.0]; 頂点数],
    };

    let インデックス一覧: Vec<u32> = match 読み取り器.read_indices() {
        Some(読み取り) => 読み取り.into_u32().collect(),
        None => {
            let 頂点数u32 = u32::try_from(頂点数).map_err(|原因| ソースのglTFの値の確認Error::頂点数がu32に収まらない { 頂点数, 原因 })?;
            (0..頂点数u32).collect()
        }
    };

    let 頂点一覧 = 頂点一覧を組み立てる(位置一覧, 法線一覧, 接線一覧, テクスチャ座標list);

    Ok(未確定メッシュデータ { 頂点一覧, インデックス一覧 })
}

fn 頂点一覧を組み立てる(位置一覧: Vec<[f32; 3]>, 法線一覧: Option<Vec<[f32; 3]>>, 接線一覧: Option<Vec<[f32; 4]>>, テクスチャ座標list: Vec<[f32; 2]>) -> Vec<未確定頂点属性> {
    let 頂点数 = 位置一覧.len();
    let 法線オプション一覧 = 各頂点へオプション化する(法線一覧, 頂点数);
    let 接線オプション一覧 = 各頂点へオプション化する(接線一覧, 頂点数);

    位置一覧
        .into_iter()
        .zip(法線オプション一覧)
        .zip(接線オプション一覧)
        .zip(テクスチャ座標list)
        .map(|(((位置, 法線), 接線), テクスチャ座標)| 未確定頂点属性 { 位置, 法線, 接線, テクスチャ座標 })
        .collect()
}

fn 各頂点へオプション化する<値>(一覧: Option<Vec<値>>, 頂点数: usize) -> Vec<Option<値>> {
    match 一覧 {
        Some(一覧) => 一覧.into_iter().map(Some).collect(),
        None => (0..頂点数).map(|_| None).collect(),
    }
}
