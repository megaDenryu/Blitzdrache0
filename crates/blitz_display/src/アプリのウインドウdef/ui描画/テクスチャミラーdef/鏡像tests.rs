//! 鏡像の部分書き込みと、画像の部分更新の生成時の検証と、テクスチャミラーが部分の差分を部分の書き換えのまま渡すことを確かめるテスト。

use super::super::uiテクスチャの更新def::UIテクスチャの更新;
use super::{テクスチャミラー, 画像の書き込み位置, 画像の部分更新, 鏡像};

#[test]
fn 指定位置にだけパッチが書き込まれる() {
    let 全体幅 = 4;
    let mut 全体 = 鏡像 {
        幅: 全体幅,
        高さ: 2,
        rgba8: vec![0u8; 全体幅 * 2 * 4],
    };
    let パッチ = vec![9u8; 2 * 4];
    let 部分更新 = 画像の部分更新::try_new([2, 1], パッチ.clone()).unwrap_or_else(|誤り| panic!("{誤り}"));
    全体.部分を書き込む(画像の書き込み位置::new([1, 1]), &部分更新);
    let 開始 = (全体幅 + 1) * 4;
    assert_eq!(&全体.rgba8[開始..開始 + 8], &パッチ[..]);
    assert_eq!(&全体.rgba8[0..4], &[0, 0, 0, 0]);
}

#[test]
fn 画素の長さが寸法と合わない部分更新は作れない() {
    assert!(画像の部分更新::try_new([2, 2], vec![0u8; 15]).is_err());
}

// 1辺の画素数が`一辺`の正方形を、赤・緑・青・不透明度がどれも`値`の画素で塗ったeguiの画像。乗算済みの形で渡すのは、乗算していない形で渡すとeguiが色を不透明度で掛けて、画素の列が`値`の並びでなくなるためである。
fn 塗った画像(一辺: usize, 値: u8) -> egui::ColorImage {
    egui::ColorImage::from_rgba_premultiplied([一辺, 一辺], &vec![値; 一辺 * 一辺 * 4])
}

// 差分1件だけを持つeguiのテクスチャの差分を、ミラーへ反映して更新の列を作る。
fn 差分1件を反映する(ミラー: &mut テクスチャミラー, 差分: egui::epaint::ImageDelta) -> Vec<UIテクスチャの更新> {
    let 差分の列 = egui::TexturesDelta {
        set: vec![(egui::TextureId::Managed(3), 差分)],
        free: Vec::new(),
    };
    ミラー.try_差分を反映して更新の列を作る(&差分の列).unwrap_or_else(|誤り| panic!("{誤り}"))
}

#[test]
fn 部分の差分は全体の登録へ畳まず部分の書き換えのまま渡す() {
    let mut ミラー = テクスチャミラー::new();
    let 初回 = 差分1件を反映する(&mut ミラー, egui::epaint::ImageDelta::full(塗った画像(4, 0), egui::TextureOptions::NEAREST));
    let 最近傍 = blitz_render::UIテクスチャの補間::new(blitz_render::画素の補間::最近傍, blitz_render::画素の補間::最近傍);
    assert!(matches!(初回.as_slice(), [UIテクスチャの更新::登録(_, _, 補間)] if *補間 == 最近傍), "初めての画像をeguiが指定した最近傍の補間で登録しなかった");
    let 部分 = 差分1件を反映する(&mut ミラー, egui::epaint::ImageDelta::partial([1, 2], 塗った画像(2, 9), egui::TextureOptions::NEAREST));
    let [UIテクスチャの更新::部分の書き換え(_, 位置, 素材)] = 部分.as_slice() else {
        panic!("部分の差分を部分の書き換えのまま渡さなかった: {部分:?}");
    };
    assert_eq!(*位置, blitz_render::UIテクスチャの書き込み位置::new(1, 2));
    assert_eq!(*素材, blitz_render::UIテクスチャ素材::try_new(2, 2, vec![9; 16]).unwrap_or_else(|誤り| panic!("{誤り}")));
}

#[test]
fn 寸法の変わらない全体の差分は全体を覆う部分の書き換えにし寸法の変わる差分は登録し直す() {
    let mut ミラー = テクスチャミラー::new();
    差分1件を反映する(&mut ミラー, egui::epaint::ImageDelta::full(塗った画像(4, 0), egui::TextureOptions::NEAREST));
    let 同じ寸法 = 差分1件を反映する(&mut ミラー, egui::epaint::ImageDelta::full(塗った画像(4, 5), egui::TextureOptions::NEAREST));
    let [UIテクスチャの更新::部分の書き換え(_, 位置, 素材)] = 同じ寸法.as_slice() else {
        panic!("寸法の変わらない全体の差分を部分の書き換えにしなかった: {同じ寸法:?}");
    };
    assert_eq!(*位置, blitz_render::UIテクスチャの書き込み位置::new(0, 0));
    assert_eq!(*素材, blitz_render::UIテクスチャ素材::try_new(4, 4, vec![5; 64]).unwrap_or_else(|誤り| panic!("{誤り}")));
    let 違う寸法 = 差分1件を反映する(&mut ミラー, egui::epaint::ImageDelta::full(塗った画像(8, 1), egui::TextureOptions::NEAREST));
    assert!(matches!(違う寸法.as_slice(), [UIテクスチャの更新::登録(..)]), "寸法の変わる全体の差分を登録し直さなかった");
}
