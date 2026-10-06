//! `source_asset_export_*`試験が共有する、小さな区画割りと大域世界の組み立てヘルパー。
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use blitz_asset_compiler::{ソースアセットの相対パス, ソースルート};
use editor_server::{ファイル保管庫, プロジェクト保管庫, マザーハイトマップ, 世界の区画割り, 位置3次元, 大域世界構造, 広域道路};

pub fn 小さな区画割り() -> 世界の区画割り {
    世界の区画割り {
        一辺のメートル: 8.0,
        軸あたりチャンク数: 2,
        チャンクあたり格子解像度: 2,
    }
}

/// 実寸の家屋1件が1チャンクへ丸ごと収まる大きさの区画割り。1チャンクが32メートル四方になる。
/// 小さな区画割り(1チャンク4メートル四方)では、家屋の外接箱がチャンクからはみ出して書き出しが拒む。
pub fn 建物を据えられる区画割り() -> 世界の区画割り {
    世界の区画割り {
        一辺のメートル: 64.0,
        軸あたりチャンク数: 2,
        チャンクあたり格子解像度: 4,
    }
}

pub fn エディターの区画割り() -> 世界の区画割り {
    世界の区画割り {
        一辺のメートル: 1024.0,
        軸あたりチャンク数: 4,
        チャンクあたり格子解像度: 128,
    }
}

pub fn 大域世界を保存する(保管庫: &ファイル保管庫, 区画割り: 世界の区画割り) {
    let 構造 = 大域世界構造 {
        区画割り,
        広域道路一覧: vec![広域道路 {
            制御点列: vec![位置3次元 { x: 0.0, y: 0.0, z: 0.0 }],
            全幅メートル: 4.0,
            細分割数: 4,
        }],
    };
    保管庫.大域世界の構造を検証して保存する(構造).unwrap();
}

/// マザーハイトマップを`高さ(x,z) = z*一辺頂点数 + x`という、位置ごとに一意な値で埋める。
/// 隣接チャンクの境界一致は「たまたま同じ定数」でなく「同じ添字を指した」ことで検査したいため、一意な値にする。
pub fn マザーを一意な値で保存する(保管庫: &ファイル保管庫, 区画割り: 世界の区画割り) {
    let 一辺頂点数 = 区画割り.マザーハイトマップの格子解像度().unwrap();
    let mut バイト列 = Vec::new();
    for z in 0..一辺頂点数 {
        for x in 0..一辺頂点数 {
            let 収まる値 = u16::try_from(z * 一辺頂点数 + x).unwrap();
            バイト列.extend_from_slice(&f32::from(収まる値).to_le_bytes());
        }
    }
    let 格子 = マザーハイトマップ::生成する(一辺頂点数, バイト列).unwrap();
    保管庫.大域世界の高さ格子を検証して保存する(格子).unwrap();
}

pub fn 零のマザーを保存する(保管庫: &ファイル保管庫, 区画割り: 世界の区画割り) {
    let 一辺頂点数 = 区画割り.マザーハイトマップの格子解像度().unwrap();
    let 標本数 = usize::try_from(一辺頂点数).unwrap().pow(2);
    let 格子 = マザーハイトマップ::生成する(一辺頂点数, vec![0; 標本数 * 4]).unwrap();
    保管庫.大域世界の高さ格子を検証して保存する(格子).unwrap();
}

/// 地表層のタイル画像をリポジトリの`assets/surface_layer_textures/`から一時プロジェクトへ複製する。
/// エディターの世界を焼く経路が地表層テクスチャ集を必ず焼くため、タイルの無い一時プロジェクトでは書き出しが拒まれる。
pub fn 地表層のタイルを配置する(一時: &super::一時プロジェクト) {
    let ディレクトリ名 = Path::new("surface_layer_textures");
    let 元ディレクトリ = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets").join(ディレクトリ名);
    let 先ディレクトリ = 一時.ルート().join("assets").join(ディレクトリ名);
    std::fs::create_dir_all(&先ディレクトリ).unwrap();
    let 一覧 = std::fs::read_dir(&元ディレクトリ).unwrap_or_else(|誤り| panic!("地表層のタイルを読めない。`cargo xtask gen-source-assets`で生成し直す: {誤り}"));
    for 項目 in 一覧 {
        let 元 = 項目.unwrap().path();
        let 名前 = 元.file_name().unwrap_or_else(|| panic!("タイルのファイル名が無い: {}", 元.display()));
        std::fs::copy(&元, 先ディレクトリ.join(名前)).unwrap();
    }
}

/// 建物の部品(`parts/`)と植生の原型(`props/`)をリポジトリの`assets/`から一時プロジェクトへ複製する。
/// エディターの世界は全建物の部品と全植生の原型を必須の素材として読むため、無い一時プロジェクトでは書き出しが拒まれる。
pub fn 部品と小物の原型を配置する(一時: &super::一時プロジェクト) {
    for ディレクトリ名 in ["parts", "props"] {
        let 元ディレクトリ = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets").join(ディレクトリ名);
        let 先ディレクトリ = 一時.ルート().join("assets").join(ディレクトリ名);
        std::fs::create_dir_all(&先ディレクトリ).unwrap();
        let 一覧 = std::fs::read_dir(&元ディレクトリ).unwrap_or_else(|誤り| panic!("{}を読めない: {誤り}", 元ディレクトリ.display()));
        for 項目 in 一覧 {
            let 元 = 項目.unwrap().path();
            let 名前 = 元.file_name().unwrap_or_else(|| panic!("ファイル名が無い: {}", 元.display()));
            std::fs::copy(&元, 先ディレクトリ.join(名前)).unwrap();
        }
    }
}

pub fn フォックスのソースを配置する(一時: &super::一時プロジェクト) {
    let 元のソースルート = ソースルート::生成する(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets"));
    let 先のソースルート = ソースルート::生成する(一時.ルート().join("assets"));
    let 元 = 元のソースルート.宣言の相対パスが指すソース(ソースアセットの相対パス::フォックス);
    let 先 = 先のソースルート.宣言の相対パスが指すソース(ソースアセットの相対パス::フォックス);
    let 親 = 先のソースルート.宣言の相対パスが指すソースを収める場所(ソースアセットの相対パス::フォックス);
    std::fs::create_dir_all(親).unwrap_or_else(|誤り| panic!("フォックスの配置先を作れない。`cargo xtask fetch-assets`で素材を取得し直す: {誤り}"));
    std::fs::copy(元, 先).unwrap_or_else(|誤り| panic!("フォックスのソースを複製できない。`cargo xtask fetch-assets`で素材を取得し直す: {誤り}"));
}
