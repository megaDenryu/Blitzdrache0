//! ソースアセットの生成器。決定的・ネット不要。書き出すものは起動引数で2つに分かれる。
//!
//! 引数なし(`cargo xtask gen-source-assets`)では検証用の世界のソースを書き出す。行き先は
//! assets/smoke/ へ quad.gltf・quad_alt.gltf・quad.bin・2色のテクスチャと、
//! shadow_scene.gltf・shadow_scene.bin・shadow_scene_white.png(判断37)と、
//! 材質境界の検収用のmulti_material.bin・multi_material_two.gltf・multi_material_one.gltfと、
//! 遠方環境の消費の検収用のindirect_probe.bin・indirect_probe.gltfを、
//! assets/chunk_world/ へ25チャンク分のglTFと共有バッファと目録ソースを、
//! assets/terrain_world/ へ25チャンク分の高さ格子と目録ソースを、
//! assets/vegetation_world/ へ植生の原型glTFと頂点量の診断用に面を細分化した原型glTFと1チャンクの目録ソースを、
//! assets/village_world/ へ見本の集落の地面1チャンク分の高さ格子と目録ソースを、
//! assets/part_house_row_world/ へ部品で組んだ家の並びの平らな地面1チャンク分の高さ格子と目録ソースを、
//! assets/part_tree_row_world/ へ部品で組んだ木の並びの平らな地面1チャンク分の高さ格子と目録ソースを、
//! assets/terrain_visual_world/ へ目視見本の地面1チャンク分の高さ格子と目録ソースと材質見本の立体のglTFを、
//! assets/night_lights_world/ へ夜の多光源の地面1チャンク分の高さ格子と目録ソースを、
//! assets/stone_hut_world/ へ屋内の多光源の平らな地面1チャンク分の高さ格子と目録ソースを、
//! assets/texture_compression_world/ へブロック圧縮の対照の素材(512画素四方の滑らかなグラデーションと決定的な雑音)と
//! それらをベースカラーに持つ板2枚のglTFと1チャンクの目録ソースを、
//! assets/surface_layer_textures/ へ地表材質の4層(草・泥・岩・砂)の純色タイル画像を書き出す。
//!
//! `--game-map-seed <数>`(`cargo xtask gen-game-map --seed <数>`)では場所巡りの世界だけを書き出す。行き先は
//! ソースルート(既定はassets/、`--source-root <パス>`で差し替える)の下のfox_tour_world/であり、種から決めた
//! 9チャンク分の高さ格子と目録ソースと目的地の目印の柱のglTFと、生成に使った種そのものを書いたファイルと、
//! 焼き直しを省くための生成台帳である。
//!
//! 書き出す先の名前はどれも資産のコンパイラのソースルートのパスの宣言が持ち、この生成器は宣言したファイルへ書くだけである。

mod geometry;
mod textures;
#[path = "チャンク世界.rs"]
mod チャンク世界;
#[path = "チャンク目録ソース.rs"]
mod チャンク目録ソース;
#[path = "ブロック圧縮の対照世界.rs"]
mod ブロック圧縮の対照世界;
#[path = "一間四方の骨格の並びの世界.rs"]
mod 一間四方の骨格の並びの世界;
#[path = "動作確認のアセット.rs"]
mod 動作確認のアセット;
#[path = "四角形のgltf文書.rs"]
mod 四角形のgltf文書;
#[path = "地形の検証用の世界.rs"]
mod 地形の検証用の世界;
#[path = "地表層のタイル.rs"]
mod 地表層のタイル;
#[path = "場所巡りの世界.rs"]
mod 場所巡りの世界;
#[path = "夜の多光源の検収世界.rs"]
mod 夜の多光源の検収世界;
#[path = "家の並びの世界.rs"]
mod 家の並びの世界;
#[path = "屋内の多光源の検収世界.rs"]
mod 屋内の多光源の検収世界;
#[path = "影の検証シーンのgltf文書.rs"]
mod 影の検証シーンのgltf文書;
#[path = "影の検証シーンのテクスチャ.rs"]
mod 影の検証シーンのテクスチャ;
#[path = "影の検証シーンの幾何.rs"]
mod 影の検証シーンの幾何;
#[path = "木の並びの世界.rs"]
mod 木の並びの世界;
#[path = "材質境界の検収シーンのgltf文書.rs"]
mod 材質境界の検収シーンのgltf文書;
#[path = "材質境界の検収シーンの幾何.rs"]
mod 材質境界の検収シーンの幾何;
#[path = "植生の検証用の世界.rs"]
mod 植生の検証用の世界;
#[path = "検証用の世界.rs"]
mod 検証用の世界;
#[path = "生成の引数.rs"]
mod 生成の引数;
#[path = "目視見本の世界.rs"]
mod 目視見本の世界;
#[path = "見本の集落の世界.rs"]
mod 見本の集落の世界;
#[path = "遠方環境の検収世界のgltf文書.rs"]
mod 遠方環境の検収世界のgltf文書;
#[path = "遠方環境の検収世界の幾何.rs"]
mod 遠方環境の検収世界の幾何;
#[path = "遠方環境の検収世界の板.rs"]
mod 遠方環境の検収世界の板;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use 生成の引数::書き出す対象;

fn main() {
    if let Err(誤り) = try_起動引数から書き出しを実行する() {
        eprintln!("[generate_source_assets] {誤り}");
        std::process::exit(1);
    }
}

fn try_起動引数から書き出しを実行する() -> Result<(), String> {
    let 引数一覧: Vec<String> = std::env::args().skip(1).collect();
    match 生成の引数::try_引数一覧から書き出す対象を読む(&引数一覧)? {
        書き出す対象::場所巡りの世界 { 種, ソースルート, 広がり } => 場所巡りの世界::try_場所巡りの世界のソースを書き出す(&ソースルート, 種, 広がり).map(|_| ()),
        書き出す対象::検証用の世界 { ソースルート } => 検証用の世界::try_検証用の世界のソースを書き出す(&ソースルート),
    }
}

pub(crate) fn try_ディレクトリを作る(ディレクトリ: &絶対ディレクトリパス) -> Result<(), String> {
    ディレクトリ.try_ディレクトリを作る().map_err(|誤り| format!("{ディレクトリ}の作成に失敗した: {誤り}"))
}

/// 宣言したファイルへバイト列を書く。書き出しの失敗はどのファイルかを添えた文で返す。
pub(crate) fn try_ファイルへ書き込む(ファイル: &絶対ファイルパス, バイト列: &[u8]) -> Result<(), String> {
    ファイル.try_一時ファイル経由で書き込む(バイト列).map_err(|誤り| format!("{ファイル}: {誤り}"))
}

/// 宣言したファイルへ画像をPNGで書く。
///
/// 前提: 画像の符号化と書き出しは外部のクレート(`image`)が担い、生のパスを受け取る。
pub(crate) fn try_画像を保存する(ファイル: &絶対ファイルパス, 画像: &image::RgbaImage) -> Result<(), String> {
    画像.save(ファイル.外部の道具へ渡すパス()).map_err(|誤り| format!("{ファイル}: {誤り}"))
}
