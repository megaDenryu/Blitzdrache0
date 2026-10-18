//! 地表層テクスチャ集の層割当(同じ材質名を指す2層・タイルの無い材質名・空の材質名)の仕様の回帰テスト。
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「焼き方の指定」
//!
//! `cargo xtask gen-source-assets`で生成済みのassets/surface_layer_textures/の4枚のタイルを読む。
//!
//! 注意: `cargo test`のテストバイナリはパッケージディレクトリを作業ディレクトリとして実行されるため、
//! リポジトリのソースルートは作業ディレクトリでなく`テスト置き場test準備`が導く。

#![allow(clippy::unwrap_used)]
#![allow(non_snake_case)]

use crate::{try_地表層テクスチャ集アセットをコンパイルする, テクスチャ格納の方式, 地表層タイル置き場, 地表材質の層割当};
use blitz_engine::地表層テクスチャ集::try_実行時形式から地表層テクスチャ集を読む;

fn calcタイル置き場() -> 地表層タイル置き場 {
    地表層タイル置き場::fromソースルート(&crate::テストツール::テスト置き場test準備::リポジトリのソースルート())
}

fn 焼く(層割当: &地表材質の層割当) -> Result<Vec<u8>, String> {
    try_地表層テクスチャ集アセットをコンパイルする(&calcタイル置き場(), 層割当, テクスチャ格納の方式::全てRGBA8)
        .map(|結果| 結果.実行時バイト列)
        .map_err(|誤り| 誤り.to_string())
}

#[test]
fn 同じ材質名を2つの層が指しても焼けて索引が一致する() {
    let 層割当 = 地表材質の層割当::try_from文字列(["grass_a", "grass_a", "rock_a", "sand_a"]).unwrap();
    let テクスチャ集 = try_実行時形式から地表層テクスチャ集を読む(&焼く(&層割当).unwrap()).unwrap();
    // タイルは重複を除いて3枚になり、層0と層1が同じ索引を指す。
    assert_eq!(テクスチャ集.材質ごとのタイル().len(), 3);
    let 索引 = テクスチャ集.層ごとの材質索引().層ごとの索引();
    assert_eq!(索引[0], 索引[1]);
}

#[test]
fn 置き場にタイルが無い材質名を指す層割当は型付きエラーになる() {
    let 層割当 = 地表材質の層割当::try_from文字列(["存在しない材質", "dirt_a", "rock_a", "sand_a"]).unwrap();
    let 誤り = 焼く(&層割当).unwrap_err();
    assert!(誤り.contains("存在しない材質"), "失敗の文言が材質名を名指していない: {誤り}");
}

#[test]
fn 空の材質名を持つ層割当は生成の時点で拒む() {
    assert!(地表材質の層割当::try_from文字列(["  ", "dirt_a", "rock_a", "sand_a"]).is_err());
}
