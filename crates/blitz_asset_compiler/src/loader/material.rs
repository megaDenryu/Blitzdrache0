//! @purpose @rejected 金属粗さの物理ベース材質データの抽出: ベースカラー・metallicRoughness・法線マップ
//! (いずれも無ければNone)と係数(baseColor/metallic/roughness)をまとめる(判断23)。
//! テクスチャは復号した原寸を、テクスチャ格納の方式と材質テクスチャ役割の組が決める格納形式へ焼いてから持つ。
//! 返すのが`マテリアルデータ`でなく金属粗さPBRの選択肢そのものなのは、glTFが表せるシェーディングモデルがこれ1つだからである。
//! 判別共用体で返すと、呼び出し側にglTFからは決して出てこない選択肢の手当てを強いることになる。

use std::path::PathBuf;

use blitz_engine::テクスチャの格納::格納済みテクスチャ;
use blitz_engine::金属粗さの物理ベース材質データ;

use crate::error::ソースのglTFのreadError;
use crate::テクスチャの格納::{try_テクスチャ格納の方式と役割に従って原寸を格納済みテクスチャへ焼く, テクスチャ格納の方式, 材質テクスチャ役割};

use super::document::読み込んだGltf;
use super::テクスチャの復号;

pub(super) fn try_gltfからマテリアルを作る(
    gltf: &読み込んだGltf, プリミティブ: &gltf::Primitive<'_>, 格納の方式: テクスチャ格納の方式
) -> Result<(金属粗さの物理ベース材質データ, Vec<PathBuf>), ソースのglTFのreadError> {
    let マテリアル = プリミティブ.material();
    let pbr = マテリアル.pbr_metallic_roughness();
    let mut 参照ファイル一覧 = Vec::new();

    let ベースカラー = try_情報から取り出す(gltf, pbr.base_color_texture(), &mut 参照ファイル一覧, 格納の方式, 材質テクスチャ役割::ベースカラー)?;
    let 金属粗さ = try_情報から取り出す(gltf, pbr.metallic_roughness_texture(), &mut 参照ファイル一覧, 格納の方式, 材質テクスチャ役割::金属粗さ)?;
    let 法線マップ = try_法線情報から取り出す(gltf, マテリアル.normal_texture(), &mut 参照ファイル一覧, 格納の方式)?;

    Ok((
        金属粗さの物理ベース材質データ {
            ベースカラー,
            金属粗さ,
            法線マップ,
            ベースカラー係数: pbr.base_color_factor(),
            金属度係数: pbr.metallic_factor(),
            粗さ係数: pbr.roughness_factor(),
        },
        参照ファイル一覧,
    ))
}

fn try_情報から取り出す(
    gltf: &読み込んだGltf,
    情報: Option<gltf::texture::Info<'_>>,
    参照ファイル一覧: &mut Vec<PathBuf>,
    格納の方式: テクスチャ格納の方式,
    役割: 材質テクスチャ役割,
) -> Result<Option<格納済みテクスチャ>, ソースのglTFのreadError> {
    let Some(情報) = 情報 else {
        return Ok(None);
    };
    try_焼いて参照を足す(gltf, &情報.texture(), 参照ファイル一覧, 格納の方式, 役割).map(Some)
}

fn try_法線情報から取り出す(
    gltf: &読み込んだGltf,
    情報: Option<gltf::material::NormalTexture<'_>>,
    参照ファイル一覧: &mut Vec<PathBuf>,
    格納の方式: テクスチャ格納の方式,
) -> Result<Option<格納済みテクスチャ>, ソースのglTFのreadError> {
    let Some(情報) = 情報 else {
        return Ok(None);
    };
    try_焼いて参照を足す(gltf, &情報.texture(), 参照ファイル一覧, 格納の方式, 材質テクスチャ役割::法線マップ).map(Some)
}

fn try_焼いて参照を足す(
    gltf: &読み込んだGltf,
    テクスチャ: &gltf::Texture<'_>,
    参照ファイル一覧: &mut Vec<PathBuf>,
    格納の方式: テクスチャ格納の方式,
    役割: 材質テクスチャ役割,
) -> Result<格納済みテクスチャ, ソースのglTFのreadError> {
    let (原寸, パス) = テクスチャの復号::try_デコードする(gltf, テクスチャ)?;
    if let Some(パス) = パス {
        参照ファイル一覧.push(パス);
    }
    Ok(try_テクスチャ格納の方式と役割に従って原寸を格納済みテクスチャへ焼く(格納の方式, 役割, &原寸)?)
}
