//! チャンク目録の形式が、中身のある項目と無い項目を往復し、同じ値から同じバイト列を作り、前の形式版を断ることを検査する。

#![allow(clippy::unwrap_used)]

use super::{try_チャンク目録を実行時形式へ格納する, try_実行時形式からチャンク目録を読む};
use crate::asset::実行時形式::{try_実行時アセットを格納する, ヘッダー長, アセットの実行時形式の読み書きError, アセット形式のバージョン, 共通ヘッダーの読み書きError, 実行時アセットKind};
use crate::streaming::{チャンク一辺, チャンク目録, チャンク目録の項目};
use crate::{アセットID, チャンク座標};

fn 中身のある項目と無い項目の目録() -> チャンク目録 {
    let mut 目録 = チャンク目録::from一辺(チャンク一辺::try_new(64.0).unwrap());
    let 地形だけ = チャンク目録の項目::from地形(アセットID::try_new("editor_terrain_x0_z0").unwrap());
    let 中身あり = チャンク目録の項目::from地形(アセットID::try_new("editor_terrain_x-1_z2").unwrap()).with中身(アセットID::try_new("chunk_contents_x-1_z2").unwrap());
    目録.try_登録する(チャンク座標::new(0, 0), 地形だけ).unwrap();
    目録.try_登録する(チャンク座標::new(-1, 2), 中身あり).unwrap();
    目録
}

#[test]
fn チャンク目録の形式の足場tests_中身のある項目と無い項目が往復で等しい() {
    let 目録 = 中身のある項目と無い項目の目録();
    let 復元 = try_実行時形式からチャンク目録を読む(&try_チャンク目録を実行時形式へ格納する(&目録).unwrap()).unwrap();
    assert_eq!(復元.一辺(), 目録.一辺());
    assert_eq!(復元.iter全登録().collect::<Vec<_>>(), 目録.iter全登録().collect::<Vec<_>>());
    let 中身あり = 復元.項目を参照する(チャンク座標::new(-1, 2)).unwrap();
    assert_eq!(中身あり.中身().map(アセットID::文字列を返す), Some("chunk_contents_x-1_z2"));
    assert_eq!(復元.項目を参照する(チャンク座標::new(0, 0)).unwrap().中身(), None);
}

#[test]
fn チャンク目録の形式の足場tests_同じ値から同じバイト列ができる() {
    let 一回目 = try_チャンク目録を実行時形式へ格納する(&中身のある項目と無い項目の目録()).unwrap();
    let 二回目 = try_チャンク目録を実行時形式へ格納する(&中身のある項目と無い項目の目録()).unwrap();
    assert_eq!(一回目, 二回目);
}

#[test]
fn チャンク目録の形式の足場tests_前の形式版を断る() {
    let 内容 = try_チャンク目録を実行時形式へ格納する(&中身のある項目と無い項目の目録()).unwrap();
    let 前の形式版 = try_実行時アセットを格納する(アセット形式のバージョン::V2, 実行時アセットKind::チャンク目録, &内容[ヘッダー長..]).unwrap();
    assert!(matches!(
        try_実行時形式からチャンク目録を読む(&前の形式版),
        Err(アセットの実行時形式の読み書きError::ヘッダー(共通ヘッダーの読み書きError::未対応の形式のバージョン(2)))
    ));
}
