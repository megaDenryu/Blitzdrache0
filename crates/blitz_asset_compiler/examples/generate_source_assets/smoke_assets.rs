//! ソースルートの動作確認のディレクトリへ書き出す検証用ソースアセット一式。担当するのは、このディレクトリに何が並ぶかである。
//! quadのホットリロード検証・シャドウ検証・材質境界の検収が同じディレクトリを読むため、書き手をここへ集める。
//! ファイルの名前はソースルートのパスの宣言(`動作確認のソースのパス`)が持ち、この工程は宣言したファイルへ書くことだけを行う。
//! 文書の中で `uri` として書く共有バッファと画像の名前は glTF の文書の中身であり、文書の側が持つ。

use blitz_asset_compiler::動作確認のソースのパス;

use super::{geometry, gltf_json, indirect_probe_geometry, indirect_probe_gltf_json};
use super::{multi_material_geometry, multi_material_gltf_json};
use super::{shadow_scene_geometry, shadow_scene_gltf_json, shadow_scene_texture, textures};
use crate::try_ファイルへ書き込む;

pub(super) fn try_書き出す(動作確認: &動作確認のソースのパス) -> Result<(), String> {
    try_ファイルへ書き込む(動作確認.板(), gltf_json::文書のJSON文字列.as_bytes())?;
    let 代替文書 = gltf_json::文書のJSON文字列.replace(&動作確認.板のベースカラー().名前の表記(), &動作確認.代替板のベースカラー().名前の表記());
    try_ファイルへ書き込む(動作確認.代替板(), 代替文書.as_bytes())?;
    try_ファイルへ書き込む(動作確認.板の共有バッファ(), &geometry::バッファバイト列を作る())?;
    textures::try_quad用の単色画像2枚を保存する(動作確認)?;
    try_材質境界アセットを書き出す(動作確認)?;
    try_遠方環境の検収アセットを書き出す(動作確認)?;
    try_シャドウ検証アセットを書き出す(動作確認)
}

/// 材質境界の検収アセット。同じ形と同じバッファを、2材質2プリミティブと1材質1プリミティブの2つの文書が読む。
/// 材質の係数だけを差し替えた3つ目の文書も同じバッファを読む。差し替えの前後で形が変わらないことが、
/// 画素の違いを材質の違いだけに帰属させる根拠になる。
fn try_材質境界アセットを書き出す(動作確認: &動作確認のソースのパス) -> Result<(), String> {
    try_ファイルへ書き込む(動作確認.材質境界の検収の共有バッファ(), &multi_material_geometry::バッファバイト列を作る())?;
    try_ファイルへ書き込む(動作確認.二材質(), multi_material_gltf_json::二材質の文書().as_bytes())?;
    try_ファイルへ書き込む(動作確認.代替二材質(), multi_material_gltf_json::代替の二材質の文書().as_bytes())?;
    try_ファイルへ書き込む(動作確認.単一材質(), multi_material_gltf_json::単一材質の文書().as_bytes())
}

/// 遠方環境の消費の検収アセット。金属と誘電体の板を粗さの水準ごとに並べた1つの世界であり、
/// 板ごとに材質とプリミティブが分かれる。
fn try_遠方環境の検収アセットを書き出す(動作確認: &動作確認のソースのパス) -> Result<(), String> {
    try_ファイルへ書き込む(動作確認.遠方環境の検収の共有バッファ(), &indirect_probe_geometry::バッファバイト列を作る())?;
    try_ファイルへ書き込む(動作確認.遠方環境の検収(), indirect_probe_gltf_json::文書().as_bytes())
}

fn try_シャドウ検証アセットを書き出す(動作確認: &動作確認のソースのパス) -> Result<(), String> {
    try_ファイルへ書き込む(動作確認.影のシーン(), shadow_scene_gltf_json::文書のJSON文字列.as_bytes())?;
    try_ファイルへ書き込む(動作確認.影のシーンの共有バッファ(), &shadow_scene_geometry::バッファバイト列を作る())?;
    shadow_scene_texture::try_シャドウ検証用の白画像を保存する(動作確認)
}
